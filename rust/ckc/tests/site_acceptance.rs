// Contract rsm P2/P3/P6: snapshot isolation + archives, first fault and render rollback. No admitted tree
// gives P3's dangling link (a page links what the same inventory renders): `ui/pages.rs`'s own tests rank it.
// CKC_RSM_TEST_BIN selects a prebuilt ckc. CKC_JOBS is set per child.
#![cfg(target_os = "linux")]

#[path = "../../../tests/frozen-pages/frm.rs"]
mod frm;
#[path = "../../../tests/frozen-pages/rvk.rs"]
mod rvk;

use sha2::{Digest, Sha256};
use std::env;
use std::fs::{self, Permissions};
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

const FIXTURE: &str = "../../tests/ui/green/multi-guideline-order";
const TOKEN: &str = "0000000000000000000000000000000000000000000000000000000000000000";
const NOW: &str = "2026-12-25T00:00:00Z";
const LEDGER: &str = "audit/adjudication.tsv";
const A_DOC: &str = "/g/a/doc/a10-doc.html";
const B_DOC: &str = "/g/b/doc/shared.html";
const METERS: &str = "ui: a docs=1 regions=1 pages=3\nui: a-2 docs=1 regions=1 pages=3\nui: b docs=1 regions=1 pages=3\nui: ok 3 guidelines 10 pages\n";
const GIT_ENV: [(&str, &str); 9] = [
    ("GIT_CONFIG_GLOBAL", "/dev/null"),
    ("GIT_CONFIG_SYSTEM", "/dev/null"),
    ("GIT_AUTHOR_NAME", "fixture"),
    ("GIT_AUTHOR_EMAIL", "fixture@localhost"),
    ("GIT_COMMITTER_NAME", "fixture"),
    ("GIT_COMMITTER_EMAIL", "fixture@localhost"),
    ("GIT_AUTHOR_DATE", "2026-01-01T00:00:00+00:00"),
    ("GIT_COMMITTER_DATE", "2026-01-01T00:00:00+00:00"),
    ("GIT_DEFAULT_HASH", "sha1"),
];

fn hash(s: &str) -> String {
    Sha256::digest(s.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(FIXTURE)
}

fn write(path: &Path, bytes: impl AsRef<[u8]>) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, bytes).unwrap();
}

fn rename(path: &str) -> String {
    path.replace("/a-10/", "/a/").replace("/z/", "/b/")
}

#[track_caller]
fn success(out: Output) -> String {
    assert!(out.status.success() && out.stderr.is_empty(), "{out:?}");
    String::from_utf8(out.stdout).unwrap()
}

