// Contract inc: the memo of child runs (`CKC_MEMO`) + the parts of `ckc check`. A fixture guideline
// (two documents, two questions, both tables) over its own copy of the fork runs `compile`,
// `queries` + `certify`; a SWIPL wrapper logs each SWI-Prolog run, so a test sees which runs the
// memo answered. Each result is compared with the same command's without a memo. P1 = same bytes
// warm, cold + off; P2 = every input is in the key; P4 = a damaged store gives the cold result;
// an input edited during its run is not stored; P5 = two runs that differ are reported; P6 = the parts refuse a list that leaves a guideline out.
// `CKC_MEMO_TEST_BIN` selects a prebuilt binary for red replay.
#![cfg(unix)]
use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::{Duration, SystemTime};

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}
fn program() -> PathBuf {
    std::env::var_os("CKC_MEMO_TEST_BIN")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_BIN_EXE_ckc")))
}
fn real_swipl() -> PathBuf {
    let value = std::env::var_os("SWIPL").unwrap_or_else(|| "swipl".into());
    if value.as_encoded_bytes().contains(&b'/') {
        return PathBuf::from(value);
    }
    std::env::split_paths(&std::env::var_os("PATH").unwrap())
        .map(|dir| dir.join(&value))
        .find(|p| fs::metadata(p).is_ok_and(|m| m.permissions().mode() & 0o111 != 0))
        .expect("swipl on PATH")
}
fn append(path: &Path, text: &str) {
    let mut bytes = fs::read(path).unwrap();
    bytes.extend_from_slice(text.as_bytes());
    fs::write(path, bytes).unwrap();
}

struct Fixture {
    dir: PathBuf,
    root: PathBuf,
    memo: PathBuf,
}
impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.dir).ok();
    }
}
// What a command did: its exit, its output + the guideline's files after it.
#[derive(Debug, PartialEq)]
struct Seen {
    rc: Option<i32>,
    out: String,
    err: String,
    files: BTreeMap<PathBuf, Vec<u8>>,
}

impl Fixture {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("ckc-memo-{name}-{}", std::process::id()));
        fs::remove_dir_all(&dir).ok();
        let root = dir.join("root");
        for sub in ["vendor/clex", "rust/ckc/prolog"] {
            fs::create_dir_all(root.join(sub)).unwrap();
        }
        for (from, to) in [
            ("vendor/ape", "vendor/ape"),
            ("rust/ckc/prolog/drs_dump.pl", "rust/ckc/prolog/drs_dump.pl"),
            ("tests/queries/green/positive/tree/guidelines", "guidelines"),
        ] {
            let copied = Command::new("cp")
                .arg("-a")
                .arg(repo().join(from))
                .arg(root.join(to))
                .status()
                .unwrap();
            assert!(copied.success());
        }
        // Clex cut to the fixture's words + one fact a predicate: its build is the longest run.
        let clex = fs::read_to_string(repo().join("vendor/clex/clex_lexicon.pl")).unwrap();
        let mut seen = std::collections::BTreeSet::new();
        let cut: String = clex
            .lines()
            .filter(|line| match line.split_once('(') {
                Some((name, _)) if line.starts_with(|c: char| c.is_ascii_lowercase()) => {
                    seen.insert(name)
                        || ["patient", "nurse", "doctor", "wait", "sleep"]
                            .iter()
                            .any(|word| line.contains(word))
                }
                _ => true,
            })
            .flat_map(|line| [line, "\n"])
            .collect();
        fs::write(root.join("vendor/clex/clex_lexicon.pl"), cut).unwrap();
        let fx = Self {
            memo: dir.join("memo"),
            root,
            dir,
        };
        fs::write(fx.fx("ace/two.ace"), "A nurse sleeps.\n").unwrap();
        fs::write(
            fx.fx("lexicon.ulex"),
            "noun_sg(biomarker,biomarker,neutr).\n",
        )
        .unwrap();
        fs::write(
            fx.fx("vocabulary.tsv"),
            "# format: kind\tlemma\tvalue\nunit\thour\thour\n",
        )
        .unwrap();
        let wrapper = fx.dir.join("swipl");
        // `drift` = the number of the dump run whose output differs from the others'; `on-<kind>` =
        // a script that each run of that kind starts first; `leak` = a variable outside the key.
        fs::write(
            &wrapper,
            format!(
                r#"#!/bin/sh
kind=stage
for a in "$@"; do
  case "$a" in
    --version|--dump-runtime-variables) exec '{real}' "$@" ;;
    */drs_dump.pl) kind=dump ;;
    */ace_to_pl.pl) kind=fork ;;
  esac
