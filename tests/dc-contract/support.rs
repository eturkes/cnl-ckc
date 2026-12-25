use super::base::{ULEX, quote};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, Weak};

pub fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}
pub fn program() -> PathBuf {
    std::env::var_os("CKC_DC_TEST_BIN")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_BIN_EXE_ckc")))
}
pub fn sha(bytes: impl AsRef<[u8]>) -> String {
    Sha256::digest(bytes.as_ref())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
pub fn write(path: impl AsRef<Path>, bytes: impl AsRef<[u8]>) {
    fs::create_dir_all(path.as_ref().parent().unwrap()).unwrap();
    fs::write(path, bytes).unwrap();
}
pub fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for e in fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        assert!(!e.file_type().unwrap().is_symlink());
        if e.file_type().unwrap().is_dir() {
            copy_tree(&e.path(), &to.join(e.file_name()));
        } else {
            fs::copy(e.path(), to.join(e.file_name())).unwrap();
        }
    }
}
static NEXT: AtomicUsize = AtomicUsize::new(0);
pub struct Scratch(pub PathBuf);
impl Scratch {
    pub fn new(label: &str) -> Self {
        let p = root().join(format!(
            "rust/target/dc-contract/{label}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        assert!(!p.exists(), "scratch collision: {}", p.display());
        fs::create_dir_all(&p).unwrap();
        Self(p)
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run {
    pub rc: i32,
    pub stdout: String,
    pub stderr: String,
}
impl Run {
    pub fn ok(text: impl Into<String>) -> Self {
        Self {
            rc: 0,
            stdout: text.into(),
            stderr: String::new(),
        }
    }
    pub fn err(text: impl Into<String>) -> Self {
        Self {
            rc: 1,
            stdout: String::new(),
            stderr: text.into(),
        }
    }
    pub fn success(&self) -> bool {
        self.rc == 0 && self.stderr.is_empty()
    }
    pub fn require_ok(&self, label: &str) {
        assert!(self.success(), "{label}: {}", self.describe());
    }
    pub fn describe(&self) -> String {
        format!(
            "rc={} stdout={:?} stderr={:?}",
            self.rc,
            self.stdout.chars().take(600).collect::<String>(),
            self.stderr.chars().take(600).collect::<String>()
        )
    }
}
pub fn command_env(
    bin: &Path,
    cwd: &Path,
    args: &[&str],
    input: &str,
    env: &[(&str, &Path)],
) -> Run {
    fs::create_dir_all(cwd).unwrap();
    let mut child = Command::new("timeout")
        .args(["--kill-after=2", "40"])
        .arg(bin)
        .args(args)
        .current_dir(cwd)
        .env("LC_ALL", "C.UTF-8")
        .env("LANG", "C.UTF-8")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .env("GIT_CEILING_DIRECTORIES", cwd)
        .env("GIT_OPTIONAL_LOCKS", "0")
        .env("TMPDIR", cwd)
        .env("CKC_JOBS", "4")
        .envs(env.iter().copied())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
    let out = child.wait_with_output().unwrap();
    Run {
        rc: out.status.code().unwrap_or(-1),
        stdout: String::from_utf8(out.stdout).unwrap(),
        stderr: String::from_utf8(out.stderr).unwrap(),
    }
}
pub fn command(bin: &Path, cwd: &Path, args: &[&str], input: &str) -> Run {
    command_env(bin, cwd, args, input, &[])
}
pub fn native(cwd: &Path, args: &[&str]) -> Run {
    command(&program(), cwd, args, "")
}
#[derive(Default)]
pub struct Checks {
    count: usize,
    failures: Vec<String>,
}
impl Checks {
    pub fn require(&mut self, yes: bool, detail: impl Into<String>) {
        self.count += 1;
        if !yes {
            self.failures.push(detail.into());
        }
    }
    pub fn equal(&mut self, got: &str, want: &str, label: &str) {
        let at = got
            .lines()
            .zip(want.lines())
            .position(|(a, b)| a != b)
            .unwrap_or_else(|| got.lines().count().min(want.lines().count()));
        self.require(
            got == want,
            format!(
                "{label}: line {} got {:?}; want {:?}; bytes {}/{}",
                at + 1,
                got.lines().nth(at),
                want.lines().nth(at),
                got.len(),
                want.len()
            ),
        );
    }
    pub fn output(&mut self, got: &Run, want: &Run, label: &str) {
        if got.rc == want.rc && got.stderr == want.stderr {
            self.equal(&got.stdout, &want.stdout, label);
        } else {
            self.require(
                false,
                format!("{label}: got {}; want {}", got.describe(), want.describe()),
            );
        }
    }
    pub fn finish(self, label: &str) {
        println!(
            "DC {label}: {} checks; {} failures",
            self.count,
            self.failures.len()
        );
        assert!(
            self.failures.is_empty(),
            "DC {label}:\n{}",
            self.failures.join("\n")
        );
    }
}

pub struct Compiler {
    pub stage: PathBuf,
    _work: Scratch,
}
pub fn compiler() -> Arc<Compiler> {
    static STAGE: Mutex<Weak<Compiler>> = Mutex::new(Weak::new());
    let mut weak = STAGE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(live) = weak.upgrade() {
        return live;
    }
    let made = Arc::new({
        let work = Scratch::new("stage");
        let stage = work.0.join("ape");
        let ver = command(Path::new("swipl"), &work.0, &["--version"], "");
        ver.require_ok("SWI pin");
        assert!(ver.stdout.contains("version 11.0.4 "));
        copy_tree(&root().join("vendor/ape"), &stage);
        fs::copy(
            root().join("vendor/clex/clex_lexicon.pl"),
            stage.join("prolog/lexicon/clex_lexicon.pl"),
        )
        .unwrap();
        let goal = format!(
            "working_directory(_,{}),[fit_to_plp],halt.",
            quote(stage.join("prolog/parser").to_str().unwrap())
        );
        let fit = command(
            Path::new("swipl"),
            &work.0,
            &[
                "-O", "-f", "none", "-F", "none", "-g", &goal, "-t", "halt(9)",
            ],
            "",
        );
        assert_eq!(fit.rc, 0, "APE setup: {}", fit.describe());
        let goal = format!(
            "style_check(-discontiguous),qcompile({}),halt.",
            quote(
                stage
                    .join("prolog/lexicon/clex_lexicon.pl")
                    .to_str()
                    .unwrap()
            )
        );
        command(
            Path::new("swipl"),
            &work.0,
            &[
                "-q", "-f", "none", "-F", "none", "-g", &goal, "-t", "halt(9)",
            ],
            "",
        )
        .require_ok("Clex setup");
        Compiler { _work: work, stage }
    });
    *weak = Arc::downgrade(&made);
    made
}
impl Compiler {
    pub fn run(&self, cwd: &Path, id: &str, mode: &str, ace: &str, table: &str) -> Run {
        write(cwd.join("lexicon.ulex"), ULEX);
        write(cwd.join("vocabulary.tsv"), table);
        let script = self.stage.join("prolog/ace_to_pl.pl");
        let mut args = vec![
            "-q",
            "-f",
            "none",
            "-F",
            "none",
            "-s",
            script.to_str().unwrap(),
            "-g",
            "main",
            "-t",
            "halt(9)",
            "--",
            self.stage.to_str().unwrap(),
            id,
            "vocabulary.tsv",
            "lexicon.ulex",
        ];
        if mode == "proof" {
            args.push("proof");
        }
        command(Path::new("swipl"), cwd, &args, ace)
    }
    pub fn dump(&self, cwd: &Path, ace: &str) -> Run {
        write(cwd.join("lexicon.ulex"), ULEX);
        let driver = root().join("rust/ckc/prolog/drs_dump.pl");
        command(
            Path::new("swipl"),
            cwd,
            &[
                "-q",
                "-f",
                "none",
                "-F",
                "none",
                "-s",
                driver.to_str().unwrap(),
                "-g",
                "main",
                "-t",
                "halt(9)",
                "--",
                self.stage.to_str().unwrap(),
                "lexicon.ulex",
            ],
            ace,
        )
    }
}
pub fn certify_one(cwd: &Path, id: &str, ace: &str, dump: &str, pl: &str, table: &str) -> Run {
    write(cwd.join("source.ace"), ace);
    write(cwd.join("source.dump"), dump);
    write(cwd.join("input.pl"), pl);
    write(cwd.join("lexicon.ulex"), ULEX);
    write(cwd.join("vocabulary.tsv"), table);
    native(
        cwd,
        &[
            "certify-one",
            "doc",
            id,
            "source.ace",
            "lexicon.ulex",
            "source.dump",
            "input.pl",
            "vocabulary.tsv",
        ],
    )
}
pub fn install_root(cwd: &Path, id: &str, ace: &str, pl: Option<&str>, table: &str) {
    fs::create_dir_all(cwd.join("rust/ckc")).unwrap();
    std::os::unix::fs::symlink(root().join("vendor"), cwd.join("vendor")).unwrap();
    std::os::unix::fs::symlink(root().join("rust/ckc/prolog"), cwd.join("rust/ckc/prolog"))
        .unwrap();
    write(cwd.join(format!("guidelines/fx/ace/{id}.ace")), ace);
    write(cwd.join("guidelines/fx/lexicon.ulex"), ULEX);
    write(cwd.join("guidelines/fx/vocabulary.tsv"), table);
    fs::create_dir_all(cwd.join("guidelines/fx/queries")).unwrap();
    if let Some(pl) = pl {
        write(cwd.join(format!("guidelines/fx/pl/{id}.pl")), pl);
    }
}
