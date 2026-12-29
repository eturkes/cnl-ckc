use super::common::*;
use super::open::Opener;
use super::request::{self, Config, Outcome};
use ckc_kernel::ERequest;
use std::collections::{BTreeMap, VecDeque};
use std::io::{BufRead, BufReader, ErrorKind, Read, Write};
use std::net::{Ipv4Addr, Shutdown, TcpListener, TcpStream};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Sender, channel};
use std::time::{Duration, Instant};

// One loop (`run`) holds every connection that owes no page (`Idle`) on nonblocking sockets, so a
// silent, slow or refused client costs a table entry; a signed-in request takes a thread of its own
// (`answer`), then its connection comes back to the loop for the lingering close (contract evl).

// One deadline for reading the head, a fresh one for a signed-in request's body and one for writing
// the answer: a slow client holds its place for a bounded time, and a slow snapshot or ledger write
// never cuts off an answer already earned.
const DEADLINE: Duration = Duration::from_secs(10);
// The lingering close ends at the client's own end of the stream, after this time or this many bytes.
const LINGER: (Duration, usize) = (Duration::from_secs(1), 128 * 1024);
// Signed-in requests that are answered at a time; the others wait in the order they came.
const ANSWERS: usize = 32;
// Past this many idle connections the longest-idle ones go, each once its grace is over: long enough
// that a request which its client sends late on a loaded host is still read.
const IDLE: usize = 32;
const GRACE: Duration = Duration::from_millis(50);
// Open connections in all, under the common limit of 1,024 files a process: half of them stay free
// for the answers' own files and pipes. At the cap the longest-idle half goes, grace or not.
const OPEN: usize = 512;
// A browser's request head is a few KB. The loop buffers it before anyone has signed in.
const HEAD_CAP: usize = 64 * 1024;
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
// The bytes of an answer.
fn wire(response: &request::Response) -> Result<Vec<u8>> {
    let mut bytes = format!("HTTP/1.0 {} {}\r\n", response.status, response.reason());
    for (name, value) in response.headers()? {
        bytes.push_str(&format!("{name}: {value}\r\n"));
    }
    bytes.push_str(&format!("Content-Length: {}\r\n\r\n", response.body.len()));
    let mut bytes = bytes.into_bytes();
    bytes.extend_from_slice(&response.body);
    Ok(bytes)
}

// A connection that owes no page: it has shown no signed-in request yet, its refusal goes out, or its
// answer is out. The close lingers, because a client still sending (a body that the gate refused
// unread) would turn a plain close into a reset that discards the answer: the server half-closes,
// then drains.
enum Stage {
    Reading(Vec<u8>),
    Refusing(Vec<u8>),
    Lingering(usize),
}
struct Idle {
    stream: TcpStream,
    since: Instant,
    until: Instant,
    stage: Stage,
}
// What one look at a connection found.
enum Seen {
    Nothing,
    Progress,
    // A signed-in request: the bytes read so far, its head whole.
    Signed(Vec<u8>),
    End,
}
impl Idle {
    fn new(stream: TcpStream, stage: Stage, time: Duration) -> std::io::Result<Self> {
        stream.set_nonblocking(true)?;
        let since = Instant::now();
        Ok(Self {
            stream,
            since,
            until: since + time,
            stage,
        })
    }
    fn lingering(stream: TcpStream) -> std::io::Result<Self> {
        let _ = stream.shutdown(Shutdown::Write);
        Self::new(stream, Stage::Lingering(0), LINGER.0)
    }
    // The answer goes out in the same look, so a newcomer's place never costs the sign-in answer.
    fn refuse(&mut self, response: &request::Response, config: &Config) -> Result<Seen> {
        self.stage = Stage::Refusing(wire(response)?);
        self.until = Instant::now() + DEADLINE;
        self.look(config)
    }
    // One read or write, as far as the socket takes it.
    fn look(&mut self, config: &Config) -> Result<Seen> {
        let late = Instant::now() >= self.until;
        let mut chunk = [0; 8192];
        match &mut self.stage {
            Stage::Reading(head) => {
                // Two bytes back: the blank line can come in two reads.
                let from = head.len().saturating_sub(2);
                let room = chunk.len().min(HEAD_CAP - head.len());
                let read = match self.stream.read(&mut chunk[..room]) {
                    Ok(n) => n,
                    Err(e) if waits(&e) && late => {
                        return self.refuse(&request::Response::unreadable(), config);
                    }
                    Err(e) if waits(&e) => return Ok(Seen::Nothing),
                    Err(_) => return Ok(Seen::End),
                };
                head.extend_from_slice(&chunk[..read]);
                if read == 0 || blank_line(&head[from..]) {
                    match parse(&head[..], config) {
                        Ok(Parsed::Request(_)) => Ok(Seen::Signed(std::mem::take(head))),
                        Ok(Parsed::Answered(Outcome::Response(response))) => {
                            self.refuse(&response, config)
                        }
                        Ok(Parsed::Answered(Outcome::Crash) | Parsed::Closed) => Ok(Seen::End),
                        Err(_) => self.refuse(&request::Response::unreadable(), config),
                    }
                } else if late || head.len() >= HEAD_CAP {
                    self.refuse(&request::Response::unreadable(), config)
                } else {
                    Ok(Seen::Progress)
                }
            }
            Stage::Refusing(answer) => match self.stream.write(answer) {
                Ok(n) if n < answer.len() => {
                    answer.drain(..n);
                    Ok(if late { Seen::End } else { Seen::Progress })
                }
                Ok(_) => {
                    let _ = self.stream.shutdown(Shutdown::Write);
                    self.since = Instant::now();
                    self.until = self.since + LINGER.0;
                    self.stage = Stage::Lingering(0);
                    Ok(Seen::Progress)
                }
                Err(e) if waits(&e) && !late => Ok(Seen::Nothing),
                Err(_) => Ok(Seen::End),
            },
            Stage::Lingering(drained) => match self.stream.read(&mut chunk) {
                Ok(n) if n > 0 && !late && *drained + n < LINGER.1 => {
                    *drained += n;
                    Ok(Seen::Progress)
                }
                Err(e) if waits(&e) && !late => Ok(Seen::Nothing),
                _ => Ok(Seen::End),
            },
        }
    }
}
fn waits(error: &std::io::Error) -> bool {
    matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::Interrupted)
}
// The end of a head: `parse` takes the end of its input for the end of the headers, so it gets a head
// that comes in pieces only once it is whole.
fn blank_line(bytes: &[u8]) -> bool {
    bytes.windows(2).any(|w| w == b"\n\n") || bytes.windows(3).any(|w| w == b"\n\r\n")
}

