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
use std::sync::OnceLock;

const CASES: [&str; 6] = ["apart", "defeat", "entity", "formula", "loop", "scope"];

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

// One repository root with every case's guidelines compiled + their obligations in `o/<guideline>/`.
struct Root(PathBuf);
impl Root {
    fn get() -> &'static Root {
        static ROOT: OnceLock<Root> = OnceLock::new();
        ROOT.get_or_init(Root::build)
    }
    fn build() -> Root {
        let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
        let root = base.join(format!("ckc-combination-{}", std::process::id()));
        for entry in fs::read_dir(&base).unwrap().flatten() {
            let name = entry.file_name().into_string().unwrap();
            let dead = name.strip_prefix("ckc-combination-");
            if dead.is_some_and(|pid| !Path::new("/proc").join(pid).exists()) {
                fs::remove_dir_all(entry.path()).ok();
            }
        }
        fs::remove_dir_all(&root).ok();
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
