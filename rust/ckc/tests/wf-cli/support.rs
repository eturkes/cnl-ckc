use super::{
    EAsk,
    checker::{self, Files, Outcome},
    reference,
};
use ckc_kernel::{ESrc, contract};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    fs,
    io::Read,
    os::unix::{
        fs::PermissionsExt,
        process::{CommandExt, ExitStatusExt},
    },
    path::{Path, PathBuf},
    process::{Child, Command, Output, Stdio},
    sync::atomic::{AtomicUsize, Ordering},
    thread,
    time::{Duration, Instant},
};

pub const DEADLINE_S: u64 = 1_800;
pub const STACK: &str = "--stack-limit=8g";
pub const TABLES: &str = "--table-space=12g";
pub const LIST_CAP: u64 = 1_073_741_824;
pub const PIPE_CAP: usize = 65_536;
pub const KNOB: &str = "CKC_MODEL_DEADLINE_S";
pub const MODEL: &[&str] = &["model", "manifest"];
pub const CHECK: &[&str] = &["model-check", "manifest", "list"];
pub const ASK: &[&str] = &["model", "manifest", "question"];
pub const GOOD: &str = "guideline_event(actual,a,see)";
pub const VERSION: &str = "guideline_schema_version(2).\n";
pub const COPY: &str = "output.write_bytes((base / 'list').read_bytes())";

pub fn record(id: &str) -> String {
    format!(
        "guideline_document({id},ace_sha256('{}'),ulex(none),vocabulary(none)).\n",
        "0".repeat(64)
    )
}
pub fn tiny() -> (Files, Vec<u8>) {
    (
        vec![reference::raw_document("k", &[GOOD])],
        format!("{VERSION}{GOOD}.\n{}", record("k")).into_bytes(),
    )
}
pub fn hash(b: &[u8]) -> String {
    Sha256::digest(b)
        .iter()
        .map(|v| format!("{v:02x}"))
        .collect()
}
pub fn answers(q: &[u8], result: &str) -> Vec<u8> {
    reference::answers(&hash(q), result)
}

// D9 freezes only the first line on failure. On success every stderr byte matters.
#[derive(Clone, PartialEq, Eq)]
pub struct Row(pub i32, pub Vec<u8>, pub String);
impl std::fmt::Debug for Row {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let bytes = &self.1[..self.1.len().min(240)];
        write!(
            f,
            "rc={} stdout={} B {:?} stderr={:?}",
            self.0,
            self.1.len(),
            String::from_utf8_lossy(bytes),
            self.2
        )
    }
}
pub fn ok(out: impl AsRef<[u8]>) -> Row {
    Row(0, out.as_ref().to_vec(), String::new())
}
pub fn meter(rows: usize, n: usize) -> Row {
    ok(format!("ace_to_pl model ok {rows} documents {n} facts\n"))
}
pub fn err(rc: i32, msg: &str) -> Row {
    Row(rc, vec![], format!("{msg}\n"))
}
pub fn load_err(detail: &str) -> Row {
    err(2, &format!("ace_to_pl_error(check_load,{detail})."))
}
pub fn proof(detail: &str) -> Row {
    err(1, &format!("ace_to_pl_error(proof,{detail})."))
}
pub fn limit(k: &str) -> Row {
    err(3, &format!("ace_to_pl_error(indeterminate,resource({k}))."))
}
pub fn producer(k: &str) -> Row {
    err(
        3,
        &format!("ace_to_pl_error(indeterminate,model_producer({k}))."),
    )
}
pub fn observed(o: Output) -> Row {
    let Some(rc) = o.status.code() else {
        panic!("unexpected signal {:?}", o.status.signal())
    };
    let e = if rc == 0 {
        &o.stderr[..]
    } else {
        o.stderr
            .split_inclusive(|b| *b == b'\n')
            .next()
            .unwrap_or_default()
    };
    Row(rc, o.stdout, String::from_utf8(e.to_vec()).unwrap())
}

// The command has no patient suffix. Compare through D3, including custody before load.
pub fn library(docs: &Files, q: Option<&[u8]>, list: &[u8], check: bool) -> Row {
    let ask = if let Some(query) = q {
        let src = ESrc::Bytes(query.to_vec());
        if let Some(o) = contract::wf_custody(&src) {
            return Row(i32::from(o.rc), o.out, String::from_utf8(o.err).unwrap());
        }
        EAsk::Answers(src, hash(query).into_bytes(), list.to_vec())
    } else {
        EAsk::Model(list.to_vec())
    };
    let result = match checker::open(docs) {
        Ok(mut warm) => warm(&vec![], &vec![], &ask),
        Err(o) => o,
    };
    match result {
        Outcome::Verified(n) if check => meter(docs.len(), n),
        Outcome::Verified(_) => ok(list),
        Outcome::Indeterminate(rc, out, e)
        | Outcome::Refused(rc, out, e)
        | Outcome::Query(rc, out, e) => Row(i32::from(rc), out, String::from_utf8(e).unwrap()),
        o => panic!("not a shared row: {o:?}"),
    }
}

