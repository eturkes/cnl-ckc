// Contract aln P3/P4 + Flow: 2 MiB stack vs unlimited, HTTP + marks, full
// align-check models and align writes/refusals vs the align.rs reference.
// CKC_ALN_TEST_BIN selects a prebuilt ckc for red replay.
#[path = "aln-acceptance/differential.rs"]
mod differential;
#[path = "aln-acceptance/oracle.rs"]
mod oracle;
#[path = "support/prop.rs"]
mod prop;

use oracle::{Mode, Plant, Table};
use sha2::{Digest, Sha256};
use std::fmt::Write;
use std::fs::{self, File};
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

const TARGET: &str = "guidelines/probe/align/doc.tsv";
const ACE: &str = "guidelines/probe/ace/doc.ace";
const COVERAGE: &str =
    include_str!("../../../tests/align-probes/fixture/guidelines/probe/coverage.tsv.in");
const CHECK: &[&str] = &["align-check", TARGET, "source.txt", ACE];
const ALIGN: &[&str] = &["align", "probe", "doc"];
const ROOT: &[&str] = &["ui", "request", "GET", "/", "."];
const PAGE: &[&str] = &["ui", "request", "GET", "/g/probe/doc/doc.html", "."];
const SMALL: &str = "2048";
const CONTROL: &str = "unlimited";

struct Tree(PathBuf);

impl Drop for Tree {
    fn drop(&mut self) {
        if let Err(e) = fs::remove_dir_all(&self.0) {
            eprintln!("cleanup {}: {e}", self.0.display());
        }
    }
}

impl Tree {
    fn new(src: &str, ace: &str) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let base = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../target/aln-acceptance");
        fs::create_dir_all(&base).unwrap();
        let path = base.join(format!(
            "{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        let tree = Self(path.canonicalize().unwrap());
        for dir in ["source", "ace", "align", "audit", "pl"] {
            fs::create_dir_all(tree.0.join("guidelines/probe").join(dir)).unwrap();
        }
        tree.write("guidelines/probe/coverage.tsv", COVERAGE);
        tree.write(
            "guidelines/probe/source/evidence.txt",
            &format!(
                "Region authority: identify the 1 payloads below.\n\n[R1 | p1 | Section]\n{src}\n"
            ),
        );
        tree.write("source.txt", src);
        tree.write(ACE, ace);
        tree
    }

    fn write(&self, name: &str, contents: &str) {
        fs::write(self.0.join(name), contents).unwrap();
    }

    // check.rs retained + bundle_block: hash the payload without the LF,
    // the coverage row with it. No manifest or table from the program.
    fn review(&self, src: &str, ace: &str) {
        let digest = |text: &str| {
            let mut hex = String::new();
            for b in Sha256::digest(text.as_bytes()) {
                write!(hex, "{b:02x}").unwrap();
            }
            hex
        };
        let clauses = "guideline_schema_version(2).\nfixture_fact(doc).\n";
        self.write("guidelines/probe/README.md", "# Alignment fixture\n");
        self.write(
            "guidelines/probe/pl/doc.pl",
            &format!("guideline_document(doc, ace_sha256(fixture), ulex(none)).\n{clauses}"),
        );
        let ace = digest(ace);
        let cov = digest(&COVERAGE[COVERAGE.find("R1\t").unwrap()..]);
        let pay = digest(src);
        let cl = digest(clauses);
        let bundle = digest(&format!(
            "bundle v2 doc\nace {ace}\ncoverage {cov}\npayload {pay}\nclauses {cl}\n"
        ));
        self.write("guidelines/probe/audit/review-manifest.tsv", &format!(
            "# format: docid<TAB>ace_sha256<TAB>coverage_row_sha256<TAB>region_payload_sha256<TAB>semantic_clause_sha256<TAB>review_sha256\n\
             # bundle v2; review_sha256 = sha256 of the labeled component-digest block; regenerate: ckc review-manifest <id>; do not edit.\n\
             doc\t{ace}\t{cov}\t{pay}\t{cl}\t{bundle}\n"));
    }

    fn run(&self, stack: &str, args: &[&str]) -> Output {
        let program = std::env::var_os("CKC_ALN_TEST_BIN")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(env!("CARGO_BIN_EXE_ckc")));
        let mut command = Command::new("sh");
        command
            .current_dir(&self.0)
            .env("TMPDIR", &self.0)
            .env("GIT_CEILING_DIRECTORIES", self.0.parent().unwrap())
            .args([
                "-c",
                &format!("ulimit -c 0 && ulimit -s {stack} && exec \"$0\" \"$@\""),
            ])
            .arg(program.canonicalize().unwrap())
            .args(args);
        if args == ALIGN {
            command.stdin(File::open(self.0.join("draft.tsv")).unwrap());
        }
        let out = command.output().unwrap();
        if out.status.code().is_none() || out.status.code() == Some(134) {
            eprintln!(
                "{stack} {args:?}: {}: {}",
                out.status,
                String::from_utf8_lossy(&out.stderr)
            );
        }
        out
    }

