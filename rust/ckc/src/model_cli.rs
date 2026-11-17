// ckc v1 model | model-check: contract mp core (D1–D6, R5, R8). The kernel owns every verdict
// byte; the shell owns argv, knobs, reads, the producer's process, the capture + D2's shell rows.
// One watchdog thread owns every asynchronous end of a run (the deadline, a received SIGINT |
// SIGTERM | SIGHUP); the run ends at one claim on `PHASE` — main's publication or the watchdog's
// expiry, whichever lands first (D5 (a)). The watchdog takes `RUN` at its claim and keeps it until
// the process exits; main holds it only around non-blocking steps.
// Spike (wip/amend-spike): the producer port (mp D4a), identity framing (mc D4) + the envelope
// reader (mc D5) are wired; MP-AMENDMENT marks what stays open (the deadline default, SWI's limit
// flags, the question's slice input form).
use ckc_kernel::contract;
use ckc_kernel::contract::EEnvelopeFail;
use ckc_kernel::{EMcInput, EOut, EProducerKind, EResource, ESrc};
use std::fs;
use std::io::{ErrorKind, Read, Write};
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt};
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitCode, ExitStatus, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering::SeqCst};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

// MP-AMENDMENT: the deadline default, SWI's stack + table limits.
const DEADLINE_DEFAULT_S: u64 = 300;
const LIMIT_FLAGS: [&str; 0] = [];
// mp D4a: the producer port, embedded (an untrusted payload outside the kernel crates).
const PRODUCER: &[u8] = include_bytes!("model/producer.pl");
const ENTRY: &str = "ckc_model_main";
const CAP: usize = 65_536;
const TICK: Duration = Duration::from_millis(5);
const UNDECODABLE: &str = "ckc: checker: undecodable document";
const CAPTURE: &str = "ckc: capture: cannot write";

// The C library's signal calls (std has none). The handler only records the first signal (an
// atomic store, async-signal-safe); the watchdog acts on it. Numbers = Linux's.
mod sig {
    use std::sync::atomic::{AtomicI32, Ordering::SeqCst};
    pub static RECEIVED: AtomicI32 = AtomicI32::new(0);
    // SIGHUP, SIGINT, SIGTERM.
    const WATCHED: [i32; 3] = [1, 2, 15];
    const SIG_DFL: usize = 0;
    const SIG_IGN: usize = 1;
    const SIGKILL: i32 = 9;
    unsafe extern "C" {
        fn signal(signum: i32, handler: usize) -> usize;
        safe fn raise(sig: i32) -> i32;
        safe fn kill(pid: i32, sig: i32) -> i32;
    }
    extern "C" fn record(n: i32) {
        RECEIVED.compare_exchange(0, n, SeqCst, SeqCst).ok();
    }
    // An inherited ignore (nohup, a background job) stays: ckc then never receives n.
    pub fn install() {
        for n in WATCHED {
            if unsafe { signal(n, record as extern "C" fn(i32) as usize) } == SIG_IGN {
                unsafe { signal(n, SIG_IGN) };
            }
        }
    }
    // The default disposition, then the signal itself: the parent sees ckc end by it.
    pub fn reraise(n: i32) -> ! {
        unsafe { signal(n, SIG_DFL) };
        raise(n);
        std::process::exit(128 + n)
    }
    pub fn kill_group(pgid: i32) {
        kill(-pgid, SIGKILL);
    }
}

const RUNNING: u8 = 0;
const PUBLISHED: u8 = 1;
const DONE: u8 = 2;
const EXPIRED: u8 = 3;
static PHASE: AtomicU8 = AtomicU8::new(RUNNING);

type Bytes = Arc<Mutex<Vec<u8>>>;
enum Producer {
    Idle,
    Running(Bytes),
    // `producer.status`'s line + the stderr read so far.
    Ended(Vec<u8>, Bytes),
}
struct Capture {
    dir: PathBuf,
    status: bool,
    stderr: bool,
    writing: Option<PathBuf>,
}
struct Run {
    scratch: Option<PathBuf>,
    group: Option<(i32, Child)>,
    producer: Producer,
    capture: Option<Capture>,
}
static RUN: Mutex<Run> = Mutex::new(Run {
    scratch: None,
    group: None,
    producer: Producer::Idle,
    capture: None,
});
fn run_state() -> MutexGuard<'static, Run> {
    RUN.lock().unwrap_or_else(PoisonError::into_inner)
}
fn bytes_of(b: &Bytes) -> Vec<u8> {
    b.lock().unwrap_or_else(PoisonError::into_inner).clone()
}

