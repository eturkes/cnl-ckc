// Contract vbd P1–P5: bundle membership, review classes, page/POST custody, diagnostics
// and corpus-wide reading/annotation census. CKC_VBD_TEST_BIN selects a prebuilt ckc.
use ckc_kernel::contract::check_word_rows;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

#[path = "support/prop.rs"]
mod prop;

const DIR: &str = "guidelines/alpha";
const MANIFEST: &str = "guidelines/alpha/audit/review-manifest.tsv";
const LEDGER: &str = "guidelines/alpha/audit/adjudication.tsv";
const VOC: &str = "guidelines/alpha/vocabulary.tsv";
const ACE: &str = "guidelines/alpha/ace/approved.ace";
const EVIDENCE: &str = "guidelines/alpha/source/evidence.txt";
const PAGE: &str = "/g/alpha/doc/approved.html";
const NOW: &str = "2026-01-01T00:00:00Z";
const HEADER: &str = "# format: docid<TAB>review_sha256<TAB>ace_commit<TAB>verdict<TAB>reviewer<TAB>date<TAB>comment\n";
const DOCS: [&str; 5] = ["approved", "contested", "rejected", "stale", "unreviewed"];
const TABLE: &str = concat!(
    "# format: kind\tlemma\tvalue\n",
    "qualifier\ttypically\tusuality\n",
    "qualifier\tfrequently\tusuality\n",
    "supersession\tapproved\t20240229 https://example.org/aa Alpha\n",
    "supersession\trejected\t20240101 https://example.org/bb Beta\n",
    "superseded\tr6\t20240101 https://example.org/cc Gamma\n"
);
const OUTDATED: &str = "The document, its source or the meaning of one of its words changed after the last decision. No recorded decision applies to the version shown here.";
const CONFLICT: &str = "The document, its source or the meaning of one of its words changed after this page was loaded. The decision was not recorded. Open the document page again and check the current version.";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}
fn hash(bytes: impl AsRef<[u8]>) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
fn block(f: &[&str]) -> String {
    format!(
        "bundle v3 {}\nace {}\ncoverage {}\npayload {}\nwords {}\n",
        f[0], f[1], f[2], f[3], f[4]
    )
}
fn fields<'a>(manifest: &'a str, id: &str) -> [&'a str; 6] {
    manifest
        .lines()
        .find(|line| line.starts_with(&format!("{id}\t")))
        .unwrap()
        .split('\t')
        .collect::<Vec<_>>()
        .try_into()
        .unwrap()
}
fn hidden<'a>(html: &'a str, name: &str) -> &'a str {
    let open = format!(r#"<input type="hidden" name="{name}" value=""#);
    assert_eq!(html.matches(&open).count(), 1, "{name}");
    html.split_once(&open).unwrap().1.split_once('"').unwrap().0
}

#[track_caller]
fn run(cmd: &mut Command, rc: i32) -> String {
    let out = cmd.output().unwrap();
    assert_eq!(out.status.code(), Some(rc), "{cmd:?}: {out:?}");
    let expected_err = if rc == 2 {
        "ckc: swipl-version: version probe failed: /bin/false\n"
    } else {
        ""
    };
    assert_eq!(out.stderr, expected_err.as_bytes(), "{cmd:?}: {out:?}");
    String::from_utf8(out.stdout).unwrap()
}