    fn invoke(&self, mode: Mode, stack: &str, input: &str) -> Answer {
        let args = match mode {
            Mode::Validate => {
                self.write(TARGET, input);
                CHECK
            }
            Mode::Resolve => {
                self.write(TARGET, PRIOR);
                self.write("draft.tsv", input);
                ALIGN
            }
        };
        let out = self.run(stack, args);
        Answer {
            rc: out.status.code(),
            stdout: String::from_utf8(out.stdout).unwrap(),
            stderr: String::from_utf8(out.stderr).unwrap(),
            written: if mode == Mode::Resolve {
                fs::read_to_string(self.0.join(TARGET)).unwrap()
            } else {
                String::new()
            },
        }
    }
}

const PRIOR: &str = "73\tace\t0\tprior\n73\tsrc\t0\tprior\n";

#[derive(PartialEq, Eq)]
struct Answer {
    rc: Option<i32>,
    stdout: String,
    stderr: String,
    written: String,
}

impl Answer {
    fn expected(mode: Mode, reference: Result<&Table<'_>, &String>) -> Self {
        let (rc, stdout, stderr, written) = match (mode, reference) {
            (Mode::Validate, Ok(t)) => (0, t.model(), String::new(), String::new()),
            (Mode::Validate, Err(e)) => (1, format!("err {e}\n"), String::new(), String::new()),
            (Mode::Resolve, Ok(t)) => {
                let (meter, rows) = t.draft();
                (0, meter, String::new(), rows)
            }
            (Mode::Resolve, Err(e)) => {
                (2, String::new(), format!("ckc: align: {e}\n"), PRIOR.into())
            }
        };
        Self {
            rc: Some(rc),
            stdout,
            stderr,
            written,
        }
    }

    fn compare(&self, expected: &Self, label: &str) {
        assert_eq!(self.rc, expected.rc, "{label}: {}", self.stderr);
        equal(label, self.stdout.as_bytes(), expected.stdout.as_bytes());
        equal(label, self.stderr.as_bytes(), expected.stderr.as_bytes());
        equal(label, self.written.as_bytes(), expected.written.as_bytes());
    }
}

fn equal(label: &str, actual: &[u8], expected: &[u8]) {
    if actual != expected {
        let at = actual
            .iter()
            .zip(expected)
            .position(|(a, b)| a != b)
            .unwrap_or(actual.len().min(expected.len()));
        let sample = |b: &[u8]| String::from_utf8_lossy(&b[at..b.len().min(at + 96)]).into_owned();
        panic!(
            "{label} byte {at}: actual {:?}, expected {:?}",
            sample(actual),
            sample(expected)
        );
    }
}

