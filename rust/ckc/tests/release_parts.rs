// The tracked release manifest cut by guideline + the streamed archive (contract rsp P2, P3, P5, P6): a
// planted repository of six guidelines, each file of the set against the bag's own manifest, each fault of
// HEAD's set against `ckc dist build`, each fault of the working files against `ckc release-manifest`, the
// builder's peak memory. `ckc check`'s reader = the `release-part-*` rows of `check_mutants`, the bag itself
// = `dist_cases`. CKC_RELEASE_PARTS_BIN names another program.
use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

const PARTS: &str = "release-manifest/guidelines";
const SHARED: &str = "release-manifest/shared.tsv";
// guideline, rights profile, documents: ids in prefix relation, one spelled like a tag file, one like the
// shared part; a document id says nothing about its guideline.
const CORPUS: [(&str, &str, &[&str]); 6] = [
    ("f", "reconstructable", &["b-1"]),
    ("g", "redistributable", &["a-9", "m-1"]),
    ("g-a", "redistributable", &["a-1"]),
    ("h", "restricted", &["a-5"]),
    ("notice", "redistributable", &["z-1"]),
    ("shared", "redistributable", &["c-1"]),
];

struct Scratch(PathBuf);
impl Scratch {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("ckc-parts-{}-{n}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).ok();
    }
}

