use super::support::*;
use std::collections::BTreeSet;
use std::fs;
use std::io::Read;
use std::os::unix::fs::symlink;
use std::os::unix::process::ExitStatusExt;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

fn docs() -> Vec<Vec<u8>> {
    vec![document("mp", &[entity("patient", "person")])]
}
const GROUP: &str = "/bin/sleep 25 &\nchild=$!\nprintf '%s %s\\n' \"$$\" \"$child\" >> \"$MP_TEST_ROOT/hook.pids\"\npwd -P > \"$MP_TEST_ROOT/scratch.path\"\n";
fn ready(s: &Sandbox, child: &mut Running) {
    let start = Instant::now();
    loop {
        if s.dir.join("hook.pids").is_file() {
            return;
        }
        if child.poll().is_some() {
            panic!("producer/probe did not reach hook checkpoint");
        }
        assert!(
            start.elapsed() < Duration::from_secs(5),
            "hook checkpoint not reached"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}
fn running_pid(pid: u32) -> bool {
    // A dead orphan can retain a /proc entry as a zombie until init reaps it; it cannot execute.
    let Ok(stat) = fs::read_to_string(format!("/proc/{pid}/stat")) else {
        return false;
    };
    let state = stat.rsplit_once(") ").unwrap().1.as_bytes()[0];
    state != b'Z' && state != b'X'
}
#[track_caller]
fn reaped(s: &Sandbox) {
    let pids =
        fs::read_to_string(s.dir.join("hook.pids")).expect("hook records producer + child pid");
    let pids = pids
        .split_whitespace()
        .map(|p| p.parse::<u32>().unwrap())
        .collect::<Vec<_>>();
    assert!(pids.len() >= 2, "two pid positive control");
    assert!(
        wait_for(
            || pids.iter().all(|p| !running_pid(*p)),
            Duration::from_secs(2)
        ),
        "group survivors: {pids:?}"
    );
    let scratch = fs::read_to_string(s.dir.join("scratch.path")).unwrap();
    assert!(
        !std::path::Path::new(scratch.trim()).exists(),
        "scratch survives controlled exit"
    );
    assert_eq!(fs::read_dir(s.dir.join("tmp")).unwrap().count(), 0);
}
fn cap_two(s: &Sandbox, status: &str, err: &[u8]) {
    let cap = s.dir.join("capture");
    assert_eq!(
        inventory(&cap),
        BTreeSet::from(["producer.status".into(), "producer.stderr".into()])
    );
    assert_eq!(
        fs::read(cap.join("producer.status")).unwrap(),
        status.as_bytes()
    );
    assert_eq!(fs::read(cap.join("producer.stderr")).unwrap(), err);
    assert_eq!(mode(&cap), 0o700);
    for name in inventory(&cap) {
        assert_eq!(mode(&cap.join(name)), 0o600);
    }
}
#[test]
fn p3_deadline_kills_producer_group_and_captures_only_memory_status() {
    let s = Sandbox::new("producer-deadline");
    let a = s.model_args(&docs());
    let hook = s.pin_hook(&format!("{GROUP}printf 'private-log\\n' >&2\nprintf 'unverified model' > model\nprintf 'unverified certificate' > certificate\nwait\nexit 23"));
    let mut c = Running::start(
        s.command(&a)
            .env("SWIPL", hook)
            .env("CKC_MODEL_CAPTURE", s.dir.join("capture"))
            .env("CKC_MODEL_DEADLINE_S", "1"),
    );
    ready(&s, &mut c);
    let o = c.finish(Duration::from_secs(8));
    exact(
        &o,
        3,
        "ace_to_pl_error(indeterminate,resource(deadline)).\n",
    );
    reaped(&s);
    cap_two(&s, "killed deadline\n", b"private-log\n");
}
#[test]
fn p3_deadline_in_version_probe_kills_its_group_and_leaves_empty_capture() {
    let s = Sandbox::new("probe-deadline");
    let a = s.model_args(&docs());
    let hook = s.hook("swipl-hook", &format!("{GROUP}wait\nexit 0"), "exit 23");
    let mut c = Running::start(
        s.command(&a)
            .env("SWIPL", hook)
            .env("CKC_MODEL_CAPTURE", s.dir.join("capture"))
            .env("CKC_MODEL_DEADLINE_S", "1"),
    );
    ready(&s, &mut c);
    let o = c.finish(Duration::from_secs(8));
    exact(
        &o,
        3,
        "ace_to_pl_error(indeterminate,resource(deadline)).\n",
    );
    reaped(&s);
    assert!(inventory(&s.dir.join("capture")).is_empty());
}
fn signal_case(n: u32, capture_collision: bool) {
    let s = Sandbox::new(&format!("signal-{n}"));
    let a = s.model_args(&docs());
    let collision = if capture_collision {
        "/usr/bin/mkdir \"$CKC_MODEL_CAPTURE/producer.status\"\n"
    } else {
        ""
    };
    let hook = s.pin_hook(&format!("printf 'private-log\\n' >&2\nprintf 'unverified model' > model\nprintf 'unverified certificate' > certificate\n{collision}{GROUP}wait\nexit 23"));
    let mut c = Running::start(
        s.command(&a)
            .env("SWIPL", hook)
            .env("CKC_MODEL_CAPTURE", s.dir.join("capture"))
            .env("CKC_MODEL_DEADLINE_S", "10"),
    );
    ready(&s, &mut c);
    let kill = Command::new("/bin/kill")
        .args([&format!("-{n}"), "--", &c.id().to_string()])
        .status()
        .unwrap();
    assert!(kill.success());
    let o = c.finish(Duration::from_secs(8));
    assert_eq!(
        o.status.signal(),
        Some(n as i32),
        "must re-raise same signal: {}",
        describe(&o)
    );
    assert!(o.stdout.is_empty());
    reaped(&s);
    if !capture_collision {
        cap_two(&s, &format!("killed signal {n}\n"), b"private-log\n");
    }
}
#[test]
fn p3_sigint_is_reraised_after_group_reaping_and_capture() {
    signal_case(2, false);
}
#[test]
fn p3_sigterm_is_reraised_after_group_reaping_and_capture() {
    signal_case(15, false);
}
#[test]
fn p3_sighup_is_reraised_after_group_reaping_and_capture() {
    signal_case(1, false);
}
#[test]
fn p3_capture_cleanup_write_failure_does_not_replace_received_signal() {
    signal_case(15, true);
}
#[test]
fn p3_capture_cleanup_write_failure_does_not_replace_deadline() {
    let s = Sandbox::new("deadline-capture-failure");
    let a = s.model_args(&docs());
    let hook = s.pin_hook(&format!(
        "/usr/bin/mkdir \"$CKC_MODEL_CAPTURE/producer.status\"\n{GROUP}wait"
    ));
    let mut c = Running::start(
        s.command(&a)
            .env("SWIPL", hook)
            .env("CKC_MODEL_CAPTURE", s.dir.join("capture"))
            .env("CKC_MODEL_DEADLINE_S", "1"),
    );
    ready(&s, &mut c);
    let o = c.finish(Duration::from_secs(8));
    exact(
        &o,
        3,
        "ace_to_pl_error(indeterminate,resource(deadline)).\n",
    );
    reaped(&s);
}
fn ordinary_reaping(kind: &str, end: &str) {
    let s = Sandbox::new(kind);
    let a = s.model_args(&docs());
    let hook = s.pin_hook(&format!("{GROUP}{end}"));
    let mut c = Running::start(
        s.command(&a)
            .env("SWIPL", hook)
            .env("CKC_MODEL_DEADLINE_S", "3"),
    );
    ready(&s, &mut c);
    let o = c.finish(Duration::from_secs(8));
    exact(
        &o,
        3,
        &format!("ace_to_pl_error(indeterminate,model_producer({kind})).\n"),
    );
    reaped(&s);
}
#[test]
fn p3_nonzero_exit_reaps_descendant_holding_both_pipes() {
    ordinary_reaping("exit(23)", "exit 23");
}
#[test]
fn p3_foreign_signal_reaps_descendant_holding_both_pipes() {
    ordinary_reaping("signal(15)", "kill -TERM $$");
}
#[test]
fn p3_valid_report_reaps_descendant_holding_both_pipes() {
    ordinary_reaping(
        "undefined",
        "printf 'ckc_model_producer(undefined).\\n' >&2; exit 1",
    );
}
#[test]
fn p3_cap_trip_reaps_producer_group() {
    ordinary_reaping("protocol", "/usr/bin/head -c 65537 /dev/zero; wait");
}
#[test]
fn p3_successful_probe_reaps_its_descendant_before_starting_producer() {
    let s = Sandbox::new("probe-success-reaping");
    let a = s.model_args(&docs());
    let hook = s.hook(
        "swipl-hook",
        &format!("{GROUP}printf 'SWI-Prolog version 10.0.2\\n'; exit 0"),
        "exit 23",
    );
    let mut c = Running::start(
        s.command(&a)
            .env("SWIPL", hook)
            .env("CKC_MODEL_DEADLINE_S", "3"),
    );
    ready(&s, &mut c);
    let o = c.finish(Duration::from_secs(8));
    exact(
        &o,
        3,
        "ace_to_pl_error(indeterminate,model_producer(exit(23))).\n",
    );
    reaped(&s);
}
#[test]
fn p3_private_modes_and_frozen_producer_invocation() {
    let s = Sandbox::new("private-modes");
    let a = s.model_args(&docs());
    let hook = s.pin_hook("/usr/bin/stat -c '%a' . \"$CKC_MODEL_CAPTURE\" > \"$MP_TEST_ROOT/hook.info\"\nprintf '%s\\n' \"$@\" > \"$MP_TEST_ROOT/hook.argv\"\npwd -P > \"$MP_TEST_ROOT/scratch.path\"\nexit 23");
    let o = run(s
        .command(&a)
        .env("SWIPL", hook)
        .env("CKC_MODEL_CAPTURE", s.dir.join("capture")));
    exact(
        &o,
        3,
        "ace_to_pl_error(indeterminate,model_producer(exit(23))).\n",
    );
    assert_eq!(fs::read(s.dir.join("hook.info")).unwrap(), b"700\n700\n");
    cap_two(&s, "exit 23\n", b"");
    let args = fs::read_to_string(s.dir.join("hook.argv")).unwrap();
    let words = args.lines().collect::<Vec<_>>();
    assert!(words.starts_with(&["-q", "-f", "none", "-F", "none"]));
    assert!(
        words
            .windows(2)
            .any(|w| w[0] == "-s" && w[1].ends_with("/producer.pl"))
    );
    assert!(words.windows(2).any(|w| w == ["-t", "halt(9)"]));
    assert!(words.contains(&"--"));
    assert!(
        !args.contains(&a[2]),
        "producer never receives manifest path"
    );
    assert!(
        !args.contains(&s.dir.join("doc-0.pl").display().to_string()),
        "producer never receives original document path"
    );
    let scratch = fs::read_to_string(s.dir.join("scratch.path")).unwrap();
    assert!(std::path::Path::new(scratch.trim()).starts_with(s.dir.join("tmp")));
    assert!(!std::path::Path::new(scratch.trim()).exists());
}
#[test]
fn p3_capture_normal_failure_keeps_status_stderr_and_regular_outputs() {
    let s = Sandbox::new("normal-capture");
    let a = s.model_args(&docs());
    let hook = s.pin_hook("printf 'private-log\\n' >&2\nprintf 'unverified-model\\n' > model\nprintf 'unverified-certificate\\n' > certificate\nexit 23");
    let o = run(s
        .command(&a)
        .env("SWIPL", hook)
        .env("CKC_MODEL_CAPTURE", s.dir.join("capture")));
    exact(
        &o,
        3,
        "ace_to_pl_error(indeterminate,model_producer(exit(23))).\n",
    );
    let cap = s.dir.join("capture");
    assert_eq!(
        inventory(&cap),
        BTreeSet::from([
            "producer.status".into(),
            "producer.stderr".into(),
            "model".into(),
            "certificate".into()
        ])
    );
    assert_eq!(fs::read(cap.join("producer.status")).unwrap(), b"exit 23\n");
    assert_eq!(
        fs::read(cap.join("producer.stderr")).unwrap(),
        b"private-log\n"
    );
    assert_eq!(fs::read(cap.join("model")).unwrap(), b"unverified-model\n");
    assert_eq!(
        fs::read(cap.join("certificate")).unwrap(),
        b"unverified-certificate\n"
    );
    assert_eq!(mode(&cap), 0o700);
    for name in inventory(&cap) {
        assert_eq!(mode(&cap.join(name)), 0o600);
    }
}
#[test]
fn p3_capture_never_started_producer_is_empty() {
    let s = Sandbox::new("empty-capture");
    let a = s.model_args(&docs());
    let o = run(s
        .command(&a)
        .env("SWIPL", s.dir.join("missing"))
        .env("CKC_MODEL_CAPTURE", s.dir.join("capture")));
    exact(
        &o,
        3,
        "ace_to_pl_error(indeterminate,model_producer(missing)).\n",
    );
    assert!(inventory(&s.dir.join("capture")).is_empty());
    assert_eq!(mode(&s.dir.join("capture")), 0o700);
}
#[test]
fn p3_capture_rejects_existing_names_without_following_them() {
    let s = Sandbox::new("capture-no-follow");
    let a = s.model_args(&docs());
    let protected = s.file("protected", b"unchanged");
    let hook = s.pin_hook("/usr/bin/ln -s \"$MP_TEST_ROOT/protected\" \"$CKC_MODEL_CAPTURE/producer.status\"; exit 23");
    let o = run(s
        .command(&a)
        .env("SWIPL", hook)
        .env("CKC_MODEL_CAPTURE", s.dir.join("capture")));
    exact(&o, 2, "ckc: capture: cannot write\n");
    assert_eq!(fs::read(protected).unwrap(), b"unchanged");
}
#[test]
fn p3_sweep_removes_own_dead_pid_scratch_and_leaves_symbolic_link() {
    let s = Sandbox::new("scratch-sweep");
    let a = s.model_args(&docs());
    let hook = s.pin_hook("pwd -P > \"$MP_TEST_ROOT/scratch.path\"; exit 23");
    let c = Running::start(s.command(&a).env("SWIPL", &hook));
    let pid = c.id();
    let o = c.finish(Duration::from_secs(8));
    exact(
        &o,
        3,
        "ace_to_pl_error(indeterminate,model_producer(exit(23))).\n",
    );
    let observed = fs::read_to_string(s.dir.join("scratch.path")).unwrap();
    let name = std::path::Path::new(observed.trim())
        .file_name()
        .unwrap()
        .to_str()
        .unwrap();
    let mut dead = Command::new("/bin/true").spawn().unwrap();
    let gone = dead.id();
    assert!(dead.wait().unwrap().success());
    assert!(!std::path::Path::new(&format!("/proc/{gone}")).exists());
    let needle = pid.to_string();
    assert_eq!(
        name.matches(&needle).count(),
        1,
        "scratch pid must be observable without guessing a prefix"
    );
    let dead_name = name.replacen(&needle, &gone.to_string(), 1);
    let dead_dir = s.dir.join("tmp").join(&dead_name);
    fs::create_dir(&dead_dir).unwrap();
    fs::write(dead_dir.join("private"), b"stale").unwrap();
    // Another dead pid produces another valid name without assuming counter punctuation.
    let mut dead2 = Command::new("/bin/true").spawn().unwrap();
    let gone2 = dead2.id();
    assert!(dead2.wait().unwrap().success());
    let link = s
        .dir
        .join("tmp")
        .join(name.replacen(&needle, &gone2.to_string(), 1));
    let target = s.dir.join("preserved");
    fs::create_dir(&target).unwrap();
    fs::write(target.join("private"), b"preserved").unwrap();
    symlink(&target, &link).unwrap();
    let o = run(s.command(&a).env("SWIPL", hook));
    exact(
        &o,
        3,
        "ace_to_pl_error(indeterminate,model_producer(exit(23))).\n",
    );
    assert!(!dead_dir.exists());
    assert!(link.is_symlink());
    assert_eq!(fs::read(target.join("private")).unwrap(), b"preserved");
}
#[test]
fn p1_stdout_write_error_returns_rc_two_and_io_prefix() {
    let s = Sandbox::new("stdout-full");
    let a = s.model_args(&docs());
    let full = fs::OpenOptions::new()
        .write(true)
        .open("/dev/full")
        .unwrap();
    let o = run(s
        .command(&a)
        .stdout(Stdio::from(full))
        .env("CKC_MODEL_DEADLINE_S", "20"));
    assert_eq!(o.status.code(), Some(2));
    assert!(
        first(&o.stderr).starts_with(b"ckc: stdout: "),
        "{}",
        describe(&o)
    );
    assert_eq!(fs::read_dir(s.dir.join("tmp")).unwrap().count(), 0);
}
#[test]
fn p1_broken_stdout_reader_returns_rc_two_not_sigpipe() {
    let s = Sandbox::new("stdout-broken");
    let a = s.model_args(&docs());
    let mut c = Running::start(s.command(&a).env("CKC_MODEL_DEADLINE_S", "20"));
    drop(c.stdout());
    let o = c.finish(Duration::from_secs(25));
    assert_eq!(o.status.code(), Some(2));
    assert!(
        first(&o.stderr).starts_with(b"ckc: stdout: "),
        "{}",
        describe(&o)
    );
    assert_eq!(fs::read_dir(s.dir.join("tmp")).unwrap().count(), 0);
}
#[test]
fn p3_stalled_stdout_reader_expires_after_publication_and_keeps_capture() {
    let s = Sandbox::new("stdout-stalled");
    let facts = (0..2500)
        .map(|i| entity(&format!("patient{i}"), "person"))
        .collect::<Vec<_>>();
    let a = s.model_args(&[document("mp", &facts)]);
    let cap = s.dir.join("capture");
    let mut c = Running::start(
        s.command(&a)
            .env("CKC_MODEL_DEADLINE_S", "10")
            .env("CKC_MODEL_CAPTURE", &cap),
    );
    let mut stdout = c.stdout();
    let o = c.finish(Duration::from_secs(18));
    let mut prefix = vec![];
    stdout.read_to_end(&mut prefix).unwrap();
    assert_eq!(o.status.code(), Some(2), "{}", describe(&o));
    assert_eq!(first(&o.stderr), b"ckc: stdout: deadline\n");
    assert_eq!(
        fs::read_dir(s.dir.join("tmp")).unwrap().count(),
        0,
        "cleanup precedes publication"
    );
    assert_eq!(
        inventory(&cap),
        BTreeSet::from([
            "producer.status".into(),
            "producer.stderr".into(),
            "model".into(),
            "certificate".into()
        ])
    );
    assert_eq!(fs::read(cap.join("producer.status")).unwrap(), b"exit 0\n");
    assert!(
        !prefix.is_empty(),
        "stalled-reader positive control: some model bytes filled the pipe"
    );
}