done
[ -z "$HOME" ] || kind=leak
echo $kind >> '{dir}/runs'
[ ! -e '{dir}/on-'$kind ] || sh '{dir}/on-'$kind
if [ $kind = dump ] && [ "$(grep -c dump '{dir}/runs')" = "$(cat '{dir}/drift' 2>/dev/null)" ]; then
  '{real}' "$@" | sed 's/^messages(\[\])/messages([drift])/'
  exit 0
fi
exec '{real}' "$@"
"#,
                real = real_swipl().display(),
                dir = fx.dir.display()
            ),
        )
        .unwrap();
        fs::set_permissions(&wrapper, fs::Permissions::from_mode(0o755)).unwrap();
        // The first compile writes the committed files; it runs without a memo.
        for command in ["compile", "queries"] {
            let seen = fx.see(command, None, &[]);
            assert_eq!(seen.rc, Some(0), "{command}: {}{}", seen.out, seen.err);
        }
        fx
    }
    fn fx(&self, rel: &str) -> PathBuf {
        self.root.join("guidelines/fx").join(rel)
    }
    fn output(&self, args: &[&str], memo: Option<&Path>, env: &[(&str, &str)]) -> Output {
        let mut command = Command::new(program());
        command
            .args(args)
            .current_dir(&self.root)
            .env("SWIPL", self.dir.join("swipl"))
            .env("LC_ALL", "C.UTF-8")
            .env_remove("CKC_MEMO")
            .envs(env.iter().copied());
        if let Some(memo) = memo {
            command.env("CKC_MEMO", memo);
        }
        fs::remove_file(self.dir.join("runs")).ok();
        command.output().unwrap()
    }
    fn see(&self, command: &str, memo: Option<&Path>, env: &[(&str, &str)]) -> Seen {
        let out = self.output(&[command, "fx"], memo, env);
        let mut files = BTreeMap::new();
        for dir in ["pl", "queries/pl", "queries/answers", "queries/traces"] {
            for entry in fs::read_dir(self.fx(dir)).into_iter().flatten().flatten() {
                files.insert(entry.path(), fs::read(entry.path()).unwrap());
            }
        }
        Seen {
            rc: out.status.code(),
            out: String::from_utf8(out.stdout).unwrap(),
            err: String::from_utf8(out.stderr).unwrap(),
            files,
        }
    }
    // The runs of the last command: (tree build, compiler, DRS dump).
    fn runs(&self) -> [usize; 3] {
        let log = fs::read_to_string(self.dir.join("runs")).unwrap_or_default();
        ["stage", "fork", "dump"].map(|kind| log.lines().filter(|l| *l == kind).count())
    }
    // `command` over the memo gives what it gives without one, in this many runs.
    fn same(&self, what: &str, command: &str, env: &[(&str, &str)], runs: [usize; 3]) {
        let warm = self.see(command, Some(&self.memo), env);
        assert_eq!(self.runs(), runs, "{what}: runs of {command}: {}", warm.err);
        assert_eq!(warm, self.see(command, None, env), "{what}: {command}");
    }
    fn warm(&self) {
        for command in ["compile", "queries", "certify"] {
            assert_eq!(self.see(command, Some(&self.memo), &[]).rc, Some(0));
        }
    }
    fn entries(&self) -> Vec<PathBuf> {
        let mut out = vec![];
        for dir in fs::read_dir(&self.memo).into_iter().flatten().flatten() {
            for entry in fs::read_dir(dir.path()).unwrap() {
                out.push(entry.unwrap().path());
            }
        }
        out.sort();
        out
    }
}

#[test]
fn a_warm_memo_repeats_every_run() {
    let fx = Fixture::new("same");
    // Two documents: one compile + one dump each; the certifier adds the second dump of each + its
    // proof run; the two questions the same without a proof.
    fx.same("cold", "compile", &[], [2, 2, 2]);
    fx.same("cold", "queries", &[], [2, 2, 2]);
    fx.same("cold", "certify", &[], [2, 2, 4]);
    // 4 compiles, 2 proofs, 4 dumps; the composition's aggregate (one entry for the compiler's child
    // run + the certifier's own) + recursion; per question an answer, a trace + its check.
    let entries = fx.entries();
    assert_eq!(entries.len(), 10 + 2 + 6);
    let old = SystemTime::now() - Duration::from_secs(86_400);
    for path in &entries {
        fs::File::open(path).unwrap().set_modified(old).unwrap();
    }
    for command in ["compile", "queries", "certify"] {
        fx.same("warm", command, &[], [0, 0, 0]);
    }
    assert_eq!(fx.entries(), entries);
    for path in &entries {
        let used = fs::metadata(path).unwrap().modified().unwrap();
        assert!(used > old, "a warm run left {} aside", path.display());
    }
}

