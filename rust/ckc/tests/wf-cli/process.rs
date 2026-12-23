use super::{
    reference::{query_text, raw_document},
    support::*,
};
use ckc_kernel::contract;
use std::{
    fs::{self, File},
    io::{Read, Write},
    os::unix::{
        fs::{PermissionsExt, symlink},
        process::ExitStatusExt,
    },
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, Instant},
};

// Enough names that a signal falls between the first + the last of them.
const DOCUMENTS: usize = 10_000;
const FILES: usize = 40_000;

fn running(pid: u32) -> bool {
    // A zombie cannot execute. Orphan reaping belongs to init, not ckc.
    fs::read_to_string(format!("/proc/{pid}/stat"))
        .is_ok_and(|stat| !matches!(stat.rsplit_once(") ").unwrap().1.as_bytes()[0], b'Z' | b'X'))
}
fn ready(s: &Case, c: &mut Running) {
    assert!(until(7, || {
        if !s.log("group").exists() {
            assert!(
                c.0.try_wait().unwrap().is_none(),
                "stand-in never reached its checkpoint"
            );
            return false;
        }
        true
    }));
    assert!(group(s).iter().all(|pid| running(*pid)));
}
fn group(s: &Case) -> Vec<u32> {
    let pids = fs::read_to_string(s.log("group"))
        .unwrap()
        .split_whitespace()
        .map(|p| p.parse().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(pids.len(), 2);
    pids
}
fn reaped(s: &Case) {
    let pids = group(s);
    assert!(
        until(2, || pids.iter().all(|pid| !running(*pid))),
        "survivors {pids:?}"
    );
    s.clean();
}
fn identity(s: &Case, phase: &str) {
    let line = fs::read_to_string(s.log(phase)).unwrap();
    let words: Vec<_> = line.split_whitespace().collect();
    assert_eq!(
        words,
        [words[0], words[0], "/dev/null"],
        "{phase}: pid pgid stdin"
    );
    assert!(!running(words[0].parse().unwrap()));
}
fn signal(c: &mut Running, n: i32) {
    // The child is live and ours. Its pid cannot be reused until wait.
    assert!(c.0.try_wait().unwrap().is_none());
    assert!(
        Command::new("/bin/kill")
            .args([&format!("-{n}"), "--", &c.0.id().to_string()])
            .status()
            .unwrap()
            .success()
    );
}

fn expiry(probe: bool) {
    let s = Case::new(&[]);
    // With no short deadline the same late over-cap output gives a different row.
    let late = "group()\nwait_for('abort', 3)\nemit(2, b'a' * (cap+1))\nsys.exit(23)";
    let script = if probe {
        s.script(late, COPY)
    } else {
        s.script("", late)
    };
    let mut cmd = s.command(MODEL);
    cmd.env("SWIPL", script);
    let start = Instant::now();
    let mut c = Running::start(cmd.env(KNOB, "1"));
    ready(&s, &mut c);
    let out = c.finish(7);
    assert!(start.elapsed() >= Duration::from_secs(1));
    reaped(&s);
    assert_eq!(observed(out), limit("deadline"));
    let other = s.run(cmd.env_remove(KNOB));
    reaped(&s);
    assert_eq!(other, producer(if probe { "version" } else { "protocol" }));
}
#[test]
fn version_deadline() {
    expiry(true);
}
#[test]
fn producer_deadline_before_cap() {
    expiry(false);
}

fn received(n: i32, ignore: bool) {
    let (docs, list) = tiny();
    let s = Case::new(&docs);
    let script = s.script("", &format!("{COPY}\ngroup()\nassert wait_for('release')"));
    s.put("list", &list);
    let shell = if ignore {
        "trap '' HUP INT TERM"
    } else {
        "trap - HUP INT TERM"
    };
    let mut c = Running::start(s.wrap(MODEL, shell).env("SWIPL", script));
    ready(&s, &mut c);
    signal(&mut c, n);
    if ignore {
        s.put("log/release", b"");
    }
    let o = c.finish(7);
    reaped(&s);
    if ignore {
        assert_eq!(observed(o), ok(&list));
    } else {
        assert_eq!(
            o.status.signal(),
            Some(n),
            "must re-raise, status={}",
            o.status
        );
        assert!(o.stdout.is_empty());
    }
}
#[test]
fn interrupt() {
    received(2, false);
}
#[test]
fn terminate() {
    received(15, false);
}
#[test]
fn hangup() {
    received(1, false);
}
#[test]
fn an_inherited_sigchld_ignore() {
    let (docs, list) = tiny();
    let s = Case::new(&docs);
    s.put("list", &list);
    let mut cmd = s.wrap(MODEL, "trap '' CHLD");
    cmd.env("SWIPL", s.script("", COPY)).env(KNOB, "6");
    assert_eq!(observed(Running::start(&mut cmd).finish(9)), ok(&list));
}
// The stand-in signals ckc, then ends well: the signal came before the claim, so no list may follow.
#[test]
fn terminate_right_before_success() {
    let (docs, list) = tiny();
    let s = Case::new(&docs);
    s.put("list", &list);
    assert_eq!(s.run(&mut s.fake(MODEL, COPY)), ok(&list));
    let script = s.script(
        "",
        &format!("{COPY}\nos.kill(os.getppid(), signal.SIGTERM)\nos._exit(0)"),
    );
    for i in 1..=48 {
        let mut cmd = s.wrap(MODEL, "trap - TERM");
        let out = Running::start(cmd.env("SWIPL", &script)).finish(7);
        s.clean();
        assert_eq!(
            (out.status.signal(), out.stdout.len()),
            (Some(15), 0),
            "run {i}: {:?}",
            observed(out)
        );
    }
}
// Main makes one link a document while the watchdog removes the directory: no name may appear
// behind the removal.
#[test]
fn terminate_while_the_scratch_fills() {
    let docs = (0..DOCUMENTS)
        .map(|i| raw_document(&format!("k{i}"), &[GOOD]))
        .collect::<Vec<_>>();
    let s = Case::new(&docs);
    let mut cmd = s.wrap(MODEL, "trap - TERM");
    cmd.env("SWIPL", s.script("", COPY));
    for _ in 0..3 {
        let mut c = Running::start(&mut cmd);
        let link = s.path(&format!("tmp/ckc-model-{}-0/99.pl", c.0.id()));
        assert!(until(60, || link.is_symlink()), "no link");
        signal(&mut c, 15);
        let out = c.finish(20);
        assert_eq!((out.status.signal(), out.stdout.len()), (Some(15), 0));
        assert!(
            !s.log("probe").exists(),
            "the links stood before the signal"
        );
        s.clean();
    }
}
#[test]
fn inherited_ignore() {
    for n in [1, 2, 15] {
        received(n, true);
    }
}

#[track_caller]
fn descendant(probe: bool, end: &str, want: Row) {
    let s = Case::new(&[]);
    let action = format!("group()\n{end}");
    let hook = if probe {
        s.script(&action, COPY)
    } else {
        s.script("", &action)
    };
    for _ in 0..2 {
        let row = s.run(s.command(MODEL).env("SWIPL", &hook).env(KNOB, "6"));
        assert_eq!(row, want, "{end}");
        reaped(&s);
        identity(&s, "probe");
        if s.log("run").exists() {
            identity(&s, "run");
        }
    }
}
#[test]
fn probe_descendants() {
    descendant(true, "", ok(""));
    descendant(true, "sys.exit(23)", producer("version"));
    descendant(
        true,
        "emit(2,b'x'*(cap+1)); wait_for('abort')",
        producer("version"),
    );
}
#[test]
fn success_descendant() {
    descendant(false, COPY, ok(""));
}
#[test]
fn report_descendant() {
    descendant(false, "emit(2,report); sys.exit(1)", producer("undefined"));
}
#[test]
fn nonzero_descendant() {
    descendant(false, "sys.exit(23)", producer("exit(23)"));
}
#[test]
fn signalled_descendant() {
    descendant(
        false,
        "os.kill(os.getpid(),signal.SIGTERM)",
        producer("signal(15)"),
    );
}
#[test]
fn cap_descendant() {
    descendant(
        false,
        "emit(2,b'x'*(cap+1)); wait_for('abort')",
        producer("protocol"),
    );
}
#[test]
fn no_early_publication() {
    let (docs, list) = tiny();
    let s = Case::new(&docs);
    let path = s.put("stdout", b"");
    s.put("list", &list);
    let before = inventory(&s.0);
    let mut cmd = s.fake(
        MODEL,
        &format!("{COPY}\ngroup()\nassert wait_for('release')\nsys.exit(23)"),
    );
    let mut expected = before;
    expected.insert("fake".into());
    let mut c = Running::start(cmd.stdout(File::create(&path).unwrap()));
    ready(&s, &mut c);
    assert_eq!(inventory(&s.0), expected);
    assert_eq!(fs::metadata(&path).unwrap().len(), 0);
    s.put("log/release", b"");
    assert_eq!(observed(c.finish(7)), producer("exit(23)"));
    reaped(&s);
    assert_eq!(fs::metadata(&path).unwrap().len(), 0);
}

fn scratch(s: &Case, pid: u32) -> PathBuf {
    let path = PathBuf::from(fs::read_to_string(s.log("cwd")).unwrap());
    let prefix = format!("ckc-model-{pid}-");
    path.file_name()
        .unwrap()
        .to_str()
        .unwrap()
        .strip_prefix(&prefix)
        .expect("D12 scratch name")
        .parse::<u64>()
        .unwrap();
    let lock = File::open(path.join("lock")).unwrap();
    assert!(matches!(lock.try_lock(), Err(fs::TryLockError::WouldBlock)));
    path
}
fn mode(path: &Path) -> u32 {
    fs::symlink_metadata(path).unwrap().permissions().mode() & 0o7777
}
#[test]
fn private_from_creation_and_d11_argv() {
    let docs = vec![raw_document("a", &[GOOD]), raw_document("b", &[GOOD])];
    let s = Case::new(&docs);
    let q = query_text(GOOD, "[]");
    let qpath = s.put("question", &q);
    let script = s.script(
        "",
        r#"import subprocess
assert os.environ['LC_ALL'] == 'C.UTF-8'
marker('args', '\n'.join(argv))
subprocess.run(['swipl', *argv], check=True)
group()
assert wait_for('release')"#,
    );
    let mut watcher = Running::start(
        Command::new("/usr/bin/python3")
            .arg("-I")
            .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/wf-cli/modes.py.in"))
            .env("TMPDIR", s.path("tmp"))
            .env("WF_ROOT", &s.0)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped()),
    );
    assert!(until(5, || s.log("watching").exists()));
    let mut c = Running::start(
        s.wrap(ASK, "umask 000")
            .env("SWIPL", script)
            .env("LC_ALL", "C"),
    );
    ready(&s, &mut c);
    let p = scratch(&s, c.0.id());
    assert_eq!(p.parent(), Some(s.path("tmp").as_path()));
    assert_eq!(mode(&p), 0o700);
    for f in fs::read_dir(&p).unwrap() {
        let path = f.unwrap().path();
        if !path.is_symlink() {
            assert_eq!(mode(&path), 0o600, "{path:?}");
        }
    }
    let args = fs::read_to_string(s.log("args")).unwrap();
    let a = args.lines().collect::<Vec<_>>();
    assert_eq!(&a[..5], ["-q", "-f", "none", "-F", "none"]);
    let pos = a.iter().position(|s| *s == "-s").unwrap();
    assert!(a[5..pos].contains(&STACK) && a[5..pos].contains(&TABLES));
    assert_eq!(
        &a[pos + 2..pos + 8],
        ["-g", "ckc_model_main", "-t", "halt(9)", "--", "once"]
    );
    assert_eq!(a.len(), pos + 12);
    let staged = |arg: &str| {
        let path = p.join(arg);
        assert_eq!(path.parent(), Some(p.as_path()));
        path
    };
    assert!(staged(a[pos + 1]).is_file());
    let paths = fs::read_to_string(staged(a[pos + 8])).unwrap();
    let names = paths.lines().collect::<Vec<_>>();
    assert_eq!(names.len(), 3);
    assert_eq!(fs::read(staged(names[0])).unwrap(), contract::schema_file());
    for (name, target) in [
        (names[1], s.path("doc0")),
        (names[2], s.path("doc1")),
        (a[pos + 10], qpath),
    ] {
        let path = staged(name);
        assert!(path.is_symlink());
        assert_eq!(path.canonicalize().unwrap(), target);
    }
    assert!(staged(a[pos + 9]).is_file());
    assert_eq!(a[pos + 11], hash(&q));
    watcher.0.stdin.as_mut().unwrap().write_all(b"x").unwrap();
    let watched = watcher.finish(5);
    assert_eq!(observed(watched), ok(""));
    s.put("log/release", b"");
    assert_eq!(observed(c.finish(7)), ok(answers(&q, "yes")));
    reaped(&s);
    identity(&s, "probe");
    identity(&s, "run");
}