pub(crate) fn model(mpath: &str, query: Option<&str>) -> ExitCode {
    let deadline = match deadline(Instant::now()) {
        Ok(d) => d,
        Err(code) => return code,
    };
    let capture = match std::env::var_os("CKC_MODEL_CAPTURE") {
        None => None,
        Some(dir) => match fs::DirBuilder::new().mode(0o700).create(&dir) {
            Ok(()) => Some(PathBuf::from(dir)),
            Err(e) if e.kind() == ErrorKind::AlreadyExists => {
                return refuse("ckc: CKC_MODEL_CAPTURE: exists");
            }
            Err(_) => return refuse("ckc: CKC_MODEL_CAPTURE: cannot create"),
        },
    };
    begin(deadline, capture);
    finish(model_run(mpath, query))
}

pub(crate) fn check(mpath: &str, model: &str, certificate: &str) -> ExitCode {
    let deadline = match deadline(Instant::now()) {
        Ok(d) => d,
        Err(code) => return code,
    };
    if std::env::var_os("CKC_MODEL_CAPTURE").is_some() {
        return refuse("ckc: CKC_MODEL_CAPTURE: model-check runs no producer");
    }
    begin(deadline, None);
    finish(check_run(mpath, model, certificate))
}

// D5 (a): a positive decimal integer without a leading zero, any width; past the clock's range =
// no practical deadline (saturated).
fn deadline(start: Instant) -> Result<Option<Instant>, ExitCode> {
    let secs = match std::env::var_os("CKC_MODEL_DEADLINE_S") {
        None => DEADLINE_DEFAULT_S,
        Some(v) => {
            let b = v.as_encoded_bytes();
            if b.first().is_none_or(|d| *d == b'0') || !b.iter().all(u8::is_ascii_digit) {
                return Err(refuse(
                    "ckc: CKC_MODEL_DEADLINE_S: not a positive decimal integer",
                ));
            }
            std::str::from_utf8(b)
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(u64::MAX)
        }
    };
    Ok(start.checked_add(Duration::from_secs(secs)))
}

// A knob row: before any read, so before the watchdog + any run state.
fn refuse(line: &str) -> ExitCode {
    std::io::stderr()
        .write_all(format!("{line}\n").as_bytes())
        .ok();
    ExitCode::from(2)
}

fn row(line: &str) -> EOut {
    EOut {
        rc: 2,
        out: Vec::new(),
        err: format!("{line}\n").into_bytes(),
    }
}

fn begin(deadline: Option<Instant>, capture: Option<PathBuf>) {
    run_state().capture = capture.map(|dir| Capture {
        dir,
        status: false,
        stderr: false,
        writing: None,
    });
    sig::install();
    std::thread::spawn(move || watchdog(deadline));
}

fn watchdog(deadline: Option<Instant>) {
    loop {
        std::thread::sleep(TICK);
        let n = sig::RECEIVED.load(SeqCst);
        if n == 0 && deadline.is_none_or(|d| Instant::now() < d) {
            continue;
        }
        match PHASE.compare_exchange(RUNNING, EXPIRED, SeqCst, SeqCst) {
            Ok(_) => {
                // Held until the process ends: main runs no further step of this run.
                let mut run = run_state();
                let killed = match n {
                    0 => b"killed deadline\n".to_vec(),
                    n => format!("killed signal {n}\n").into_bytes(),
                };
                settle(&mut run, killed);
                if n != 0 {
                    sig::reraise(n);
                }
                let o = contract::mp_indeterminate(&EResource::Deadline);
                std::io::stderr().write_all(&o.err).ok();
                std::process::exit(o.rc.into());
            }
            Err(PUBLISHED)
                if PHASE
                    .compare_exchange(PUBLISHED, EXPIRED, SeqCst, SeqCst)
                    .is_ok() =>
            {
                if n != 0 {
                    sig::reraise(n);
                }
                std::io::stderr().write_all(b"ckc: stdout: deadline\n").ok();
                std::process::exit(2);
            }
            Err(_) => return,
        }
    }
}