#[test]
fn a_changed_input_runs_again() {
    let fx = Fixture::new("inputs");
    fx.warm();
    // Nothing the runs read: other variables of the caller.
    let other = [("HOME", "/nonexistent"), ("CKC_JOBS", "1")];
    fx.same("other variables", "compile", &other, [0, 0, 0]);
    for language in ["eo", "fr"] {
        fx.same("locale", "compile", &[("LANGUAGE", language)], [2, 2, 2]);
    }
    // `SWIPL` = a script here, whose programs PATH finds.
    let path = format!("{}:/nonexistent", std::env::var("PATH").unwrap());
    fx.same("programs", "compile", &[("PATH", &path)], [2, 2, 2]);
    // One document's text: its own runs + the composition's; the other document keeps its.
    let before = fx.entries().len();
    fs::write(fx.fx("ace/two.ace"), "A nurse waits.\n").unwrap();
    fx.same("one document", "compile", &[], [2, 1, 1]);
    assert_eq!(fx.entries().len(), before + 4);
    fx.same("the questions' composition", "queries", &[], [0, 0, 0]);
    assert_eq!(fx.entries().len(), before + 4 + 6);
    fx.same("the certifier", "certify", &[], [2, 1, 1]);
    fs::write(fx.fx("queries/q-wh.ace"), "Which nurse waits?\n").unwrap();
    fx.same("one question", "queries", &[], [2, 1, 1]);
    // Two documents of one text are two compiler runs, since the clauses name the document; the
    // dump does not.
    fs::copy(fx.fx("ace/doc.ace"), fx.fx("ace/twin.ace")).unwrap();
    fx.same("a twin document", "compile", &[], [2, 1, 0]);
    fs::remove_file(fx.fx("ace/twin.ace")).unwrap();
    // The driver of the dump reads no table; the compiler does.
    append(&fx.fx("vocabulary.tsv"), "unit\tday\tday\n");
    fx.same("table", "compile", &[], [2, 2, 0]);
    append(
        &fx.fx("lexicon.ulex"),
        "noun_pl(biomarkers,biomarker,neutr).\n",
    );
    fx.same("lexicon", "compile", &[], [2, 2, 2]);
    let compiler = fx.root.join("vendor/ape/prolog/ace_to_pl.pl");
    append(&compiler, "\n% note\n");
    fx.same("compiler source", "compile", &[], [2, 2, 2]);
    append(&fx.root.join("vendor/clex/clex_lexicon.pl"), "\n% note\n");
    fx.same("Clex", "compile", &[], [2, 2, 2]);
    // The committed clauses are judged, not run: no SWI-Prolog starts, the certifier refuses.
    fx.warm();
    let pl = fx.fx("pl/two.pl");
    let text = fs::read_to_string(&pl).unwrap();
    fs::write(&pl, text.replace("nurse", "doctor")).unwrap();
    fx.same("committed clauses", "certify", &[], [0, 0, 0]);
    assert_eq!(fx.see("certify", Some(&fx.memo), &[]).rc, Some(1));
    fs::write(&pl, text).unwrap();
    let driver = fx.root.join("rust/ckc/prolog/drs_dump.pl");
    let source = fs::read_to_string(&driver).unwrap();
    fs::write(
        &driver,
        source.replacen("main :-", "main :- halt(7).\nmain :-", 1),
    )
    .unwrap();
    let seen = fx.see("certify", Some(&fx.memo), &[]);
    assert_eq!(seen.err, "ckc: certify: doc: driver_failed(7).\n");
    assert_eq!(seen, fx.see("certify", None, &[]));
}

