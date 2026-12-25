// ckc v1 model | model-check (contract wfc D9, D10, D12). The kernel decides + renders every
// verdict; this shell owns argv, the knob, the reads, the producer's process, the scratch + the
// clock. A run ends at one claim on `PHASE`, whichever lands first: main's publication, the deadline
// (the watchdog thread) or a received SIGINT | SIGTERM | SIGHUP (its handler). The watchdog carries
// out every end but main's: it takes `RUN` after the claim and keeps it until the process exits;
// main holds it only around one short step at a time: a spawn, a wait for a killed leader, a name it
// makes in the scratch.
use crate::check::process::{kill_group, locate_swipl, version_guard};
use crate::v1_cli::{read_src, read_unparsed, sha_of};
use ckc_kernel::contract;
use ckc_kernel::{EAsk, EOut, EProducerKind, EResource, ERow, ESrc};
use std::ffi::OsStr;
use std::fs::{self, File};
use std::io::{ErrorKind, Read, Write};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt, symlink};
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitCode, ExitStatus, Stdio};
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering::SeqCst};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

pub(crate) const PRODUCER: &[u8] = include_bytes!("../prolog/model_producer.pl");
// Contract wfc § Values.
const DEADLINE_S: u64 = 1800;
const LIMITS: [&str; 2] = ["--stack-limit=8g", "--table-space=12g"];
const LIST_CAP: u64 = 1 << 30;
const PIPE_CAP: usize = 65_536;
const TICK: Duration = Duration::from_millis(5);

