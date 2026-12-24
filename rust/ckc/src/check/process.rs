use super::common::*;
use crate::bench::procfs;
use std::fs;
use std::io::{ErrorKind, Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};

pub(super) struct Output {
    pub rc: i32,
    pub out: Vec<u8>,
    pub err: Vec<u8>,
}
impl Output {
    pub fn relay(self) -> Failure {
        Failure {
            rc: self.rc as u8,
            out: vec![],
            err: self.err,
        }
    }
}
fn reader(mut pipe: impl Read + Send + 'static) -> mpsc::Receiver<std::io::Result<Vec<u8>>> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        let result = pipe.read_to_end(&mut bytes).map(|_| bytes);
        tx.send(result).ok();
    });
    rx
}
// The C library call std lacks. Numbers = Linux's.
mod sys {
    use std::io::{Error, Result};
    const SIGKILL: i32 = 9;
    const ESRCH: i32 = 3;
    unsafe extern "C" {
        safe fn kill(pid: i32, sig: i32) -> i32;
    }
    // SIGKILL to every process of the group; a group already gone is no error.
    pub fn kill_group(pgid: i32) -> Result<()> {
        if kill(-pgid, SIGKILL) == 0 {
            return Ok(());
        }
        match Error::last_os_error() {
            e if e.raw_os_error() == Some(ESRCH) => Ok(()),
            e => Err(e),
        }
    }
}
pub(crate) use sys::kill_group;
// The wall ends a hung run, never a slow one: it counts the time the run's leader ran or slept, not
// the time it stood ready while other work held the CPUs (`ckc check` starts one worker per CPU, and
// a host serves others too).
fn spent(start: Instant, leader: u32) -> Duration {
    let waited = Duration::from_secs_f64(procfs::waited(&leader.to_string()));
    start.elapsed().saturating_sub(waited)
}
// How long a killed group may take to end and to release its pipes.
const KILL_GRACE: Duration = Duration::from_secs(5);
pub(super) fn walled(
    command: &mut Command,
    input: Option<&[u8]>,
    wall: Duration,
) -> Result<(bool, Output)> {
    walled_by(command, input, wall, kill_group)
}
// `kill` ends the group at the wall. A kill that fails, or that leaves a process holding the run,
// is a failure of its own: waiting on would hide a host whose timed-out runs live on.
fn walled_by(
    command: &mut Command,
    input: Option<&[u8]>,
    wall: Duration,
    kill: impl Fn(i32) -> std::io::Result<()>,
) -> Result<(bool, Output)> {
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .process_group(0)
        .spawn()
        .map_err(|e| fail("subprocess", e.to_string()))?;
    let pid = child.id();
    let out_rx = reader(
        child
            .stdout
            .take()
            .ok_or_else(|| fail("subprocess", "stdout pipe missing"))?,
    );
    let err_rx = reader(
        child
            .stderr
            .take()
            .ok_or_else(|| fail("subprocess", "stderr pipe missing"))?,
    );
    let mut stdin = child
        .stdin
        .take()
        .ok_or_else(|| fail("subprocess", "stdin pipe missing"))?;
    let input = input.unwrap_or_default().to_vec();
    let writer = std::thread::spawn(move || {
        stdin.write_all(&input).ok();
    });
    let start = Instant::now();
    let (mut stdout, mut stderr, mut status) = (None, None, None);
    let (mut timed_out, mut limit) = (false, wall);
    loop {
        if stdout.is_none() {
            stdout = out_rx.try_recv().ok();
        }
        if stderr.is_none() {
            stderr = err_rx.try_recv().ok();
        }
        if status.is_none() {
            status = child
                .try_wait()
                .map_err(|e| fail("subprocess", e.to_string()))?;
        }
        // The stdin writer belongs to the run: a descendant can hold stdin unread
        // after the parent exits, and only the group kill below releases it.
        if stdout.is_some() && stderr.is_some() && status.is_some() && writer.is_finished() {
            break;
        }
        if start.elapsed() >= limit && (timed_out || spent(start, pid) >= limit) {
            if timed_out {
                return Err(fail(
                    "group-kill",
                    format!(
                        "timed-out process group {pid} outlived its kill by {}s",
                        KILL_GRACE.as_secs()
                    ),
                ));
            }
            // The group also owns descendant-held pipes after the parent exits.
            kill(pid as i32)
                .map_err(|e| fail("group-kill", format!("timed-out process group {pid}: {e}")))?;
            timed_out = true;
            limit = start.elapsed() + KILL_GRACE;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    writer
        .join()
        .map_err(|_| fail("subprocess", "stdin writer failed"))?;
    let status = status.ok_or_else(|| fail("subprocess", "exit status missing"))?;
    let out = stdout
        .ok_or_else(|| fail("subprocess", "stdout missing"))?
        .map_err(|e| fail("subprocess", e.to_string()))?;
    let err = stderr
        .ok_or_else(|| fail("subprocess", "stderr missing"))?
        .map_err(|e| fail("subprocess", e.to_string()))?;
    Ok((
        timed_out,
        Output {
            rc: status
                .code()
                .unwrap_or_else(|| -status.signal().unwrap_or(2)),
            out,
            err,
        },
    ))
}
pub(super) const WALL: Duration = Duration::from_secs(300);
pub(super) fn bounded(command: &mut Command, label: &str, input: Option<&[u8]>) -> Result<Output> {
    let (timed, result) = walled(command, input, WALL)?;
    if timed {
        return Err(fail(
            "swipl-timeout",
            format!("{label} exceeded 300s wall clock"),
        ));
    }
    Ok(result)
}
// `.goal.tmp.<pid>.<n>` in the cwd. A kill skips Drop ⇒ each new scratch first
// sweeps leftovers whose creator is gone, then steps past names still taken (a
// reused pid, an in-process sibling). Liveness = `/proc/<pid>` in this pid namespace.
static NEXT: AtomicU64 = AtomicU64::new(0);
pub(super) struct Scratch(pub PathBuf);
impl Scratch {
    pub fn new() -> Result<Self> {
        Self::new_in(Path::new(""))
    }
    pub fn new_in(base: &Path) -> Result<Self> {
        let pid = std::process::id();
        sweep(base, pid);
        loop {
            let path = base.join(format!(
                ".goal.tmp.{pid}.{}",
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::create_dir(&path) {
                Ok(()) => return Ok(Self(path)),
                Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
                Err(_) => return Err(fail("scratch", format!("cannot create: {}", show(&path)))),
            }
        }
    }
}
// Creator pid of a name `Scratch` writes, or wrote before the `.<n>` suffix.
fn scratch_pid(name: &str) -> Option<u32> {
    let rest = name.strip_prefix(".goal.tmp.")?;
    let (pid, n) = match rest.split_once('.') {
        Some((pid, n)) => (pid.parse::<u32>().ok()?, Some(n.parse::<u64>().ok()?)),
        None => (rest.parse::<u32>().ok()?, None),
    };
    let canonical = match n {
        Some(n) => format!(".goal.tmp.{pid}.{n}"),
        None => format!(".goal.tmp.{pid}"),
    };
    (canonical == name).then_some(pid)
}
fn sweep(base: &Path, own: u32) {
    if !Path::new("/proc/self").exists() {
        return;
    }
    let dir = if base.as_os_str().is_empty() {
        Path::new(".")
    } else {
        base
    };
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        let gone = entry
            .file_name()
            .to_str()
            .and_then(scratch_pid)
            .is_some_and(|pid| pid != own && !Path::new(&format!("/proc/{pid}")).exists());
        if gone && entry.file_type().is_ok_and(|t| t.is_dir()) {
            fs::remove_dir_all(entry.path()).ok();
        }
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).ok();
    }
}
fn executable(path: &Path) -> bool {
    fs::metadata(path).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}
// `SWIPL` (a value holding `/` = that file, else a PATH lookup of the value) | `swipl` on PATH:
// an executable regular file (`ckc check`, `certify`, `v1 model`'s producer: contract wfc D11).
pub(crate) fn locate_swipl() -> Option<PathBuf> {
    let value = swipl_value();
    let wanted = PathBuf::from(&value);
    if value.as_encoded_bytes().contains(&b'/') {
        executable(&wanted).then_some(wanted)
    } else {
        std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
            .map(|p| p.join(&value))
            .find(|p| executable(p))
    }
}
fn swipl_value() -> std::ffi::OsString {
    std::env::var_os("SWIPL").unwrap_or_else(|| "swipl".into())
}
// The 10.0.2 guard: the probe's first three whitespace-separated stdout words.
pub(crate) fn version_guard(stdout: &[u8]) -> bool {
    let text = String::from_utf8_lossy(stdout);
    let words: Vec<&str> = text
        .split(super::text::space)
        .filter(|s| !s.is_empty())
        .take(3)
        .collect();
    words == ["SWI-Prolog", "version", "10.0.2"]
}
pub(super) fn swipl() -> Result<PathBuf> {
    let path = locate_swipl().ok_or_else(|| {
        fail(
            "swipl-exec",
            format!("not executable: {}", swipl_value().to_string_lossy()),
        )
    })?;
    let out = Command::new(&path).arg("--version").output().map_err(|_| {
        fail(
            "swipl-version",
            format!("version probe failed: {}", show(&path)),
        )
    })?;
    if !out.status.success() {
        return Err(fail(
            "swipl-version",
            format!("version probe failed: {}", show(&path)),
        ));
    }
    if !version_guard(&out.stdout) {
        return Err(fail(
            "swipl-version",
            format!(
                "expected 10.0.2, found: {}",
                super::text::strip(&String::from_utf8_lossy(&out.stdout))
            ),
        ));
    }
    Ok(path)
}
fn copy_tree(src: &Path, dst: &Path) -> Result {
    fs::create_dir(dst).map_err(|e| fail("ape-stage", e.to_string()))?;
    for path in entries(src, "ape-stage")? {
        let to = dst.join(path.file_name().unwrap_or_default());
        if path.is_dir() {
            copy_tree(&path, &to)?;
        } else {
            fs::copy(&path, &to).map_err(|e| fail("ape-stage", e.to_string()))?;
        }
    }
    Ok(())
}
pub(super) fn stage(scratch: &Scratch, swipl: &Path) -> Result<PathBuf> {
    if !Path::new("vendor/ape/prolog/ace_to_pl.pl").is_file() {
        return Err(fail(
            "compiler-source",
            "missing: vendor/ape/prolog/ace_to_pl.pl",
        ));
    }
    let stage = scratch.0.join("ape-stage");
    copy_tree(Path::new("vendor/ape"), &stage)?;
    fs::copy(
        "vendor/clex/clex_lexicon.pl",
        stage.join("prolog/lexicon/clex_lexicon.pl"),
    )
    .map_err(|e| fail("ape-stage", e.to_string()))?;
    build_stage(&stage, swipl).map_err(|fault| match fault {
        BuildFault::Spawn { rc, err } => Failure {
            rc,
            out: vec![],
            err,
        },
        BuildFault::Timeout => fail("swipl-timeout", "ape-stage build exceeded 300s wall clock"),
        BuildFault::Grammar { rc: 0, .. } => fail("ape-stage", "missing grammar.plp after build"),
        BuildFault::Grammar { rc, err } => Failure {
            rc: rc as u8,
            out: vec![],
            err,
        },
        BuildFault::Lexicon(detail) => fail("ape-stage", detail),
    })?;
    Ok(stage)
}
// Where building a copied APE stage stopped; each caller words it in its own vocabulary.
pub(crate) enum BuildFault {
    Spawn { rc: u8, err: Vec<u8> },
    Timeout,
    Grammar { rc: i32, err: Vec<u8> },
    Lexicon(String),
}
// Builds a copied APE stage in place: the parser (`fit_to_plp`), then Clex qcompiled beside its
// source with the options `clex.pl` loads it with, so each per-document process loads the `.qlf`
// (0.10 s vs 1.24 s from source; contract qlf). From source a malformed lexicon reaches stderr in
// every per-document run; from the `.qlf` only the qcompile run sees it → that run must exit 0
// silent. SWI-Prolog 10.0.2 reloads from source only once the source's mtime passes the `.qlf`'s
// (boot/init.pl `'$qlf_out_of_date'`), and recompiles a writable `.qlf` then → the order is checked.
pub(crate) fn build_stage(stage: &Path, swipl: &Path) -> std::result::Result<(), BuildFault> {
    let parser = stage.join("prolog/parser");
    let built = build_run(Command::new(swipl).current_dir(&parser).args([
        "-O",
        "-f",
        "none",
        "-F",
        "none",
        "-g",
        "[fit_to_plp], halt.",
        "-t",
        "halt",
    ]))?;
    if built.rc != 0 || !parser.join("grammar.plp").is_file() {
        return Err(BuildFault::Grammar {
            rc: built.rc,
            err: built.err,
        });
    }
    let lexicon = stage.join("prolog/lexicon");
    let out = build_run(Command::new(swipl).current_dir(&lexicon).args([
        "-q",
        "-f",
        "none",
        "-F",
        "none",
        "-g",
        "style_check(-discontiguous), qcompile(clex_lexicon, [encoding(utf8)]), halt.",
        "-t",
        "halt",
    ]))?;
    if out.rc != 0 || !out.out.is_empty() || !out.err.is_empty() {
        return Err(BuildFault::Lexicon(format!(
            "clex qcompile rc {}: {}{}",
            out.rc,
            String::from_utf8_lossy(&out.out),
            String::from_utf8_lossy(&out.err)
        )));
    }
    let modified = |name: &str| fs::metadata(lexicon.join(name)).and_then(|m| m.modified());
    match (modified("clex_lexicon.pl"), modified("clex_lexicon.qlf")) {
        (Ok(source), Ok(qlf)) if qlf >= source => Ok(()),
        (_, Err(_)) => Err(BuildFault::Lexicon(
            "missing clex_lexicon.qlf after qcompile".into(),
        )),
        _ => Err(BuildFault::Lexicon(
            "clex_lexicon.qlf older than its source".into(),
        )),
    }
}
fn build_run(command: &mut Command) -> std::result::Result<Output, BuildFault> {
    match walled(command, None, WALL) {
        Err(f) => Err(BuildFault::Spawn {
            rc: f.rc,
            err: f.err,
        }),
        Ok((true, _)) => Err(BuildFault::Timeout),
        Ok((false, out)) => Ok(out),
    }
}
pub(crate) fn compiler(swipl: &Path, stage: &Path, tail: &[String]) -> Command {
    let mut c = Command::new(swipl);
    c.args(["-q", "-f", "none", "-F", "none", "-s"])
        .arg(stage.join("prolog/ace_to_pl.pl"))
        .args(["-g", "main", "-t", "halt(9)", "--"])
        .args(tail);
    c
}
pub(super) fn write(path: &Path, bytes: &[u8]) -> Result {
    fs::write(path, bytes).map_err(|e| fail("scratch", e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wall_covers_a_stdin_holding_descendant() {
        let start = Instant::now();
        let (timed, _) = walled(
            Command::new("/bin/sh")
                .args(["-c", "exec 3<&0; sleep 5 <&3 3<&- >/dev/null 2>&1 & exit 0"]),
            Some(&vec![b'x'; 1 << 20]),
            Duration::from_secs(1),
        )
        .unwrap();
        assert!(
            timed && start.elapsed() < Duration::from_secs(3),
            "timed {timed}, elapsed {:?}",
            start.elapsed()
        );
    }

    // A run past its wall whose kill is refused, or kills nothing: each its own failure, seconds
    // after the wall, never a wait for the run's own end.
    #[test]
    fn a_group_kill_that_fails_is_its_own_failure() {
        let refused = |_| Err(std::io::Error::from_raw_os_error(1));
        for (kills, detail) in [
            (None, "Operation not permitted (os error 1)"),
            (Some(()), "outlived its kill by 5s"),
        ] {
            let group = std::cell::Cell::new(0);
            let start = Instant::now();
            let ended = walled_by(
                Command::new("/bin/sh").args(["-c", "sleep 60 & exec sleep 60"]),
                None,
                Duration::from_millis(200),
                |pgid| {
                    group.set(pgid);
                    kills.map_or_else(|| refused(pgid), Ok)
                },
            );
            let took = start.elapsed();
            kill_group(group.get()).unwrap();
            let Err(f) = ended else {
                panic!("{detail}: the run reads as ended")
            };
            let line = String::from_utf8(f.err).unwrap();
            assert!(f.rc == 2 && line.starts_with("ckc: group-kill: "), "{line}");
            assert!(line.trim_end().ends_with(detail), "{line}");
            assert!(took < Duration::from_secs(10), "{detail}: {took:?}");
        }
        // A group already gone is no failure.
        let mut gone = Command::new("true").process_group(0).spawn().unwrap();
        gone.wait().unwrap();
        kill_group(gone.id() as i32).unwrap();
    }

    // Three spinners share the run's CPU: a run that needs 0.5 s of it ends inside a 1 s wall whatever
    // the clock on the host's wall reads, and a run that never ends still meets that wall.
    #[test]
    fn the_wall_leaves_out_the_wait_for_a_cpu() {
        let bash = |script: &str| {
            let mut c = Command::new("taskset");
            c.args(["-c", "0", "bash", "-c", script]);
            c
        };
        let mut others: Vec<_> = (0..3)
            .map(|_| bash("while :; do :; done").spawn().unwrap())
            .collect();
        // Fields 14 + 15 of its own stat line = its CPU time in 1/100 s.
        let work =
            "while read -r -a s < /proc/$BASHPID/stat; do (( s[13] + s[14] < 50 )) || exit 7; done";
        let start = Instant::now();
        let ended = walled(&mut bash(work), None, Duration::from_secs(1));
        let took = start.elapsed();
        let hung = walled(
            &mut bash("while :; do :; done"),
            None,
            Duration::from_secs(1),
        );
        for o in &mut others {
            o.kill().unwrap();
            o.wait().unwrap();
        }
        let (timed, out) = ended.unwrap();
        assert!(!timed && out.rc == 7, "timed {timed}, rc {}", out.rc);
        assert!(
            took > Duration::from_secs(1),
            "the spinners took no time: {took:?}"
        );
        assert!(hung.unwrap().0);
    }

    // A leftover whose creator is gone is swept; a name a live pid holds (here the
    // own pid) is stepped past and never removed.
    #[test]
    fn scratch_sweeps_gone_and_steps_past_taken() {
        let base = std::env::temp_dir().join(format!("ckc-scratch-test.{}", std::process::id()));
        fs::remove_dir_all(&base).ok();
        fs::create_dir(&base).unwrap();
        let mut child = Command::new("true").spawn().unwrap();
        let gone = child.id();
        child.wait().unwrap();
        let own = std::process::id();
        let next = NEXT.load(Ordering::Relaxed);
        let plant = |name: String| {
            fs::create_dir(base.join(&name)).unwrap();
            fs::write(base.join(&name).join("leftover"), b"x").unwrap();
            name
        };
        let swept = [
            plant(format!(".goal.tmp.{gone}")),
            plant(format!(".goal.tmp.{gone}.0")),
        ];
        let mut kept = vec![
            plant(format!(".goal.tmp.{own}")),
            plant(format!(".goal.tmp.0{gone}")),
            plant(format!(".goal.tmp.{gone}.x")),
        ];
        kept.extend((next..next + 3).map(|n| plant(format!(".goal.tmp.{own}.{n}"))));
        fs::write(base.join(format!(".goal.tmp.{own}.{}", next + 3)), b"x").unwrap();
        let link = base.join(format!(".goal.tmp.{gone}.1"));
        std::os::unix::fs::symlink(base.join(&kept[0]), &link).unwrap();
        let scratch = Scratch::new_in(&base).unwrap();
        assert_eq!(
            scratch.0,
            base.join(format!(".goal.tmp.{own}.{}", next + 4))
        );
        assert!(scratch.0.is_dir());
        for name in &swept {
            assert!(!base.join(name).exists(), "{name} survived the sweep");
        }
        for name in &kept {
            assert!(
                base.join(name).join("leftover").is_file(),
                "{name} was removed"
            );
        }
        assert!(link.is_symlink(), "symlink leftover was removed");
        let path = scratch.0.clone();
        drop(scratch);
        assert!(!path.exists(), "drop left {}", path.display());
        fs::remove_dir_all(&base).unwrap();
    }
}