struct Repo(PathBuf);
impl Drop for Repo {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
impl Repo {
    fn empty() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let base = root().join("rust/target");
        fs::create_dir_all(&base).unwrap();
        let path = base.join(format!(
            "vbd-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn write(&self, path: &str, text: impl AsRef<[u8]>) {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    fn read(&self, path: &str) -> String {
        fs::read_to_string(self.0.join(path)).unwrap()
    }
    fn change(&self, path: &str, from: &str, to: &str) -> String {
        let original = self.read(path);
        assert_eq!(original.matches(from).count(), 1, "{path}: {from:?}");
        self.write(path, original.replace(from, to));
        original
    }
    fn command(&self, bin: &Path) -> Command {
        let mut c = Command::new(bin);
        c.current_dir(&self.0)
            .envs([
                ("GIT_CONFIG_GLOBAL", "/dev/null"),
                ("GIT_CONFIG_SYSTEM", "/dev/null"),
                ("GIT_AUTHOR_NAME", "fixture"),
                ("GIT_AUTHOR_EMAIL", "fixture@localhost"),
                ("GIT_COMMITTER_NAME", "fixture"),
                ("GIT_COMMITTER_EMAIL", "fixture@localhost"),
                ("GIT_DEFAULT_HASH", "sha1"),
                ("GIT_AUTHOR_DATE", NOW),
                ("GIT_COMMITTER_DATE", NOW),
            ])
            .env("GIT_CEILING_DIRECTORIES", self.0.parent().unwrap())
            .env_remove("CKC_MEMO");
        c
    }
    fn git(&self, args: &[&str]) -> String {
        run(self.command(Path::new("git")).args(args), 0)
            .trim()
            .to_owned()
    }
    fn commit(&self) -> String {
        self.git(&["add", "-A"]);
        self.git(&["commit", "-qm", "fixture"]);
        self.git(&["rev-parse", "HEAD"])
    }
    fn ckc(&self) -> Command {
        let bin =
            env::var_os("CKC_VBD_TEST_BIN").unwrap_or_else(|| env!("CARGO_BIN_EXE_ckc").into());
        self.command(&Path::new(&bin).canonicalize().unwrap())
    }
    fn refresh(&self) -> String {
        run(self.ckc().args(["review-manifest", "alpha"]), 0);
        self.read(MANIFEST)
    }
    fn meter(&self, rc: i32) -> String {
        run(
            self.ckc()
                .args(["ledger-validate", LEDGER, MANIFEST, "alpha"]),
            rc,
        )
    }
    fn get(&self, path: &str) -> String {
        let html = run(
            self.ckc()
                .args(["ui", "request", "GET", path, ".", "--token", "tok"]),
            0,
        );
        assert!(
            html.starts_with("HTTP 200\n"),
            "{path}: {:?}",
            html.lines().find(|l| l.starts_with("<!--"))
        );
        html
    }
    fn check(&self, rc: i32) -> String {
        // Stop after the real adjudication check, before the SWI-Prolog stage.
        run(
            self.ckc()
                .env("SWIPL", "/bin/false")
                .args(["check", "guideline", "alpha"]),
            rc,
        )
    }
    fn new() -> Self {
        let repo = Self::empty();
        let src = root().join("tests/ui/green/verdicts/tree");
        for path in [
            "guidelines/alpha/README.md",
            "guidelines/alpha/coverage.tsv",
            "guidelines/alpha/audit/projection-notes.tsv",
            EVIDENCE,
        ] {
            repo.write(path, fs::read(src.join(path)).unwrap());
        }
        repo.write(
            EVIDENCE,
            repo.read(EVIDENCE).replace("5 payloads", "6 payloads")
                + "\n[r6 | p1 | Fixture section]\nHeading.\n",
        );
        let cov = "guidelines/alpha/coverage.tsv";
        repo.write(
            cov,
            repo.read(cov)
                + "r6\tsource/evidence.txt\tp1\tFixture section\tuncovered(heading: title)\n",
        );
        for id in DOCS {
            let ace = format!("{DIR}/ace/{id}.ace");
            repo.write(&ace, fs::read(src.join(&ace)).unwrap());
            repo.write(
                &format!("{DIR}/align/{id}.tsv"),
                format!("0\tace\t0\tA\n0\tsrc\t0\t{}\n", id[..1].to_uppercase()),
            );
            let clauses = format!(
                "guideline_schema_version(2).\n\
                 guideline_document({id},ace_sha256(fixture),ulex(none),vocabulary(none)).\n\
                 guideline_entity(actual,x,cat,countable).\n\
                 guideline_entity(actual,y,dog,countable).\n"
            );
            repo.write(&format!("{DIR}/pl/{id}.pl"), clauses);
        }
        repo.change(ACE, "inspect", "typically inspect");
        repo.write(VOC, TABLE);
        repo.write(
            "guidelines/alpha/audit/census-map.tsv",
            "# format: census<TAB>region<TAB>disposition\np001.C01\tr1\tmapped\n",
        );
        repo.write(LEDGER, HEADER);
        repo.git(&["init", "-q", "-b", "main"]);
        repo.refresh();
        repo
    }
}

fn decision(id: &str, digest: &str, commit: &str, verdict: &str) -> String {
    format!("{id}\t{digest}\t{commit}\t{verdict}\tReader\t{NOW}\t\n")
}

fn reviewed() -> Repo {
    let r = Repo::new();
    for path in [
        "vendor/ape/prolog/ace_to_pl.pl",
        "vendor/clex/clex_lexicon.pl",
        "LICENSE",
        "NOTICE",
    ] {
        r.write(path, "fixture.\n");
    }
    for path in ["docs/REFERENCE.md", "guidelines/schema.pl"] {
        r.write(path, fs::read(root().join(path)).unwrap());
    }
    r.write(
        "guidelines/alpha/rights.tsv",
        "profile\tstatement\turl\tretrieved\tnote\n\
         redistributable\tfixture\thttps://example.org/\t2026-01-01\texample\n",
    );
    let previous = r.read(MANIFEST);
    let head = r.commit();
    let mut ledger = HEADER.to_owned();
    for (id, verdict) in [
        ("approved", "approved"),
        ("contested", "approved"),
        ("contested", "rejected"),
        ("rejected", "rejected"),
        ("stale", "approved"),
    ] {
        ledger += &decision(id, fields(&previous, id)[5], &head, verdict);
    }
    r.write(LEDGER, ledger);
    r.change("guidelines/alpha/ace/stale.ace", "should", "must");
    r.refresh();
    r.commit();
    r
}

fn classes(r: &Repo, release: bool) {
    let meter = "ckc: adjudication alpha approved=1 rejected=1 contested=1 stale=1 unreviewed=1 decisions=5\n";
    assert_eq!(r.meter(0), meter);
    assert!(r.check(2).contains(meter));
    let page = r.get("/g/alpha/");
    for (id, label) in DOCS.into_iter().zip([
        "Approved",
        "Contested",
        "Rejected",
        "Outdated",
        "Unreviewed",
    ]) {
        assert!(
            page.contains(&format!("<td>{label}</td><td>1</td>")),
            "{label}"
        );
        let row = page
            .split_once("<h2>Documents</h2>")
            .unwrap()
            .1
            .split_once(&format!("doc/{id}.html"))
            .unwrap()
            .1
            .split_once("</tr>")
            .unwrap()
            .0;
        assert!(
            row.contains(&format!("chip-{id}\">{label}</span>")),
            "{row}"
        );
    }
    if release {
        // A different identifier still fails the archive's own schema check.
        let path = "release-manifest/guidelines/alpha.tsv";
        assert!(!r.0.join(path).exists());
        run(r.ckc().arg("release-manifest"), 0);
        let file = r.read(path);
        fs::remove_dir_all(r.0.join("release-manifest")).unwrap();
        assert_eq!(
            file.lines()
                .filter(|l| l.starts_with("label\t"))
                .collect::<Vec<_>>(),
            DOCS.map(|id| format!("label\t{id}\t{id}"))
        );
    }
}

#[test]
fn p1_compiled_edits_preserve_all_classes() {
    let r = reviewed();
    let original = r.read(MANIFEST);
    classes(&r, true);
    let a = "guideline_entity(actual,x,cat,countable).\n";
    let b = "guideline_entity(actual,y,dog,countable).\n";
    let c = "guideline_entity(actual,z,bird,countable).\n";
    for (from, to, release) in [
        (format!("{a}{b}"), format!("{b}{a}"), true),
        (a.to_string(), format!("{a}{c}"), true),
        ("version(2)".into(), "version(1)".into(), false),
    ] {
        for id in DOCS {
            r.change(&format!("{DIR}/pl/{id}.pl"), &from, &to);
        }
        r.commit();
        let new = r.refresh();
        assert!(
            new == original,
            "{to}: changed {} to {}",
            hash(&original),
            hash(&new)
        );
        classes(&r, release);
    }
}

#[test]
fn p1_manifest_ignores_malformed_prolog_even_without_a_table() {
    let r = Repo::new();
    fs::remove_file(r.0.join(VOC)).unwrap();
    let before = r.refresh();
    for bytes in [
        b"".as_slice(),
        b"no document.\n",
        b"broken",
        b"\xff\n",
        b"guideline_document(x).\nguideline_document(y).\n",
    ] {
        r.write("guidelines/alpha/pl/approved.pl", bytes);
        assert_eq!(r.refresh(), before);
    }
    assert_eq!(fields(&before, "approved")[4], hash([]));
}

#[cfg(unix)]
#[test]
fn p2_non_files_are_not_absent_tables() {
    let r = Repo::new();
    let original = r.read(MANIFEST);
    let path = r.0.join(VOC);
    fs::rename(&path, r.0.join("guidelines/alpha/words")).unwrap();
    std::os::unix::fs::symlink("words", &path).unwrap();
    let refused = || {
        let result = r.ckc().args(["review-manifest", "alpha"]).output().unwrap();
        assert!(result.status.code().is_some_and(|rc| rc != 0), "{result:?}");
        assert_eq!(r.read(MANIFEST), original);
    };
    refused();
    fs::remove_file(&path).unwrap();
    fs::create_dir(&path).unwrap();
    refused();
}

#[test]
fn p2_exact_outdating_boundary() {
    let r = Repo::new();
    let original = r.read(MANIFEST);
    let before = fields(&original, "approved");
    let head = r.commit();
    r.write(
        LEDGER,
        format!(
            "{HEADER}{}",
            decision("approved", before[5], &head, "approved")
        ),
    );
    r.write("guidelines/alpha/lexicon.ulex", "prep(for,for).\n");
    r.commit();
    let current = "ckc: adjudication alpha approved=1 rejected=0 contested=0 stale=0 unreviewed=4 decisions=1\n";
    let stale = "ckc: adjudication alpha approved=0 rejected=0 contested=0 stale=1 unreviewed=4 decisions=1\n";
    assert_eq!(r.meter(0), current);
    for (path, from, to, column) in [
        (VOC, "typically\tusuality", "typically\tmanner", 4),
        (ACE, "inspect", "Inspect", 1),
        (
            "guidelines/alpha/coverage.tsv",
            "Fixture section\tace(approved)",
            "New section\tace(approved)",
            2,
        ),
        (EVIDENCE, "Approved payload.", "Approved payload!", 3),
        (VOC, "qualifier\ttypically\tusuality\n", "", 4),
        (VOC, "value\n", "value\nqualifier\tinspect\tfocus\n", 4),
        (VOC, "20240229", "20240228", 4),
        (VOC, "/aa Alpha", "/aa Replaced", 4),
        (VOC, "/aa Alpha", "/alt Alpha", 4),
        (VOC, "frequently\tusuality", "frequently\tmanner", 0),
        (VOC, "/bb Beta", "/bb Delta", 0),
        (VOC, "/cc Gamma", "/cc Delta", 0),
        (
            VOC,
            "qualifier\ttypically\tusuality\nqualifier\tfrequently\tusuality",
            "qualifier\tfrequently\tusuality\nqualifier\ttypically\tusuality",
            0,
        ),
        ("guidelines/alpha/lexicon.ulex", "for,for", "at,at", 0),
        (
            "guidelines/alpha/align/approved.tsv",
            "ace\t0\tA",
            "ace\t2\treviewer",
            0,
        ),
        ("guidelines/alpha/ace/rejected.ace", "inspect", "review", 0),
        (EVIDENCE, "Rejected payload.", "Rejected payload!", 0),
        (
            "guidelines/alpha/coverage.tsv",
            "Fixture section\tace(stale)",
            "Next section\tace(stale)",
            0,
        ),
    ] {
        let old = r.change(path, from, to);
        let new = r.refresh();
        let after = fields(&new, "approved");
        for i in 1..=5 {
            assert_eq!(
                before[i] != after[i],
                column == i || (column != 0 && i == 5),
                "{from:?} -> {to:?}, column {i}"
            );
        }
        let changed_head = r.commit();
        let outdated = column != 0;
        assert_eq!(r.meter(0), if outdated { stale } else { current }, "{to:?}");
        let page = r.get(PAGE);
        assert_eq!(hidden(&page, "review_sha256"), after[5]);
        assert_eq!(page.contains(OUTDATED), outdated, "{to:?}");
        r.write(path, old);
        assert_eq!(r.refresh(), original);
        r.commit();
        assert_eq!(r.meter(0), current);
        // Reverse the direction too: a decision on the edit judged against the original.
        let prior = r.read(LEDGER);
        r.write(
            LEDGER,
            format!(
                "{HEADER}{}",
                decision("approved", after[5], &changed_head, "approved")
            ),
        );
        assert_eq!(
            r.meter(0),
            if outdated { stale } else { current },
            "reverse {from:?}"
        );
        r.write(LEDGER, prior);
    }
}

#[test]
fn p2_generated_row_orders_preserve_the_bundle() {
    let r = Repo::new();
    let original = r.read(MANIFEST);
    prop::check(32, proptest::array::uniform5(0..5usize), |swaps| {
        let mut rows: Vec<_> = TABLE.lines().skip(1).collect();
        for (i, j) in swaps.into_iter().enumerate() {
            rows.swap(i, j);
        }
        r.write(
            VOC,
            format!("# format: kind\tlemma\tvalue\n{}\n", rows.join("\n")),
        );
        let fresh = r.refresh();
        let own = "qualifier\ttypically\tusuality\nsupersession\tapproved\t20240229 https://example.org/aa Alpha";
        assert_eq!(fields(&fresh, "approved")[4], hash(own));
        assert_eq!(fresh, original);
        Ok(())
    });
}

#[test]
fn p3_post_the_page_across_a_commit() {
    for (path, from, to, record) in [
        ("guidelines/alpha/pl/approved.pl", "x,cat", "x,bird", true),
        (
            "guidelines/alpha/pl/approved.pl",
            "version(2)",
            "version(3)",
            true,
        ),
        (
            "guidelines/alpha/pl/approved.pl",
            "dog,countable).\n",
            "dog,countable).",
            true,
        ),
        (ACE, "inspect", "Inspect", false),
        (EVIDENCE, "Approved payload.", "Approved payload!", false),
        (VOC, "typically\tusuality", "typically\tmanner", false),
        (VOC, "/aa Alpha", "/aa Replaced", false),
    ] {
        let r = Repo::new();
        let head = r.commit();
        let page = r.get(PAGE);
        let digest = hidden(&page, "review_sha256");
        assert_eq!(hidden(&page, "commit"), head);
        assert_eq!(digest, fields(&r.read(MANIFEST), "approved")[5]);
        let mut body = String::from("verdict=approved&reviewer=Reader&comment=");
        for name in ["review_sha256", "ledger_sha256", "commit", "csrf"] {
            body += &format!("&{name}={}", hidden(&page, name));
        }
        let submit = |form: &str| {
            run(
                r.ckc().args([
                    "ui", "request", "POST", PAGE, ".", "--token", "tok", "--now", NOW, "--body",
                    form,
                ]),
                0,
            )
        };
        r.change(path, from, to);
        if path == VOC {
            // The checked-in manifest still pins the old meaning: no page of the document stands,
            // a decision posted from the old one neither (contract jdg J7).
            r.commit();
            let get = ["ui", "request", "GET", PAGE, ".", "--token", "tok"];
            let page = run(r.ckc().args(get), 0);
            for answer in [submit(&body), page] {
                assert!(answer.starts_with("HTTP 500\n"));
                assert!(answer.contains("<!-- ui: digest mismatch: approved words -->"));
                assert!(!answer.contains("Decisions on this version"));
            }
            assert_eq!(r.read(LEDGER), HEADER);
        }
        if !record {
            r.refresh();
        }
        assert_ne!(head, r.commit());
        let post = submit(&body);
        let detail = post.lines().find(|l| l.starts_with("<!--"));
        if record {
            assert!(post.starts_with("HTTP 303\n"), "{to:?}: {detail:?}");
            assert_eq!(
                r.read(LEDGER),
                format!(
                    "{HEADER}{}",
                    decision("approved", digest, &head, "approved")
                )
            );
            assert_eq!(
                r.git(&["status", "--porcelain", "--untracked-files=all"]),
                format!("M {LEDGER}")
            );
        } else {
            assert!(post.starts_with("HTTP 409\n"), "{to:?}: {detail:?}");
            assert!(post.contains("<!-- ui: verdict: subject changed -->"));
            assert!(post.contains(CONFLICT));
            assert_eq!(r.read(LEDGER), HEADER);
            // A current digest paired with the earlier commit passes freshness,
            // not the historical attestation. In particular, re-read its own table.
            let current = r.get(PAGE);
            let fresh = hidden(&current, "review_sha256");
            assert_ne!(fresh, digest);
            let replay = submit(&body.replace(digest, fresh));
            assert!(replay.starts_with("HTTP 409\n"));
            assert!(
                replay.contains("<!-- ui: verdict: commit does not hold the reviewed bundle -->")
            );
            assert_eq!(r.read(LEDGER), HEADER);
            assert_eq!(
                r.git(&["status", "--porcelain", "--untracked-files=all"]),
                ""
            );
        }
    }
}

#[test]
fn p4_manifest_rejections_and_precedence() {
    let r = Repo::new();
    let valid = r.read(MANIFEST);
    let first = fields(&valid, "approved");
    let second = fields(&valid, "contested");
    let bad = "f".repeat(64);
    let mut changed = first;
    changed[4] = &bad;
    let wrong = valid.replacen(first[4], &bad, 1);
    let wrong_review = valid.replacen(first[5], &bad, 1);
    let grammar = valid.replacen(first[4], "G", 1);
    let order = wrong_review.replacen(second[4], "G", 1);
    let v2 = valid
        .replace("word_rows_sha256", "semantic_clause_sha256")
        .replace("bundle v3", "bundle v2");
    let v2_second = valid.replace("bundle v3", "bundle v2");
    let cases = [
        (v2, "manifest header line 1"),
        (v2_second, "manifest header line 2"),
        (grammar, "manifest row 3 word_rows_sha256"),
        (
            valid.replacen(first[5], "G", 1),
            "manifest row 3 review_sha256",
        ),
        (
            wrong.clone(),
            "manifest row 3 review_sha256 self-consistency",
        ),
        (
            wrong_review,
            "manifest row 3 review_sha256 self-consistency",
        ),
        (order, "manifest row 3 review_sha256 self-consistency"),
        (wrong.replacen(first[5], &hash(block(&changed)), 1), ""),
    ];
    for (text, why) in cases {
        r.write(MANIFEST, text);
        let line = format!(
            "ckc: adjudication: manifest stale: {MANIFEST}; regenerate: ckc review-manifest alpha\n"
        );
        let check = r.check(1);
        assert!(check.ends_with(&line), "{check}");
        if why.is_empty() {
            // Standalone validation can check consistency but cannot re-read the table.
            assert_eq!(
                r.meter(0),
                "ckc: adjudication alpha approved=0 rejected=0 contested=0 stale=0 unreviewed=5 decisions=0\n"
            );
        } else {
            assert_eq!(r.meter(1), format!("ckc: adjudication: {why}\n"));
        }
    }
}

// Contract rvk C2: the frame noun alone makes a spacing or window row the document's own.
#[test]
fn p2_frame_rows_follow_their_noun() {
    let r = Repo::new();
    r.write(ACE, "A reviewer should inspect approved at intervals.\n");
    let own = |rows: &str| {
        r.write(VOC, format!("# format: kind\tlemma\tvalue\n{rows}"));
        let manifest = r.refresh();
        let [_, _, _, _, words, bundle] = fields(&manifest, "approved").map(str::to_owned);
        (words, bundle)
    };
    let none = own("unit\tday\tday\n");
    for kind in ["spacing", "window"] {
        let every = format!("{kind}\tevery\tinterval\n");
        let with = own(&every);
        assert_eq!(with.0, hash(every.trim_end()), "{kind}");
        assert_ne!(with.1, none.1, "{kind}: a row added or dropped");
        let within = format!("{kind}\twithin\tinterval\n");
        assert_ne!(own(&within), with, "{kind}: its preposition changed");
        // "at" stands in the ACE, the frame noun "frame" does not.
        assert_eq!(own(&format!("{kind}\tat\tframe\n")), none, "{kind}");
        assert_eq!(own(&format!("{kind}\tat\tframe\n{every}")), with, "{kind}");
    }
}

#[test]
fn p5_overlapping_rows_each_change_the_digest() {
    let r = Repo::new();
    for word in ["likely--now", "likely_now"] {
        r.write(ACE, format!("A reviewer should {word} inspect approved.\n"));
        let rows = format!("qualifier\tlikely\tpossibility\nqualifier\t{word}\tforce");
        let table = format!("# format: kind\tlemma\tvalue\n{rows}\n");
        r.write(VOC, &table);
        let before = r.refresh();
        let first = fields(&before, "approved");
        assert_eq!(first[4], hash(&rows));
        assert_eq!(first[5], hash(block(&first)));
        for kind in ["possibility", "force"] {
            r.write(VOC, table.replace(kind, "focus"));
            let after = r.refresh();
            let next = fields(&after, "approved");
            assert_eq!(&first[1..4], &next[1..4]);
            assert_eq!(next[4], hash(rows.replace(kind, "focus")));
            assert_eq!(next[5], hash(block(&next)));
            assert_ne!(first[5], next[5]);
        }
    }
}

// Read only the outer arguments of each emitted literal (heads AND conditions,
// including negated goals). Quoted atoms, dependency lists and identities can
// contain commas, and a superseding source can also contain parentheses.
type Atom<'a> = (&'a str, Vec<&'a str>);
fn atoms(mut line: &str) -> Vec<Atom<'_>> {
    let mut result = Vec::new();
    while let Some((_, tail)) = line.split_once("guideline_") {
        let (name, rest) = tail.split_once('(').unwrap();
        let mut args = Vec::new();
        let (mut start, mut depth, mut quoted) = (0, 0, false);
        let mut it = rest.char_indices();
        loop {
            let (i, c) = it.next().unwrap_or_else(|| panic!("unterminated {line}"));
            match c {
                '\'' => quoted = !quoted,
                '\\' if quoted => {
                    it.next().unwrap();
                }
                _ if quoted => (),
                '(' | '[' => depth += 1,
                ',' | ')' if depth == 0 => {
                    args.push(rest[start..i].trim().trim_matches('\''));
                    start = i + 1;
                    if c == ')' {
                        break;
                    }
                }
                ')' | ']' => depth -= 1,
                _ => (),
            }
        }
        result.push((name, args));
        line = &rest[start..];
    }
    result
}

// Unique in the CDC table, not necessarily in a future guideline. An ambiguity
// must stop the census rather than let it pick whichever row is already covered.
fn lookup<'a>(table: &'a str, kind: &str, word: &str, value: &str) -> &'a str {
    let mut choices = table.lines().skip(1).filter(|row| {
        let mut f = row.split('\t');
        let [k, w, v] = std::array::from_fn(|_| f.next().unwrap());
        k == kind && (word.is_empty() || w == word) && (value.is_empty() || v == value)
    });
    let row = choices
        .next()
        .unwrap_or_else(|| panic!("missing row {kind} {word} {value}"));
    assert!(
        choices.next().is_none(),
        "ambiguous row {kind} {word} {value}"
    );
    row
}