// The watchdog's end before publication (D5 (d)–(f)): the group SIGKILLed + its leader waited;
// the capture's file being written removed + a started producer's status + stderr written from
// memory when not yet written (never `model` or `certificate`); the scratch removed. Write
// failures leave the deadline row or the re-raised signal in force.
fn settle(run: &mut Run, killed: Vec<u8>) {
    if let Some((pgid, mut child)) = run.group.take() {
        sig::kill_group(pgid);
        child.wait().ok();
        if let Producer::Running(err) = &run.producer {
            let err = err.clone();
            run.producer = Producer::Ended(killed, err);
        }
    }
    let Run {
        producer,
        capture,
        scratch,
        ..
    } = run;
    if let Some(c) = capture {
        if let Some(p) = c.writing.take() {
            fs::remove_file(p).ok();
        }
        if let Producer::Ended(status, err) = producer {
            if !c.status {
                put(&c.dir.join("producer.status"), status).ok();
            }
            if !c.stderr {
                put(&c.dir.join("producer.stderr"), &bytes_of(err)).ok();
            }
        }
    }
    if let Some(p) = scratch.take() {
        remove_tree(&p);
    }
}

// A producer can leave a directory nothing can be removed through (mode 000): its owner (this
// uid) restores 0700 on every directory, never through a link, then removes the tree.
fn remove_tree(path: &Path) {
    if fs::remove_dir_all(path).is_ok() {
        return;
    }
    let mut dirs = vec![path.to_path_buf()];
    while let Some(d) = dirs.pop() {
        if fs::symlink_metadata(&d).is_ok_and(|m| m.file_type().is_dir()) {
            fs::set_permissions(&d, fs::Permissions::from_mode(0o700)).ok();
            dirs.extend(
                fs::read_dir(&d)
                    .into_iter()
                    .flatten()
                    .flatten()
                    .map(|e| e.path()),
            );
        }
    }
    fs::remove_dir_all(path).ok();
}

// Main's end of a run: the scratch removed before the claim (idempotent with the watchdog's), then
// stdout + stderr; a lost claim = the watchdog is ending the process (R5: the deadline runs to the
// last stdout byte).
fn finish(o: EOut) -> ExitCode {
    let scratch = run_state().scratch.clone();
    if let Some(p) = scratch {
        remove_tree(&p);
        run_state().scratch = None;
    }
    if PHASE
        .compare_exchange(RUNNING, PUBLISHED, SeqCst, SeqCst)
        .is_err()
    {
        park();
    }
    let written = crate::stdout_all(&o.out);
    if PHASE
        .compare_exchange(PUBLISHED, DONE, SeqCst, SeqCst)
        .is_err()
    {
        park();
    }
    let mut stderr = std::io::stderr();
    match written {
        Ok(()) => {
            stderr.write_all(&o.err).ok();
            ExitCode::from(o.rc)
        }
        Err(e) => {
            stderr
                .write_all(format!("ckc: stdout: {e}\n").as_bytes())
                .ok();
            ExitCode::from(2)
        }
    }
}

fn park() -> ! {
    loop {
        std::thread::park();
    }
}

// D1's load stage (R8): the v1 composition law over one read of every cell; the documents' bytes
// then serve every later binding.
fn load(mpath: &str) -> Result<Vec<Vec<u8>>, EOut> {
    let mp = mpath.as_bytes();
    let m = crate::v1_cli::read_src(mp);
    let rows = contract::v1_manifest(mp, &m)?;
    let pls: Vec<ESrc> = rows
        .iter()
        .map(|r| crate::v1_cli::read_src(&r.pl))
        .collect();
    let pys: Vec<ESrc> = rows
        .iter()
        .map(|r| crate::v1_cli::read_src(&r.payload))
        .collect();
    if let Some(o) = contract::mp_load(mp, &m, &pls, &pys) {
        return Err(o);
    }
    pls.into_iter()
        .map(|s| match s {
            ESrc::Bytes(b) => Ok(b),
            _ => Err(row(UNDECODABLE)),
        })
        .collect()
}