struct Site(PathBuf);
impl Drop for Site {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

impl Site {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../target");
        fs::create_dir_all(&root).unwrap();
        let path = root.canonicalize().unwrap().join(format!(
            "site-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        let site = Self(path);
        // Keep the fixture's reverse creation order and shared docid in a-2 and b.
        let fx = fixture();
        for rel in fs::read_to_string(fx.join("tree-order.txt"))
            .unwrap()
            .lines()
        {
            write(
                &site.0.join("tree").join(rename(rel)),
                fs::read(fx.join("tree").join(rel)).unwrap(),
            );
        }
        fs::create_dir(site.file("a", "queries")).unwrap();
        site
    }

    fn file(&self, id: &str, path: &str) -> PathBuf {
        self.0.join("tree/guidelines").join(id).join(path)
    }

    fn commit(&self) -> String {
        let git = |args: &[&str]| {
            success(
                Command::new("git")
                    .args(args)
                    .current_dir(self.0.join("tree"))
                    .envs(GIT_ENV)
                    .output()
                    .unwrap(),
            )
        };
        git(&["init", "-q", "-b", "main"]);
        git(&["add", "-A"]);
        git(&["commit", "-qm", "fixture corpus"]);
        git(&["rev-parse", "HEAD"]).trim().to_owned()
    }

    fn ui(&self, jobs: &str, limit: bool) -> Command {
        let bin =
            env::var_os("CKC_RSM_TEST_BIN").unwrap_or_else(|| env!("CARGO_BIN_EXE_ckc").into());
        let mut cmd = if limit {
            // RLIMIT_FSIZE gives a real short write even as root. Ignore SIGXFSZ
            // so ckc receives EFBIG and can do its ordinary error cleanup.
            let mut cmd = Command::new("bash");
            cmd.args([
                "-c",
                r#"trap '' XFSZ; ulimit -f 8 || exit 2; exec "$@""#,
                "_",
            ])
            .arg(bin);
            cmd
        } else {
            Command::new(bin)
        };
        cmd.current_dir(&self.0)
            .envs(GIT_ENV)
            .env("LC_ALL", "C")
            .env("TMPDIR", &self.0)
            .env("GIT_CEILING_DIRECTORIES", &self.0)
            .env("CKC_JOBS", jobs)
            .arg("ui");
        cmd
    }

    fn request(&self, method: &str, path: &str) -> Command {
        let mut cmd = self.ui("4", false);
        cmd.args([
            "request", method, path, "tree", "--token", TOKEN, "--now", NOW,
        ]);
        cmd
    }

    fn get(&self, path: &str, status: u16) -> String {
        let raw = success(
            self.request("GET", path)
                .args(["--commit", &TOKEN[..40]])
                .output()
                .unwrap(),
        );
        assert_eq!(
            raw.lines().next().unwrap(),
            format!("HTTP {status}"),
            "GET {path}"
        );
        raw
    }

    fn render(&self, jobs: &str, dest: &str, limit: bool) -> Output {
        self.ui(jobs, limit)
            .args(["render", dest, "tree"])
            .output()
            .unwrap()
    }
}

#[derive(Debug, Clone, Copy)]
enum Fault {
    Coverage,
    Ledger,
    Link,
}
impl Fault {
    fn plant(self, site: &Site) -> String {
        match self {
            Self::Coverage => write(&site.file("a-2", "coverage.tsv"), "broken\n"),
            Self::Link => symlink("coverage.tsv", site.file("a-2", "link")).unwrap(),
            Self::Ledger => (),
        }
        let head = site.commit();
        if matches!(self, Self::Ledger) {
            let path = site.file("a-2", LEDGER);
            fs::remove_file(&path).unwrap();
            fs::create_dir(path).unwrap();
        }
        head
    }

