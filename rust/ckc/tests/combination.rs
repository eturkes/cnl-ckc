// Contract cmb: `ckc v1 combination-check` + `ckc obligations` over the cases of `tests/combination/`:
// <case>/<case>-{a,b}/ = two guidelines, each green alone, + the pinned report of their union (P1),
// whatever the manifest's order (P2); a table row rules its own guideline's readers alone (P3); an
// unusable input prints no report (P4); a guideline's obligation manifest + its refusals (P5); the
// commands that REFERENCE publishes run (P7).
// `CKC_COMBINATION_TEST_BIN` selects a prebuilt binary for red replay.
#![cfg(unix)]
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, Weak};

const CASES: [&str; 7] = [
    "apart", "defeat", "defeats", "entity", "formula", "loop", "scope",
];

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}
fn program() -> std::ffi::OsString {
    std::env::var_os("CKC_COMBINATION_TEST_BIN").unwrap_or_else(|| env!("CARGO_BIN_EXE_ckc").into())
}
fn copy(from: &Path, to: &Path) {
    let copied = Command::new("cp").arg("-a").arg(from).arg(to).status();
    assert!(copied.unwrap().success());
}

// One repository root with every case's guidelines compiled + their obligations in `o/<guideline>/`,
// shared by the tests that run at a time; the last one removes it.
struct Root(PathBuf);
impl Drop for Root {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
impl Root {
    fn get() -> Arc<Root> {
        static ROOT: Mutex<Weak<Root>> = Mutex::new(Weak::new());
        let mut held = ROOT.lock().unwrap_or_else(|poison| poison.into_inner());
        held.upgrade().unwrap_or_else(|| {
            let root = Arc::new(Root::build());
            *held = Arc::downgrade(&root);
            root
        })
    }
    fn build() -> Root {
        static SERIAL: AtomicUsize = AtomicUsize::new(0);
        let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
        // A killed run's root goes here.
        for entry in fs::read_dir(&base).unwrap().flatten() {
            let name = entry.file_name().into_string().unwrap();
            let pid = name.strip_prefix("ckc-combination-");
            let pid = pid.map(|rest| rest.split('.').next().unwrap());
            if pid.is_some_and(|pid| !Path::new("/proc").join(pid).exists()) {
                fs::remove_dir_all(entry.path()).ok();
            }
        }
        let serial = SERIAL.fetch_add(1, Ordering::Relaxed);
        let root = base.join(format!("ckc-combination-{}.{serial}", std::process::id()));
        fs::create_dir(&root).unwrap();
        for dir in ["vendor/clex", "rust/ckc/prolog", "guidelines"] {
            fs::create_dir_all(root.join(dir)).unwrap();
        }
        copy(&repo().join("vendor/ape"), &root.join("vendor/ape"));
        let dump = "rust/ckc/prolog/drs_dump.pl";
        copy(&repo().join(dump), &root.join(dump));
        // Clex cut to the cases' words + one fact a predicate: building it is most of a run.
        let clex = fs::read_to_string(repo().join("vendor/clex/clex_lexicon.pl")).unwrap();
        let words = [
            "apply",
            "applies",
            "contain",
            "doctor",
            "find",
            "have",
            "has",
            "include",
            "man",
            "nurse",
            "recommendation",
            "sleep",
            "test",
            "wait",
        ];
        let mut seen = std::collections::BTreeSet::new();
        let kept = |line: &&str| match line.split_once('(') {
            Some((name, rest)) if line.starts_with(|c: char| c.is_ascii_lowercase()) => {
                seen.insert(name.to_owned()) || words.iter().any(|w| rest.starts_with(w))
            }
            _ => true,
        };
        let cut: String = clex.lines().filter(kept).flat_map(|l| [l, "\n"]).collect();
        fs::write(root.join("vendor/clex/clex_lexicon.pl"), cut).unwrap();
        let root = Root(root);
        for case in CASES {
            for part in ["a", "b"] {
                let id = format!("{case}-{part}");
                let from = repo().join(format!("tests/combination/{case}/{id}"));
                copy(&from, &root.0.join("guidelines").join(&id));
                let (rc, _, err) = root.ckc(&["compile", &id]);
                assert_eq!((rc, err.as_str()), (0, ""), "{id}");
                let (rc, out, err) = root.ckc(&["obligations", &id, &format!("o/{id}")]);
                assert_eq!((rc, err.as_str()), (0, ""), "{id}: {out}");
            }
        }
        root
    }
    fn ckc(&self, args: &[&str]) -> (i32, String, String) {
        let out = Command::new(program())
            .args(args)
            .current_dir(&self.0)
            .env("CKC_MEMO", self.0.join("memo"))
            .output()
            .unwrap();
        let text = |bytes| String::from_utf8(bytes).unwrap();
        (
            out.status.code().unwrap(),
            text(out.stdout),
            text(out.stderr),
        )
    }
    fn read(&self, path: &str) -> String {
        fs::read_to_string(self.0.join(path)).unwrap()
    }
    // The check over a manifest written as `o/<name>`.
    fn check(&self, name: &str, manifest: &str) -> (i32, String, String) {
        let path = format!("o/{name}");
        fs::write(self.0.join(&path), manifest).unwrap();
        self.ckc(&["v1", "combination-check", &path])
    }
    fn manifest(&self, id: &str) -> String {
        self.read(&format!("o/{id}/manifest"))
    }
}

#[test]
fn p1_each_guideline_is_green_alone_and_the_union_reports_the_cases_failure() {
    let root = Root::get();
    for case in CASES {
        for part in ["a", "b"] {
            let id = format!("{case}-{part}");
            let (rc, out, err) = root.check(&format!("alone-{id}"), &root.manifest(&id));
            assert_eq!((rc, err.as_str()), (0, ""), "{id}: {out}");
            let checks: Vec<&str> = out.lines().map(|l| l.split(' ').nth(1).unwrap()).collect();
            let all = [
                "recursion",
                "aggregate",
                "formula-cycles",
                "derived-entities",
            ];
            assert_eq!(checks, all, "{id}");
            assert!(
                out.lines().all(|l| l.split(' ').nth(2) == Some("ok")),
                "{out}"
            );
        }
        let union = [format!("{case}-a"), format!("{case}-b")].map(|id| root.manifest(&id));
        let expected = repo().join(format!("tests/combination/{case}/union.expect"));
        let expected = fs::read_to_string(expected).unwrap();
        let (rc, out, err) = root.check(&format!("union-{case}"), &union.concat());
        assert_eq!((out, err.as_str()), (expected, ""), "{case}");
        assert_eq!(rc, i32::from(!["apart", "scope"].contains(&case)), "{case}");
    }
}

#[test]
fn p2_the_order_of_the_manifest_moves_no_verdict() {
    let root = Root::get();
    for case in CASES {
        let [a, b] = ["a", "b"].map(|part| root.manifest(&format!("{case}-{part}")));
        let verdicts = |name: &str, manifest: String| {
            let (rc, out, err) = root.check(&format!("order-{name}-{case}"), &manifest);
            assert_eq!(err, "", "{case}");
            // A loop + a formula's path name the first clause met; every other line is whole.
            let line = |l: &str| match l.split_once("_cycle(") {
                Some((kind, _)) => kind.to_owned(),
                None if l.starts_with("ckc: formula-cycles found") => "formula".to_owned(),
                None => l.to_owned(),
            };
            (rc, out.lines().map(line).collect::<Vec<_>>())
        };
        assert_eq!(
            verdicts("ab", format!("{a}{b}")),
            verdicts("ba", format!("{b}{a}")),
            "{case}"
        );
    }
}

// Contract agg P2: every failed obligation, in the order of the manifest's rows, then of a payload's
// lines, from both commands.
#[test]
fn every_failed_obligation_is_named_in_the_manifests_order() {
    let root = Root::get();
    let (a, b) = (root.manifest("defeats-a"), root.manifest("defeats-b"));
    let rows: Vec<&str> = a.lines().collect();
    let proof = root.read("o/defeats-a/defeats-a-1.proof");
    let turned: Vec<&str> = proof.lines().rev().collect();
    fs::write(root.0.join("o/turned.proof"), turned.join("\n") + "\n").unwrap();
    let turned = rows[0].split_once('\t').unwrap().0.to_owned() + "\to/turned.proof";
    let (one, two, three) = (("a-1", 1), ("a-1", 2), ("a-3", 1));
    for (rows, failed) in [
        ([rows[0], rows[1], rows[2]], [one, two, three]),
        ([rows[2], rows[1], rows[0]], [three, one, two]),
        ([rows[1], &turned, rows[2]], [two, one, three]),
    ] {
        let manifest = format!("{}\n{b}", rows.join("\n"));
        let (rc, out, err) = root.check("defeats", &manifest);
        assert_eq!((rc, err.as_str()), (1, ""));
        let failed =
            failed.map(|(d, s)| format!("obligation_failed('defeats-{d}',{s},variant(1))"));
        let found = failed
            .each_ref()
            .map(|f| format!("ckc: aggregate found {f}\n"));
        let union = fs::read_to_string(repo().join("tests/combination/defeats/union.expect"));
        let lines = union.unwrap();
        let mut lines: Vec<&str> = lines.split_inclusive('\n').collect();
        lines.splice(1..4, found.each_ref().map(String::as_str));
        assert_eq!(out, lines.concat());
        let errors = failed.map(|f| format!("ace_to_pl_error(proof,{f}).\n"));
        let kernel = root.ckc(&["v1", "aggregate-check", "o/defeats"]);
        assert_eq!(kernel, (1, String::new(), errors.concat()));
    }
}

// Contract agg D4: in one guideline a loop is the static gate's finding, ahead of the obligations
// that it stops.
#[test]
fn a_loop_inside_one_guideline_is_named_as_a_loop() {
    let root = Root::get();
    let ace = root.0.join("guidelines/looping/ace");
    fs::create_dir_all(&ace).unwrap();
    for id in ["loop-a", "loop-b"] {
        copy(
            &root.0.join(format!("guidelines/{id}/ace/{id}-1.ace")),
            &ace,
        );
    }
    let (rc, out, err) = root.ckc(&["compile", "looping"]);
    assert_eq!((rc, out.as_str()), (1, ""));
    assert!(
        err.starts_with("ace_to_pl_error(proof,negative_cycle(["),
        "{err}"
    );
    assert_eq!(err.lines().count(), 1);
}

#[test]
fn p3_a_table_row_rules_its_own_guidelines_readers_alone() {
    let root = Root::get();
    // The same documents without their table: the maker's own guideline is reported too.
    let bare = root.0.join("bare/entity-a");
    fs::create_dir_all(&bare).unwrap();
    copy(&root.0.join("guidelines/entity-a/pl"), &bare);
    let manifest = root.manifest("entity-a").replace("guidelines/", "bare/");
    let (rc, out, _) = root.check("bare", &(manifest + &root.manifest("entity-b")));
    assert_eq!(rc, 1);
    let found: Vec<&str> = out
        .lines()
        .filter(|l| l.contains("derived-entities"))
        .collect();
    let line = "ckc: derived-entities found entity-a-1 S1 test: documents of";
    assert_eq!(
        found,
        [
            format!("{line} bare/entity-a that read it: 1"),
            format!("{line} guidelines/entity-b that read it: 1"),
        ]
    );
    // Documents outside a `pl/` directory: each directory is a guideline of its own.
    let mut manifest = String::new();
    for id in ["entity-a", "entity-b"] {
        let flat = format!("flat/{id}");
        fs::create_dir_all(root.0.join(&flat)).unwrap();
        for row in root.manifest(id).lines() {
            let (pl, proof) = row.split_once('\t').unwrap();
            copy(&root.0.join(pl), &root.0.join(&flat));
            let name = Path::new(pl).file_name().unwrap().to_str().unwrap();
            manifest += &format!("{flat}/{name}\t{proof}\n");
        }
    }
    let (_, out, _) = root.check("flat", &manifest);
    let found = out.lines().filter(|l| l.contains("derived-entities"));
    assert_eq!(
        found.collect::<Vec<_>>(),
        [
            format!("{line} flat/entity-a that read it: 1"),
            format!("{line} flat/entity-b that read it: 1"),
        ]
    );
}

#[test]
fn p4_an_unusable_input_prints_no_report() {
    let root = Root::get();
    let good = root.manifest("entity-a");
    let row = good.lines().next().unwrap();
    let (pl, proof) = row.split_once('\t').unwrap();
    let text = root.read(pl);
    fs::write(root.0.join("o/open.pl"), text.trim_end()).unwrap();
    fs::write(root.0.join("o/cut.proof"), root.read(proof).trim_end()).unwrap();
    fs::write(root.0.join("o/empty.proof"), "").unwrap();
    let cases = [
        ("no final newline", row.to_owned(), "manifest"),
        (
            "missing document",
            format!("o/none.pl\t{proof}\n"),
            "unreadable",
        ),
        (
            "missing payload",
            format!("{pl}\to/none.proof\n"),
            "unreadable",
        ),
        (
            "noncanonical",
            format!("o/open.pl\t{proof}\n"),
            "noncanonical",
        ),
        (
            "cut payload",
            format!("{pl}\to/cut.proof\n"),
            "payload_term",
        ),
        (
            "no payload",
            format!("{pl}\to/empty.proof\n"),
            "missing_obligation",
        ),
        ("twice", format!("{row}\n{row}\n"), "document_records"),
    ];
    for (name, manifest, why) in cases {
        let (rc, out, err) = root.check("bad", &manifest);
        assert_eq!((rc, out.as_str()), (2, ""), "{name}: {err}");
        assert!(err.contains(why), "{name}: {err}");
    }
    let (rc, out, _) = root.ckc(&["v1", "combination-check", "o/none"]);
    assert_eq!((rc, out.as_str()), (2, ""));
    // A guideline's table that cannot be read.
    let group = root.0.join("tables/entity-a");
    fs::create_dir_all(group.join("audit")).unwrap();
    copy(&root.0.join("guidelines/entity-a/pl"), &group.join("pl"));
    let header = "# format: docid\tsentence\tnoun\tclass\treason\n";
    let manifest = good.replace("guidelines/", "tables/");
    for (row, why) in [
        ("entity-a-1\t01\ttest\tread\twhy", "row shape at line 2"),
        ("entity-a-1\tx\ttest\tread\twhy", "row shape at line 2"),
        ("entity-a-1\t1\ttest\tread", "row shape at line 2"),
        ("Entity A\t1\ttest\tread\twhy", "row field at line 2"),
        ("entity-a-1\t1\ttest\t\twhy", "row field at line 2"),
        ("entity-a-1\t1\ttest\tread\twhy ", "row field at line 2"),
    ] {
        fs::write(
            group.join("audit/derived-entities.tsv"),
            format!("{header}{row}\n"),
        )
        .unwrap();
        let (rc, out, err) = root.check("table", &manifest);
        assert_eq!((rc, out.as_str()), (2, ""), "{row}: {err}");
        assert!(err.contains(why), "{row}: {err}");
    }
    let (rc, out, _) = root.check("none-at-all", "");
    assert_eq!(rc, 0, "{out}");
}

// The commands of REFERENCE § Combining guidelines, their placeholders filled.
#[test]
fn p7_the_published_commands_run() {
    let root = Root::get();
    let reference = fs::read_to_string(repo().join("docs/REFERENCE.md")).unwrap();
    let section = reference
        .split_once("\n### Combining guidelines\n")
        .unwrap()
        .1;
    let block = section.split_once("\n```sh\n").unwrap().1;
    let lines: Vec<&str> = block.split_once("\n```\n").unwrap().0.lines().collect();
    let [obligations, join, check] = lines[..] else {
        panic!("{lines:?}")
    };
    let of = |part: &str| {
        let id = format!("defeat-{part}");
        let line = obligations.replace("<guideline-id>", &id);
        line.replace("<dir>", &format!("o/published-{part}"))
    };
    let join = join.replace("<dir-1>", "o/published-a");
    let join = join.replace("<dir-2>", "o/published-b");
    let script = ["set -e", &of("a"), &of("b"), &join, check].join("\n");
    let script = script.replace("<manifest>", "o/published");
    assert!(!script.contains('<'), "{script}");
    let out = Command::new("sh")
        .args(["-c", &format!("ckc() {{ \"$CKC\" \"$@\"; }}\n{script}")])
        .current_dir(&root.0)
        .env("CKC", program())
        .env("CKC_MEMO", root.0.join("memo"))
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1), "{script}");
    let expected = fs::read(repo().join("tests/combination/defeat/union.expect")).unwrap();
    assert!(out.stdout.ends_with(&expected), "{script}");
}

