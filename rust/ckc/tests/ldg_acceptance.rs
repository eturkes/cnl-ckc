// Contract ldg P2/P4/P5: decision posts and ledger reads on disk, plus all verdict responses.
// CKC_LDG_TEST_BIN selects a prebuilt ckc for red replay.
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

#[path = "../../../tests/frozen-pages/rvk.rs"]
mod rvk;
#[path = "../../../tests/frozen-pages/vbd.rs"]
mod vbd;

const CASE: &str = "ui/red/verdict-ok-create";
const PAGE: &str = "/g/alpha/doc/a-10.html";
const LEDGER: &str = "guidelines/alpha/audit/adjudication.tsv";
const MANIFEST: &str = "guidelines/alpha/audit/review-manifest.tsv";
const HEADER: &str = "# format: docid<TAB>review_sha256<TAB>ace_commit<TAB>verdict<TAB>reviewer<TAB>date<TAB>comment\n";
const REVIEW: &str = "16f8dba24498ea8cff493a6aa962b1d40a5ec84cae5cc060e6fad9e1016db070";
const NOW: &str = "2026-08-19T12:34:56Z";
const GENERIC: &str = "The submitted form was not valid. Go back to the document page, reload it, and submit the decision again.";
const NAME: &str = "The reviewer name is empty, or it holds a tab or a hidden control character. The decision was not recorded. Go back to the document page, type the name again, and submit the decision again.";
const NOTE: &str = "The comment holds a line break, a tab or a hidden control character. The decision was not recorded. Go back to the document page, type the comment again on one line, and submit the decision again.";

fn tests() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests")
}

fn ckc() -> Command {
    let bin = env::var_os("CKC_LDG_TEST_BIN").unwrap_or_else(|| env!("CARGO_BIN_EXE_ckc").into());
    Command::new(Path::new(&bin).canonicalize().unwrap())
}