// The C library calls std lacks: signals + the file mode mask. Numbers = Linux's.
mod sys {
    use super::{PUBLISHED, RUNNING, SIGNALLED, claim};
    // SIGHUP, SIGINT, SIGTERM.
    const WATCHED: [i32; 3] = [1, 2, 15];
    const SIG_DFL: usize = 0;
    const SIG_IGN: usize = 1;
    const SIGCHLD: i32 = 17;
    unsafe extern "C" {
        fn signal(signum: i32, handler: usize) -> usize;
        safe fn raise(sig: i32) -> i32;
        safe fn umask(mask: u32) -> u32;
    }
    // The claim itself (atomic exchanges alone, async-signal-safe), so a signal received before
    // main's claim always ends the run.
    extern "C" fn received(n: i32) {
        let _ = [RUNNING, PUBLISHED]
            .iter()
            .any(|p| claim(*p, SIGNALLED + n));
    }
    // An inherited ignore (nohup, a background job) stays: ckc then never receives n. An ignored
    // SIGCHLD would have the system reap the producer, its exit status lost.
    pub fn watch_signals() {
        unsafe { signal(SIGCHLD, SIG_DFL) };
        for n in WATCHED {
            if unsafe { signal(n, received as extern "C" fn(i32) as usize) } == SIG_IGN {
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
    // Every file of the call, the producer's too: its owner's alone from creation.
    pub fn private_files() {
        umask(0o077);
    }
}

const RUNNING: i32 = 0;
const PUBLISHED: i32 = 1;
const DONE: i32 = 2;
const EXPIRED: i32 = 3;
// + the signal's number.
const SIGNALLED: i32 = 64;
static PHASE: AtomicI32 = AtomicI32::new(RUNNING);
fn claim(from: i32, to: i32) -> bool {
    PHASE.compare_exchange(from, to, SeqCst, SeqCst).is_ok()
}

struct Run {
    // The scratch + its owner lock, held until the directory is gone.
    scratch: Option<(PathBuf, Option<File>)>,
    group: Option<(i32, Child)>,
}
static RUN: Mutex<Run> = Mutex::new(Run {
    scratch: None,
    group: None,
});
fn run_state() -> MutexGuard<'static, Run> {
    RUN.lock().unwrap_or_else(PoisonError::into_inner)
}

pub(crate) fn model(mpath: &str, query: Option<&str>) -> ExitCode {
    command(|| model_run(mpath, query))
}

pub(crate) fn check(mpath: &str, list: &str) -> ExitCode {
    command(|| check_run(mpath, list))
}

fn command(run: impl FnOnce() -> Result<EOut, EOut>) -> ExitCode {
    let Some(deadline) = deadline(Instant::now()) else {
        let o = row("ckc: CKC_MODEL_DEADLINE_S: not a positive decimal integer");
        std::io::stderr().write_all(&o.err).ok();
        return ExitCode::from(o.rc);
    };
    sys::private_files();
    sys::watch_signals();
    std::thread::spawn(move || watchdog(deadline));
    finish(&run().unwrap_or_else(|o| o), deadline)
}

// The knob: a positive decimal integer without a leading zero, any width; past the clock's range =
// no deadline. None = malformed.
fn deadline(start: Instant) -> Option<Option<Instant>> {
    let secs = match std::env::var_os("CKC_MODEL_DEADLINE_S") {
        None => DEADLINE_S,
        Some(v) => {
            let b = v.as_encoded_bytes();
            if b.first().is_none_or(|d| *d == b'0') || !b.iter().all(u8::is_ascii_digit) {
                return None;
            }
            std::str::from_utf8(b)
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(u64::MAX)
        }
    };
    Some(start.checked_add(Duration::from_secs(secs)))
}

fn passed(deadline: Option<Instant>) -> bool {
    deadline.is_some_and(|d| Instant::now() >= d)
}

fn row(line: &str) -> EOut {
    EOut {
        rc: 2,
        out: Vec::new(),
        err: format!("{line}\n").into_bytes(),
    }
}

// --- the two commands ---
fn model_run(mpath: &str, query: Option<&str>) -> Result<EOut, EOut> {
    let Cells { m, rows, pls, pys } = cells(mpath)?;
    let src = query.map(|q| read_src(q.as_bytes()));
    let k = contract::wf_start(mpath.as_bytes(), &m, pls, pys, &src)?;
    let (k, o) = contract::wf_report(k, &EAsk::Admit(src.as_ref().map(again)), false);
    if o.rc != 0 {
        return Err(o);
    }
    let sha = src.as_ref().map(sha_of);
    let given = produce(&rows, query.zip(sha.as_deref()))?;
    let ask = match (src, sha) {
        (Some(q), Some(sha)) => EAsk::Answers(q, sha.into_bytes(), given),
        _ => EAsk::Model(given),
    };
    let (k, o) = contract::wf_report(k, &ask, false);
    // The process ends right after: its exit frees the handle at once.
    std::mem::forget(k);
    Ok(o)
}

fn check_run(mpath: &str, list: &str) -> Result<EOut, EOut> {
    let Cells { m, pls, pys, .. } = cells(mpath)?;
    // A list it cannot use: the documents' own refusal comes first.
    let unusable = |o: EOut| match contract::wf_documents(mpath.as_bytes(), &m, &pls, &pys) {
        Ok(_) => Err(o),
        Err(refused) => Err(refused),
    };
    let file = Some(Path::new(list))
        .filter(|p| p.is_file())
        .map(File::open);
    let given = match file.map(|f| f.and_then(read_list)) {
        Some(Ok(Some(b))) => b,
        Some(Ok(None)) => return unusable(contract::wf_bound(&EResource::Memory)),
        _ => {
            return unusable(EOut {
                rc: 2,
                out: Vec::new(),
                err: b"ace_to_pl_error(check_load,unreadable).\n".to_vec(),
            });
        }
    };
    let k = contract::wf_start(mpath.as_bytes(), &m, pls, pys, &None)?;
    let (k, o) = contract::wf_report(k, &EAsk::Model(given), true);
    std::mem::forget(k);
    Ok(o)
}

struct Cells {
    m: ESrc,
    rows: Vec<ERow>,
    pls: Vec<ESrc>,
    pys: Vec<ESrc>,
}

// One read of the manifest + of every cell it names.
fn cells(mpath: &str) -> Result<Cells, EOut> {
    let mp = mpath.as_bytes();
    let m = read_src(mp);
    let rows = contract::v1_manifest(mp, &m)?;
    let pls: Vec<ESrc> = rows.iter().map(|r| read_src(&r.pl)).collect();
    let pys: Vec<ESrc> = rows.iter().map(|r| read_unparsed(&r.payload)).collect();
    Ok(Cells { m, rows, pls, pys })
}

fn again(s: &ESrc) -> ESrc {
    match s {
        ESrc::Missing => ESrc::Missing,
        ESrc::Bad(at) => ESrc::Bad(*at),
        ESrc::Bytes(b) => ESrc::Bytes(b.clone()),
    }
}

// None = over the cap, which the file's size decides before any byte is read.
fn read_list(file: File) -> std::io::Result<Option<Vec<u8>>> {
    let size = file.metadata()?.len();
    if size > LIST_CAP {
        return Ok(None);
    }
    let mut bytes = Vec::with_capacity(size as usize);
    file.take(LIST_CAP + 1).read_to_end(&mut bytes)?;
    Ok((bytes.len() as u64 <= LIST_CAP).then_some(bytes))
}

// A regular file of a directory other processes write in: read through the inode its name holds,
// never through a link.
fn open_own(path: &Path) -> Option<File> {
    let named = fs::symlink_metadata(path)
        .ok()
        .filter(fs::Metadata::is_file)?;
    let file = File::open(path).ok()?;
    let m = file.metadata().ok()?;
    (m.dev() == named.dev() && m.ino() == named.ino()).then_some(file)
}

// --- the producer ---
// The list or answers file of one SWI-Prolog run over the rows' documents; Err = D9's row.
fn produce(rows: &[ERow], ask: Option<(&str, &str)>) -> Result<Vec<u8>, EOut> {
    let scratch = make_scratch().ok_or_else(|| row("ckc: scratch: cannot create"))?;
    stage(&scratch, rows, ask).map_err(|_| row("ckc: scratch: cannot write"))?;
    let missing = || contract::wf_producer(&EProducerKind::Missing);
    // Absolute: both runs start in the scratch.
    let swipl = locate_swipl()
        .and_then(|p| std::path::absolute(p).ok())
        .ok_or_else(missing)?;
    let mut probe = Command::new(&swipl);
    let probe = supervise(probe.arg("--version").current_dir(&scratch)).map_err(|()| missing())?;
    if probe.status.is_none_or(|s| s.code() != Some(0)) || !version_guard(&probe.out) {
        return Err(contract::wf_producer(&EProducerKind::Version));
    }
    let mut once = producer(&swipl, &scratch, "once");
    once.arg("list");
    if let Some((_, sha)) = ask {
        once.args(["question.pl", sha]);
    }
    let ran = supervise(&mut once).map_err(|()| missing())?;
    if let Some(kind) = failure(&ran) {
        return Err(contract::wf_producer(&kind));
    }
    let list = scratch.join("list");
    let protocol = || contract::wf_producer(&EProducerKind::Protocol);
    if !fs::symlink_metadata(&list).is_ok_and(|m| m.is_file()) {
        return Err(protocol());
    }
    match open_own(&list).map(read_list) {
        Some(Ok(given)) => given.ok_or_else(protocol),
        _ => Err(row("ckc: producer: cannot read output")),
    }
}

// The program over `<dir>`'s producer.pl + paths, in one of its modes (contract wfc D11).
pub(crate) fn producer(swipl: &Path, dir: &Path, mode: &str) -> Command {
    let mut c = Command::new(swipl);
    c.args(["-q", "-f", "none", "-F", "none"])
        .args(LIMITS)
        .args(["-s", "producer.pl", "-g", "ckc_model_main", "-t", "halt(9)"])
        .args(["--", mode, "paths"])
        .env("LC_ALL", "C.UTF-8")
        .current_dir(dir);
    c
}

// The call's files under short names: no byte of a path reaches Prolog.
fn stage(scratch: &Path, rows: &[ERow], ask: Option<(&str, &str)>) -> std::io::Result<()> {
    put(&scratch.join("producer.pl"), PRODUCER)?;
    put(&scratch.join("schema.pl"), &contract::schema_file())?;
    let mut paths = String::from("schema.pl\n");
    for (i, r) in rows.iter().enumerate() {
        let name = format!("{i}.pl");
        link(Path::new(OsStr::from_bytes(&r.pl)), &scratch.join(&name))?;
        paths.push_str(&name);
        paths.push('\n');
    }
    put(&scratch.join("paths"), paths.as_bytes())?;
    match ask {
        Some((q, _)) => link(Path::new(q), &scratch.join("question.pl")),
        None => Ok(()),
    }
}

// Each new name under `RUN`: none appears behind the watchdog's removal.
fn link(to: &Path, name: &Path) -> std::io::Result<()> {
    let to = std::path::absolute(to)?;
    let _run = run_state();
    symlink(to, name)
}

fn put(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let run = run_state();
    let mut file = create(path)?;
    drop(run);
    file.write_all(bytes)
}

// A new file, never through an existing name (or a link's target), mode 0600.
fn create(path: &Path) -> std::io::Result<File> {
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)
}

struct Ran {
    // None = ckc killed the group at a pipe's cap, or the system gives no status: never a success.
    status: Option<ExitStatus>,
    out: Vec<u8>,
    err: Vec<u8>,
}

type Bytes = Arc<Mutex<Vec<u8>>>;
fn bytes_of(b: &Bytes) -> Vec<u8> {
    std::mem::take(&mut *b.lock().unwrap_or_else(PoisonError::into_inner))
}

// An own process group, stdin /dev/null, each pipe read up to its cap (one more byte → the group
// killed), SIGKILL to the whole group once the leader ends (a descendant can hold the pipes), the
// leader waited. Err = not startable. Spawn + record share one `RUN` hold, so an expiry always
// finds the group.
fn supervise(cmd: &mut Command) -> Result<Ran, ()> {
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
        readers.into_iter().flatten().collect()
    };
    let status = loop {
        if over.load(SeqCst) {
            break None;
        }
        let ended = run_state().group.as_mut().map(|(_, c)| c.try_wait());
        match ended {
            Some(Ok(Some(s))) => break Some(s),
            Some(Err(_)) => break None,
            _ => std::thread::sleep(TICK),
        }
    };
    {
        let mut run = run_state();
        let Some((pgid, mut child)) = run.group.take() else {
            drop(run);
            park();
        };
        kill_group(pgid).ok();
        if status.is_none() {
            child.wait().ok();
        }
    }
    for r in readers {
        r.join().ok();
    }
    // A cap passed only after the leader's exit = the same end as one seen before it.
    Ok(Ran {
        status: status.filter(|_| !over.load(SeqCst)),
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
                    let room = PIPE_CAP - b.len();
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

// D9's producer precedence after ckc's own kills; None = rc 0 with two empty pipes.
fn failure(ran: &Ran) -> Option<EProducerKind> {
    let Some(status) = ran.status else {
        return Some(EProducerKind::Protocol);
    };
    if let Some(n) = status.signal() {
        return Some(EProducerKind::Signal(n as u32));
    }
    match status.code() {
        Some(0) if ran.out.is_empty() && ran.err.is_empty() => None,
        Some(0) => Some(EProducerKind::Protocol),
        Some(1) => Some(report(&ran.err).unwrap_or(EProducerKind::Exit(1))),
        rc => Some(EProducerKind::Exit(rc.unwrap_or(-1))),
    }
}

// The producer's own report: one line of the closed set.
fn report(err: &[u8]) -> Option<EProducerKind> {
    Some(match err {
        b"ckc_model_producer(undefined).\n" => EProducerKind::Undefined,
        b"ckc_model_producer(resource(memory)).\n" => EProducerKind::Memory,
        b"ckc_model_producer(resource(term_size)).\n" => EProducerKind::TermSize,
        b"ckc_model_producer(resource(number_size)).\n" => EProducerKind::NumberSize,
        _ => return None,
    })
}

// --- the scratch ---
// `<TMPDIR | /tmp>/ckc-model-<pid>-<n>`: made under a name no sweeper reads, its lock taken, then
// renamed. Each step is recorded in `RUN` before the next, so an expiry removes what stands.
fn make_scratch() -> Option<PathBuf> {
    let root = std::path::absolute(std::env::temp_dir()).ok()?;
    let pid = std::process::id();
    for n in 0_u64.. {
        let path = root.join(format!("ckc-model-{pid}-{n}"));
        let young = root.join(format!(".ckc-model-{pid}-{n}"));
        let mut run = run_state();
        // `rename` would replace an empty directory of that name.
        if fs::symlink_metadata(&path).is_ok() {
            continue;
        }
        match fs::DirBuilder::new().mode(0o700).create(&young) {
            Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
            made => made.ok()?,
        }
        run.scratch = Some((young.clone(), None));
        let lock = create(&young.join("lock")).ok()?;
        lock.try_lock().ok()?;
        if fs::rename(&young, &path).is_err() {
            // Another process with this pid (a namespace of its own) took the name meanwhile.
            remove_tree(&young);
            run.scratch = None;
            if fs::symlink_metadata(&path).is_ok() {
                continue;
            }
            return None;
        }
        run.scratch = Some((path.clone(), Some(lock)));
        drop(run);
        sweep(&root, &path);
        return Some(path);
    }
    None
}

// Leftovers of dead callers: directories of our uid under the scratch's name pattern, never through
// a link, whose owner lock is free; the lock is held through the removal.
fn sweep(root: &Path, own: &Path) {
    let Ok(uid) = fs::symlink_metadata(own).map(|m| m.uid()) else {
        return;
    };
    for entry in fs::read_dir(root).into_iter().flatten().flatten() {
        let path = entry.path();
        if path == own
            || !entry.file_name().to_str().is_some_and(scratch_name)
            || !fs::symlink_metadata(&path).is_ok_and(|m| m.is_dir() && m.uid() == uid)
        {
            continue;
        }
        if let Some(lock) = open_own(&path.join("lock"))
            && lock.try_lock().is_ok()
        {
            remove_tree(&path);
        }
    }
}

fn scratch_name(name: &str) -> bool {
    let number = |s: &str| {
        !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) && (s == "0" || !s.starts_with('0'))
    };
    name.strip_prefix("ckc-model-")
        .and_then(|r| r.split_once('-'))
        .is_some_and(|(pid, n)| number(pid) && number(n))
}

fn entries(dir: &Path) -> impl Iterator<Item = PathBuf> + use<> {
    let read = fs::read_dir(dir).into_iter().flatten().flatten();
    read.map(|e| e.path())
}

// The owner lock goes last: a removal cut short leaves a directory that the next sweep takes.
fn remove_tree(path: &Path) {
    let rest = || entries(path).filter(|p| !p.ends_with("lock"));
    for opened in [false, true] {
        if opened {
            open_up(path);
        }
        for p in rest() {
            if fs::remove_file(&p).is_err() {
                fs::remove_dir_all(&p).ok();
            }
        }
        if rest().next().is_none() && fs::remove_dir_all(path).is_ok() {
            return;
        }
    }
}

// A producer can leave a directory nothing can be removed through (mode 000): its owner (this
// uid) restores 0700 on every directory, never through a link.
fn open_up(path: &Path) {
    let mut dirs = vec![path.to_path_buf()];
    while let Some(d) = dirs.pop() {
        if fs::symlink_metadata(&d).is_ok_and(|m| m.is_dir()) {
            fs::set_permissions(&d, fs::Permissions::from_mode(0o700)).ok();
            dirs.extend(entries(&d));
        }
    }
}

// --- the end of a run ---
fn watchdog(deadline: Option<Instant>) {
    loop {
        std::thread::sleep(TICK);
        let phase = PHASE.load(SeqCst);
        if phase > SIGNALLED {
            let _run = end_run();
            sys::reraise(phase - SIGNALLED);
        }
        if phase == DONE {
            return;
        }
        if !passed(deadline) {
            continue;
        }
        if claim(RUNNING, EXPIRED) {
            let _run = end_run();
            let o = contract::wf_bound(&EResource::Deadline);
            std::io::stderr().write_all(&o.err).ok();
            std::process::exit(o.rc.into());
        }
        if claim(PUBLISHED, EXPIRED) {
            std::io::stderr().write_all(b"ckc: stdout: deadline\n").ok();
            std::process::exit(2);
        }
        // Another claim landed first: the next round reads it.
    }
}

// The producer's group reaped, then the scratch removed. The guard, held until the process ends,
// keeps main from any further step of the run.
fn end_run() -> MutexGuard<'static, Run> {
    let mut run = run_state();
    if let Some((pgid, mut child)) = run.group.take() {
        kill_group(pgid).ok();
        child.wait().ok();
    }
    if let Some((path, _lock)) = run.scratch.take() {
        remove_tree(&path);
    }
    run
}

// Main's end: the scratch removed before the claim (idempotent with the watchdog's removal), then
// stdout + stderr. The clock runs to the last stdout byte, so both claims read it: past the
// deadline, as after a lost claim, the watchdog ends the process.
fn finish(o: &EOut, deadline: Option<Instant>) -> ExitCode {
    let scratch = run_state().scratch.as_ref().map(|(p, _)| p.clone());
    if let Some(p) = scratch {
        remove_tree(&p);
        run_state().scratch = None;
    }
    let step = |from, to| {
        if passed(deadline) || !claim(from, to) {
            park();
        }
    };
    step(RUNNING, PUBLISHED);
    let written = crate::stdout_all(&o.out);
    step(PUBLISHED, DONE);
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