fn stale(parent: &Path, name: &str, lock: bool) -> PathBuf {
    let path = parent.join(name);
    fs::create_dir(&path).unwrap();
    if lock {
        File::create(path.join("lock")).unwrap();
    }
    fs::write(path.join("data"), b"must survive when protected").unwrap();
    path
}
fn dead_pid() -> u32 {
    let mut c = Command::new("/bin/true").spawn().unwrap();
    let pid = c.id();
    assert!(c.wait().unwrap().success());
    assert!(!running(pid));
    pid
}
#[test]
fn sweep_by_lock_not_pid() {
    let s = Case::new(&[]);
    let tmp = s.path("tmp");
    let pid = dead_pid();
    let name = |n| format!("ckc-model-{pid}-{n}");
    let active = stale(&tmp, &name(1), true);
    let f = File::open(active.join("lock")).unwrap();
    f.try_lock().unwrap();
    let stale_dead = stale(&tmp, &name(2), true);
    let stale_live = stale(&tmp, &format!("ckc-model-{}-3", std::process::id()), true);
    let no = stale(&tmp, &name(4), false);
    let other = stale(&tmp, &format!("{}.old", name(5)), true);
    let target = stale(&s.0, "target", true);
    let link = tmp.join(name(6));
    symlink(&target, &link).unwrap();
    let mut cmd = s.fake(MODEL, COPY);
    for held in [true, false] {
        if !held {
            f.unlock().unwrap();
        }
        assert_eq!(observed(Running::start(&mut cmd).finish(7)), ok(""));
        assert!(!stale_dead.exists() && !stale_live.exists());
        assert_eq!(active.join("data").exists(), held);
        assert!(link.is_symlink());
        for p in [&no, &other, &target, &link] {
            assert_eq!(
                fs::read(p.join("data")).unwrap(),
                b"must survive when protected"
            );
        }
        assert_eq!(inventory(&tmp).len(), 3 + usize::from(held));
    }
}
// A name of its pattern that a caller with the same pid left: taken, whatever it holds.
#[test]
fn an_empty_directory_without_lock_stays() {
    let s = Case::new(&[]);
    let mut cmd = s.wrap(MODEL, r#"mkdir "$TMPDIR/ckc-model-$$-0""#);
    let c = Running::start(cmd.env("SWIPL", s.script("", COPY)));
    let old = s.path(&format!("tmp/ckc-model-{}-0", c.0.id()));
    assert_eq!(observed(c.finish(7)), ok(""));
    assert!(old.is_dir(), "replaced: {old:?}");
}
#[test]
fn a_link_is_no_owner_lock() {
    let s = Case::new(&[]);
    let tmp = s.path("tmp");
    let old = stale(&tmp, "ckc-model-42-1", false);
    symlink(s.path("payload"), old.join("lock")).unwrap();
    let control = stale(&tmp, "ckc-model-42-2", true);
    assert_eq!(
        observed(Running::start(&mut s.fake(MODEL, COPY)).finish(7)),
        ok("")
    );
    assert!(!control.exists());
    assert!(old.join("data").exists() && old.join("lock").is_symlink());
}
// A sweep that a signal ends leaves a leftover that the next sweep takes: its lock goes last.
#[test]
fn an_interrupted_sweep_is_taken_up() {
    let s = Case::new(&[]);
    let tmp = s.path("tmp");
    let old = stale(&tmp, "ckc-model-42-1", true);
    for i in 0..FILES {
        File::create(old.join(format!("{i}.pl"))).unwrap();
    }
    let count = || fs::read_dir(&old).map_or(0, Iterator::count);
    let mut cmd = s.wrap(MODEL, "trap - TERM");
    let mut c = Running::start(cmd.env("SWIPL", s.script("", COPY)));
    assert!(until(20, || count() < FILES), "no sweep");
    signal(&mut c, 15);
    assert_eq!(c.finish(20).status.signal(), Some(15));
    let left = count();
    assert!(left > 0, "the sweep ended before the signal: enlarge FILES");
    assert!(old.join("lock").is_file(), "{left} entries, no lock");
    assert_eq!(observed(Running::start(&mut cmd).finish(20)), ok(""));
    s.clean();
}
#[test]
fn concurrent_starts_and_sweeps() {
    let (a, b) = (Case::new(&[]), Case::new(&[]));
    let tmp = a.path("tmp");
    let pid = dead_pid();
    for n in 1..=64 {
        stale(&tmp, &format!("ckc-model-{pid}-{n}"), true);
    }
    let cmd = |s: &Case| {
        let mut c = s.fake(
            MODEL,
            &format!("{COPY}\ngroup()\nassert wait_for('release')"),
        );
        c.env("TMPDIR", &tmp);
        c
    };
    let (mut ca, mut cb) = (cmd(&a), cmd(&b));
    let mut ac = Running::start(&mut ca);
    let mut bc = Running::start(&mut cb);
    ready(&a, &mut ac);
    ready(&b, &mut bc);
    let ap = scratch(&a, ac.0.id());
    let bp = scratch(&b, bc.0.id());
    assert_ne!(ap, bp);
    assert_eq!(inventory(&tmp).len(), 2);
    a.put("log/release", b"");
    assert_eq!(observed(ac.finish(7)), ok(""));
    assert!(!ap.exists() && bp.is_dir());
    b.put("log/release", b"");
    assert_eq!(observed(bc.finish(7)), ok(""));
    for s in [&a, &b] {
        reaped(s);
    }
}

#[test]
fn closed_reader_and_full_device() {
    let (docs, list) = tiny();
    let s = Case::new(&docs);
    s.put("list", list);
    for args in [CHECK, MODEL] {
        for errno in [28, 32] {
            let sink = if errno == 28 {
                Stdio::from(
                    fs::OpenOptions::new()
                        .write(true)
                        .open("/dev/full")
                        .unwrap(),
                )
            } else {
                let (read, write) = std::io::pipe().unwrap();
                drop(read);
                Stdio::from(write)
            };
            let out = Running::start(s.fake(args, COPY).stdout(sink)).finish(7);
            let message = format!("ckc: stdout: {}", std::io::Error::from_raw_os_error(errno));
            assert_eq!(observed(out), err(2, &message));
            s.clean();
        }
    }
}
#[test]
fn stalled_reader_after_publication() {
    let lines = (0..3000)
        .map(|i| format!("guideline_event(actual,a{i:04},see)"))
        .collect::<Vec<_>>();
    let docs = vec![raw_document(
        "k",
        &lines.iter().map(String::as_str).collect::<Vec<_>>(),
    )];
    let list = format!("{VERSION}{}.\n{}", lines.join(".\n"), record("k"));
    let s = Case::new(&docs);
    s.put("list", &list);
    assert_eq!(s.run(&mut s.fake(MODEL, COPY)), ok(&list));
    let mut c = Running::start(s.fake(MODEL, COPY).env(KNOB, "3"));
    let mut pipe = c.0.stdout.take().unwrap();
    let mut first = [0];
    let read = std::thread::spawn(move || {
        pipe.read_exact(&mut first).unwrap();
        (pipe, first)
    });
    assert!(until(7, || read.is_finished()), "no publication");
    let (mut pipe, first) = read.join().unwrap();
    s.clean(); // already gone before publication
    let row = observed(c.finish(9));
    assert_eq!(row, err(2, "ckc: stdout: deadline"));
    let mut prefix = first.to_vec();
    pipe.read_to_end(&mut prefix).unwrap();
    assert!(list.as_bytes().starts_with(&prefix) && prefix.len() < list.len());
    s.clean();
}
#[test]
fn stalled_meter_reader() {
    let s = Case::new(&[]);
    assert_eq!(s.run(&mut s.command(CHECK)), meter(0, 0));
    let (mut reader, writer) = std::io::pipe().unwrap();
    // A meter fits even the smallest pipe. Fill the pipe first, independently
    // of its configured capacity, keeping its reading end open.
    let fill = Command::new("/usr/bin/python3")
        .args([
            "-I",
            "-c",
            "import os, fcntl; n=fcntl.fcntl(1, fcntl.F_GETPIPE_SZ); assert os.write(1,b'x'*n)==n",
        ])
        .stdout(writer.try_clone().unwrap())
        .status()
        .unwrap();
    assert!(fill.success());
    let c = Running::start(s.command(CHECK).env(KNOB, "1").stdout(writer));
    assert_eq!(observed(c.finish(7)), err(2, "ckc: stdout: deadline"));
    let mut before = vec![];
    reader.read_to_end(&mut before).unwrap();
    assert!(!before.is_empty() && before.iter().all(|b| *b == b'x'));
    s.clean();
}

#[test]
fn one_clock_across_probe_and_run() {
    let s = Case::new(&[]);
    // Each bounded wait fits the clock with 2 s to spare for a loaded host's process starts; both
    // together cannot. No reset on handoff.
    let pause = "assert not wait_for('abort', 3)";
    let script = s.script(pause, &format!("{pause}\n{COPY}"));
    let mut cmd = s.command(MODEL);
    cmd.env("SWIPL", script);
    assert_eq!(s.run(cmd.env(KNOB, "5")), limit("deadline"));
    assert!(s.log("run").exists());
    assert_eq!(s.run(cmd.env_remove(KNOB)), ok(""));
}