fn typed<'a>(table: &'a str, pl: &str) -> BTreeSet<&'a str> {
    let mut rows = BTreeSet::new();
    let mut need = |kind: &str, word: &str, value: &str| {
        rows.insert(lookup(table, kind, word, value));
    };
    let mut group = |ts: &[Atom<'_>], heads: bool| {
        for (name, f) in ts {
            match *name {
                "grade" => need(f[2], "", f[3]),
                "qualifier" => need("qualifier", f[3], f[2]),
                "supersession" => need("supersession", f[0], ""),
                "judgment" => need("judgment", f[2], ""),
                // A negated guard in the body is not an exclusion record.
                "exclusion" if heads => {
                    need("scope", "", f[0]);
                    need("exclusion", "", "");
                }
                "preference" => {
                    if f[3] != "none" {
                        need("alternative", "", "");
                    }
                    let mut adjective = false;
                    for (n, g) in ts {
                        if *n == "property"
                            && table
                                .lines()
                                .any(|row| row == format!("preference\t{}\tpreferred", g[2]))
                        {
                            need("preference", g[2], "");
                            adjective = true;
                        }
                    }
                    assert!(
                        f[3] != "none" || adjective,
                        "preference without adjective: {f:?}"
                    );
                }
                // Converted conditions use a variable in unit/3 and give the
                // authored unit as the sixth argument of satisfies/6 instead.
                "unit" if f[2].starts_with(|c: char| c.is_ascii_lowercase()) => {
                    need("unit", "", f[2])
                }
                "satisfies" if f.len() == 6 => need("unit", "", f[5]),
                "interval" | "order" => {
                    // Both for and during map to duration. The pp that shares
                    // context, event + object disambiguates them.
                    let prep = ts
                        .iter()
                        .find(|(n, g)| *n == "pp" && g[..2] == f[..2] && g[3] == f[3])
                        .unwrap_or_else(|| panic!("no matching pp: {name} {f:?}"));
                    need("relation", prep.1[2], f[2]);
                }
                "recurrence" => need("spacing", "", ""),
                "recurrence_window" => {
                    need("spacing", "", "");
                    need("window", "", "");
                }
                "frequency" | "range" => need(name, "", ""),
                "cardinality" if f[3] == "about" => need("approximation", "", ""),
                _ => (),
            }
        }
    };
    for sentence in pl.split("\n% S").skip(1) {
        let mut heads = Vec::new();
        for line in sentence.lines().skip(1).filter(|l| !l.is_empty()) {
            assert!(line.starts_with("guideline_"), "{line}");
            let mut terms = atoms(line);
            heads.push(terms.remove(0));
            group(&terms, false);
        }
        group(&heads, true);
    }
    rows
}