// A signed-in request's connection on its thread; dropping it, also while a panic unwinds or on a
// failed spawn, hands the connection back to the loop.
struct Answering {
    stream: Option<TcpStream>,
    back: Sender<Option<TcpStream>>,
}
impl Drop for Answering {
    fn drop(&mut self) {
        let _ = self.back.send(self.stream.take());
    }
}
fn answer(stream: &TcpStream, head: &[u8], root: &Path, config: &Config) -> Result<()> {
    let within = || Timed {
        stream,
        until: Instant::now() + DEADLINE,
    };
    let send = |response: &request::Response| {
        let answer = wire(response)?;
        within()
            .write_all(&answer)
            .map_err(|e| format!("ui: socket: {e}"))
    };
    stream
        .set_nonblocking(false)
        .map_err(|e| format!("ui: socket: {e}"))?;
    let request = match parse(head.chain(within()), config) {
        Ok(Parsed::Request(request)) => request,
        Ok(Parsed::Answered(Outcome::Response(response))) => return send(&response),
        Ok(Parsed::Answered(Outcome::Crash) | Parsed::Closed) => return Ok(()),
        Err(_) => return send(&request::Response::unreadable()),
    };
    let response = match request::respond(root, &request, config)? {
        Outcome::Response(response) => response,
        Outcome::Crash => return Err("ui: unexpected serve fault".into()),
    };
    if !response.cause.is_empty() {
        eprintln!("{}", response.cause);
    }
    send(&response)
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
    serve(&listener, root, config).map_err(|e| format!("ui: socket: {e}"))
}
// How many idle connections go, the longest-idle first in `ages`.
fn surplus(ages: &[Duration], full: bool) -> usize {
    let spare = ages.len().saturating_sub(IDLE);
    let over = ages[..spare].partition_point(|age| *age >= GRACE);
    if full { over.max(ages.len() / 2) } else { over }
}
fn serve(listener: &TcpListener, root: &Path, config: Config) -> std::io::Result<()> {
    let (root, config) = (Arc::new(PathBuf::from(root)), Arc::new(config));
    let (back, returned) = channel();
    let mut idle: Vec<Idle> = Vec::new();
    let mut signed: VecDeque<(TcpStream, Vec<u8>)> = VecDeque::new();
    let (mut answering, mut pause) = (0, Duration::ZERO);
    loop {
        // Nothing to look at: the accept itself waits.
        listener.set_nonblocking(!idle.is_empty() || answering > 0)?;
        let open = |idle: &Vec<Idle>, signed: &VecDeque<_>| idle.len() + signed.len() + answering;
        let (mut moved, mut full) = (false, open(&idle, &signed) >= OPEN);
        while !full {
            match listener.accept() {
                Ok((stream, _)) => {
                    listener.set_nonblocking(true)?;
                    idle.extend(Idle::new(stream, Stage::Reading(Vec::new()), DEADLINE));
                    moved = true;
                    full = open(&idle, &signed) >= OPEN;
                }
                Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                Err(e) if e.kind() == ErrorKind::ConnectionAborted => {}
                // Out of files: without a connection to give up, no later accept can succeed.
                Err(e) if idle.is_empty() && answering == 0 => return Err(e),
                Err(_) => full = true,
            }
        }
        idle = idle
            .into_iter()
            .filter_map(|mut client| {
                // A fault in one connection's step ends that connection alone.
                let seen = catch_unwind(AssertUnwindSafe(|| client.look(&config)));
                match seen.unwrap_or(Ok(Seen::End)) {
                    Ok(Seen::Nothing) => return Some(client),
                    Ok(Seen::Progress) => {
                        moved = true;
                        return Some(client);
                    }
                    Ok(Seen::Signed(head)) => signed.push_back((client.stream, head)),
                    Ok(Seen::End) => {}
                    Err(error) => eprintln!("{error}"),
                }
                moved = true;
                None
            })
            .collect();
        while answering < ANSWERS
            && let Some((stream, head)) = signed.pop_front()
        {
            answering += 1;
            let (root, config) = (Arc::clone(&root), Arc::clone(&config));
            let connection = Answering {
                stream: Some(stream),
                back: back.clone(),
            };
            let spawned = std::thread::Builder::new().spawn(move || {
                let stream = connection.stream.as_ref();
                if let Some(Err(error)) = stream.map(|s| answer(s, &head, &root, &config)) {
                    eprintln!("{error}");
                }
            });
            if let Err(error) = spawned {
                eprintln!("ui: serve: {error}");
            }
        }
        // Dropped only now, after each one was looked at: a request that had come is never among them.
        idle.sort_unstable_by_key(|client| client.since);
        let now = Instant::now();
        let ages: Vec<_> = idle.iter().map(|client| now - client.since).collect();
        let over = surplus(&ages, full);
        idle.drain(..over);
        moved |= over > 0;
        // The wait between two looks: none while something moves, else it grows to 10 ms.
        pause = if moved {
            Duration::ZERO
        } else {
            (pause * 2).clamp(Duration::from_micros(500), Duration::from_millis(10))
        };
        let first = returned.recv_timeout(pause).ok();
        for stream in first.into_iter().chain(returned.try_iter()) {
            answering -= 1;
            idle.extend(stream.map(Idle::lingering).and_then(std::io::Result::ok));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LONG: Duration = Duration::from_secs(60);

    // A loopback connection: the server's end as the loop holds it + its client.
    fn connection(stage: Stage, time: Duration) -> (Idle, TcpStream) {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        let (stream, _) = listener.accept().unwrap();
        (Idle::new(stream, stage, time).unwrap(), client)
    }
    fn look(idle: &mut Idle) -> &'static str {
        match idle.look(&Config::new(1)).unwrap() {
            Seen::Nothing => "nothing",
            Seen::Progress => "progress",
            Seen::Signed(_) => "signed",
            Seen::End => "end",
        }
    }
    // The first look that finds something, 5 s at most.
    fn awaited(idle: &mut Idle) -> &'static str {
        let end = Instant::now() + Duration::from_secs(5);
        loop {
            let seen = look(idle);
            if seen != "nothing" || Instant::now() >= end {
                return seen;
            }
            std::thread::sleep(Duration::from_millis(1));
        }
    }
    // The bytes stand at the server's end once this returns.
    fn send(client: &mut TcpStream, idle: &Idle, bytes: &[u8]) {
        client.write_all(bytes).unwrap();
        let mut seen = vec![0; bytes.len()];
        while !idle.stream.peek(&mut seen).is_ok_and(|n| n == bytes.len()) {
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    // 128 KiB, the time or the client's end of the stream.
    #[test]
    fn a_lingering_close_drains_up_to_its_caps() {
        let chunk = [b'a'; 8192];
        let (mut idle, mut client) = connection(Stage::Lingering(131_072 - 8_193), LONG);
        assert_eq!(look(&mut idle), "nothing");
        send(&mut client, &idle, &chunk);
        assert_eq!(look(&mut idle), "progress");
        assert!(matches!(idle.stage, Stage::Lingering(131_071)));
        send(&mut client, &idle, b"a");
        assert_eq!(look(&mut idle), "end");
        let (mut idle, mut client) = connection(Stage::Lingering(0), Duration::ZERO);
        assert_eq!(look(&mut idle), "end");
        send(&mut client, &idle, &chunk);
        assert_eq!(look(&mut idle), "end");
        let (mut idle, client) = connection(Stage::Lingering(0), LONG);
        drop(client);
        assert_eq!(awaited(&mut idle), "end");
    }

    // 16 MiB = past both socket buffers, so the client's reading paces it.
    #[test]
    fn a_refusal_goes_out_as_its_client_reads_it() {
        let answer = vec![b'a'; 16 << 20];
        let (mut idle, mut client) = connection(Stage::Refusing(answer.clone()), LONG);
        assert_eq!(look(&mut idle), "progress");
        while look(&mut idle) == "progress" {}
        assert!(matches!(&idle.stage, Stage::Refusing(rest) if rest.len() < answer.len()));
        assert_eq!(look(&mut idle), "nothing");
        let reader = std::thread::spawn(move || {
            let mut read = Vec::new();
            client.read_to_end(&mut read).map(|_| read)
        });
        while matches!(idle.stage, Stage::Refusing(_)) {
            assert_eq!(awaited(&mut idle), "progress");
        }
        assert!(idle.until > Instant::now());
        assert!(reader.join().unwrap().unwrap() == answer);
        // Its time over, or its client gone.
        let (mut idle, client) = connection(Stage::Refusing(answer.clone()), LONG);
        while look(&mut idle) == "progress" {}
        idle.until = Instant::now();
        assert_eq!(look(&mut idle), "end");
        idle.until += LONG;
        drop(client);
        assert_eq!(awaited(&mut idle), "end");
    }

    #[test]
    fn a_head_ends_at_its_cap_or_with_its_client() {
        let (mut idle, mut client) = connection(Stage::Reading(vec![b'a'; 65_534]), LONG);
        for refused in [false, true] {
            send(&mut client, &idle, b"a");
            assert_eq!(look(&mut idle), "progress");
            assert_eq!(matches!(idle.stage, Stage::Lingering(0)), refused);
        }
        // A client that leaves its answer unread resets the connection: its half head is no request.
        let half = b"GET / HTTP/1.1\r\nHost: 127.0.0.1:1\r\n".to_vec();
        let (mut idle, client) = connection(Stage::Reading(half), LONG);
        idle.stream.write_all(b"a").unwrap();
        client.peek(&mut [0]).unwrap();
        drop(client);
        assert_eq!(awaited(&mut idle), "end");
    }

    // The end of the input = the end of the headers; the repeats of a Cookie header join (contract sec7 P1).
    #[test]
    fn a_request_reads_to_the_end_of_its_input() {
        let head = b"GET / HTTP/1.1\r\nHost: 127.0.0.1:1\r\nCookie: a=1\r\nCookie: b=2\r\n";
        let Ok(Parsed::Request(request)) = parse(&head[..], &Config::new(1)) else {
            panic!("no request");
        };
        assert_eq!(request.cookie.as_deref(), Some(&b"a=1; b=2"[..]));
    }

    // The deadline of the answer starts at the refusal, not at the connect.
    #[test]
    fn a_refusal_gets_its_own_deadline() {
        let (mut idle, mut client) = connection(Stage::Reading(Vec::new()), LONG);
        send(&mut client, &idle, b"GET / HTTP/9.9\r\n\r\n");
        // The send buffer is full once a write fails after the bytes on their way have settled.
        while idle.stream.write(&[b'a'; 65_536]).is_ok() {
            while idle.stream.write(&[b'a'; 65_536]).is_ok() {}
            std::thread::sleep(Duration::from_millis(20));
        }
        assert_eq!(look(&mut idle), "nothing");
        assert!(matches!(idle.stage, Stage::Refusing(_)));
        assert!(idle.until > Instant::now());
    }

    #[test]
    fn the_longest_idle_connections_go_first() {
        let ages = |old: usize, young: usize| {
            let mut ages = vec![GRACE; old];
            ages.extend(vec![Duration::from_millis(49); young]);
            ages
        };
        for (old, young, full, gone) in [
            (32, 0, false, 0),
            (40, 0, false, 8),
            (5, 35, false, 5),
            (0, 40, false, 0),
            (0, 40, true, 20),
            (40, 40, true, 40),
            (70, 0, true, 38),
            (0, 0, true, 0),
        ] {
            assert_eq!(
                surplus(&ages(old, young), full),
                gone,
                "{old} {young} {full}"
            );
        }
    }
}
