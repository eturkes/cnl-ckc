// Private fixture, CLI, loopback and flock drivers. The ledger oracle stays in the suite.
use std::fs::{self, File};
use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::os::unix::fs::{DirBuilderExt, MetadataExt};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

const TIMEOUT: Duration = Duration::from_secs(20);
const HOST: &str = "127.0.0.1";
const TOKEN: &str = "fixture";
pub const NOW: &str = "2024-02-29T12:34:56Z";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

fn copy(src: &Path, dst: &Path) {
    fs::create_dir_all(dst).unwrap();
    for entry in fs::read_dir(src).unwrap() {
        let e = entry.unwrap();
        let dest = dst.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            copy(&e.path(), &dest);
        } else {
            fs::copy(e.path(), dest).unwrap();
        }
    }
}

fn poll<T>(label: &str, mut ready: impl FnMut() -> Option<T>) -> T {
    let until = Instant::now() + TIMEOUT;
    loop {
        if let Some(value) = ready() {
            return value;
        }
        assert!(Instant::now() < until, "timeout: {label}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

pub struct Case {
    home: PathBuf,
    tree: PathBuf,
    pub audit: PathBuf,
    pub head: String,
}

impl Drop for Case {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.home).unwrap();
    }
}

pub fn route(doc: &str) -> String {
    format!("/g/alpha/doc/{doc}.html")
}

impl Case {
    pub fn new(fixture: &str) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let home = root().join(format!(
            "rust/target/pdl-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::DirBuilder::new().mode(0o700).create(&home).unwrap();
        let tree = home.join("tree");
        let audit = tree.join("guidelines/alpha/audit");
        let case = Self {
            home,
            tree,
            audit,
            head: String::new(),
        };
        copy(&root().join(format!("tests/ui/{fixture}/tree")), &case.tree);
        case
    }

    pub fn committed() -> Self {
        let mut case = Self::new("green/basic");
        case.git(&["init", "-q", "-b", "main"]);
        case.git(&["add", "guidelines"]);
        case.git(&["commit", "-qm", "fixture"]);
        case.head = case.git(&["rev-parse", "HEAD"]);
        case
    }

    pub fn git(&self, args: &[&str]) -> String {
        let out = Command::new("git")
            .current_dir(&self.tree)
            .args(args)
            .envs([
                ("GIT_CONFIG_GLOBAL", "/dev/null"),
                ("GIT_CONFIG_SYSTEM", "/dev/null"),
                ("GIT_DEFAULT_HASH", "sha1"),
                ("GIT_AUTHOR_NAME", "fixture"),
                ("GIT_COMMITTER_NAME", "fixture"),
                ("GIT_AUTHOR_EMAIL", "fixture@localhost"),
                ("GIT_COMMITTER_EMAIL", "fixture@localhost"),
            ])
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap().trim().into()
    }

    pub fn change_subject(&self) {
        copy(
            &root().join("tests/ui/green/git-uncommitted-edit/worktree"),
            &self.tree,
        );
        self.git(&["commit", "-qam", "changed a-2"]);
    }

    pub fn ledger(&self) -> PathBuf {
        self.audit.join("adjudication.tsv")
    }

    pub fn bytes(&self) -> String {
        fs::read_to_string(self.ledger()).unwrap()
    }

    pub fn install(&self, data: &[u8]) {
        let tmp = self.audit.join("holder.tsv");
        fs::write(&tmp, data).unwrap();
        fs::rename(tmp, self.ledger()).unwrap();
    }

    pub fn clean(&self) {
        for e in fs::read_dir(&self.audit).unwrap() {
            let name = e.unwrap().file_name();
            assert!(
                !name.as_encoded_bytes().starts_with(b".adjudication"),
                "left {name:?}"
            );
        }
    }

    fn ui(&self) -> Command {
        let mut cmd = Command::new(
            std::env::var_os("CKC_PDL_TEST_BIN")
                .unwrap_or_else(|| env!("CARGO_BIN_EXE_ckc").into()),
        );
        cmd.arg("ui")
            .current_dir(&self.home)
            .env("TMPDIR", &self.home)
            .env("GIT_CEILING_DIRECTORIES", &self.home)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_SYSTEM", "/dev/null");
        cmd
    }

    pub fn request(&self, method: &str, doc: &str) -> Command {
        let mut cmd = self.ui();
        cmd.args(["request", method, &route(doc)]).arg(&self.tree);
        cmd
    }

    pub fn get(&self, doc: &str) -> String {
        let raw = cli(self.request("GET", doc).args(["--token", TOKEN]));
        expect(&raw, 200);
        raw.split_once("\n\n").unwrap().1.into()
    }

    pub fn post(&self, doc: &str, body: &str) -> Command {
        let mut cmd = self.request("POST", doc);
        cmd.args(["--token", TOKEN, "--body", body, "--now", NOW]);
        cmd
    }

    pub fn queue(&self, doc: &str, body: &str) -> Pending {
        // A refusal page can fill a pipe before the waiter exits.
        let path = self.home.join(format!("{doc}.out"));
        let child = self
            .post(doc, body)
            .stdout(File::create(&path).unwrap())
            .spawn()
            .unwrap();
        Pending::Process(Running(child), path)
    }

    pub fn hold(&self) -> Held {
        let path = self.audit.join(".adjudication.lock");
        let file = File::create_new(&path).unwrap();
        file.try_lock().unwrap();
        Held { path, file }
    }
}

pub fn cli(cmd: &mut Command) -> String {
    let out = cmd.output().unwrap();
    assert!(
        out.status.success() && out.stderr.is_empty(),
        "{:?}: {}",
        out.status,
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

#[track_caller]
pub fn expect(raw: &str, status: u16) {
    let got: u16 = raw
        .split_ascii_whitespace()
        .nth(1)
        .unwrap()
        .parse()
        .unwrap();
    assert_eq!(
        got,
        status,
        "{}",
        raw.lines()
            .find(|l| l.starts_with("<!-- ui:"))
            .unwrap_or("no refusal detail")
    );
}

pub struct Held {
    path: PathBuf,
    file: File,
}
impl Held {
    pub fn wait(&self, pending: &Pending, count: usize) {
        let inode = self.file.metadata().unwrap().ino().to_string();
        let pid = pending.pid().to_string();
        poll(&format!("{count} waiter(s) pid {pid} on {inode}"), || {
            let locks = fs::read_to_string("/proc/locks").unwrap();
            let n = locks.lines().filter(|line| {
                let fields: Vec<_> = line.split_ascii_whitespace().collect();
                matches!(fields.as_slice(), [_, "->", "FLOCK", "ADVISORY", "WRITE", owner, dev, ..]
                    if *owner == pid && dev.rsplit(':').next() == Some(&inode))
            }).count();
            (n == count).then_some(())
        });
    }

    // Unlink before unlock, as a cooperating holder does. Keeping this descriptor
    // locked delays a chosen waiter until another writer finishes on a new inode.
    pub fn unlink(self) -> File {
        fs::remove_file(self.path).unwrap();
        self.file
    }
}

pub struct Running(Child);
impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

pub enum Pending {
    Process(Running, PathBuf),
    Connection(u32, TcpStream),
}
impl Pending {
    fn pid(&self) -> u32 {
        match self {
            Self::Process(p, _) => p.0.id(),
            Self::Connection(pid, _) => *pid,
        }
    }
    pub fn receive(self) -> String {
        match self {
            Self::Process(mut p, path) => {
                let status = poll("request exit", || p.0.try_wait().unwrap());
                assert!(status.success(), "{status}");
                fs::read_to_string(path).unwrap()
            }
            Self::Connection(_, mut s) => {
                let mut raw = String::new();
                s.read_to_string(&mut raw).unwrap();
                raw
            }
        }
    }
}

pub struct Server {
    child: Running,
    port: u16,
    cookie: String,
}
impl Server {
    pub fn start(case: &Case) -> Self {
        let port = TcpListener::bind((HOST, 0))
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let stdout = case.home.join("serve.out");
        let mut child = Running(
            case.ui()
                .args(["serve", &port.to_string()])
                .arg(&case.tree)
                .env("XDG_RUNTIME_DIR", &case.home)
                .env_remove("BROWSER")
                .env_remove("DISPLAY")
                .env_remove("WAYLAND_DISPLAY")
                .env_remove("WSL_DISTRO_NAME")
                .stdin(Stdio::null())
                .stdout(File::create(&stdout).unwrap())
                .spawn()
                .unwrap(),
        );
        let prefix = format!("ui: no browser opened. Open this address: http://{HOST}:{port}");
        let path: String = poll("sign-in address", || {
            assert!(child.0.try_wait().unwrap().is_none(), "server exited");
            let log = fs::read_to_string(&stdout).unwrap();
            let path = log.lines().find_map(|s| s.strip_prefix(&prefix))?;
            (path.strip_prefix("/session/")?.len() == 64).then(|| path.into())
        });
        let mut server = Self {
            child,
            port,
            cookie: String::new(),
        };
        let raw = server.send(&path, "").receive();
        expect(&raw, 303);
        server.cookie = raw
            .lines()
            .find_map(|s| s.strip_prefix("Set-Cookie: "))
            .unwrap()
            .split_once(';')
            .unwrap()
            .0
            .into();
        server
    }

    fn send(&self, path: &str, body: &str) -> Pending {
        let port = self.port;
        let mut s = TcpStream::connect((HOST, port)).unwrap();
        s.set_read_timeout(Some(TIMEOUT)).unwrap();
        s.set_write_timeout(Some(TIMEOUT)).unwrap();
        let method = if body.is_empty() { "GET" } else { "POST" };
        write!(s,"{method} {path} HTTP/1.1\r\nHost: {HOST}:{port}\r\nCookie: {}\r\nConnection: close\r\nOrigin: http://{HOST}:{port}\r\nContent-Type: application/x-www-form-urlencoded\r\nContent-Length: {}\r\n\r\n{body}",self.cookie,body.len()).unwrap();
        s.shutdown(Shutdown::Write).unwrap();
        Pending::Connection(self.child.0.id(), s)
    }

    pub fn get(&self, doc: &str) -> String {
        let raw = self.send(&route(doc), "").receive();
        expect(&raw, 200);
        raw.split_once("\r\n\r\n").unwrap().1.into()
    }
    pub fn post(&self, doc: &str, body: &str) -> Pending {
        self.send(&route(doc), body)
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.0.kill();
        let _ = self.child.0.wait();
        if !std::thread::panicking() {
            assert!(
                TcpStream::connect((HOST, self.port)).is_err(),
                "listener remained after shutdown"
            );
        }
    }
}