fn p3(src: &str, ace: &str, rows: &str) {
    let table = oracle::read(Mode::Validate, rows, src, ace, Plant::Clean).unwrap();
    let marked = table.marked();
    let expected = Answer::expected(Mode::Validate, Ok(&table));
    let tree = Tree::new(src, ace);
    tree.review(src, ace);
    tree.write(TARGET, rows);
    // Run all commands even on the red revision, and grade all three
    // controls before asserting any of the bounded results.
    let requests =
        [CONTROL, SMALL].map(|limit| [ROOT, PAGE, CHECK].map(|args| tree.run(limit, args)));
    for (limit, outputs) in [CONTROL, SMALL].into_iter().zip(&requests) {
        for (args, out) in [ROOT, PAGE, CHECK].into_iter().zip(outputs) {
            let label = format!("{limit} {args:?}");
            assert!(
                out.status.success(),
                "{label}: {}: {}",
                out.status,
                String::from_utf8_lossy(&out.stderr)
            );
            equal(&label, &out.stderr, b"");
            if args == CHECK {
                equal(&label, &out.stdout, expected.stdout.as_bytes());
                continue;
            }
            let page = std::str::from_utf8(&out.stdout).unwrap();
            assert!(page.starts_with("HTTP 200\n"), "{label}: {page:.1000}");
            if args == PAGE {
                let mut prose = page.split("<pre class=\"prose\">").skip(1);
                for side in &marked {
                    let (html, _) = prose.next().unwrap().split_once("</pre>").unwrap();
                    equal(&label, html.as_bytes(), side.as_bytes());
                }
                assert!(prose.next().is_none());
            }
        }
        eprintln!("{limit}: both HTTP 200, marks + model match");
    }
    for (control, small) in requests[0].iter().zip(&requests[1]) {
        equal("unlimited vs 2048", &small.stdout, &control.stdout);
    }
}

#[test]
fn p3a_long_spans() {
    let text = "x".repeat(99_991);
    let rows = format!("0\tace\t0\t{text}\n0\tsrc\t0\t{text}\n");
    assert_eq!(rows.len(), 200_000);
    p3(&text, &text, &rows);
}

#[test]
fn p3b_long_insertion() {
    let src = "y".repeat(1101);
    let mut rows = format!("0\tsrc\t0\t{src}\n0\tace\t14999\tx\n");
    for i in 0..14_999 {
        writeln!(rows, "0\tace\t{i}\tx").unwrap();
    }
    assert_eq!(rows.len(), 200_000);
    p3(&src, &"x".repeat(15_000), &rows);
}

#[test]
fn p3c_many_groups() {
    let mut rows = String::new();
    for i in 0..5_000 {
        writeln!(rows, "{}\tsrc\t{i}\ty", 4999 - i).unwrap();
    }
    for i in 0..20_000 {
        let group = if i < 5000 { i } else { 0 };
        writeln!(rows, "{group}\tace\t{i}\tx").unwrap();
    }
    p3(&"y".repeat(5_000), &"x".repeat(20_000), &rows);
}

fn p4(text: &str, input: &str) {
    let table = oracle::read(Mode::Resolve, input, text, text, Plant::Clean).unwrap();
    let expected = Answer::expected(Mode::Resolve, Ok(&table));
    let tree = Tree::new(text, text);
    let [control, small] = [CONTROL, SMALL].map(|limit| tree.invoke(Mode::Resolve, limit, input));
    control.compare(&expected, CONTROL);
    eprintln!("unlimited: {} table bytes match", control.written.len());
    small.compare(&expected, SMALL);
    small.compare(&control, "unlimited vs 2048");
}

#[test]
fn p4a_last_occurrence() {
    p4(
        &"x".repeat(200_000),
        "0\tsrc\t200000\tx\n0\tace\t200000\tx\n",
    );
}

#[test]
fn p4b_many_rows() {
    let mut rows = String::new();
    for k in 1..=15_000 {
        writeln!(rows, "0\tsrc\t{k}\tx\n0\tace\t{k}\tx").unwrap();
    }
    p4(&"x".repeat(15_000), &rows);
}

#[test]
fn p4c_long_decimal() {
    let group = "9".repeat(70_000);
    p4("x", &format!("{group}\tsrc\t1\tx\n{group}\tace\t1\tx\n"));
}
