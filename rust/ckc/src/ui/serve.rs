use super::common::*;
use super::open::Opener;
use super::request::{self, Config, Outcome};
use ckc_kernel::ERequest;
use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, Shutdown, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, RecvTimeoutError, SyncSender, sync_channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

// One deadline for reading the request (line, headers, body) and a fresh one
// for writing the answer: a slow client holds its connection slot for a bounded
// time, and a slow snapshot or ledger write never cuts off an answer already earned.
const DEADLINE: Duration = Duration::from_secs(10);
// Connections run on their own threads, at most this many at a time (each
// ledger write holds the ledger lock): stalled clients take slots, never the
// loop; past the cap, a newcomer takes the slot of the longest-idle one (`Idle`).
const CONNECTIONS: usize = 32;
// The decision form is a few hundred bytes; a larger body is never read.
const BODY_CAP: usize = 64 * 1024;

struct Timed<'a> {
    stream: &'a TcpStream,
    until: Instant,
}
impl Timed<'_> {
    fn left(&self) -> std::io::Result<Duration> {
        let left = self.until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::TimedOut,
                "HTTP deadline",
            ));
        }
        Ok(left)
    }
}
impl Read for Timed<'_> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.stream.set_read_timeout(Some(self.left()?))?;
        let mut stream = self.stream;
        stream.read(buf)
    }
}
impl Write for Timed<'_> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.stream.set_write_timeout(Some(self.left()?))?;
        let mut stream = self.stream;
        stream.write(buf)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        let mut stream = self.stream;
        stream.flush()
    }
}