#[test]
fn p5_the_obligations_of_a_guideline_and_their_refusals() {
    let root = Root::get();
    let manifest = root.manifest("entity-a");
    let rows = "guidelines/entity-a/pl/entity-a-1.pl\to/entity-a/entity-a-1.proof\n\
                guidelines/entity-a/pl/entity-a-2.pl\to/entity-a/entity-a-2.proof\n";
    assert_eq!(manifest, rows);
    let (rc, out, _) = root.ckc(&["v1", "aggregate-check", "o/entity-a/manifest"]);
    let meter = "ace_to_pl aggregate ok 2 documents 2 obligations\n";
    assert_eq!((rc, out.as_str()), (0, meter));
    // It writes in its directory alone: the guideline's files keep their names + bytes.
    let files = || {
        let mut held = std::collections::BTreeMap::new();
        let mut dirs = vec![root.0.join("guidelines/entity-a")];
        while let Some(dir) = dirs.pop() {
            for path in fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()) {
                if path.is_dir() {
                    dirs.push(path);
                } else {
                    let bytes = fs::read(&path).unwrap();
                    held.insert(path, bytes);
                }
            }
        }
        held
    };
    let before = files();
    assert!(before.len() >= 5, "{:?}", before.keys());
    let (rc, _, err) = root.ckc(&["obligations", "entity-a", "o/again"]);
    assert_eq!((rc, err.as_str()), (0, ""));
    assert_eq!(files(), before);
    let refused = |args: &[&str], why: &str| {
        let (rc, out, err) = root.ckc(args);
        assert_eq!((rc, out.as_str(), err.as_str()), (2, "", why), "{args:?}");
    };
    refused(
        &["obligations", "entity-a", "o/entity-b"],
        "ckc: obligations: not empty: o/entity-b\n",
    );
    refused(
        &["obligations", "none", "o/none"],
        "ckc: guideline: not a directory: guidelines/none\n",
    );
    refused(
        &["obligations", "entity-a"],
        "ckc: usage: expected: ckc obligations <guideline-id> <dir>\n",
    );
    assert!(!root.0.join("o/none").exists());
    // A manifest cell has no escape: refused before the first document is compiled.
    for (dir, shown) in [
        ("o/a\tb", "o/a\\tb"),
        ("o/a\nb", "o/a\\nb"),
        ("o/a\u{202e}b", "o/a\\u{202e}b"),
    ] {
        let why = format!("ckc: manifest: no row can name the path \"{shown}\"\n");
        refused(&["obligations", "entity-a", dir], &why);
        assert!(!root.0.join(dir).exists());
    }
    // A committed file that its ACE text no longer gives is refused, as in `ckc check`.
    let stale = root.0.join("guidelines/stale");
    fs::create_dir_all(&stale).unwrap();
    for dir in ["ace", "pl"] {
        copy(&root.0.join("guidelines/loop-b").join(dir), &stale);
    }
    fs::write(stale.join("ace/loop-b-1.ace"), "Every man waits.\n").unwrap();
    let (rc, out, _) = root.ckc(&["obligations", "stale", "o/stale"]);
    assert_eq!(rc, 1);
    assert!(out.contains("ckc: stale: "), "{out}");
}
