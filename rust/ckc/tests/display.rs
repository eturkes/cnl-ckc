// Contract dsp: a text that holds a C1 control or a bidirectional control is refused where a command
// reads it, and no command prints one. P1 the v1 commands, P2 the exact set, P3 certification, P4 the
// alignment file (the pages' case = tests/ui/red/unsupported-control-c1-readme, `ckc check`'s =
// tests/check-mutants vocabulary-hidden-control). CKC_DSP_TEST_BIN = a prebuilt `ckc` (red replay).
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const PLANT: &str = "'pat\u{9b}31mient\u{202e}'";
const HIDDEN: [(u32, u32); 3] = [(0x80, 0x9f), (0x202a, 0x202e), (0x2066, 0x2069)];

struct Dir(PathBuf);
impl Dir {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("ckc-dsp-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
    fn write(&self, name: &str, text: impl AsRef<[u8]>) {
        std::fs::write(self.0.join(name), text).unwrap();
    }
    fn command(&self, args: &[&str]) -> Command {
        let bin = std::env::var_os("CKC_DSP_TEST_BIN").unwrap_or(env!("CARGO_BIN_EXE_ckc").into());
        let mut command = Command::new(bin);
        command.args(args).current_dir(&self.0);
        command
    }
    fn ckc(&self, args: &[&str]) -> Output {
        self.command(args).output().unwrap()
    }
}
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn hidden(c: char) -> bool {
    let c = c as u32;
    HIDDEN.iter().any(|(a, b)| (*a..=*b).contains(&c))
}
fn case(name: &str) -> String {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/v1/t-c813");
    std::fs::read_to_string(dir.join(name)).unwrap()
}
fn planted(text: &str) -> String {
    text.replace("patient", PLANT)
}
// The refusal of an input this program cannot use: rc 2, no product, nothing hidden.
fn refused(out: &Output, what: &str) -> String {
    let err = String::from_utf8(out.stderr.clone()).unwrap();
    assert_eq!(out.status.code(), Some(2), "{what}: {err}");
    assert!(out.stdout.is_empty(), "{what}: stdout");
    assert!(!err.is_empty() && !err.contains(hidden), "{what}: {err:?}");
    err
}
// A composition of one document with its question, answers + traces, each planted or not.
fn composition(dir: &Dir, plant: &[&str]) {
    let doc = ["doc.pl.in", "payload.pl.in", "query.pl.in"];
    for (name, text) in ["doc.pl", "payload.pl", "query.pl"]
        .iter()
        .zip(doc.map(case))
    {
        let text = if plant.contains(name) {
            planted(&text)
        } else {
            text
        };
        dir.write(name, text);
    }
    dir.write("manifest.tsv", "doc.pl\tpayload.pl\n");
}

const COMMANDS: [&[&str]; 10] = [
    &["check", "doc.pl"],
    &["render", "doc.pl"],
    &["answer", "manifest.tsv", "query.pl"],
    &["trace", "manifest.tsv", "query.pl", "answers.pl"],
    &[
        "trace-check",
        "manifest.tsv",
        "query.pl",
        "answers.pl",
        "traces.pl",
    ],
    &["aggregate-check", "manifest.tsv"],
    &["recursion-check", "manifest.tsv"],
    &["model", "manifest.tsv"],
    &["model-check", "manifest.tsv", "list"],
    &["combination-check", "manifest.tsv"],
];

#[test]
fn p1_no_command_reads_or_prints_a_hidden_character() {
    let clean = Dir::new("clean");
    composition(&clean, &[]);
    let answers = clean.ckc(&["v1", "answer", "manifest.tsv", "query.pl"]);
    assert_eq!(answers.status.code(), Some(0));
    clean.write("answers.pl", &answers.stdout);
    let traces = clean.ckc(&["v1", "trace", "manifest.tsv", "query.pl", "answers.pl"]);
    assert_eq!(traces.status.code(), Some(0));

    let dir = Dir::new("planted");
    composition(&dir, &["doc.pl", "payload.pl", "query.pl"]);
    dir.write("answers.pl", &answers.stdout);
    dir.write("traces.pl", &traces.stdout);
    dir.write("list", "");
    for args in COMMANDS {
        let err = refused(&dir.ckc(&[&["v1"], args].concat()), args[0]);
        let named = err.contains("noncanonical") || err.contains("hidden control U+009B at byte ");
        assert!(named, "{}: {err}", args[0]);
    }
    // A comment line spells the ACE sentence of its clauses.
    composition(&dir, &[]);
    let text = case("doc.pl.in").replace("% S1: No identity.", "% S1: No \u{202e}identity.");
    assert!(text.contains(hidden));
    dir.write("doc.pl", text);
    refused(&dir.ckc(&["v1", "check", "doc.pl"]), "comment");
    composition(&dir, &["doc.pl"]);

    // The character's first byte: line + byte column.
    let doc = std::fs::read_to_string(dir.0.join("doc.pl")).unwrap();
    let at = doc.find('\u{9b}').unwrap();
    let line = doc[..at].matches('\n').count() + 1;
    let column = at - doc[..at].rfind('\n').unwrap();
    let err = refused(&dir.ckc(&["v1", "check", "doc.pl"]), "position");
    let want = format!("ace_to_pl_error(check_load,noncanonical({line},{column})).\n");
    assert_eq!(err, want);
}

#[test]
fn p1_one_planted_file_is_enough() {
    let dir = Dir::new("single");
    composition(&dir, &[]);
    let answer = ["v1", "answer", "manifest.tsv", "query.pl"];
    let answers = dir.ckc(&answer).stdout;
    dir.write("answers.pl", &answers);
    let trace = ["v1", "trace", "manifest.tsv", "query.pl", "answers.pl"];
    let traces = dir.ckc(&trace).stdout;
    dir.write("traces.pl", &traces);
    let check = [&["v1", "trace-check"], &trace[2..], &["traces.pl"]].concat();
    assert_eq!(dir.ckc(&check).status.code(), Some(0));

    let text = |b: &[u8]| planted(std::str::from_utf8(b).unwrap());
    dir.write("traces.pl", text(&traces));
    refused(&dir.ckc(&check), "traces");
    dir.write("answers.pl", text(&answers));
    refused(&dir.ckc(&trace), "answers");
    composition(&dir, &["query.pl"]);
    refused(&dir.ckc(&answer), "question");
    composition(&dir, &["payload.pl"]);
    dir.write(
        "payload.pl",
        planted("guideline_entity(actual,patient,patient,countable).\n"),
    );
    for command in ["aggregate-check", "combination-check"] {
        refused(&dir.ckc(&["v1", command, "manifest.tsv"]), command);
    }
    // The other commands ask only that a payload is readable (REFERENCE): no word about one they use.
    dir.write("answers.pl", &answers);
    for (args, want) in [
        (&answer[..], &answers[..]),
        (&trace[..], &traces[..]),
        (&["v1", "recursion-check", "manifest.tsv"][..], &b""[..]),
        (&["v1", "model", "manifest.tsv"][..], &b""[..]),
    ] {
        let out = dir.ckc(args);
        assert_eq!(out.status.code(), Some(0), "{args:?}: {out:?}");
        assert!(out.stderr.is_empty(), "{args:?}: {out:?}");
        assert!(want.is_empty() || out.stdout == want, "{args:?}: {out:?}");
        assert!(
            !String::from_utf8(out.stdout).unwrap().contains(hidden),
            "{args:?}"
        );
    }
    // A cell that names a file: the refusal of a missing one prints the name.
    composition(&dir, &[]);
    dir.write("manifest.tsv", "d\u{9b}2J.pl\tpayload.pl\n");
    refused(
        &dir.ckc(&["v1", "aggregate-check", "manifest.tsv"]),
        "manifest",
    );
    refused(&dir.ckc(&["v1", "model", "manifest.tsv"]), "manifest");
}

#[test]
fn p2_exactly_the_listed_characters() {
    let dir = Dir::new("set");
    let text = case("doc.pl.in");
    let accepted = |c: char| {
        dir.write("doc.pl", text.replace("patient", &format!("'x{c}y'")));
        dir.ckc(&["v1", "check", "doc.pl"]).status.code() == Some(0)
    };
    for (first, last) in HIDDEN {
        for c in (first..=last).filter_map(char::from_u32) {
            assert!(!accepted(c), "U+{:04X}", c as u32);
        }
    }
    for c in
        "\u{a0}\u{ad}é法\u{61c}\u{200e}\u{200f}\u{2028}\u{2029}\u{202f}\u{2065}\u{206a}📚\u{10ffff}"
            .chars()
    {
        assert!(accepted(c), "U+{:04X}", c as u32);
    }
}

#[test]
fn p3_certification_names_the_input() {
    let dir = Dir::new("certify");
    let names = ["ace", "ulex", "dump", "pl", "vocabulary"];
    let args = [
        "certify-one",
        "doc",
        "d",
        "ace",
        "ulex",
        "dump",
        "pl",
        "vocabulary",
    ];
    // A carriage return inside a line hides in the ACE text alone.
    let planted = names.map(|name| (name, "a \u{2067}b\n"));
    for (planted, text) in planted.into_iter().chain([("ace", "a \rb\n")]) {
        for name in names {
            dir.write(name, if name == planted { text } else { "a b\n" });
        }
        let out = dir.ckc(&args);
        let err = String::from_utf8(out.stderr).unwrap();
        assert_ne!(out.status.code(), Some(0), "{planted}");
        assert!(
            err.contains(&format!("hidden_control({planted}).")),
            "{planted}: {err}"
        );
    }
}

// The compiler's inputs, refused by name before a SWI-Prolog run that would read them: the fake one
// answers its version + its home alone, + a run memo leaves the build of the compiler's tree to the
// first run (without one that build, which reads no input of the guideline, comes first).
#[test]
fn p3_compile_names_the_input() {
    let dir = Dir::new("compile");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for made in ["guidelines/g/ace", "rust/ckc", "memo", "home"] {
        std::fs::create_dir_all(dir.0.join(made)).unwrap();
    }
    for link in ["vendor", "rust/ckc/prolog"] {
        std::os::unix::fs::symlink(root.join(link), dir.0.join(link)).unwrap();
    }
    let home = dir.0.join("home");
    let fake = format!(
        "#!/bin/sh\ncase $1 in\n--version) echo 'SWI-Prolog version 11.0.4 for fake' ;;\n--dump*) echo 'PLBASE=\"{}\";' ;;\nesac\n",
        home.display()
    );
    dir.write("swipl", fake);
    let mode = std::os::unix::fs::PermissionsExt::from_mode(0o755);
    std::fs::set_permissions(dir.0.join("swipl"), mode).unwrap();
    let run = |verb: &str| {
        let mut command = dir.command(&[verb, "g"]);
        let paths = [("SWIPL", "swipl"), ("CKC_MEMO", "memo")];
        command.envs(paths.map(|(name, file)| (name, dir.0.join(file))));
        String::from_utf8(command.output().unwrap().stderr).unwrap()
    };
    let compile = |ace: &str, row: &str| {
        dir.write("guidelines/g/ace/doc.ace", ace);
        dir.write(
            "guidelines/g/vocabulary.tsv",
            format!("# format: kind\tlemma\tvalue\n{row}\n"),
        );
        let err = run("compile");
        assert!(!dir.0.join("guidelines/g/pl").exists());
        err
    };
    let (ace, row) = ("A patient waits.\n", "unit\thour\thour");
    assert!(!compile(ace, row).contains("hidden control"));
    let err = compile("A patient waits \u{2069}.\n", row);
    assert_eq!(
        err,
        "ckc: compiler-input: hidden control U+2069 at byte 16 of guidelines/g/ace/doc.ace\n"
    );
    // A carriage return that ends no line; the one before a line feed or the end of the file passes.
    for (text, at) in [
        ("A patient\r waits.\n", 9),
        ("A patient waits.\r\r\n", 16),
        ("A patient waits.\n\rA patient waits.\n", 17),
        ("A patient waits.\r\r", 16),
        ("A \rpatient\u{9b} waits.\n", 2),
    ] {
        assert_eq!(
            compile(text, row),
            format!(
                "ckc: compiler-input: hidden control U+000D at byte {at} of guidelines/g/ace/doc.ace\n"
            )
        );
    }
    for text in [
        "A patient waits.\r\n",
        "A patient waits.\r",
        "A\tpatient waits.\n",
    ] {
        assert!(!compile(text, row).contains("compiler-input"), "{text:?}");
    }
    let err = compile(ace, "unit\t\u{9b}\thour");
    assert_eq!(
        err,
        "ckc: compiler-input: hidden control U+009B at byte 32 of guidelines/g/vocabulary.tsv\n"
    );
    // Certification names the document + the role.
    compile("A patient\r waits.\n", row);
    std::fs::create_dir(dir.0.join("guidelines/g/pl")).unwrap();
    dir.write("guidelines/g/pl/doc.pl", "");
    assert_eq!(run("certify"), "ckc: certify: doc: hidden_control(ace).\n");
}

#[test]
fn p4_the_alignment_file() {
    let dir = Dir::new("align");
    dir.write("src", "a");
    dir.write("ace", "a");
    dir.write("align", "# \u{9b}\n");
    let out = dir.ckc(&["align-check", "align", "src", "ace"]);
    assert_eq!(out.stdout, b"loader control U+009B\n");
    assert_eq!(out.status.code(), Some(1));
}