fn latin1(bytes: &[u8]) -> String {
    bytes.iter().map(|b| char::from(*b)).collect()
}
fn line(reader: &mut impl BufRead) -> std::io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    reader.take(65537).read_until(b'\n', &mut bytes)?;
    if bytes.len() > 65536 {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "HTTP line too long",
        ));
    }
    Ok(bytes)
}
pub(super) enum Parsed {
    Closed,
    Request(ERequest),
    Answered(Outcome),
}
pub(super) fn parse(stream: impl Read, config: &Config) -> std::io::Result<Parsed> {
    let mut reader = BufReader::new(stream);
    let request_line = line(&mut reader)?;
    if request_line.is_empty() {
        return Ok(Parsed::Closed);
    }
    let value = latin1(&request_line);
    let parts = value.split_whitespace().collect::<Vec<_>>();
    if parts.len() != 3 || !matches!(parts[2], "HTTP/1.0" | "HTTP/1.1") {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "HTTP request line",
        ));
    }
    let mut fields: Vec<(String, String)> = Vec::new();
    for index in 0..=100 {
        let raw = line(&mut reader)?;
        if raw == b"\r\n" || raw == b"\n" || raw.is_empty() {
            break;
        }
        if index == 100 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "HTTP header count",
            ));
        }
        let value = latin1(&raw);
        if value.starts_with([' ', '\t']) {
            if let Some((_, prev)) = fields.last_mut() {
                prev.push_str(&value);
            }
            continue;
        }
        let Some((name, value)) = value.trim_end_matches(['\r', '\n']).split_once(':') else {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "HTTP header",
            ));
        };
        fields.push((name.to_ascii_lowercase(), value.trim().to_owned()));
    }
    let mut headers = BTreeMap::<String, String>::new();
    for (name, value) in fields {
        if let Some(old) = headers.get_mut(&name) {
            match name.as_str() {
                "content-type" | "content-length" => {}
                "cookie" => {
                    old.push_str("; ");
                    old.push_str(value.trim());
                }
                _ => {
                    old.push(',');
                    old.push_str(value.trim());
                }
            }
        } else {
            headers.insert(name, value.trim().to_owned());
        }
    }
    let host = headers.remove("host").unwrap_or_default();
    let origin = headers.remove("origin");
    let content_type = headers.remove("content-type").unwrap_or_default();
    let mut request = ERequest {
        method: parts[0].as_bytes().to_vec(),
        path: request::decode_path(parts[1]),
        host: host.clone().into_bytes(),
        origin: origin.clone().map(String::into_bytes),
        content_type: content_type.clone().into_bytes(),
        cookie: headers.remove("cookie").map(String::into_bytes),
        body: None,
    };
    // The kernel's gate decides Host, sign-in, method + session before a body
    // byte is read; the transport checks below keep a refused body unread.
    if let Some(outcome) = ckc_kernel::contract::ui_gate(&request, config.port, &config.session) {
        return request::gated(outcome)
            .map(Parsed::Answered)
            .map_err(std::io::Error::other);
    }
    let expected = format!("127.0.0.1:{}", config.port);
    let may_read = parts[0] == "POST"
        && host == expected
        && origin
            .as_ref()
            .is_none_or(|v| v == &format!("http://{expected}"))
        && content_type == "application/x-www-form-urlencoded";
    if may_read
        && let Some(length) = headers
            .get("content-length")
            .and_then(|s| s.parse::<usize>().ok())
            .filter(|n| *n <= BODY_CAP)
    {
        let mut bytes = Vec::new();
        if reader
            .by_ref()
            .take(length as u64)
            .read_to_end(&mut bytes)
            .is_ok_and(|n| n == length)
        {
            request.body = Some(bytes);
        }
    }
    Ok(Parsed::Request(request))
}
fn send(stream: &TcpStream, response: &request::Response) -> Result<()> {
    let mut timed = Timed {
        stream,
        until: Instant::now() + DEADLINE,
    };
    let mut header = format!("HTTP/1.0 {} {}\r\n", response.status, response.reason());
    for (name, value) in response.headers()? {
        header.push_str(&format!("{name}: {value}\r\n"));
    }
    header.push_str(&format!("Content-Length: {}\r\n\r\n", response.body.len()));
    timed
        .write_all(header.as_bytes())
        .and_then(|()| timed.write_all(&response.body))
        .map_err(|e| format!("ui: socket: {e}"))
}
// Close without dropping the answer: a client still sending (a body the gate
// refused unread) would turn a plain close into a reset that discards the
// response, so the server half-closes, then drains briefly (≤ 128 KiB, 1 s).
fn linger(stream: &TcpStream) {
    let _ = stream.shutdown(Shutdown::Write);
    let mut rest = Timed {
        stream,
        until: Instant::now() + Duration::from_secs(1),
    };
    let mut sink = [0; 8192];
    for _ in 0..16 {
        match rest.read(&mut sink) {
            Ok(n) if n > 0 => {}
            _ => break,
        }
    }
}
// A connection slot: dropping it, also while a panic unwinds, frees the slot.
struct Slot(SyncSender<()>);
impl Drop for Slot {
    fn drop(&mut self) {
        let _ = self.0.send(());
    }
}
// The connections that owe no page, oldest first: one that has shown no
// signed-in request yet (its request is being read, or its refusal goes out)
// and one in its lingering close. Without it, 32 silent connections held every
// slot until their deadlines and a page waited 11 s behind them (contract sec2
// F4). A connection with a signed-in request in hand is never in it.
#[derive(Default)]
struct Idle(Mutex<Stays>);
#[derive(Default)]
struct Stays {
    next: u64,
    open: BTreeMap<u64, (Instant, TcpStream)>,
}
// A stay this short is safe from newcomers, so a request whose thread starts
// late on a loaded host is still read, and a refused body is still drained.
const GRACE: Duration = Duration::from_millis(50);
impl Idle {
    fn stays(&self) -> MutexGuard<'_, Stays> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
    // Without a second handle to its socket the connection cannot be dropped: it stays.
    fn enter(self: &Arc<Self>, stream: &TcpStream) -> Waiting {
        let id = stream.try_clone().ok().map(|handle| {
            let mut stays = self.stays();
            let id = stays.next;
            stays.next += 1;
            stays.open.insert(id, (Instant::now(), handle));
            id
        });
        Waiting {
            idle: Arc::clone(self),
            id,
        }
    }
    // Shuts the longest-idle connection once its grace is over: its thread reads
    // the end of the stream and frees its slot.
    fn drop_oldest(&self) -> bool {
        match self.stays().open.first_entry() {
            Some(oldest) if oldest.get().0.elapsed() >= GRACE => {
                let _ = oldest.remove().1.shutdown(Shutdown::Both);
                true
            }
            _ => false,
        }
    }
}
// One connection's stay in `Idle`; dropping it, also on a failed spawn, ends the stay.
struct Waiting {
    idle: Arc<Idle>,
    id: Option<u64>,
}
impl Waiting {
    // false = the connection was dropped for a newcomer meanwhile.
    fn end(&mut self) -> bool {
        self.id
            .take()
            .is_none_or(|id| self.idle.stays().open.remove(&id).is_some())
    }
}
impl Drop for Waiting {
    fn drop(&mut self) {
        self.end();
    }
}
// A slot for an accepted connection: a free one, else the one that the
// longest-idle connection gives up; while every slot answers or stands in its
// grace, the newcomer waits.
fn claim(taken: &Receiver<()>, idle: &Idle) -> Result<()> {
    let (mut wait, mut dropped) = (Duration::ZERO, false);
    loop {
        match taken.recv_timeout(wait) {
            Ok(()) => return Ok(()),
            Err(RecvTimeoutError::Timeout) => {}
            Err(error) => return Err(format!("ui: serve: {error}")),
        }
        dropped = dropped || idle.drop_oldest();
        wait = Duration::from_millis(5);
    }
}
fn handle(
    stream: &TcpStream,
    reading: Waiting,
    root: &Path,
    config: &Config,
    idle: &Arc<Idle>,
) -> Result<()> {
    let result = answer(stream, reading, root, config);
    let _closing = idle.enter(stream);
    linger(stream);
    result
}
// A refusal goes out inside its connection's stay, so a client that does not
// read it holds no slot against a newcomer: a refusal page is 12 KB, and its
// write waits out the deadline where the socket's send buffer is smaller.
fn refuse(stream: &TcpStream, mut reading: Waiting, response: &request::Response) -> Result<()> {
    let sent = send(stream, response);
    if reading.end() { sent } else { Ok(()) }
}
fn answer(stream: &TcpStream, mut reading: Waiting, root: &Path, config: &Config) -> Result<()> {
    let reader = Timed {
        stream,
        until: Instant::now() + DEADLINE,
    };
    let request = match parse(reader, config) {
        Ok(Parsed::Request(request)) => request,
        Ok(Parsed::Answered(Outcome::Response(response))) => {
            return refuse(stream, reading, &response);
        }
        Ok(Parsed::Answered(Outcome::Crash)) | Ok(Parsed::Closed) => return Ok(()),
        Err(_) => return refuse(stream, reading, &request::Response::unreadable()),
    };
    // Dropped for a newcomer before its signed-in request stood: no answer is owed.
    if !reading.end() {
        return Ok(());
    }
    let response = match request::respond(root, &request, config)? {
        Outcome::Response(response) => response,
        Outcome::Crash => return Err("ui: unexpected serve fault".into()),
    };
    if !response.cause.is_empty() {
        eprintln!("{}", response.cause);
    }
    send(stream, &response)
}
pub(super) fn run(root: &Path, port: u16) -> Result<()> {
    let listener =
        TcpListener::bind((Ipv4Addr::LOCALHOST, port)).map_err(|e| format!("ui: serve: {e}"))?;
    let mut config = Config::new(port);
    config.token = random_hex(32)
        .map_err(|e| format!("ui: serve: {e}"))?
        .into_bytes();
    config.session = random_hex(32)
        .map_err(|e| format!("ui: serve: {e}"))?
        .into_bytes();
    let opener = Arc::new(Opener::new(port, &config.session)?);
    println!("ui: serving http://127.0.0.1:{port}/");
    opener.announce();
    let again = Arc::clone(&opener);
    std::thread::spawn(move || {
        for line in std::io::stdin().lines() {
            if line.is_err() {
                break;
            }
            again.announce();
        }
    });
    let (root, config) = (Arc::new(PathBuf::from(root)), Arc::new(config));
    let (free, taken) = sync_channel(CONNECTIONS);
    for _ in 0..CONNECTIONS {
        free.send(()).map_err(|e| format!("ui: serve: {e}"))?;
    }
    let idle = Arc::new(Idle::default());
    loop {
        let (stream, _) = listener.accept().map_err(|e| format!("ui: socket: {e}"))?;
        claim(&taken, &idle)?;
        let slot = Slot(free.clone());
        // Entered here, in accept order, so the oldest is the one accepted first.
        let reading = idle.enter(&stream);
        let (root, config, idle) = (Arc::clone(&root), Arc::clone(&config), Arc::clone(&idle));
        let spawned = std::thread::Builder::new().spawn(move || {
            let _slot = slot;
            if let Err(error) = handle(&stream, reading, &root, &config, &idle) {
                eprintln!("{error}");
            }
        });
        if let Err(error) = spawned {
            eprintln!("ui: serve: {error}");
        }
    }
}