#[track_caller]
fn run(cmd: &mut Command, rc: i32, stderr: &str) -> String {
    let out = cmd.output().unwrap();
    let err = String::from_utf8(out.stderr).unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    assert_eq!(out.status.code(), Some(rc), "{cmd:?}: {err} {text}");
    assert_eq!(err, stderr, "{cmd:?}");
    text
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
fn sha(s: &str) -> String {
    hex(&Sha256::digest(s))
}

// A directory has no payload. Include it so an empty leftover is a failure too.
type Tree = BTreeMap<PathBuf, Option<Vec<u8>>>;
fn snapshot(root: &Path) -> Tree {
    let mut tree = Tree::new();
    let mut dirs = vec![root.to_owned()];
    while let Some(dir) = dirs.pop() {
        for entry in fs::read_dir(dir).unwrap() {
            let entry = entry.unwrap();
            let path = entry.path();
            let contents = if entry.file_type().unwrap().is_dir() {
                dirs.push(path.clone());
                None
            } else {
                assert!(entry.file_type().unwrap().is_file(), "{path:?}");
                Some(fs::read(&path).unwrap())
            };
            tree.insert(path.strip_prefix(root).unwrap().to_owned(), contents);
        }
    }
    tree
}

struct Repo(PathBuf);
impl Drop for Repo {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
impl Repo {
    fn new(case: &Path) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../target");
        fs::create_dir_all(&base).unwrap();
        let root = base.canonicalize().unwrap().join(format!(
            "ldg-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        let repo = Repo(root);
        for (p, data) in snapshot(&case.join("tree")) {
            let path = repo.0.join(p);
            match data {
                None => fs::create_dir(&path).unwrap(),
                Some(bytes) => fs::write(&path, bytes).unwrap(),
            }
        }
        repo
    }
    fn command(&self) -> Command {
        let mut cmd = ckc();
        cmd.current_dir(&self.0)
            .env("GIT_CEILING_DIRECTORIES", self.0.parent().unwrap());
        cmd
    }
    fn request(&self, args: &[&str]) -> String {
        run(self.command().args(["ui", "request"]).args(args), 0, "")
    }
    fn post(&self, name: &str, note: &str, digest: &str) -> String {
        let encode = |s: &str| s.bytes().map(|b| format!("%{b:02X}")).collect::<String>();
        let body = format!(
            "verdict=approved&reviewer={}&comment={}&review_sha256={REVIEW}&ledger_sha256={digest}&csrf=tok&commit=",
            encode(name),
            encode(note)
        );
        self.request(&[
            "POST", PAGE, ".", "--body", &body, "--token", "tok", "--now", NOW,
        ])
    }
}

fn hidden() -> impl Iterator<Item = char> {
    ('\u{80}'..='\u{9f}')
        .chain('\u{202a}'..='\u{202e}')
        .chain('\u{2066}'..='\u{2069}')
}

fn row(name: &str, note: &str) -> String {
    format!("a-10\t{REVIEW}\t\tapproved\t{name}\t{NOW}\t{note}\n")
}

fn grammar(answer: &str) -> String {
    fs::read_to_string(tests().join(format!(
        "ui/red/verdict-field-grammar/{answer}.stdout.golden"
    )))
    .unwrap()
}

// Start from an unchanged invalid-form response. L3 changes just the copy and
// the detail; P5 pins that starting response independently of the live goldens.
fn refusal(field: &str, copy: &str) -> String {
    let page = grammar("verdict-empty");
    assert_eq!(page.matches(GENERIC).count(), 1);
    assert!(
        page.starts_with("HTTP 400\n") && page.contains("<!-- ui: verdict: invalid verdict -->")
    );
    page.replace(GENERIC, copy)
        .replace("invalid verdict", &format!("invalid {field}"))
}

#[track_caller]
fn same(answer: &str, expected: &str, case: &str) {
    assert!(
        answer == expected,
        "{case}: {:?}, {:?}; expected {}, got {}",
        answer.lines().next(),
        answer.lines().find(|s| s.starts_with("<!-- ui:")),
        sha(expected),
        sha(answer)
    );
}

#[test]
fn p2_refuse_without_writing_then_record_the_exact_cleaned_row() {
    let case = tests().join(CASE);
    let recorded = fs::read_to_string(case.join("post.stdout.golden")).unwrap();
    assert!(recorded.starts_with("HTTP 303\n"));
    let prior = row("first", "earlier decision");
    let existing = sha(&prior);
    for (field, copy) in [("reviewer", NAME), ("comment", NOTE)] {
        let bad = refusal(field, copy);
        for has_ledger in [false, true] {
            let repo = Repo::new(&case);
            let ledger = repo.0.join(LEDGER);
            let (old, digest) = if has_ledger {
                let text = format!("{HEADER}{prior}");
                fs::write(&ledger, &text).unwrap();
                (text, existing.as_str())
            } else {
                (HEADER.to_owned(), "absent")
            };
            let before = snapshot(&repo.0);
            let pair = |insert: &str| {
                let value = format!("علی\u{200c}رضا{insert}é+א\u{200e} & क्\u{200d}ष");
                if field == "reviewer" {
                    (value, "".to_owned())
                } else {
                    ("Ana".to_owned(), value)
                }
            };
            let (clean, comment) = pair("");
            let mut after = before.clone();
            after.insert(
                LEDGER.into(),
                Some(format!("{old}{}", row(&clean, &comment)).into_bytes()),
            );
            let faults = hidden()
                .chain('\0'..='\x1f')
                .chain(['\x7f'])
                .map(|c| c.to_string())
                .chain(["\r\n".into()]);
            for fault in faults {
                let (name, note) = pair(&fault);
                let label = format!("{field} {fault:?}, existing={has_ledger}");
                let answer = repo.post(&name, &note, digest);
                assert!(snapshot(&repo.0) == before, "write on refusal: {label}");
                same(&answer, &bad, &label);
                same(&repo.post(&clean, &comment, digest), &recorded, &label);
                assert!(
                    snapshot(&repo.0) == after,
                    "wrong write after correction: {label}"
                );
                if has_ledger {
                    fs::write(&ledger, &old).unwrap();
                } else {
                    fs::remove_file(&ledger).unwrap();
                }
            }
        }
    }
}

// The UI fixture has a placeholder predicate and no alignments or census.
// Materialize the earlier check steps once, so the real guideline check reaches
// adjudication. All the altered bytes are local to this one disposable tree.
fn check_repo() -> Repo {
    let repo = Repo::new(&tests().join(CASE));
    let dir = repo.0.join("guidelines/alpha");
    fs::create_dir(dir.join("align")).unwrap();
    for doc in ["a-10", "a-2", "z"] {
        fs::write(dir.join(format!("align/{doc}.tsv")), "").unwrap();
        let path = dir.join(format!("pl/{doc}.pl"));
        let pl = fs::read_to_string(&path).unwrap();
        fs::write(
            &path,
            pl.strip_suffix(&format!("fixture_fact('{doc}').\n"))
                .unwrap(),
        )
        .unwrap();
    }
    fs::write(
        dir.join("audit/census-map.tsv"),
        "# format: census<TAB>region<TAB>disposition\np001.C01\tr1\tmapped\n",
    )
    .unwrap();
    let manifest = run(
        repo.command()
            .args(["derive-review-manifest", "guidelines/alpha"]),
        0,
        "",
    );
    fs::write(repo.0.join(MANIFEST), manifest).unwrap();
    repo
}

#[test]
fn p4_check_and_pages_match_del_for_all_41_in_each_field() {
    let repo = check_repo();
    let ledger = repo.0.join(LEDGER);
    // Digests of GET with DEL, recorded from the pre-ldg program.
    for (field, hash) in [
        (
            "reviewer",
            "140a1297ab5dc298f9ac717f43afa9ed3f6d96289894d62f80cbd08ae2ae42a4",
        ),
        (
            "comment",
            "570f465cbb5cc99289c081610d5698ad0d3ccd4037e828a5412a0c0cbb4522ae",
        ),
    ] {
        let line = format!("ckc: adjudication: ledger row 2 {field}\n");
        let mut control = None;
        for c in ['\x7f'].into_iter().chain(hidden()) {
            let value = format!("é→{c}法€");
            let decision = if field == "reviewer" {
                row(&value, "ok")
            } else {
                row("Ana", &value)
            };
            fs::write(&ledger, format!("{HEADER}{decision}")).unwrap();
            let before = snapshot(&repo.0);
            let label = format!("{field} {c:?}");
            let checked = run(
                repo.command()
                    .env("SWIPL", "/bin/false")
                    .args(["check", "guideline", "alpha"]),
                1,
                "",
            );
            assert!(checked.ends_with(&line), "{label}: {checked}");
            assert_eq!(
                &checked,
                control.get_or_insert_with(|| checked.clone()),
                "{label}"
            );
            let message = run(
                repo.command()
                    .args(["ledger-validate", LEDGER, MANIFEST, "alpha"]),
                1,
                "",
            );
            assert_eq!(message, line, "{label}");
            for path in ["/", "/g/alpha/index.html", PAGE, "/g/alpha/records.html"] {
                let page = repo.request(&["GET", path, "."]);
                assert!(
                    page.starts_with("HTTP 500\n") && page.contains(line.trim_end()),
                    "{path} {label}"
                );
                assert_eq!(sha(&rvk::map(&page, false)), hash, "{path} {label}");
            }
            let refused = rvk::map(&repo.post("Ana", "ok", "absent"), false);
            assert_eq!(sha(&refused), hash, "POST {label}");
            assert!(
                snapshot(&repo.0) == before,
                "write on invalid ledger: {label}"
            );
        }
    }
}

// L1: file decoding precedes the byte predicate. Src::Bad names only the
// encoding. Each injected suffix sits directly before the field's TAB or LF.
#[test]
fn p4b_malformed_ledger_bytes_never_reach_a_response() {
    let repo = check_repo();
    let line = "ckc: adjudication: ledger encoding\n";
    let expected = fixture(
        &tests().join("ui/red/verdict-ledger-invalid"),
        "post.stdout.golden",
    )
    .replace("ledger header", "ledger encoding");
    assert!(expected.is_ascii() && expected.starts_with("HTTP 500\n"));
    assert!(
        expected.contains(
            "<!-- ui: adjudication ledger invalid: ckc: adjudication: ledger encoding -->"
        )
    );
    for decision in [row("Ana@", "ok"), row("Ana", "ok@")] {
        let (head, tail) = decision.split_once('@').unwrap();
        for suffix in [&[0x9b][..], &[0x85], &[0xc2], &[0xe2, 0x80], &[0xe2, 0x81]] {
            let bytes = [HEADER.as_bytes(), head.as_bytes(), suffix, tail.as_bytes()].concat();
            fs::write(repo.0.join(LEDGER), bytes).unwrap();
            let before = snapshot(&repo.0);
            let label = format!("{decision:?}: {suffix:02x?}");
            // run() requires empty stderr. All stdout, including the check's
            // preceding meters, must exclude every injected high byte.
            let checked = run(
                repo.command()
                    .env("SWIPL", "/bin/false")
                    .args(["check", "guideline", "alpha"]),
                1,
                "",
            );
            assert!(
                checked.is_ascii() && checked.ends_with(line),
                "{label}: {checked:?}"
            );
            let message = run(
                repo.command()
                    .args(["ledger-validate", LEDGER, MANIFEST, "alpha"]),
                1,
                "",
            );
            assert_eq!(message, line, "{label}");
            for path in ["/", "/g/alpha/index.html", PAGE, "/g/alpha/records.html"] {
                same(&repo.request(&["GET", path, "."]), &expected, &label);
            }
            same(&repo.post("Ana", "ok", "absent"), &expected, &label);
            assert!(
                snapshot(&repo.0) == before,
                "write on invalid ledger: {label}"
            );
        }
    }
}

#[test]
fn p4b_invalid_utf8_after_form_unquoting_is_a_pair_error() {
    let repo = Repo::new(&tests().join(CASE));
    let before = snapshot(&repo.0);
    // The body itself is ASCII. Only form_pairs sees the ill-formed bytes.
    let expected = grammar("verdict-empty").replace("invalid verdict", "body not parseable");
    assert!(expected.starts_with("HTTP 400\n") && expected.contains(GENERIC));
    assert!(expected.contains("<!-- ui: verdict: body not parseable -->"));
    for invalid in ["%9B", "%C0%9B", "%E0%82%9B", "%C2", "%E2%80"] {
        for (name, note) in [(invalid, "ok"), ("Ana", invalid)] {
            let body = format!(
                "verdict=approved&reviewer={name}&comment={note}&review_sha256={REVIEW}&ledger_sha256=absent&csrf=tok&commit="
            );
            let answer = repo.request(&[
                "POST", PAGE, ".", "--body", &body, "--token", "tok", "--now", NOW,
            ]);
            assert!(snapshot(&repo.0) == before, "write on refusal: {body}");
            same(&answer, &expected, &body);
        }
    }
}

fn directories(root: &str, prefix: &str) -> Vec<PathBuf> {
    let mut dirs: Vec<_> = fs::read_dir(tests().join(root))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.is_dir() && p.file_name().unwrap().to_str().unwrap().starts_with(prefix))
        .collect();
    dirs.sort();
    dirs
}

fn fixture(case: &Path, name: &str) -> String {
    if name == "-" {
        String::new()
    } else {
        fs::read_to_string(case.join(name)).unwrap()
    }
}

// Digest framing: case TAB argv TAB rc NUL stderr NUL stdout NUL, sorted
// case directories, requests in file order on one tree (notably the CAS pair).
// Reverse exactly the P5 deltas before comparing with the pre-unit transcript.
#[test]
fn p5_verdict_transcript_except_the_13_named_changes() {
    let mut pre = Sha256::new();
    let mut counts = [0; 4];
    for case in directories("ui/red", "verdict-") {
        let name = case.file_name().unwrap().to_str().unwrap();
        let repo = Repo::new(&case);
        let table = fixture(&case, "case.tsv");
        for line in table.lines().skip(1) {
            let cols: Vec<_> = line.split('\t').collect();
            let [argv, rc, err, out] = cols[..] else {
                panic!("{line}")
            };
            let mut cmd = repo.command();
            cmd.arg("ui");
            for arg in argv.split(' ') {
                if arg == "@TREE@" {
                    cmd.arg(&repo.0);
                } else {
                    cmd.arg(arg);
                }
            }
            let answer = run(&mut cmd, rc.parse().unwrap(), &fixture(&case, err));
            same(&answer, &fixture(&case, out), line);
            let key = out.strip_suffix(".stdout.golden").unwrap_or(out);
            let original = match (name, key) {
                ("verdict-field-grammar", "c1-valid") => {
                    counts[3] += 1;
                    same(&answer, &refusal("reviewer", NAME), line);
                    grammar("comment-empty-valid")
                }
                (
                    "verdict-field-grammar",
                    "reviewer-empty" | "reviewer-us" | "reviewer-tab" | "reviewer-cr"
                    | "reviewer-lf" | "reviewer-nul" | "reviewer-del",
                ) => {
                    counts[1] += 1;
                    same(&answer, &refusal("reviewer", NAME), line);
                    answer.replace(NAME, GENERIC)
                }
                (
                    "verdict-field-grammar",
                    "comment-tab" | "comment-cr" | "comment-lf" | "comment-nul" | "comment-del",
                ) => {
                    counts[2] += 1;
                    same(&answer, &refusal("comment", NOTE), line);
                    answer.replace(NOTE, GENERIC)
                }
                _ => {
                    counts[0] += 1;
                    answer
                }
            };
            let original = rvk::map(&original, false);
            pre.update(vbd::back(&format!(
                "{name}\t{argv}\t{rc}\0{}\0{original}\0",
                fixture(&case, err)
            )));
        }
    }
    assert_eq!(counts, [109, 7, 5, 1]);
    assert_eq!(
        hex(&pre.finalize()),
        "0284854b6beca4cd2860a3138f746a0f98e31f9be0c23c518300c2d0e98bab8a"
    );
}

#[test]
fn p5_every_ledger_fixture_keeps_its_verdict() {
    let mut pre = Sha256::new();
    let cases = directories("adjudication", "");
    assert_eq!(cases.len(), 51);
    for case in cases {
        let name = case.file_name().unwrap().to_str().unwrap();
        let (rc, expected) = if case.join("expect").exists() {
            (1, "expect")
        } else {
            (0, "golden")
        };
        // The missing-row diagnostic quotes the manifest path verbatim.
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let rel = case.strip_prefix(&root).unwrap();
        let out = run(
            ckc()
                .current_dir(&root)
                .arg("ledger-validate")
                .arg(rel.join("ledger.tsv"))
                .arg(rel.join("manifest.tsv"))
                .arg("fx"),
            rc,
            "",
        );
        assert_eq!(out, fixture(&case, expected), "{name}");
        pre.update(vbd::back(&format!("{name}\t{rc}\0{out}\0")));
    }
    assert_eq!(
        hex(&pre.finalize()),
        "30710e9291c3648170d07722dbc5fe76836a1fb8f2e66ab7560aca759883f215"
    );
}