fn program() -> PathBuf {
    std::env::var_os("CKC_RELEASE_PARTS_BIN")
        .map_or_else(|| PathBuf::from(env!("CARGO_BIN_EXE_ckc")), PathBuf::from)
}
fn command(repo: &Path, program: &Path, args: &[&str]) -> Command {
    let mut command = Command::new(program);
    command.current_dir(repo).args(args);
    for (key, value) in [
        ("GIT_CONFIG_GLOBAL", "/dev/null"),
        ("GIT_CONFIG_SYSTEM", "/dev/null"),
        ("GIT_AUTHOR_NAME", "fixture"),
        ("GIT_AUTHOR_EMAIL", "fixture@localhost"),
        ("GIT_COMMITTER_NAME", "fixture"),
        ("GIT_COMMITTER_EMAIL", "fixture@localhost"),
        ("GIT_AUTHOR_DATE", "2026-01-01T00:00:00+00:00"),
        ("GIT_COMMITTER_DATE", "2026-01-01T00:00:00+00:00"),
    ] {
        command.env(key, value);
    }
    command
}
fn ckc(repo: &Path, args: &[&str]) -> Output {
    command(repo, &program(), args).output().unwrap()
}
fn git(repo: &Path, args: &[&str]) -> Vec<u8> {
    let out = command(repo, Path::new("git"), args).output().unwrap();
    assert!(out.status.success(), "git {args:?}: {out:?}");
    out.stdout
}
fn commit(repo: &Path) {
    git(repo, &["add", "-A"]);
    git(repo, &["commit", "-q", "--allow-empty", "-m", "fixture"]);
}
fn put(repo: &Path, path: &str, bytes: impl AsRef<[u8]>) {
    let path = repo.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, bytes).unwrap();
}
fn rights(repo: &Path, gid: &str, profile: &str) {
    put(
        repo,
        &format!("guidelines/{gid}/rights.tsv"),
        format!(
            "profile\tstatement\turl\tretrieved\tnote\n{profile}\tFixture.\thttps://example.invalid/{gid}\t2026-01-01\t\n"
        ),
    );
}
fn plant(repo: &Path) {
    fs::create_dir(repo).unwrap();
    git(repo, &["init", "-q", "-b", "main"]);
    for (path, text) in [
        (
            "docs/REFERENCE.md",
            "# KB\n\n## Compiled Prolog schema\n\nFixture.\n",
        ),
        ("NOTICE", "Fixture notice.\n"),
        ("LICENSE", "Fixture license.\n"),
        ("vendor/ape/prolog/ace_to_pl.pl", "% compiler\n"),
        ("vendor/clex/clex_lexicon.pl", "% lexicon\n"),
        ("guidelines/schema.pl", "% schema\n"),
    ] {
        put(repo, path, text);
    }
    for (gid, profile, docs) in CORPUS {
        rights(repo, gid, profile);
        put(
            repo,
            &format!("guidelines/{gid}/README.md"),
            format!("# {gid}\n"),
        );
        put(repo, &format!("guidelines/{gid}/source/original.txt"), gid);
        let digest = "0".repeat(64);
        let mut review = "# fixture\n".to_owned();
        for doc in docs {
            let row = [digest.as_str(); 5].join("\t");
            review += &format!("{doc}\t{row}\n");
            put(
                repo,
                &format!("guidelines/{gid}/pl/{doc}.pl"),
                "guideline_schema_version(2).\n",
            );
        }
        put(
            repo,
            &format!("guidelines/{gid}/audit/review-manifest.tsv"),
            review,
        );
    }
}
// The planted repository with its manifest written + committed.
fn ready(scratch: &Scratch) -> PathBuf {
    let repo = scratch.0.join("repo");
    plant(&repo);
    commit(&repo);
    write(&repo);
    commit(&repo);
    repo
}
fn write(repo: &Path) {
    let out = ckc(repo, &["release-manifest"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "ckc: release-manifest 5 guidelines 30 members\n"
    );
}
fn tracked(repo: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut files = BTreeMap::new();
    for dir in ["release-manifest", PARTS] {
        for entry in fs::read_dir(repo.join(dir)).into_iter().flatten() {
            let entry = entry.unwrap();
            if entry.file_type().unwrap().is_file() {
                let path = format!("{dir}/{}", entry.file_name().to_str().unwrap());
                files.insert(path, fs::read(entry.path()).unwrap());
            }
        }
    }
    files
}
fn part(gid: &str) -> String {
    format!("{PARTS}/{gid}.tsv")
}

#[test]
fn each_row_of_the_bag_stands_in_its_guidelines_file() {
    let scratch = Scratch::new();
    let repo = ready(&scratch);
    let out = ckc(&repo, &["dist", "build", "../out"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let archive = fs::read_dir(scratch.0.join("out"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| p.to_str().unwrap().ends_with(".tar.gz"))
        .unwrap();
    let member = "*/release-manifest.tsv";
    let whole = Command::new("tar")
        .args(["-xzO", "--wildcards", "-f"])
        .args([&archive, Path::new(member)])
        .output()
        .unwrap();
    assert!(whole.status.success(), "{whole:?}");
    let whole = String::from_utf8(whole.stdout).unwrap();
    // The owner of a row, from the plant alone.
    let owner = |row: &str| {
        let fields: Vec<&str> = row.split('\t').collect();
        CORPUS.iter().find_map(|(gid, _, docs)| {
            let own = match fields[0] {
                "member" | "source" => fields[1].starts_with(&format!("data/guidelines/{gid}/")),
                "label" => docs.contains(&fields[1]),
                _ => false,
            };
            own.then(|| part(gid))
        })
    };
    let mut want: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    for row in whole.lines() {
        want.entry(owner(row).unwrap_or(SHARED.to_owned()))
            .or_default()
            .extend_from_slice(format!("{row}\n").as_bytes());
    }
    assert_eq!(tracked(&repo), want);
    let names: Vec<_> = want.keys().map(String::as_str).collect();
    let gids = ["f", "g-a", "g", "notice", "shared"].map(part);
    let mut all: Vec<_> = gids.iter().map(String::as_str).collect();
    all.push(SHARED);
    assert_eq!(names, all, "a guideline that is held back has no file");
    for (gid, kinds) in [("f", "member source label"), ("g", "member label")] {
        for kind in kinds.split(' ') {
            let text = String::from_utf8_lossy(&want[&part(gid)]);
            assert!(text.contains(&format!("{kind}\t")), "{gid}: {kind}");
        }
    }
}

// A git attribute can leave a tracked file out of the archive that the members come from, or rewrite
// it there: the export refuses instead of naming fewer or other bytes than HEAD holds.
#[test]
fn an_archive_attribute_neither_drops_nor_rewrites_a_member() {
    let document = "guidelines/g/pl/a-9.pl";
    for (attribute, why) in [
        ("export-ignore", format!("member-not-archived {document}")),
        ("export-subst", format!("member-rewritten {document}")),
    ] {
        let scratch = Scratch::new();
        let repo = ready(&scratch);
        let text = "guideline_schema_version(2).\n% $Format:%H$\n";
        put(&repo, document, text);
        commit(&repo);
        assert_eq!(ckc(&repo, &["release-manifest"]).status.code(), Some(0));
        let kept = tracked(&repo);
        put(&repo, ".gitattributes", format!("{document} {attribute}\n"));
        commit(&repo);
        let line = format!("dist: {why}\n");
        for (args, said) in [
            (&["release-manifest"][..], [&format!("ckc: {line}"), ""]),
            (&["dist", "build", "../out"], ["", &line]),
        ] {
            let out = ckc(&repo, args);
            assert_eq!(out.status.code(), Some(1), "{attribute}: {out:?}");
            let got = [&out.stdout, &out.stderr].map(|b| String::from_utf8_lossy(b));
            assert_eq!(got, said, "{attribute} {args:?}");
        }
        assert_eq!(tracked(&repo), kept, "{attribute}");
    }
}

#[test]
fn the_build_refuses_each_fault_of_the_committed_set() {
    type Fault = fn(&Path);
    fn change(repo: &Path, path: &str, f: impl Fn(String) -> String) {
        let text = fs::read_to_string(repo.join(path)).unwrap();
        let new = f(text.clone());
        assert_ne!(text, new, "{path}: nothing planted");
        fs::write(repo.join(path), new).unwrap();
    }
    fn last(text: &str) -> String {
        text.lines().last().unwrap().to_owned() + "\n"
    }
    let g_readme = "data/guidelines/g/README.md";
    let faults: [(&str, Fault, String); 11] = [
        (
            "a stale row",
            |r| {
                change(r, &part("g"), |t| {
                    t.replacen("README.md\t", "README.md\t0", 1)
                })
            },
            g_readme.into(),
        ),
        (
            "a missing part",
            |r| fs::remove_file(r.join(part("g"))).unwrap(),
            g_readme.into(),
        ),
        (
            "a link for a part",
            |r| {
                fs::rename(r.join(part("g")), r.join("elsewhere.tsv")).unwrap();
                symlink("../../elsewhere.tsv", r.join(part("g"))).unwrap();
            },
            g_readme.into(),
        ),
        (
            "a row in another guideline's part",
            |r| {
                let row = last(&fs::read_to_string(r.join(part("g"))).unwrap());
                change(r, &part("g"), |t| t.replace(&row, ""));
                change(r, &part("g-a"), |t| t + &row);
            },
            part("g-a"),
        ),
        (
            "a row twice",
            |r| change(r, &part("g"), |t| last(&t) + &t),
            part("g"),
        ),
        (
            "two rows changed over",
            |r| {
                change(r, &part("g"), |t| {
                    let mut rows: Vec<_> = t.split_inclusive('\n').collect();
                    rows.swap(0, 1);
                    rows.concat()
                })
            },
            part("g"),
        ),
        (
            "no last line feed",
            |r| change(r, &part("g"), |t| t.trim_end().to_owned()),
            part("g"),
        ),
        (
            "a replay row that a later one hides",
            |r| change(r, SHARED, |t| t.replace("compile: ckc", "compile: CKC")),
            SHARED.into(),
        ),
        (
            "a file beyond the set",
            |r| put(r, "release-manifest/notes.txt", "notes\n"),
            "release-manifest/notes.txt".into(),
        ),
        (
            "a part of no guideline",
            |r| {
                put(
                    r,
                    &part("gone"),
                    "member\tdata/guidelines/gone/README.md\t0\t1\n",
                )
            },
            "data/guidelines/gone/README.md".into(),
        ),
        (
            "no manifest",
            |r| fs::remove_dir_all(r.join("release-manifest")).unwrap(),
            "release-manifest".into(),
        ),
    ];
    let scratch = Scratch::new();
    let repo = ready(&scratch);
    let good = String::from_utf8(git(&repo, &["rev-parse", "HEAD"])).unwrap();
    for (name, fault, key) in faults {
        fault(&repo);
        commit(&repo);
        // The build reads HEAD: a repaired working set changes nothing.
        let repaired = ckc(&repo, &["release-manifest"]);
        let out = ckc(&repo, &["dist", "build", "../refused"]);
        assert_eq!(out.status.code(), Some(1), "{name}: {out:?}");
        assert_eq!(
            String::from_utf8_lossy(&out.stderr),
            format!("dist: manifest-drift {key}\n"),
            "{name}: {repaired:?}"
        );
        assert!(!scratch.0.join("refused").exists(), "{name}");
        git(&repo, &["reset", "-q", "--hard", good.trim()]);
        git(&repo, &["clean", "-qfd"]);
    }
}

#[test]
fn the_writer_repairs_its_own_files_alone() {
    let scratch = Scratch::new();
    let repo = ready(&scratch);
    let good = tracked(&repo);
    let modified = |path: &str| fs::metadata(repo.join(path)).unwrap().modified().unwrap();
    let before = modified(&part("f"));
    fs::write(repo.join(part("g")), "stale\n").unwrap();
    fs::remove_file(repo.join(part("g-a"))).unwrap();
    put(
        &repo,
        &part("gone"),
        "member\tdata/guidelines/gone/README.md\t0\t1\n",
    );
    write(&repo);
    assert_eq!(tracked(&repo), good);
    assert_eq!(
        modified(&part("f")),
        before,
        "a file as it should be was written"
    );

    // Refused before the first write: the stale part beside each fault stays.
    let hold = |name: &str, detail: &str| {
        fs::write(repo.join(part("notice")), "stale\n").unwrap();
        let before = tracked(&repo);
        let out = ckc(&repo, &["release-manifest"]);
        assert_eq!(out.status.code(), Some(1), "{name}: {out:?}");
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        assert_eq!(
            text,
            format!("ckc: dist: release manifest {detail}\n"),
            "{name}"
        );
        assert_eq!(tracked(&repo), before, "{name}");
    };
    for path in [
        "release-manifest/notes.txt".to_owned(),
        format!("{PARTS}/.g.tsv.swp"),
        part("notes"),
    ] {
        put(&repo, &path, "an author's file\n");
        hold(&path, &format!("does not know the file: {path}"));
        fs::remove_file(repo.join(&path)).unwrap();
    }
    let (at, away) = (repo.join(part("g")), scratch.0.join("away"));
    fs::rename(&at, &away).unwrap();
    symlink(&away, &at).unwrap();
    hold("a link for a part", &format!("is a symlink: {}", part("g")));
    fs::remove_file(&at).unwrap();
    fs::create_dir(&at).unwrap();
    hold(
        "a directory for a part",
        &format!("is not a regular file: {}", part("g")),
    );
    fs::remove_dir(&at).unwrap();
    let (at, away) = (repo.join(PARTS), scratch.0.join("away-parts"));
    fs::rename(&at, &away).unwrap();
    symlink(&away, &at).unwrap();
    let out = ckc(&repo, &["release-manifest"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        format!("ckc: dist: release manifest is a symlink: {PARTS}\n")
    );
    assert!(!away.join("g.tsv").exists(), "the writer followed a link");
}

#[test]
fn a_guideline_that_leaves_takes_its_file_along() {
    let scratch = Scratch::new();
    let repo = ready(&scratch);
    let before = tracked(&repo);
    rights(&repo, "g-a", "restricted");
    fs::remove_dir_all(repo.join("guidelines/notice")).unwrap();
    commit(&repo);
    let out = ckc(&repo, &["release-manifest"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let after = tracked(&repo);
    let gone: Vec<_> = before.keys().filter(|p| !after.contains_key(*p)).collect();
    assert_eq!(gone, [&part("g-a"), &part("notice")]);
    let changed: Vec<_> = after.iter().filter(|(p, b)| before[*p] != **b).collect();
    assert_eq!(changed.len(), 1, "another guideline's file changed");
    assert_eq!(changed[0].0, SHARED);
}

// Peak resident memory of the program itself, in KiB: the last `VmHWM` before it ends. Its git + tar
// children run in processes of their own.
fn peak(repo: &Path, dest: &str) -> usize {
    let mut child = command(repo, &program(), &["dist", "build", dest])
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let status = format!("/proc/{}/status", child.id());
    let mut peak = 0;
    loop {
        let text = fs::read_to_string(&status).unwrap_or_default();
        let row = text.lines().find_map(|l| l.strip_prefix("VmHWM:"));
        let kib = row.and_then(|r| r.trim().strip_suffix(" kB")?.parse().ok());
        peak = peak.max(kib.unwrap_or(0));
        if let Some(status) = child.try_wait().unwrap() {
            assert!(status.success(), "{status:?}");
            assert!(peak > 1024, "no sample of a running build");
            return peak;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
}
#[test]
fn the_archive_is_never_in_memory() {
    const MIB: usize = 1 << 20;
    let build = |members: usize| {
        let scratch = Scratch::new();
        let repo = scratch.0.join("repo");
        plant(&repo);
        // xorshift: bytes that no compression shrinks
        let mut state = 0x9E37_79B9_7F4A_7C15_u64;
        for k in 0..members {
            let mut bytes = Vec::with_capacity(MIB);
            while bytes.len() < MIB {
                for shift in [13i32, -7, 17] {
                    state ^= if shift > 0 {
                        state << shift
                    } else {
                        state >> -shift
                    };
                }
                bytes.extend_from_slice(&state.to_le_bytes());
            }
            put(&repo, &format!("guidelines/g/source/{k:02}.bin"), &bytes);
        }
        commit(&repo);
        assert_eq!(ckc(&repo, &["release-manifest"]).status.code(), Some(0));
        commit(&repo);
        // The second run compares its archive with the first one's.
        let peak = peak(&repo, "../out").max(peak(&repo, "../out"));
        let size: u64 = fs::read_dir(scratch.0.join("out"))
            .unwrap()
            .map(|e| e.unwrap().metadata().unwrap().len())
            .sum();
        assert!(
            size as usize >= members * MIB,
            "{members} members: {size} bytes"
        );
        peak
    };
    let (one, many) = (build(1), build(32));
    assert!(
        many < one + 12 * 1024,
        "peak memory follows the archive: {one} KiB with 1 MiB of members, {many} KiB with 32"
    );
}
