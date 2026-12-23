use crate::{
    checker::{self, Files, Outcome},
    mask, reference as r,
};
use std::{
    fs,
    path::PathBuf,
    process::{Command, Output},
    sync::atomic::{AtomicUsize, Ordering},
};

pub fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

pub fn raw(id: &str, body: &str) -> Vec<u8> {
    let lines = body
        .lines()
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.starts_with('%'))
        .collect::<Vec<_>>();
    r::raw_document(id, &lines)
}

pub fn plant(name: &str) -> Vec<u8> {
    let id = name.to_ascii_lowercase().replace('-', "");
    raw(
        &id,
        &fs::read_to_string(root().join(format!("tests/wf-gate/{name}.pl.in"))).unwrap(),
    )
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Row {
    Green,
    Proof(String),
    Document(usize),
    Load(String),
}

pub fn proof(detail: &str) -> Row {
    Row::Proof(format!("ace_to_pl_error(proof,{detail}).\n"))
}

pub fn grade(allowed: &[Row], got: &Row) -> Result<(), String> {
    if allowed.contains(got) {
        Ok(())
    } else {
        Err(format!("got {got:?}; expected one of {allowed:?}"))
    }
}

// Same comparator, every case, against the opposite constant gate before the real verdict.
pub fn check(allowed: &[Row], got: &Row) -> Result<(), String> {
    assert!(!allowed.is_empty());
    let wrong = if allowed.contains(&Row::Green) {
        proof("negative_cycle([edge(clause(elsewhere,2),naf(0,0),clause(elsewhere,2),neg)])")
    } else {
        Row::Green
    };
    assert!(
        grade(allowed, &wrong).is_err(),
        "constant gate survived: {wrong:?}"
    );
    grade(allowed, got)
}

pub fn observed(error: Option<Outcome>) -> Row {
    match error {
        None => Row::Green,
        Some(Outcome::Document(i)) => Row::Document(i),
        Some(Outcome::Refused(1, out, err)) if out.is_empty() => {
            Row::Proof(String::from_utf8(err).unwrap())
        }
        other => panic!("unexpected load outcome {other:?}"),
    }
}

pub fn library(docs: &Files) -> Row {
    mask::sanity();
    observed(checker::open(docs).err())
}

pub struct Manifest(PathBuf);
impl Manifest {
    pub fn new(docs: &[Vec<u8>]) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let home = root().join("rust/target/wf-gate");
        fs::create_dir_all(&home).unwrap();
        let dir = home.join(format!(
            "{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&dir).unwrap();
        let mut rows = String::new();
        fs::write(dir.join("payload"), b"").unwrap();
        for (i, data) in docs.iter().enumerate() {
            fs::write(dir.join(format!("doc{i}")), data).unwrap();
            rows.push_str(&format!("doc{i}\tpayload\n"));
        }
        fs::write(dir.join("manifest"), rows).unwrap();
        Self(dir)
    }

    pub fn set(&self, bytes: &str) {
        fs::write(self.0.join("manifest"), bytes).unwrap();
    }

    fn run(&self, args: &[&str]) -> Output {
        let bin = std::env::var_os("CKC_WF_GATE_TEST_BIN")
            .unwrap_or_else(|| env!("CARGO_BIN_EXE_ckc").into());
        Command::new(bin)
            .args(["v1", "recursion-check"])
            .args(args)
            .current_dir(&self.0)
            .output()
            .unwrap()
    }

    // Compare the retained command's usage line with the missing-argument
    // form: a surplus argument must win over every error in the manifest.
    pub fn usage_before_load(&self) {
        let missing = self.run(&[]);
        let extra = self.run(&["manifest", "surplus"]);
        for out in [&missing, &extra] {
            assert_eq!(out.status.code(), Some(2), "{out:?}");
            assert!(out.stdout.is_empty());
            assert!(
                String::from_utf8_lossy(&out.stderr).contains("recursion-check"),
                "{out:?}"
            );
        }
        assert_eq!(missing.stderr, extra.stderr);
    }

    pub fn cli(&self, docs: &[Vec<u8>], repeat: bool) -> Row {
        mask::sanity();
        let out = self.run(&["manifest"]);
        let first = |o: &Output| {
            o.stderr
                .split_inclusive(|&b| b == b'\n')
                .next()
                .unwrap_or_default()
                .to_vec()
        };
        if repeat {
            let other = self.run(&["manifest"]);
            assert_eq!(out.status.code(), other.status.code());
            assert_eq!(out.stdout, other.stdout);
            assert_eq!(first(&out), first(&other));
        }
        let line = String::from_utf8(first(&out)).unwrap();
        if out.status.success() {
            let rules = docs
                .iter()
                .flat_map(|d| std::str::from_utf8(d).unwrap().lines())
                .filter(|s| s.starts_with("guideline_") && s.contains(" :- "))
                .count();
            let meter = format!(
                "ace_to_pl recursion ok {} documents {rules} rule clauses\n",
                docs.len()
            );
            assert_eq!(out.stdout, meter.as_bytes());
            assert!(out.stderr.is_empty(), "{out:?}");
            Row::Green
        } else {
            assert!(out.stdout.is_empty(), "{out:?}");
            assert!(line.ends_with(".\n"), "{out:?}");
            match out.status.code() {
                Some(1) if line.starts_with("ace_to_pl_error(proof,") => Row::Proof(line),
                Some(2) if line.starts_with("ace_to_pl_error(check_load,") => Row::Load(line),
                _ => panic!("unexpected CLI outcome {out:?}"),
            }
        }
    }
}
impl Drop for Manifest {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

pub fn both(docs: &Files, allowed: &[Row]) -> Result<(), String> {
    let cmd = Manifest::new(docs).cli(docs, true);
    let lib = library(docs);
    assert!(
        !matches!(&cmd,Row::Proof(line) if line.contains("left_recursive(")),
        "unexpected left-recursion interception: {cmd:?}"
    );
    let cli_check = check(allowed, &cmd);
    let lib_check = check(allowed, &lib);
    lib_check
        .and(cli_check)
        .and_then(|_| grade(std::slice::from_ref(&lib), &cmd))
        .map_err(|msg| format!("library={lib:?}; recursion-check={cmd:?}; {msg}"))
}

// Retain the whole census even against a seed that never refuses cycles.
#[derive(Default)]
pub struct Census {
    pub count: usize,
    errors: usize,
    first: Option<String>,
}
impl Census {
    pub fn add(&mut self, id: impl std::fmt::Display, result: Result<(), String>) {
        self.count += 1;
        if let Err(e) = result {
            self.errors += 1;
            self.first.get_or_insert_with(|| format!("{id}: {e}"));
        }
    }
    pub fn done(self) {
        assert!(self.count > 0);
        assert_eq!(
            self.errors, 0,
            "{} of {} mismatches, first: {:?}",
            self.errors, self.count, self.first
        );
    }
}