// R8: custody (a question's: its own Out) → admission → the question stage. Every row =
// knowledge (R1); MP-AMENDMENT: the identity framing (admission never reads it).
fn admission(docs: &Vec<Vec<u8>>, query: &Option<ESrc>) -> Result<(), EOut> {
    match contract::mp_admit(docs, &Vec::new(), docs.len(), b"", query) {
        Ok(None) => Ok(()),
        Ok(Some(o)) | Err(EMcInput::Query(o)) => Err(o),
        Err(_) => Err(row(UNDECODABLE)),
    }
}

// mc D4 (spike): the kernel frames the staged bytes in load order (contract::mc_identity_frame:
// no path; the CLI supplies no direct facts); the shell supplies every SHA-256 (each record's input
// + the frame). None cannot arise (one digest per document); its empty frame would fail closed at
// the identity stage.
fn identity(docs: &Vec<Vec<u8>>) -> String {
    let schema = contract::schema_file();
    let hex = |b: &[u8]| crate::trust::sha256_hex(b).into_bytes();
    let digests: Vec<Vec<u8>> = docs.iter().map(|d| hex(d)).collect();
    let none = Vec::new();
    let frame =
        contract::mc_identity_frame(&schema, &hex(&schema), docs, &digests, &none, &Vec::new())
            .unwrap_or_default();
    crate::trust::sha256_hex(&frame)
}

// mc D5 (spike): the raw-file verdict bindings (the envelope reader inside: MC-T2c) | a question
// over every clause (MP-AMENDMENT: the slice form, ta D7); the envelope's refusal + number-size
// rows rendered here (MP-AMENDMENT: McRefusal::Envelope in the kernel).
fn decide(
    docs: &Vec<Vec<u8>>,
    query: &Option<ESrc>,
    model: &Vec<u8>,
    cert: &Vec<u8>,
    check: bool,
) -> EOut {
    let id = identity(docs);
    let none = Vec::new();
    let r = match query {
        _ if check => {
            contract::mp_model_check_raw(docs, &none, docs.len(), id.as_bytes(), model, cert)
        }
        None => contract::mp_model_raw(docs, &none, docs.len(), id.as_bytes(), model, cert),
        Some(q) => match contract::mc_read_envelope(docs, &none, model, cert) {
            Err(e) => Err(e),
            Ok((lines, c, n)) => {
                let all: Vec<usize> = (0..n).collect();
                let qsha = match q {
                    ESrc::Bytes(b) => crate::trust::sha256_hex(b),
                    _ => String::new(),
                };
                contract::mp_answer(
                    docs,
                    &none,
                    docs.len(),
                    id.as_bytes(),
                    &all,
                    &lines,
                    &c,
                    q,
                    qsha.as_bytes(),
                )
                .map_err(EEnvelopeFail::Input)
            }
        },
    };
    match r {
        Ok(o) | Err(EEnvelopeFail::Input(EMcInput::Query(o))) => o,
        Err(EEnvelopeFail::Input(_)) => row(UNDECODABLE),
        Err(EEnvelopeFail::NumberSize) => contract::mp_indeterminate(&EResource::NumberSize),
        Err(EEnvelopeFail::Envelope { certificate, line }) => {
            let kind = if certificate { "certificate" } else { "model" };
            EOut {
                rc: 1,
                out: Vec::new(),
                err: format!("ace_to_pl_error(proof,envelope({kind}({line}))).\n").into_bytes(),
            }
        }
    }
}

fn check_run(mpath: &str, model: &str, certificate: &str) -> EOut {
    let docs = match load(mpath) {
        Ok(d) => d,
        Err(o) => return o,
    };
    // D1: one regular-file read each, no UTF-8 or canonical check (content = the envelope stage).
    let (Some(m), Some(c)) = (read_raw(model), read_raw(certificate)) else {
        return EOut {
            rc: 2,
            out: Vec::new(),
            err: b"ace_to_pl_error(check_load,unreadable).\n".to_vec(),
        };
    };
    if let Err(o) = admission(&docs, &None) {
        return o;
    }
    decide(&docs, &None, &m, &c, true)
}

fn read_raw(path: &str) -> Option<Vec<u8>> {
    let p = Path::new(path);
    fs::metadata(p)
        .is_ok_and(|m| m.is_file())
        .then(|| fs::read(p).ok())
        .flatten()
}

