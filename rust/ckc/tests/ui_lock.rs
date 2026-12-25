// Ledger-lock regression (.agent/archive/contracts/m5u5-cas.md P1). The test plays the
// initial holder and a newcomer; the ckc POST is the waiter queued on the inode
// that the holder's release orphans. Schedule S1–S8 of the contract.
// Linux only: waiter state = /proc/locks. CKC_UI_TEST_BIN selects a prebuilt ckc.
#![cfg(target_os = "linux")]

#[path = "support/copy_tree.rs"]
mod copy_tree;
use copy_tree::copy_tree;
use std::fs::{self, File, OpenOptions};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output};
use std::time::{Duration, Instant};

#[path = "support/locks.rs"]
mod locks;
use locks::waits_on;

const CASE: &str = "tests/ui/red/verdict-ok-append";

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

// The case's POST argv (case.tsv row 1) with @TREE@ bound to the private copy.
fn post_args(case: &Path, tree: &Path) -> Vec<String> {
    let table = fs::read_to_string(case.join("case.tsv")).unwrap();
    let row = table.lines().find(|l| !l.starts_with('#')).unwrap();
    let argv = row.split('\t').next().unwrap();
    argv.split(' ')
        .map(|a| {
            if a == "@TREE@" {
                tree.to_str().unwrap().to_owned()
            } else {
                a.to_owned()
            }
        })
        .collect()
}

struct Scratch(PathBuf);
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

// Its streams go to files: a pipe that nobody reads would stop it once full.
struct Writer {
    child: Child,
    dir: PathBuf,
}
impl Writer {
    fn start(command: &mut Command, dir: &Path) -> Self {
        let stream = |name: &str| File::create(dir.join(name)).unwrap();
        let command = command.stdout(stream("stdout")).stderr(stream("stderr"));
        Self {
            child: command.spawn().unwrap(),
            dir: dir.to_owned(),
        }
    }
    fn pid(&self) -> u32 {
        self.child.id()
    }
    // Some(output) once the child has exited.
    fn exited(&mut self) -> Option<Output> {
        let status = self.child.try_wait().unwrap()?;
        let stream = |name: &str| fs::read(self.dir.join(name)).unwrap();
        Some(Output {
            status,
            stdout: stream("stdout"),
            stderr: stream("stderr"),
        })
    }
}
impl Drop for Writer {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn report(output: &Output) -> String {
    format!(
        "status {:?}, stdout {:?}, stderr {:?}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout[..output.stdout.len().min(120)]),
        String::from_utf8_lossy(&output.stderr)
    )
}

// Polls `ready` every 5 ms until the deadline; the writer exiting first fails the step.
fn wait_for(step: &str, writer: &mut Writer, ready: impl Fn(u32) -> bool) {
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        if let Some(output) = writer.exited() {
            panic!(
                "{step}: writer exited while the lock was held: {}",
                report(&output)
            );
        }
        if ready(writer.pid()) {
            return;
        }
        assert!(Instant::now() < deadline, "{step}: 60 s deadline passed");
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn locked(path: &Path, create_new: bool) -> File {
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .create_new(create_new)
        .truncate(false)
        .open(path)
        .unwrap();
    file.try_lock().unwrap();
    file
}

// The POST is for a-2: it meets the newcomer's row of the same document (contract pdl: 409, nothing
// written) or of another one (303, both rows).
#[test]
fn queued_post_on_an_orphaned_lock_inode_waits_for_the_newcomer() {
    for (docid, status) in [("a-2", "409"), ("a-10", "303")] {
        schedule(docid, status);
    }
}

fn schedule(docid: &str, status: &str) {
    let case = root().join(CASE);
    let scratch = Scratch(root().join(format!(
        "rust/target/ui-lock/{}-{docid}",
        std::process::id()
    )));
    let _ = fs::remove_dir_all(&scratch.0);
    let tree = scratch.0.join("tree");
    copy_tree(&case.join("tree"), &tree);
    let audit = tree.join("guidelines/alpha/audit");
    let ledger = audit.join("adjudication.tsv");
    let lock_path = audit.join(".adjudication.lock");
    let before = fs::read_to_string(&ledger).unwrap();
    // The newcomer's decision: the document's own row again, later the same year, right after it.
    let old = before
        .lines()
        .find(|l| l.starts_with(&format!("{docid}\t")))
        .unwrap();
    let row = old
        .replace("\t2026-01-0", "\t2026-02-0")
        .replace("\told", "\tnewcomer");
    assert_ne!(row, old);
    let after = before.replace(&format!("{old}\n"), &format!("{old}\n{row}\n"));
    let fixture_files = names(&audit);

    // S1: the initial holder locks the lock path (ino1).
    let first = locked(&lock_path, false);
    let ino1 = first.metadata().unwrap().ino();
    // S2: writer A queues on ino1.
    let program = std::env::var_os("CKC_UI_TEST_BIN")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_BIN_EXE_ckc")));
    let mut writer = Writer::start(
        Command::new(program)
            .arg("ui")
            .args(post_args(&case, &tree))
            .current_dir(&scratch.0)
            .env("GIT_OPTIONAL_LOCKS", "0")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_SYSTEM", "/dev/null")
            .env("TMPDIR", &scratch.0),
        &scratch.0,
    );
    wait_for("S2 A queued on ino1", &mut writer, |pid| {
        waits_on(pid, ino1)
    });
    // S3: the holder unlinks the path; S4: a newcomer locks a fresh file there (ino2).
    fs::remove_file(&lock_path).unwrap();
    let newcomer = locked(&lock_path, true);
    let ino2 = newcomer.metadata().unwrap().ino();
    assert_ne!(ino1, ino2, "S4: fresh inode");
    // S5: the holder releases ino1; S6: A must queue on ino2, never enter CAS.
    first.unlock().unwrap();
    drop(first);
    wait_for("S6 A queued on ino2", &mut writer, |pid| {
        waits_on(pid, ino2)
    });
    // S7: the newcomer commits its row, then releases in unlink-before-unlock order.
    fs::write(&ledger, &after).unwrap();
    fs::remove_file(&lock_path).unwrap();
    newcomer.unlock().unwrap();
    drop(newcomer);
    // S8: A reacquires, judges by the newcomer's ledger.
    let deadline = Instant::now() + Duration::from_secs(60);
    let output = loop {
        if let Some(output) = writer.exited() {
            break output;
        }
        assert!(Instant::now() < deadline, "S8 A exit: 60 s deadline passed");
        std::thread::sleep(Duration::from_millis(5));
    };
    assert_eq!(output.status.code(), Some(0), "S8: {}", report(&output));
    assert!(output.stderr.is_empty(), "S8: {}", report(&output));
    assert!(
        output
            .stdout
            .starts_with(format!("HTTP {status}\n").as_bytes()),
        "S8: {}",
        report(&output)
    );
    let now = fs::read_to_string(&ledger).unwrap();
    if status == "409" {
        assert_eq!(now, after, "S8: ledger = the newcomer's");
    } else {
        let kept: String = now
            .split_inclusive('\n')
            .filter(|l| !l.contains("\tnew-b\t"))
            .collect();
        assert_eq!(kept, after, "S8: every row of the newcomer's ledger");
        assert_eq!(
            now.lines().count(),
            after.lines().count() + 1,
            "S8: + A's row"
        );
    }
    assert_eq!(
        names(&audit),
        fixture_files,
        "S8: audit dir = fixture files"
    );
}