#[test]
fn a_damaged_store_gives_the_cold_result() {
    let fx = Fixture::new("damage");
    fx.warm();
    let entries = fx.entries();
    let intact: Vec<Vec<u8>> = entries.iter().map(|p| fs::read(p).unwrap()).collect();
    let cold = fx.see("certify", None, &[]);
    let runs = |what: &str, runs: [usize; 3]| {
        let seen = fx.see("certify", Some(&fx.memo), &[]);
        assert_eq!(fx.runs(), runs, "{what}: {}", seen.err);
        assert_eq!(seen, cold, "{what}");
    };
    let damage = |what: &str, change: &dyn Fn(usize) -> Vec<u8>| {
        for (i, path) in entries.iter().enumerate() {
            fs::write(path, change(i)).unwrap();
        }
        runs(what, [2, 2, 8]);
        for (path, bytes) in entries.iter().zip(&intact) {
            fs::write(path, bytes).unwrap();
        }
    };
    damage("truncated", &|i| intact[i][..intact[i].len() - 1].to_vec());
    damage("empty", &|_| vec![]);
    damage("altered", &|i| {
        let mut bytes = intact[i].clone();
        let last = bytes.len() - 2;
        bytes[last] ^= 1;
        bytes
    });
    damage("another key's", &|i| intact[(i + 1) % intact.len()].clone());
    // The certifier asks for two dump runs: one stored run marked as two is no evidence of a second.
    damage("a changed count", &|i| {
        let text = String::from_utf8(intact[i].clone()).unwrap();
        let (runs, rest) = text.split_once(' ').unwrap();
        format!("{} {rest}", if runs == "1" { 2 } else { 1 }).into_bytes()
    });
    runs("intact", [0, 0, 0]);
    // No store at all: the path is a file, or one that cannot be made.
    let file = fx.dir.join("runs-file");
    fs::write(&file, "").unwrap();
    for memo in [file.as_path(), Path::new("/proc/ckc-memo")] {
        let seen = fx.see("certify", Some(memo), &[]);
        assert_eq!((seen.rc, fx.runs()), (Some(0), [2, 2, 8]), "{}", seen.err);
    }
    let seen = fx.see("certify", Some(Path::new("memo")), &[]);
    assert_eq!(seen.rc, Some(2));
    assert_eq!(
        seen.err,
        "ckc: memo: CKC_MEMO is not an absolute path: memo\n"
    );
    assert!(!fx.root.join("memo").exists());
}

#[test]
fn an_input_edited_during_its_run_is_not_stored() {
    let fx = Fixture::new("edit");
    let table = fx.fx("vocabulary.tsv");
    let compiler = fx.root.join("vendor/ape/prolog/ace_to_pl.pl");
    for (kind, path, line) in [
        ("fork", &table, "unit\tday\tday"),
        ("stage", &compiler, "% note"),
    ] {
        let before = fs::read(path).unwrap();
        let hook = fx.dir.join(format!("on-{kind}"));
        let edit = format!(
            "grep -qxF '{line}' '{0}' || printf '%s\\n' '{line}' >> '{0}'\n",
            path.display()
        );
        fs::write(&hook, edit).unwrap();
        let seen = fx.see("compile", Some(&fx.memo), &[]);
        assert_ne!(fs::read(path).unwrap(), before, "{kind}: no edit");
        if kind == "stage" {
            assert_eq!(
                (seen.rc, seen.err.as_str()),
                (
                    Some(2),
                    "ckc: ape-stage: its sources changed while the run copied them\n"
                )
            );
        }
        fs::remove_file(&hook).unwrap();
        fs::write(path, before).unwrap();
        let after = fx.see("compile", Some(&fx.memo), &[]);
        assert_eq!(after, fx.see("compile", None, &[]), "{kind}");
        // The next pass starts without entries: each of its runs is new.
        fs::remove_dir_all(&fx.memo).unwrap();
    }
}

// SWIPL = the same program under any spelling of its path, whichever directory a run starts in.
#[test]
fn a_relative_program_path_works() {
    let fx = Fixture::new("relative");
    let memo = Some(fx.memo.as_path());
    let relative = [("SWIPL", "../swipl")];
    for command in ["compile", "queries", "certify"] {
        let want = fx.see(command, None, &[]);
        assert_eq!(want.rc, Some(0), "{command}: {}{}", want.out, want.err);
        assert_eq!(fx.see(command, None, &relative), want, "{command}");
        assert_eq!(fx.see(command, memo, &relative), want, "{command}: cold");
        assert_eq!(fx.see(command, memo, &relative), want, "{command}: warm");
    }
}