fn model_run(mpath: &str, query: Option<&str>) -> EOut {
    let docs = match load(mpath) {
        Ok(d) => d,
        Err(o) => return o,
    };
    let qs = query.map(|q| crate::v1_cli::read_src(q.as_bytes()));
    if let Err(o) = admission(&docs, &qs) {
        return o;
    }
    let Some(scratch) = make_scratch() else {
        return row("ckc: scratch: cannot create");
    };
    let Ok(inputs) = stage(&scratch, &docs, &qs) else {
        return row("ckc: scratch: cannot write");
    };
    let missing = || contract::mp_producer(&EProducerKind::Missing);
    let Some(swipl) = crate::check::process::locate_swipl() else {
        return missing();
    };
    let Ok(probe) = supervise(
        Command::new(&swipl).arg("--version").current_dir(&scratch),
        false,
    ) else {
        return missing();
    };
    let guarded = matches!(probe.status, Some(s) if s.code() == Some(0))
        && !probe.over
        && crate::check::process::version_guard(&probe.out);
    if !guarded {
        return contract::mp_producer(&EProducerKind::Version);
    }
    let mut producer = Command::new(&swipl);
    producer
        .args(["-q", "-f", "none", "-F", "none"])
        .args(LIMIT_FLAGS)
        .arg("-s")
        .arg(scratch.join("producer.pl"))
        .args(["-g", ENTRY, "-t", "halt(9)", "--", "whole"])
        .args(&inputs[..docs.len() + 1])
        .current_dir(&scratch);
    let Ok(ran) = supervise(&mut producer, true) else {
        return missing();
    };
    // D5 (f): the capture's inventory, in order, before any verdict.
    if capture("producer.status", &status_line(ran.status, ran.over)).is_err()
        || capture("producer.stderr", &ran.err).is_err()
    {
        return row(CAPTURE);
    }
    let clean = matches!(ran.status, Some(s) if s.code() == Some(0))
        && !ran.over
        && ran.out.is_empty()
        && ran.err.is_empty();
    let files = if clean || run_state().capture.is_some() {
        match (output(&scratch, "model"), output(&scratch, "certificate")) {
            (Ok(m), Ok(c)) => [m, c],
            // D2's host row where the kernel needs the file; else the capture alone fails (D5 (f)).
            _ if clean => return row("ckc: producer: cannot read output"),
            _ => return row(CAPTURE),
        }
    } else {
        [None, None]
    };
    for (name, bytes) in ["model", "certificate"].iter().zip(&files) {
        if let Some(b) = bytes
            && capture(name, b).is_err()
        {
            return row(CAPTURE);
        }
    }
    match failure(&ran, &files) {
        Some(kind) => contract::mp_producer(&kind),
        None => match &files {
            [Some(m), Some(c)] => decide(&docs, &qs, m, c, false),
            _ => row("ckc: producer: cannot read output"),
        },
    }
}

// D5 (e): `$TMPDIR` (else /tmp) / `ckc-model-<pid>-<n>`, created atomically 0700 (a taken name →
// the next n) + recorded in one `RUN` hold, then the sweep of dead callers' scratches.
fn make_scratch() -> Option<PathBuf> {
    let root = std::path::absolute(std::env::temp_dir()).ok()?;
    let pid = std::process::id();
    for n in 0_u64.. {
        let path = root.join(format!("ckc-model-{pid}-{n}"));
        let mut run = run_state();
        match fs::DirBuilder::new().mode(0o700).create(&path) {
            Ok(()) => {
                run.scratch = Some(path.clone());
                drop(run);
                sweep(&root, &path);
                return Some(path);
            }
            Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
            Err(_) => return None,
        }
    }
    None
}

// Only directories of this uid (the fresh scratch's owner) whose creator pid is gone
// (`/proc/<pid>` absent), never through a symbolic link; no /proc = no liveness = no sweep.
fn sweep(root: &Path, own: &Path) {
    let Ok(uid) = fs::symlink_metadata(own).map(|m| m.uid()) else {
        return;
    };
    if !Path::new("/proc/self").exists() {
        return;
    }
    for entry in fs::read_dir(root).into_iter().flatten().flatten() {
        let path = entry.path();
        let Some(pid) = entry.file_name().to_str().and_then(scratch_pid) else {
            continue;
        };
        if path != own
            && fs::symlink_metadata(&path).is_ok_and(|m| m.file_type().is_dir() && m.uid() == uid)
            && !Path::new(&format!("/proc/{pid}")).exists()
        {
            remove_tree(&path);
        }
    }
}

