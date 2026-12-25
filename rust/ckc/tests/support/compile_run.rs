// The harness of `s1_compiler` + `s2_compiler`: one staged compiler, its runs observed whole, a count of
// every assertion.
use super::copy_tree::copy_tree;
use super::{fixture, root};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const GIT_ENV: [(&str, &str); 2] = [
    ("GIT_CONFIG_GLOBAL", "/dev/null"),
    ("GIT_CONFIG_SYSTEM", "/dev/null"),
];

pub fn sha(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

pub fn write(path: &Path, bytes: impl AsRef<[u8]>) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, bytes).unwrap();
}

#[derive(Debug)]
pub struct Observed {
    pub rc: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

impl From<Output> for Observed {
    fn from(out: Output) -> Self {
        Self {
            rc: out.status.code(),
            stdout: String::from_utf8(out.stdout).unwrap(),
            stderr: String::from_utf8(out.stderr).unwrap(),
        }
    }
}

impl Observed {
    pub fn ok(&self) -> bool {
        self.rc == Some(0) && self.stderr.is_empty()
    }
    pub fn violation(&self) -> &str {
        if self.stderr.is_empty() {
            self.stdout.lines().last().unwrap_or("")
        } else {
            self.stderr.trim_end_matches('\n')
        }
    }
    pub fn describe(&self) -> String {
        format!("rc={:?}, diagnostic={:?}", self.rc, self.violation())
    }
    pub fn reject(&self, class: &str, detail: Option<&str>) -> bool {
        let rc = if matches!(class, "unsupported" | "proof") {
            1
        } else {
            2
        };
        self.rc == Some(rc)
            && self.stdout.is_empty()
            && self.stderr.lines().count() == 1
            && self
                .stderr
                .starts_with(&format!("ace_to_pl_error({class},"))
            && self.stderr.ends_with(").\n")
            && detail.is_none_or(|d| self.stderr == format!("ace_to_pl_error({class},{d}).\n"))
    }
}

pub fn command(bin: &Path, cwd: &Path, args: &[String], input: &[u8]) -> Observed {
    let mut child = Command::new("timeout")
        .args(["--kill-after=2", "60"])
        .arg(bin)
        .args(args)
        .current_dir(cwd)
        .envs(GIT_ENV)
        .env("LC_ALL", "C.UTF-8")
        .env("GIT_CEILING_DIRECTORIES", cwd)
        .env("TMPDIR", cwd)
        .env("CKC_JOBS", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input).unwrap();
    child.wait_with_output().unwrap().into()
}

pub fn git(cwd: &Path, args: &[&str]) -> String {
    let out = command(
        Path::new("git"),
        cwd,
        &args.iter().map(|s| (*s).into()).collect::<Vec<_>>(),
        b"",
    );
    assert_eq!(out.rc, Some(0), "git {args:?}: {}", out.describe());
    out.stdout
}

pub struct Compiler {
    pub stage: PathBuf,
}

impl Compiler {
    pub fn new(scratch: &Path) -> Self {
        let version = command(Path::new("swipl"), scratch, &["--version".into()], b"");
        assert!(
            version.ok() && version.stdout.contains("version 11.0.4 "),
            "SWI pin: {}",
            version.describe()
        );
        let stage = scratch.join("ape");
        copy_tree(&root().join("vendor/ape"), &stage);
        fs::copy(
            root().join("vendor/clex/clex_lexicon.pl"),
            stage.join("prolog/lexicon/clex_lexicon.pl"),
        )
        .unwrap();
        let parser = stage
            .join("prolog/parser")
            .to_str()
            .unwrap()
            .replace('\\', "\\\\")
            .replace('\'', "\\'");
        let out = command(
            Path::new("swipl"),
            scratch,
            &[
                "-O".into(),
                "-f".into(),
                "none".into(),
                "-F".into(),
                "none".into(),
                "-g".into(),
                format!("working_directory(_, '{parser}'), [fit_to_plp], halt."),
                "-t".into(),
                "halt(9)".into(),
            ],
            b"",
        );
        assert_eq!(out.rc, Some(0), "compiler stage: {}", out.describe());
        Self { stage }
    }
    pub fn compile(
        &self,
        cwd: &Path,
        id: &str,
        mode: &str,
        ace: &str,
        table: Option<&str>,
    ) -> Observed {
        fs::create_dir_all(cwd).unwrap();
        let table_arg = table.map_or_else(
            || "-".into(),
            |t| {
                let p = cwd.join("vocabulary.tsv");
                write(&p, t);
                p.to_str().unwrap().to_string()
            },
        );
        let mut args: Vec<String> = ["-q", "-f", "none", "-F", "none", "-s"]
            .iter()
            .map(|s| (*s).into())
            .collect();
        args.push(
            self.stage
                .join("prolog/ace_to_pl.pl")
                .to_str()
                .unwrap()
                .into(),
        );
        args.extend(
            ["-g", "main", "-t", "halt(9)", "--"]
                .iter()
                .map(|s| (*s).into()),
        );
        if mode == "query" {
            args.push("question".into());
        }
        args.extend([
            self.stage.to_str().unwrap().into(),
            id.into(),
            table_arg,
            fixture().join("lexicon.ulex").to_str().unwrap().into(),
        ]);
        if mode == "proof" {
            args.push("proof".into());
        }
        command(Path::new("swipl"), cwd, &args, ace.as_bytes())
    }
}

pub struct Checks {
    row: &'static str,
    pub count: usize,
    failures: Vec<String>,
}

impl Checks {
    pub fn new(row: &'static str) -> Self {
        Self {
            row,
            count: 0,
            failures: Vec::new(),
        }
    }
    pub fn require(&mut self, ok: bool, detail: impl Into<String>) {
        self.count += 1;
        if !ok {
            self.failures.push(detail.into());
        }
    }
    pub fn finish(self) {
        eprintln!(
            "{}: {} assertions, {} failures",
            self.row,
            self.count,
            self.failures.len()
        );
        assert!(self.count > 0, "{}: no case ran", self.row);
        assert!(
            self.failures.is_empty(),
            "{}: {} of {} assertions fail:\n{}",
            self.row,
            self.failures.len(),
            self.count,
            self.failures.join("\n")
        );
    }
}

pub fn difference(expected: &str, actual: &str) -> String {
    let e: Vec<_> = expected.lines().collect();
    let a: Vec<_> = actual.lines().collect();
    let i = e
        .iter()
        .zip(&a)
        .position(|(e, a)| e != a)
        .unwrap_or(e.len().min(a.len()));
    format!(
        "line {} expected {:?}, got {:?}; bytes {} vs {}",
        i + 1,
        e.get(i),
        a.get(i),
        expected.len(),
        actual.len()
    )
}