fn census(src: &Path, id: &str, cdc: bool) -> [usize; 4] {
    let r = Repo::empty();
    let dir = src.join("guidelines").join(id);
    let table = fs::read_to_string(dir.join("vocabulary.tsv")).unwrap();
    let manifest = run(r.ckc().arg("derive-review-manifest").arg(&dir), 0);
    run(r.ckc().args(["ui", "render", "out"]).arg(src), 0);
    let mut counts = [0; 4];
    let docs = |area: &str| {
        fs::read_dir(dir.join(area))
            .unwrap()
            .map(|e| {
                e.unwrap()
                    .path()
                    .file_stem()
                    .unwrap()
                    .to_str()
                    .unwrap()
                    .to_owned()
            })
            .collect::<BTreeSet<_>>()
    };
    let ids = docs("ace");
    assert_eq!(docs("pl"), ids);
    assert_eq!(manifest.lines().count(), ids.len() + 2);
    for doc in ids {
        let ace = fs::read(dir.join(format!("ace/{doc}.ace"))).unwrap();
        let rows =
            String::from_utf8(check_word_rows(table.as_bytes(), doc.as_bytes(), &ace)).unwrap();
        let f = fields(&manifest, &doc);
        assert_eq!(f[4], hash(&rows), "{doc}: words");
        assert_eq!(f[5], hash(block(&f)), "{doc}: bundle");
        let page = r.read(&format!("out/g/{id}/doc/{doc}.html"));
        assert_eq!(hidden(&page, "review_sha256"), f[5], "{doc}");
        let covered = |row: &str| {
            assert!(
                rows.lines().any(|r| r == row),
                "{doc} missing {row:?} in {rows:?}"
            )
        };
        let words: BTreeSet<_> = page
            .split("<button ")
            .skip(1)
            .map(|part| part.split_once('>').unwrap().0)
            .filter_map(|attrs| attrs.split_once("data-w=\""))
            .map(|(_, rest)| rest.split_once('"').unwrap().0)
            .collect();
        for word in &words {
            let mut matches = table
                .lines()
                .skip(1)
                .filter(|row| {
                    let mut f = row.split('\t');
                    matches!(
                        f.next(),
                        Some(
                            "strength"
                                | "evidence"
                                | "preference"
                                | "alternative"
                                | "qualifier"
                                | "scope"
                                | "exclusion"
                                | "judgment"
                        )
                    ) && f.next() == Some(*word)
                })
                .peekable();
            assert!(
                matches.peek().is_some(),
                "{doc}: unexplained reading {word}"
            );
            for row in matches {
                covered(row);
            }
        }
        let notice = page.contains("<section class=\"superseded\">");
        if notice {
            covered(lookup(&table, "supersession", &doc, ""));
        }
        counts[0] += 1;
        counts[1] += words.len();
        counts[2] += usize::from(notice);
        if cdc {
            let pl = fs::read_to_string(dir.join(format!("pl/{doc}.pl"))).unwrap();
            let facts = typed(&table, &pl);
            counts[3] += facts.len();
            for row in facts {
                covered(row);
            }
        }
    }
    counts
}