fn scratch_pid(name: &str) -> Option<u32> {
    let (pid, n) = name.strip_prefix("ckc-model-")?.split_once('-')?;
    let (pid, n) = (pid.parse::<u32>().ok()?, n.parse::<u64>().ok()?);
    (format!("ckc-model-{pid}-{n}") == name).then_some(pid)
}

// A new file, never through an existing name (or a link's target), mode 0600.
fn put(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)?
        .write_all(bytes)
}

// D4: the producer's inputs = files ckc writes into the scratch, never the manifest's paths.
// MP-AMENDMENT: their form (the read documents + the schema, or a question's slice: ta D7).
fn stage(scratch: &Path, docs: &[Vec<u8>], query: &Option<ESrc>) -> std::io::Result<Vec<PathBuf>> {
    put(&scratch.join("producer.pl"), PRODUCER)?;
    let schema = scratch.join("schema.pl");
    put(&schema, &contract::schema_file())?;
    let mut inputs = vec![schema];
    for (i, d) in docs.iter().enumerate() {
        let p = scratch.join(format!("{i}.pl"));
        put(&p, d)?;
        inputs.push(p);
    }
    if let Some(ESrc::Bytes(q)) = query {
        let p = scratch.join("question.pl");
        put(&p, q)?;
        inputs.push(p);
    }
    Ok(inputs)
}

struct Ran {
    // None = ckc killed the group at a pipe's cap before the leader ended.
    status: Option<ExitStatus>,
    over: bool,
    out: Vec<u8>,
    err: Vec<u8>,
}

// D5 (c) + (d): its own process group, stdin /dev/null, each pipe read into ≤ 65,536 B (one more
// byte → the group killed), SIGKILL to the whole group once the leader ends (a descendant can hold
// the pipes), the leader waited. Err = not startable. Spawn + record share one `RUN` hold, so an
// expiry always finds the group.
fn supervise(cmd: &mut Command, producer: bool) -> Result<Ran, ()> {
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .process_group(0);
    let (out, err): (Bytes, Bytes) = Default::default();
    let over = Arc::new(AtomicBool::new(false));
    let readers: Vec<JoinHandle<()>> = {
        let mut run = run_state();
        let mut child = cmd.spawn().map_err(|_| ())?;
        let readers = [
            child
                .stdout
                .take()
                .map(|p| reader(p, out.clone(), over.clone())),
            child
                .stderr
                .take()
                .map(|p| reader(p, err.clone(), over.clone())),
        ];
        run.group = Some((child.id() as i32, child));
        if producer {
            run.producer = Producer::Running(err.clone());
        }
        readers.into_iter().flatten().collect()
    };
    let status = loop {
        if over.load(SeqCst) {
            break None;
        }
        if let Some((_, child)) = run_state().group.as_mut()
            && let Ok(Some(s)) = child.try_wait()
        {
            break Some(s);
        }
        std::thread::sleep(TICK);
    };
    {
        let mut run = run_state();
        let Some((pgid, mut child)) = run.group.take() else {
            drop(run);
            park();
        };
        sig::kill_group(pgid);
        if status.is_none() {
            child.wait().ok();
        }
        if producer {
            run.producer = Producer::Ended(status_line(status, over.load(SeqCst)), err.clone());
        }
    }
    for r in readers {
        r.join().ok();
    }
    // A cap trip seen only after the leader's exit: the same `killed cap` as one seen before.
    let over = over.load(SeqCst);
    if producer
        && over
        && let Producer::Ended(line, _) = &mut run_state().producer
    {
        *line = status_line(status, true);
    }
    Ok(Ran {
        status,
        over,
        out: bytes_of(&out),
        err: bytes_of(&err),
    })
}