// The program is no staged copy: once another one stands in its place, no run of it counts as a run of
// the first.
#[test]
fn a_program_replaced_during_a_command_is_not_stored() {
    let fx = Fixture::new("replaced");
    let swipl = fx.dir.join("swipl");
    let edit = format!(
        "sed '$a # another program' '{0}' > '{0}.new' && chmod 755 '{0}.new' && mv '{0}.new' '{0}'\n",
        swipl.display()
    );
    fs::write(fx.dir.join("on-stage"), edit).unwrap();
    let before = fs::read(&swipl).unwrap();
    let seen = fx.see("compile", Some(&fx.memo), &[]);
    let changed = "ckc: ape-stage: its sources changed while the run copied them\n";
    assert_eq!((seen.rc, seen.err.as_str()), (Some(2), changed));
    fs::write(&swipl, &before).unwrap();
    fs::rename(fx.dir.join("on-stage"), fx.dir.join("on-fork")).unwrap();
    // One run at a time: the first one starts the replacement.
    let seen = fx.see("compile", Some(&fx.memo), &[("CKC_JOBS", "1")]);
    assert_eq!(seen.rc, Some(0), "{}{}", seen.out, seen.err);
    assert_ne!(fs::read(&swipl).unwrap(), before);
    // The first program again: a run stored as its own would not run now.
    fs::remove_file(fx.dir.join("on-fork")).unwrap();
    fs::write(&swipl, &before).unwrap();
    fx.same("the first program", "compile", &[], [2, 2, 2]);
}

#[test]
fn two_runs_that_differ_are_reported() {
    let fx = Fixture::new("drift");
    // One artifact, so the number of a dump run is the same in every schedule.
    fs::remove_file(fx.fx("ace/two.ace")).unwrap();
    fs::remove_dir_all(fx.fx("queries")).unwrap();
    assert_eq!(fx.see("compile", None, &[]).rc, Some(0));
    let refused = "ckc: certify: doc: dump_nondeterministic.\n";
    // Without a memo + with an empty one the second dump differs.
    fs::write(fx.dir.join("drift"), "2").unwrap();
    for memo in [None, Some(fx.memo.as_path())] {
        let seen = fx.see("certify", memo, &[]);
        assert_eq!((seen.rc, seen.err.as_str()), (Some(1), refused), "{memo:?}");
    }
    // The compiler stored one dump: the certifier's first is that one, its second a new run.
    fs::remove_dir_all(&fx.memo).unwrap();
    assert_eq!(fx.see("compile", Some(&fx.memo), &[]).rc, Some(0));
    fs::write(fx.dir.join("drift"), "1").unwrap();
    let seen = fx.see("certify", Some(&fx.memo), &[]);
    assert_eq!((seen.rc, seen.err.as_str()), (Some(1), refused));
    assert_eq!(fx.runs()[2], 1);
    // The disagreement left no entry: both runs start again.
    fs::remove_file(fx.dir.join("drift")).unwrap();
    assert_eq!(fx.see("certify", Some(&fx.memo), &[]).rc, Some(0));
    assert_eq!(fx.runs()[2], 2);
}

#[test]
fn the_parts_of_check_name_every_guideline() {
    let mut present: Vec<String> = fs::read_dir(repo().join("guidelines"))
        .unwrap()
        .map(|e| e.unwrap())
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().into_string().unwrap())
        .collect();
    present.sort();
    let all: Vec<&str> = present.iter().map(String::as_str).collect();
    let run = |args: &[&str]| {
        let out = Command::new(program())
            .arg("check")
            .args(args)
            .current_dir(repo())
            .env("SWIPL", "/bin/false")
            .env_remove("CKC_MEMO")
            .output()
            .unwrap();
        let text = String::from_utf8(out.stdout).unwrap();
        (
            out.status.code(),
            text.lines().last().unwrap_or("").to_owned(),
            String::from_utf8(out.stderr).unwrap(),
        )
    };
    let unknown = run(&["guideline", "nope"]);
    assert_eq!(unknown.0, Some(1));
    assert_eq!(unknown.1, "ckc: shards: no such guideline: nope");
    for named in [
        &["nope"][..],
        &all[1..],
        &[&all[..], &all[..1]].concat(),
        &[&all[..], &["nope"]].concat(),
    ] {
        // One guideline alone: no list leaves it out.
        if named.is_empty() {
            continue;
        }
        let mut args = vec!["combination"];
        args.extend(named);
        let refused = run(&args);
        assert_eq!(refused.0, Some(1), "{named:?}");
        assert_eq!(
            refused.1,
            format!(
                "ckc: shards: guidelines named: {}; guidelines present: {}",
                named.join(" "),
                all.join(" ")
            )
        );
    }
    // The right names pass that point: each part goes on to its SWI-Prolog runs.
    for args in [
        vec!["guideline", all[0]],
        [&["combination"], &all[..]].concat(),
    ] {
        let (rc, _, err) = run(&args);
        assert_eq!(rc, Some(2), "{args:?}: {err}");
        assert!(err.starts_with("ckc: swipl-version: "), "{args:?}: {err}");
    }
}