#[test]
fn p5_cdc_pages_and_typed_clauses() {
    let stats = census(&root(), "cdc-2022-opioid", true);
    eprintln!("CDC [documents, reading pairs, notices, typed pairs]: {stats:?}");
    assert!(stats[0] >= 494 && stats[1] >= 393 && stats[2] > 0 && stats[3] >= 492);
}

#[test]
fn p5_green_pages_with_a_table() {
    let mut stats = BTreeMap::new();

    for case in fs::read_dir(root().join("tests/ui/green")).unwrap() {
        let case = case.unwrap().path();
        let src = case.join("tree");
        if !src.join("guidelines").is_dir() {
            continue;
        }
        for guideline in fs::read_dir(src.join("guidelines")).unwrap() {
            let guideline = guideline.unwrap().path();
            if guideline.join("vocabulary.tsv").is_file() {
                let id = guideline.file_name().unwrap().to_str().unwrap();
                stats.insert(guideline.clone(), census(&src, id, false));
            }
        }
    }
    eprintln!(
        "green [documents, reading pairs, notices, typed pairs]: {:?}",
        stats.values().collect::<Vec<_>>()
    );
    assert!(
        stats.len() >= 4 && stats.values().any(|s| s[2] > 0),
        "{stats:?}"
    );
}