fn reader(
    mut pipe: impl Read + Send + 'static,
    buf: Bytes,
    over: Arc<AtomicBool>,
) -> JoinHandle<()> {
    std::thread::spawn(move || {
        let mut chunk = [0_u8; 8192];
        loop {
            match pipe.read(&mut chunk) {
                Ok(0) => return,
                Ok(n) => {
                    let mut b = buf.lock().unwrap_or_else(PoisonError::into_inner);
                    let room = CAP - b.len();
                    b.extend_from_slice(&chunk[..n.min(room)]);
                    if n > room {
                        over.store(true, SeqCst);
                        return;
                    }
                }
                Err(e) if e.kind() == ErrorKind::Interrupted => {}
                Err(_) => return,
            }
        }
    })
}

// `producer.status` (D5 (f)) of a producer that ended itself or passed a pipe's cap.
fn status_line(status: Option<ExitStatus>, over: bool) -> Vec<u8> {
    match status.filter(|_| !over) {
        None => b"killed cap\n".to_vec(),
        Some(s) => match (s.code(), s.signal()) {
            (Some(rc), _) => format!("exit {rc}\n"),
            (None, n) => format!("signal {}\n", n.unwrap_or(0)),
        }
        .into_bytes(),
    }
}

// One capture file (D5 (f)): its exclusive create + completion recorded in `RUN`, so an expiry
// removes it while incomplete; a failed write removes it too.
fn capture(name: &str, bytes: &[u8]) -> Result<(), ()> {
    let (path, mut file) = {
        let mut run = run_state();
        let Some(c) = &mut run.capture else {
            return Ok(());
        };
        let path = c.dir.join(name);
        let file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&path)
            .map_err(|_| ())?;
        c.writing = Some(path.clone());
        (path, file)
    };
    let wrote = file.write_all(bytes);
    let mut run = run_state();
    let Some(c) = &mut run.capture else {
        return Ok(());
    };
    c.writing = None;
    if wrote.is_err() {
        fs::remove_file(&path).ok();
        return Err(());
    }
    match name {
        "producer.status" => c.status = true,
        "producer.stderr" => c.stderr = true,
        _ => {}
    }
    Ok(())
}

// A producer output: Ok(None) = absent, not a regular file or a symbolic link (D4: `protocol`);
// Err = a read error on a regular file (D2's host row). Read only through the lstat'ed inode.
fn output(scratch: &Path, name: &str) -> Result<Option<Vec<u8>>, ()> {
    let path = scratch.join(name);
    let Ok(meta) = fs::symlink_metadata(&path) else {
        return Ok(None);
    };
    if !meta.file_type().is_file() {
        return Ok(None);
    }
    let mut file = fs::File::open(&path).map_err(|_| ())?;
    if !file
        .metadata()
        .is_ok_and(|m| m.dev() == meta.dev() && m.ino() == meta.ino())
    {
        return Ok(None);
    }
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).map_err(|_| ())?;
    Ok(Some(bytes))
}

// D2's producer precedence after ckc's own kills: a pipe over its cap → a foreign signal → exit 1
// with a valid report → another nonzero exit → rc 0 with bytes on a pipe or an output not a
// regular file; None = the files go to the envelope stage.
fn failure(ran: &Ran, files: &[Option<Vec<u8>>; 2]) -> Option<EProducerKind> {
    let Some(status) = ran.status.filter(|_| !ran.over) else {
        return Some(EProducerKind::Protocol);
    };
    if let Some(n) = status.signal() {
        return Some(EProducerKind::Signal(n as u32));
    }
    match status.code() {
        Some(0)
            if ran.out.is_empty() && ran.err.is_empty() && files.iter().all(Option::is_some) =>
        {
            None
        }
        Some(0) => Some(EProducerKind::Protocol),
        Some(1) => Some(report(&ran.err).unwrap_or(EProducerKind::Exit(1))),
        rc => Some(EProducerKind::Exit(rc.unwrap_or(-1))),
    }
}

// D4: exactly one line `ckc_model_producer(<kind>).` + LF, the closed kind set.
fn report(err: &[u8]) -> Option<EProducerKind> {
    Some(match err {
        b"ckc_model_producer(undefined).\n" => EProducerKind::Undefined,
        b"ckc_model_producer(resource(memory)).\n" => EProducerKind::Reported(EResource::Memory),
        b"ckc_model_producer(resource(term_size)).\n" => {
            EProducerKind::Reported(EResource::TermSize)
        }
        b"ckc_model_producer(resource(number_size)).\n" => {
            EProducerKind::Reported(EResource::NumberSize)
        }
        _ => return None,
    })
}