pub fn inventory(p: &Path) -> BTreeSet<String> {
    fs::read_dir(p)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect()
}
pub fn until(seconds: u64, mut f: impl FnMut() -> bool) -> bool {
    let start = Instant::now();
    loop {
        if f() {
            return true;
        }
        if start.elapsed() >= Duration::from_secs(seconds) {
            return false;
        }
        thread::sleep(Duration::from_millis(4));
    }
}

// Drain in parallel, including stderr, but never wait forever on a surviving writer.
pub struct Running(pub Child);
impl Running {
    pub fn start(cmd: &mut Command) -> Self {
        Self(cmd.spawn().unwrap())
    }
    pub fn finish(mut self, seconds: u64) -> Output {
        fn reader(p: Option<impl Read + Send + 'static>) -> thread::JoinHandle<Vec<u8>> {
            thread::spawn(move || {
                let mut b = vec![];
                if let Some(mut p) = p {
                    p.read_to_end(&mut b).unwrap();
                }
                b
            })
        }
        drop(self.0.stdin.take());
        let out = reader(self.0.stdout.take());
        let err = reader(self.0.stderr.take());
        assert!(
            until(seconds, || self.0.try_wait().unwrap().is_some()),
            "harness timeout: {seconds} s"
        );
        let status = self.0.wait().unwrap();
        assert!(
            until(2, || out.is_finished() && err.is_finished()),
            "surviving writer"
        );
        Output {
            status,
            stdout: out.join().unwrap(),
            stderr: err.join().unwrap(),
        }
    }
}
impl Drop for Running {
    fn drop(&mut self) {
        if matches!(self.0.try_wait(), Ok(None)) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
}

pub fn binary() -> PathBuf {
    std::env::var_os("CKC_WF_CLI_BIN")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_BIN_EXE_ckc")))
}
pub struct Case(pub PathBuf);
impl Case {
    pub fn new(docs: &[Vec<u8>]) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/wf-cli");
        fs::create_dir_all(&root).unwrap();
        let base = root.canonicalize().unwrap().join(format!(
            "{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&base).unwrap();
        let case = Self(base);
        for d in ["tmp", "log", "empty"] {
            fs::create_dir(case.path(d)).unwrap();
        }
        case.put("list", b"");
        case.put("payload", b"not a Prolog stream\n");
        let mut rows = String::new();
        for (i, doc) in docs.iter().enumerate() {
            case.put(&format!("doc{i}"), doc);
            rows.push_str(&format!("doc{i}\tpayload\n"));
        }
        case.put("manifest", rows);
        case
    }
    pub fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
    pub fn put(&self, name: &str, bytes: impl AsRef<[u8]>) -> PathBuf {
        let p = self.path(name);
        fs::write(&p, bytes).unwrap();
        p
    }
    pub fn script(&self, probe: &str, action: &str) -> PathBuf {
        let src = fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/wf-cli/standin.py.in"),
        )
        .unwrap();
        let p = self.put(
            "fake",
            src.replace("# PROBE", &probe.replace('\n', "\n    "))
                .replace("# ACTION", action),
        );
        fs::set_permissions(&p, fs::Permissions::from_mode(0o700)).unwrap();
        p
    }
    pub fn command(&self, args: &[&str]) -> Command {
        self.wrap(args, "")
    }
    pub fn wrap(&self, args: &[&str], shell: &str) -> Command {
        let mut cmd = if shell.is_empty() {
            Command::new(binary())
        } else {
            let mut c = Command::new("/bin/bash");
            c.args(["-c", &format!("set -e; {shell}; exec \"$@\""), "wf-cli"])
                .arg(binary());
            c
        };
        cmd.arg("v1")
            .args(args)
            .current_dir(&self.0)
            .process_group(0)
            .env_remove(KNOB)
            .env_remove("SWIPL")
            .env("LC_ALL", "C.UTF-8")
            .env("TMPDIR", self.path("tmp"))
            .env("WF_ROOT", &self.0)
            .env("WF_PIPE", PIPE_CAP.to_string())
            .env("WF_LIST", LIST_CAP.to_string())
            .stdin(fs::File::open(self.path("payload")).unwrap())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        cmd
    }
    pub fn fake(&self, args: &[&str], action: &str) -> Command {
        let mut cmd = self.command(args);
        cmd.env("SWIPL", self.script("", action));
        cmd
    }
    pub fn clean(&self) {
        assert_eq!(
            inventory(&self.path("tmp")),
            BTreeSet::new(),
            "scratch survived"
        );
    }
    pub fn log(&self, label: &str) -> PathBuf {
        self.path("log").join(label)
    }
    pub fn reset(&self) {
        for name in inventory(&self.path("log")) {
            fs::remove_file(self.log(&name)).unwrap();
        }
    }
    #[track_caller]
    pub fn run(&self, cmd: &mut Command) -> Row {
        self.reset();
        let old = inventory(&self.0);
        let o = Running::start(cmd).finish(40);
        assert_eq!(inventory(&self.0), old, "changed cwd entries");
        self.clean();
        observed(o)
    }
    #[track_caller]
    pub fn twice(&self, cmd: &mut Command, want: &Row) -> Row {
        let a = self.run(cmd);
        let b = self.run(cmd);
        assert_eq!(a, b, "P10: {cmd:?}");
        assert_eq!(&a, want, "{cmd:?}");
        a
    }
}
impl Drop for Case {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