    // SHA-256 of the entire ui request stdout, including the HTTP envelope,
    // on the pre-rsm program; the diagnostic comment distinguishes all three.
    fn refusal(self) -> &'static str {
        match self {
            Self::Coverage => "06e0303b9d544950a486ce406cc96359aa99ba089946eee012af4017b3b5db19",
            Self::Ledger => "58bfcfee11e3c94dd020ea5904dbbd84df44cb8796631593ff72016482a65871",
            Self::Link => "d1b8da393c9b7489ee6380a432d99362be6ddb30aad604cb57c5aa059949d20a",
        }
    }
}

const FAULTS: [Fault; 3] = [Fault::Coverage, Fault::Ledger, Fault::Link];

#[test]
fn p2_own_and_global_refusals_keep_their_bytes() {
    for fault in FAULTS {
        let site = Site::new();
        fault.plant(&site);
        for path in [
            "/",
            "/index.html",
            "/g/zz/",
            "/g/a-2/",
            "/g/a-2/index.html",
            "/g/a-2/records.html",
            "/g/a-2/doc/shared.html",
            "/g/a-2/source/evidence.txt",
        ] {
            assert_eq!(
                hash(&frm::map(&rvk::map(&site.get(path, 500), false), false)),
                fault.refusal(),
                "{fault:?} {path}"
            );
        }
    }
}

#[test]
fn p2_other_pages_equal_the_sound_twin() {
    let twin = Site::new();
    twin.commit();
    let pages = [
        "/g/a/",
        "/g/a/index.html",
        "/g/a/records.html",
        A_DOC,
        "/g/a/source/evidence.txt",
        "/g/b/",
        "/g/b/index.html",
        "/g/b/records.html",
        B_DOC,
        "/g/b/source/evidence.txt",
    ]
    .map(|path| (path, twin.get(path, 200)));
    for fault in FAULTS {
        let site = Site::new();
        fault.plant(&site);
        for (path, expected) in &pages {
            assert_eq!(
                hash(&site.get(path, 200)),
                hash(expected),
                "{fault:?} {path}"
            );
        }
    }
}

fn decide(site: &Site, head: &str, gid: &str, doc: &str, path: &str) -> String {
    let page = success(site.request("GET", path).output().unwrap());
    assert!(
        page.starts_with("HTTP 200\n"),
        "{path}: {:?}",
        page.lines().next()
    );
    let ledger = site.file(gid, LEDGER);
    let header = "# format: docid<TAB>review_sha256<TAB>ace_commit<TAB>verdict<TAB>reviewer<TAB>date<TAB>comment\n";
    let before = if gid == "a" {
        assert!(!ledger.try_exists().unwrap());
        header.to_owned()
    } else {
        fs::read_to_string(&ledger).unwrap()
    };
    let rows = before.strip_prefix(header).unwrap();
    let decided = if rows.is_empty() {
        "absent".to_owned()
    } else {
        hash(rows)
    };
    let manifest = fs::read_to_string(site.file(gid, "audit/review-manifest.tsv")).unwrap();
    let review = manifest
        .lines()
        .last()
        .unwrap()
        .rsplit('\t')
        .next()
        .unwrap();
    let mut body = "verdict=approved&reviewer=Reviewer&comment=hello".to_owned();
    for (name, value) in [
        ("csrf", TOKEN),
        ("commit", head),
        ("review_sha256", review),
        ("ledger_sha256", &decided),
    ] {
        assert_eq!(
            page.matches(&format!(
                r#"<input type="hidden" name="{name}" value="{value}">"#
            ))
            .count(),
            1,
            "{path} {name}"
        );
        body.push_str(&format!("&{name}={value}"));
    }
    let post = |form: &str| {
        success(
            site.request("POST", path)
                .args([
                    "--header",
                    "Content-Type:application/x-www-form-urlencoded",
                    "--body",
                    form,
                ])
                .output()
                .unwrap(),
        )
    };
    let stale = post(&body.replace(review, TOKEN));
    assert!(
        stale.starts_with("HTTP 409\n") && stale.contains("<!-- ui: verdict: subject changed -->")
    );
    let raw = post(&body);
    assert!(
        raw.starts_with("HTTP 303\n"),
        "POST {path}: {:?}",
        raw.lines().next()
    );
    let replay = post(&body);
    assert!(
        replay.starts_with("HTTP 409\n") && replay.contains("<!-- ui: verdict: ledger changed -->")
    );
    assert_eq!(
        fs::read_to_string(ledger).unwrap(),
        format!("{before}{doc}\t{review}\t{head}\tapproved\tReviewer\t{NOW}\thello\n")
    );
    raw
}

#[test]
fn p2_decisions_and_conflicts_are_local() {
    let decisions = |site: &Site, head: &str| {
        [
            decide(site, head, "a", "a10-doc", A_DOC),
            decide(site, head, "b", "shared", B_DOC),
        ]
    };
    let twin = Site::new();
    let expected = decisions(&twin, &twin.commit());
    for fault in FAULTS {
        let site = Site::new();
        let got = decisions(&site, &fault.plant(&site));
        assert!(got == expected, "{fault:?}: POST answers differ");
    }
}

#[test]
fn p2_archives_only_the_selected_paths() {
    let site = Site::new();
    let head = site.commit();
    let wrapper = site.0.join("git");
    let log = site.0.join("git.log");
    // One printf = one line, even for the parallel index workers. All fixture
    // arguments following 'archive' contain neither a tab nor a line break.
    write(
        &wrapper,
        r#"#!/bin/sh
IFS=$(printf '\t')
printf '%s\n' "$*" >> "$SITE_LOG"
PATH=$SITE_PATH exec git "$@"
"#,
    );
    fs::set_permissions(&wrapper, Permissions::from_mode(0o755)).unwrap();
    let old = env::var_os("PATH").unwrap();
    let paths =
        env::join_paths(std::iter::once(site.0.clone()).chain(env::split_paths(&old))).unwrap();
    for (path, ids) in [
        (A_DOC, &["a"][..]),
        (B_DOC, &["b"]),
        ("/", &["a", "a-2", "b"]),
    ] {
        fs::write(&log, "").unwrap();
        let raw = success(
            site.request("GET", path)
                .env("PATH", &paths)
                .env("SITE_LOG", &log)
                .env("SITE_PATH", &old)
                .output()
                .unwrap(),
        );
        assert!(raw.starts_with("HTTP 200\n"));
        let calls = fs::read_to_string(&log).unwrap();
        let mut archives: Vec<_> = calls
            .lines()
            .filter_map(|line| {
                let mut args = line.split('\t');
                args.find(|arg| *arg == "archive")?;
                let mut positional = vec![];
                while let Some(arg) = args.next() {
                    match arg {
                        "-o" | "--output" => {
                            args.next().expect("output file");
                        }
                        "--" => (),
                        arg if arg.starts_with("--format=") || arg.starts_with("--output=") => (),
                        arg => positional.push(arg),
                    }
                }
                assert_eq!(positional.len(), 2, "{line}");
                assert_eq!(positional[0], head);
                Some(positional[1])
            })
            .collect();
        archives.sort();
        assert_eq!(
            archives,
            ids.iter()
                .map(|id| format!("guidelines/{id}"))
                .collect::<Vec<_>>(),
            "{path}"
        );
    }
}

#[derive(Clone, Copy, Debug)]
enum Defect {
    Missing,
    Malformed,
    Ace,
    Payload,
    Index,
    Title,
}
impl Defect {
    fn plant(self, site: &Site, id: &str) {
        let file = |name: &str| site.file(id, name);
        let doc = if id == "a" { "a10-doc" } else { "shared" };
        match self {
            Self::Missing => fs::remove_file(file("coverage.tsv")).unwrap(),
            Self::Malformed => write(&file("coverage.tsv"), "broken\n"),
            Self::Ace => write(&file(&format!("ace/{doc}.ace")), "Change.\n"),
            Self::Payload => {
                let evidence = file("source/evidence.txt");
                let original = fs::read_to_string(&evidence).unwrap();
                assert!(original.contains("Payload"));
                write(&evidence, original.replace("Payload", "Words"));
            }
            // Reading absent from the ACE → only the guideline index contains it.
            Self::Index => write(
                &file("vocabulary.tsv"),
                "# format: kind\tlemma\tvalue\nqualifier\tsha256\tfocus\n",
            ),
            // A title reaches every page of the guideline + the root index; doc/ sorts first.
            Self::Title => write(&file("README.md"), "# title sha256\n"),
        }
    }
}

// The order = the pre-rsm program's. A page invariant grades check only.
fn check_order(plants: &[(&str, Defect)], line: &str) {
    let site = Site::new();
    for &(id, defect) in plants {
        defect.plant(&site, id);
    }
    for jobs in ["1", "4"] {
        for render in [false, true] {
            let out = if render {
                site.render(jobs, &format!("out-{jobs}"), false)
            } else {
                site.ui(jobs, false)
                    .args(["check", "tree"])
                    .output()
                    .unwrap()
            };
            let label = format!("{plants:?}, jobs={jobs}, render={render}");
            if render && line.starts_with("ui: page invariant failed:") {
                assert_eq!(success(out), METERS, "{label}");
            } else {
                assert_eq!(out.status.code(), Some(1), "{label}: {out:?}");
                assert!(out.stdout.is_empty(), "{label}: {out:?}");
                assert_eq!(
                    String::from_utf8(out.stderr).unwrap(),
                    format!("{line}\n"),
                    "{label}"
                );
            }
        }
    }
}

#[test]
fn p3_load_before_documents_before_pages() {
    use Defect::*;
    let missing = "ui: viewmodel: b missing coverage.tsv";
    let malformed = "ui: viewmodel: a-2 malformed coverage row: broken";
    let ace = "ui: digest mismatch: a10-doc ace";
    check_order(&[("a", Ace), ("b", Missing)], missing);
    check_order(&[("a", Ace), ("a-2", Index), ("b", Missing)], missing);
    check_order(&[("a", Ace), ("a-2", Malformed), ("b", Missing)], malformed);
    check_order(
        &[("a", Missing), ("a-2", Malformed)],
        "ui: viewmodel: a missing coverage.tsv",
    );
    check_order(&[("a", Ace), ("b", Payload)], ace);
    check_order(
        &[("a-2", Ace), ("b", Payload)],
        "ui: digest mismatch: shared ace",
    );
    check_order(
        &[("a", Index), ("b", Payload)],
        "ui: digest mismatch: shared payload",
    );
}

#[test]
fn p3_page_faults_in_path_byte_order() {
    use Defect::*;
    // Guideline ids sort a before a-2; page paths sort g/a-2/ before g/a/.
    check_order(
        &[("a", Index), ("b", Title)],
        "ui: page invariant failed: g/a/index.html copy-sha256",
    );
    check_order(
        &[("a", Title), ("a-2", Index), ("b", Title)],
        "ui: page invariant failed: g/a-2/index.html copy-sha256",
    );
    check_order(
        &[("a", Index), ("a-2", Title), ("b", Index)],
        "ui: page invariant failed: g/a-2/doc/shared.html copy-sha256",
    );
    check_order(
        &[("a", Title), ("b", Title)],
        "ui: page invariant failed: g/a/doc/a10-doc.html copy-sha256",
    );
}

// A reviewer writes any text (contract ldg): no word of a name or a comment is the program's copy,
// and compiled Prolog is a file's text. Both once failed the check of the whole site.
#[test]
fn p3_data_fires_no_page_invariant() {
    let site = Site::new();
    let words = "See SHA256 0123456789abcdef a1b2c3d ace(x) style=APA tabindex=0 bundle differs";
    let ledger = site.file("a-2", LEDGER);
    let row = fs::read_to_string(&ledger).unwrap();
    write(
        &ledger,
        format!("{}{words}\n", row.strip_suffix('\n').unwrap()),
    );
    write(&site.file("a", "pl/a10-doc.pl"), format!("{words}\n"));
    let out = site
        .ui("1", false)
        .args(["check", "tree"])
        .output()
        .unwrap();
    assert_eq!(success(out), format!("{METERS}ui: check ok\n"));
    assert!(site.get("/g/a-2/records.html", 200).contains(words));
}

fn rollback(site: &Site, limit: bool) {
    for jobs in ["1", "4"] {
        for existing in [false, true] {
            let dest = format!("parent-{jobs}-{existing}/sub/site");
            let out = site.0.join(&dest);
            let parent = out.ancestors().nth(2).unwrap();
            assert!(!parent.try_exists().unwrap());
            if existing {
                fs::create_dir_all(&out).unwrap()
            }
            let result = site.render(jobs, &dest, limit);
            assert_eq!(result.status.code(), Some(1), "{result:?}");
            assert!(result.stdout.is_empty(), "{result:?}");
            let error = String::from_utf8(result.stderr).unwrap();
            if limit {
                assert!(error.contains("File too large"), "{error}")
            } else {
                assert_eq!(error, "ui: digest mismatch: shared payload\n");
            }
            if existing {
                assert_eq!(fs::read_dir(&out).unwrap().count(), 0, "{dest}")
            } else {
                assert!(!parent.try_exists().unwrap(), "new parent remains: {dest}");
            }
        }
    }
}

#[test]
fn p6_last_guideline_rollback() {
    let site = Site::new();
    Defect::Payload.plant(&site, "b");
    rollback(&site, false);
}

#[test]
fn p6_short_write_rollback() {
    rollback(&Site::new(), true);
}

fn inventory(root: &Path) -> Vec<String> {
    fn walk(dir: &Path, rel: &str, out: &mut Vec<String>) {
        for item in fs::read_dir(dir).unwrap() {
            let item = item.unwrap();
            let ty = item.file_type().unwrap();
            assert!(ty.is_dir() || ty.is_file());
            let path = format!("{rel}{}", item.file_name().to_str().unwrap());
            if ty.is_dir() {
                walk(&item.path(), &format!("{path}/"), out);
            }
            out.push(path);
        }
    }
    let mut paths = vec![];
    walk(root, "", &mut paths);
    paths.sort();
    paths
}

#[test]
fn p6_complete_site_only() {
    let site = Site::new();
    let golden = fixture().join("golden");
    let paths = inventory(&golden);
    let mut expected: Vec<_> = paths
        .iter()
        .map(|path| {
            rename(&format!("{path}/"))
                .trim_end_matches('/')
                .to_string()
        })
        .collect();
    expected.sort();
    for existing in [false, true] {
        let dest = format!("parent/{existing}");
        let dir = site.0.join(&dest);
        if existing {
            fs::create_dir_all(&dir).unwrap()
        }
        assert_eq!(success(site.render("4", &dest, false)), METERS);
        assert_eq!(inventory(&dir), expected);
        for path in &paths {
            if golden.join(path).is_file() {
                let mut bytes = fs::read_to_string(golden.join(path)).unwrap();
                if path == "index.html" {
                    bytes = rename(&bytes);
                }
                assert_eq!(
                    hash(&fs::read_to_string(dir.join(rename(path))).unwrap()),
                    hash(&bytes),
                    "{path}"
                );
            }
        }
    }
}
