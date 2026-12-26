// Contract jdg P1–P3, P5–P7: J2 from clause bodies vs emission + certification,
// table faults, model invariance, page readings and opposite patient controls.
// CKC_JDG_TEST_BIN selects ckc; CKC_JDG_COMPILER selects ace_to_pl.pl.
use sha2::{Digest, Sha256};
use std::env;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};

#[path = "support/prop.rs"]
mod prop;
#[path = "../../../tests/frozen-pages/rvk.rs"]
mod rvk;

const HEADER: &str = "# format: kind\tlemma\tvalue\n";
const CDC: &str = "guidelines/cdc-2022-opioid";
const JDG: &str = "guideline_judgment(";
const DECL: &str = ":- multifile(guideline_judgment/3).\n:- discontiguous(guideline_judgment/3).\n:- multifile(guideline_extent/2).\n:- discontiguous(guideline_extent/2).\nguideline_schema_version(2).\n";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}
fn read(path: impl AsRef<Path>) -> String {
    fs::read_to_string(path).unwrap()
}
fn sha(text: &str) -> String {
    Sha256::digest(text)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
// Atoms of these fixtures + the CDC identifiers/lemmas (letters, digits, '-' and '_').
fn atom(s: &str) -> String {
    if s.starts_with(|c: char| c.is_ascii_lowercase())
        && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
    {
        s.to_owned()
    } else {
        format!("'{}'", s.replace('\\', "\\\\").replace('\'', "\\'"))
    }
}
fn rows(words: &[&str]) -> String {
    words
        .iter()
        .map(|w| format!("judgment\t{w}\tclinician\n"))
        .collect()
}
fn digest(table: &str) -> String {
    format!("vocabulary(sha256({}))", atom(&sha(table)))
}

struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = root().join(format!(
            "rust/target/jdg-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&dir).unwrap();
        Self(dir)
    }
    fn put(&self, name: &str, bytes: impl AsRef<[u8]>) {
        let path = self.0.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }
    fn ckc(&self, args: &[&str]) -> Run {
        let exe =
            env::var_os("CKC_JDG_TEST_BIN").unwrap_or_else(|| env!("CARGO_BIN_EXE_ckc").into());
        run(&self.0, &fs::canonicalize(exe).unwrap(), args, "")
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
#[derive(Debug)]
struct Run {
    rc: i32,
    out: String,
    err: String,
}
impl Run {
    #[track_caller]
    fn ok(&self) -> &str {
        assert!(self.rc == 0 && self.err.is_empty(), "{self:?}");
        &self.out
    }
    #[track_caller]
    fn refused(&self, why: &str) {
        assert_eq!(
            (self.rc, self.out.as_str(), self.err.as_str()),
            (1, "", why)
        );
    }
}
fn run(cwd: &Path, bin: &Path, args: &[&str], input: &str) -> Run {
    let mut child = Command::new("timeout")
        .args(["--kill-after=10", "600"])
        .arg(bin)
        .args(args)
        .current_dir(cwd)
        .env("LC_ALL", "C.UTF-8")
        .env("GIT_CEILING_DIRECTORIES", cwd)
        .env("TMPDIR", cwd)
        .env_remove("CKC_MEMO")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    Run {
        rc: out.status.code().unwrap(),
        out: String::from_utf8(out.stdout).unwrap(),
        err: String::from_utf8(out.stderr).unwrap(),
    }
}

// The shared batch owns the observations only: the staged parser + Clex leave with the batch builder.
struct Stage {
    dir: Temp,
}
impl Stage {
    fn new() -> Self {
        let tmp = Temp::new();
        let vendor = root().join("vendor");
        let src = vendor.join("ape");
        run(
            &tmp.0,
            Path::new("cp"),
            &["-R", src.to_str().unwrap(), "ape"],
            "",
        )
        .ok();
        let driver = env::var_os("CKC_JDG_COMPILER")
            .map(PathBuf::from)
            .unwrap_or_else(|| src.join("prolog/ace_to_pl.pl"));
        fs::copy(driver, tmp.0.join("ape/prolog/ace_to_pl.pl")).unwrap();
        fs::copy(
            vendor.join("clex/clex_lexicon.pl"),
            tmp.0.join("ape/prolog/lexicon/clex_lexicon.pl"),
        )
        .unwrap();
        let swi = Path::new("swipl");
        let build = run(
            &tmp.0,
            swi,
            &[
                "-O",
                "-f",
                "none",
                "-F",
                "none",
                "-g",
                "working_directory(_,'ape/prolog/parser'),[fit_to_plp],halt.",
                "-t",
                "halt(9)",
            ],
            "",
        );
        assert_eq!(build.rc, 0, "{build:?}");
        run(
            &tmp.0,
            swi,
            &[
                "-q",
                "-f",
                "none",
                "-F",
                "none",
                "-g",
                // Include the parser's dependencies (Clex in its own module). Re-reading the
                // grammar from source in each of the CDC dump processes costs ~0.3 CPU s per file.
                "style_check(-discontiguous),qcompile('ape/prolog/parser/ace_to_drs.pl',[include(user)]),halt.",
                "-t",
                "halt(9)",
            ],
            "",
        )
        .ok();
        Self { dir: tmp }
    }
    fn invoke(&self, id: &str, ace: &str, tab: Option<&[u8]>, mode: &str, ulex: &str) -> Run {
        let dump = root().join("rust/ckc/prolog/drs_dump.pl");
        let script = if mode == "dump" {
            dump.to_str().unwrap()
        } else {
            "ape/prolog/ace_to_pl.pl"
        };
        let mut args = vec![
            "-q",
            "-f",
            "none",
            "-F",
            "none",
            "-l",
            "ape/prolog/parser/ace_to_drs.qlf",
            "-s",
            script,
            "-g",
            "main",
            "-t",
            "halt(9)",
            "--",
        ];
        let ape = self.dir.0.join("ape");
        if mode == "question" {
            args.push("question");
        }
        args.push(ape.to_str().unwrap());
        if mode != "dump" {
            args.push(id);
            args.push(if let Some(t) = tab {
                self.dir.put("table", t);
                "table"
            } else {
                "-"
            });
        }
        if mode != "dump" || ulex != "-" {
            args.push(ulex);
        }
        if mode == "proof" {
            args.push("proof");
        }
        run(&self.dir.0, Path::new("swipl"), &args, ace)
    }
}

// J2 oracle. Split only outside quoted atoms, lists and compound terms. In particular an
// operator or a time comparison cannot smuggle a word into the set via a different slot.
fn terms(text: &str) -> Vec<&str> {
    let (mut quote, mut escape, mut depth, mut start) = (false, false, 0, 0);
    let mut out = Vec::new();
    for (i, c) in text.char_indices() {
        if escape {
            escape = false;
        } else if quote && c == '\\' {
            escape = true;
        } else if c == '\'' {
            quote = !quote;
        } else if !quote {
            match c {
                '(' | '[' => depth += 1,
                ')' | ']' => depth -= 1,
                ',' if depth == 0 => {
                    out.push(text[start..i].trim());
                    start = i + 1;
                }
                _ => {}
            }
        }
    }
    assert!(!quote && depth == 0, "{text}");
    out.push(text[start..].trim());
    out
}
#[derive(PartialEq, Eq, Debug, Copy, Clone)]
enum Read {
    Body,
    NoNaf,
    Heads,
    NoQualifier,
    Sorted,
    PerGoal,
}
fn stated<'a>(goal: &'a str, how: Read, words: &mut Vec<&'a str>) {
    let (name, args) = goal.split_once('(').unwrap();
    let slot = match name {
        "guideline_entity" | "guideline_event" | "guideline_property" => 2,
        "guideline_qualifier" if how != Read::NoQualifier => 3,
        _ => return,
    };
    words.push(terms(args.strip_suffix(')').unwrap())[slot]);
}
fn without(text: &str, prefix: &str) -> String {
    text.split_inclusive('\n')
        .filter(|line| !line.starts_with(prefix))
        .collect()
}
fn oracle(id: &str, bare: &str, table: &str, how: Read) -> String {
    let mut order: Vec<_> = table
        .lines()
        .filter_map(|l| l.strip_prefix("judgment\t"))
        .map(|s| s.strip_suffix("\tclinician").unwrap())
        .collect();
    if how == Read::Sorted {
        order.sort_unstable();
    }
    let mut bundles = bare.split("\n% S");
    let mut out = bundles.next().unwrap().to_owned() + "\n";
    for (index, bundle) in bundles.enumerate() {
        let s = index + 1;
        assert!(bundle.starts_with(&format!("{s}: ")));
        out += &format!("% S{}\n", bundle.trim_end_matches('\n'));
        let mut words = vec![];
        for line in bundle.lines().skip(1) {
            let clause = line.strip_suffix('.').unwrap();
            assert!(!clause.starts_with(JDG));
            let (head, body) = clause.split_once(" :- ").unwrap_or((clause, ""));
            if how == Read::Heads {
                stated(head, how, &mut words);
            }
            if body.is_empty() {
                continue;
            }
            for goal in terms(body) {
                if let Some(group) = goal.strip_prefix("\\+ ") {
                    if how == Read::NoNaf {
                        continue;
                    }
                    if let Some(group) = group.strip_prefix('(') {
                        for item in terms(group.strip_suffix(')').unwrap()) {
                            stated(item, how, &mut words);
                        }
                    } else {
                        stated(group, how, &mut words);
                    }
                } else {
                    stated(goal, how, &mut words);
                }
            }
        }
        for lemma in &order {
            let w = atom(lemma);
            for _ in words.iter().filter(|&&a| a == w) {
                out += &format!("{JDG}{},{s},{w}).\n", atom(id));
                if how != Read::PerGoal {
                    break;
                }
            }
        }
    }
    out
}
fn reference(id: &str, text: &str, table: &str) -> String {
    oracle(id, &without(text, JDG), table, Read::Body)
}
fn records(pl: &str) -> Vec<&str> {
    pl.lines().filter(|l| l.starts_with(JDG)).collect()
}
#[track_caller]
fn assert_bytes(id: &str, got: &str, want: &str) {
    if got != want {
        let i = got
            .lines()
            .zip(want.lines())
            .take_while(|(a, b)| a == b)
            .count();
        panic!(
            "{id} line {}: expected {:?}, got {:?}; bytes {}/{}",
            i + 1,
            want.lines().nth(i),
            got.lines().nth(i),
            want.len(),
            got.len()
        );
    }
}

const BOXES: &str = concat!(
    "If a patient carefully inspects a blue dog then the patient sleeps.\n",
    "If a patient does not provably carefully inspect a blue dog then the patient sleeps.\n",
    "If a patient does not carefully inspect a blue dog then the patient sleeps.\n",
    "If a patient can carefully inspect a blue dog then the patient sleeps.\n",
    "If it is false that a patient can carefully inspect a blue dog then a cat sleeps.\n",
    "If there is a patient then if there is a cat or there is a dog then the patient should wait.\n",
    "Every dog sleeps.\n",
    "If a dog is inspected by a patient then the patient waits.\n",
    "If a patient has a dog and has a cat then the patient should sleep.\n",
    "If a patient sleeps for 2 days then the patient waits.\n",
    "If a patient has a fever then it is false that a recommendation applies to the patient.\n",
    "A cat should sleep.\n",
    "A mouse sleeps.\n",
);
const BASE: &str = concat!(
    "qualifier\tcarefully\tmanner\nunit\tday\tday\nrelation\tfor\tduration\n",
    "scope\trecommendation\talpha\nexclusion\tapply\tscope\n",
    "supersession\ttest\t20240101 https://example.org/ Law\n",
);
const WORDS: [&str; 17] = [
    "inspect",
    "dog",
    "carefully",
    "blue",
    "cat",
    "have",
    "day",
    "sleep",
    "mouse",
    "for",
    "can",
    "should",
    "manner",
    "alpha",
    "less",
    "actual",
    "unused",
];
const PAIRED: &str = concat!(
    "If a patient does not provably need a drug then the patient sleeps.\n",
    "If a patient needs a drug then the patient waits.\n",
);
const NEGATIVE: &str = concat!(
    "If a patient sleeps for at least 2 days then the patient waits.\n",
    "If a patient waits then a dog sleeps.\n",
    "A dog is blue.\n",
);
struct Doc {
    id: &'static str,
    ace: &'static str,
    table: String,
    pl: Run,
    dump: Run,
}
impl Doc {
    fn input(&self) -> &str {
        self.pl.ok()
    }
    fn certify(&self, tmp: &Temp, pl: &str) -> Run {
        certify(tmp, self.id, self.ace, "-", self.dump.ok(), pl, &self.table)
    }
    fn check(&self) {
        let pl = self.input();
        assert_eq!(pl.matches(DECL).count(), 1);
        assert_eq!(pl.matches(":- multifile(").count(), 24);
        let expected = reference(self.id, pl, &self.table);
        assert_bytes(self.id, pl, &expected);
        let result = self.certify(&Temp::new(), &expected);
        assert!(
            !result.ok().contains(JDG),
            "a judgment is not an obligation"
        );
    }
}
fn certify(tmp: &Temp, id: &str, ace: &str, ulex: &str, dump: &str, pl: &str, table: &str) -> Run {
    tmp.put("input.ace", ace);
    tmp.put("input.drs", dump);
    tmp.put("input.pl", pl);
    let mut args = vec![
        "certify-one",
        "doc",
        id,
        "input.ace",
        ulex,
        "input.drs",
        "input.pl",
    ];
    if !table.is_empty() {
        tmp.put("words", table);
        args.push("words");
    }
    tmp.ckc(&args)
}
impl Stage {
    fn document(&self, id: &'static str, ace: &'static str, table: String) -> Doc {
        let tab = (!table.is_empty()).then_some(table.as_bytes());
        let pl = self.invoke(id, ace, tab, "compile", "-");
        let dump = self.invoke(id, ace, None, "dump", "-");
        Doc {
            id,
            ace,
            table,
            pl,
            dump,
        }
    }
}
struct Batch {
    boxes: Doc,
    negative: Doc,
    plain: Doc,
    paired: Doc,
    patient: Doc,
    unmarked: [Run; 2],
    proof: Run,
    query: Run,
    query_before: Run,
    bad_adverb: Run,
    asserted: Run,
    grammar: Vec<(Case, Run)>,
    generated: Vec<Doc>,
    cdc: Vec<(PathBuf, Run)>,
}
fn pl_files(dir: &Path) -> Vec<PathBuf> {
    let mut files: Vec<_> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|ext| ext == "pl"))
        .collect();
    files.sort();
    files
}
fn batch() -> &'static Batch {
    static RESULTS: OnceLock<Batch> = OnceLock::new();
    RESULTS.get_or_init(observe)
}
fn observe() -> Batch {
    let stage = Stage::new();
    let words = format!("{HEADER}{BASE}{}", rows(&WORDS));
    let boxes = stage.document("test", BOXES, words.clone());
    let negative = stage.document(
        "negative",
        NEGATIVE,
        format!(
            "{HEADER}unit\tday\tday\nrelation\tfor\tduration\n{}",
            rows(&["dog", "blue", "for", "day", "duration", "geq", "unused"])
        ),
    );
    let plain = stage.document("plain", "Every dog sleeps.\n", String::new());
    let before = format!("{HEADER}qualifier\tcarefully\tmanner\n");
    let table = before.clone() + &rows(&["need"]);
    let paired = stage.document("rules", PAIRED, table.clone());
    let patient = stage.document("person", "A patient needs a drug.\n", table);
    let unmarked = [&paired, &patient]
        .map(|d| stage.invoke(d.id, d.ace, Some(before.as_bytes()), "compile", "-"));
    let proof = stage.invoke("test", BOXES, Some(words.as_bytes()), "proof", "-");
    let query = |t: &str| {
        stage.invoke(
            "q",
            "Does a patient inspect a dog?\n",
            Some(t.as_bytes()),
            "question",
            "-",
        )
    };
    let query_before = query(&format!("{HEADER}{BASE}"));
    let query = query(&words);
    let bad_adverb = stage.invoke(
        "bad",
        "Every patient carefully inspects a dog.\n",
        Some((HEADER.to_string() + &rows(&["carefully"])).as_bytes()),
        "compile",
        "-",
    );
    let asserted = stage.invoke(
        "bad",
        "A patient usually sleeps.\n",
        Some(
            format!("{HEADER}qualifier\tusually\tusuality\njudgment\tusually\tclinician\n")
                .as_bytes(),
        ),
        "compile",
        "-",
    );
    let grammar = cases()
        .into_iter()
        .map(|c| {
            let result = stage.invoke("grammar", "A cat sleeps.\n", Some(&c.bytes), "compile", "-");
            (c, result)
        })
        .collect();
    // Across rotations, every slot can lead, disappear, or move past a word not in the condition.
    let mut generated = Vec::new();
    for n in 0..6 {
        let mut subset = ["dog", "inspect", "blue", "carefully", "unused", "sleep"];
        subset.rotate_left(n);
        let table = format!(
            "{HEADER}qualifier\tcarefully\tmanner\n{}",
            rows(&subset[..n + 1])
        );
        let ace = "If a patient does not provably carefully inspect a blue dog then the patient sleeps.\n";
        generated.push(stage.document("generated", ace, table));
    }
    let g = root().join(CDC);
    let mut cdc = vec![];
    let ulex = g.join("lexicon.ulex");
    for path in pl_files(&g.join("pl")) {
        let pl = read(&path);
        if records(&pl).is_empty() {
            continue;
        }
        let ace = g
            .join("ace")
            .join(path.file_name().unwrap())
            .with_extension("ace");
        let dump = stage.invoke("", &read(ace), None, "dump", ulex.to_str().unwrap());
        cdc.push((path, dump));
        if cdc.len() == 60 {
            break;
        }
    }
    Batch {
        boxes,
        negative,
        plain,
        paired,
        patient,
        unmarked,
        proof,
        query,
        query_before,
        bad_adverb,
        asserted,
        grammar,
        generated,
        cdc,
    }
}

#[test]
fn p1_slots_variants_scope_and_supersession() {
    let b = batch();
    let d = &b.boxes;
    d.check();
    // Independent non-vacuity witnesses: real NAF + nested/classical boxes, passive, split,
    // repeated verb, retained unit entity, exclusion, dated root. Each slot alone can win.
    let shape = ["inspect dog carefully blue"; 5].into_iter().chain([
        "dog cat",
        "dog",
        "inspect dog",
        "dog cat have",
        "day sleep",
        "have",
        "",
        "",
    ]);
    let want = shape
        .enumerate()
        .flat_map(|(s, ws)| {
            ws.split_whitespace()
                .map(move |w| format!("{JDG}test,{},{w}).", s + 1))
        })
        .collect::<Vec<_>>();
    assert_eq!(records(d.input()), want);
    let pl = d.input();
    for goal in [
        "\\+ (guideline_entity(",
        "guideline_operator(actual,A,-)",
        "guideline_operator(A,C,can)",
        "guideline_exclusion(alpha) :- ",
        "guideline_unit(",
        "\\+ guideline_exclusion(alpha).",
    ] {
        assert!(pl.contains(goal), "missing {goal}");
    }
    assert!(
        pl.split_once("% S12: ")
            .unwrap()
            .1
            .lines()
            .nth(1)
            .unwrap()
            .contains(" :- guideline_evaluation_date(")
    );
    assert_eq!(pl.matches("\nguideline_supersession(").count(), 13);
    assert_bytes("proof", d.certify(&Temp::new(), pl).ok(), b.proof.ok());
    assert!(!b.proof.ok().contains(JDG));
    let before = digest(&format!("{HEADER}{BASE}"));
    assert!(b.query_before.ok().contains(&before));
    assert_bytes(
        "question",
        b.query.ok(),
        &b.query_before.ok().replace(&before, &digest(&d.table)),
    );
    for input in &b.generated {
        input.check();
    }
}
#[test]
fn p1_non_goals_no_table_and_earlier_refusals() {
    let b = batch();
    for d in [&b.negative, &b.plain, &b.patient] {
        d.check();
        assert!(records(d.input()).is_empty());
    }
    // 'at least' removes the time entity; '2 days' in BOXES keeps it. Only the latter states day.
    for witness in [
        "guideline_pp(",
        "guideline_unit(",
        ",geq,2,day)",
        ",dog,countable) :- ",
        ",blue,pos).",
    ] {
        assert!(b.negative.input().contains(witness), "{witness}");
    }
    assert!(b.plain.input().contains("vocabulary(none)"));
    b.bad_adverb
        .refused("ace_to_pl_error(unsupported,condition_shape(modifier_adv(A,carefully,pos))).\n");
    b.asserted
        .refused("ace_to_pl_error(unsupported,qualifier_shape(asserted,1)).\n");
}
#[test]
fn p1_cdc_compiled_bodies_and_certify_one() {
    let g = root().join(CDC);
    let table = read(g.join("vocabulary.tsv"));
    let ulex = g.join("lexicon.ulex");
    let mut marked = 0;
    for path in pl_files(&g.join("pl")) {
        let id = path.file_stem().unwrap().to_str().unwrap();
        let pl = read(&path);
        let expected = reference(id, &pl, &table);
        assert_bytes(id, &pl, &expected);
        if !records(&expected).is_empty() {
            marked += 1;
        }
    }
    let tmp = Temp::new();
    let docs = &batch().cdc;
    assert_eq!(docs.len(), 60);
    assert!(marked >= docs.len());
    for (path, dump) in docs {
        let id = path.file_stem().unwrap().to_str().unwrap();
        let ace = read(g.join("ace").join(format!("{id}.ace")));
        let expected = reference(id, &read(path), &table);
        let proof = certify(
            &tmp,
            id,
            &ace,
            ulex.to_str().unwrap(),
            dump.ok(),
            &expected,
            &table,
        );
        assert!(!proof.ok().contains(JDG), "{id}");
    }
}
#[test]
fn p1_oracle_kills_five_plants() {
    let d = &batch().boxes;
    let bare = without(d.input(), JDG);
    let want = oracle(d.id, &bare, &d.table, Read::Body);
    for how in [
        Read::NoNaf,
        Read::Heads,
        Read::NoQualifier,
        Read::Sorted,
        Read::PerGoal,
    ] {
        assert!(
            oracle(d.id, &bare, &d.table, how) != want,
            "survived: {how:?}"
        );
    }
}

struct Case {
    bytes: Vec<u8>,
    fault: Option<(&'static str, usize)>,
}
fn cases() -> Vec<Case> {
    let mut cases = Vec::new();
    for (text, why, n) in [
        ("judgment\tx\tclinician\n".into(), "header", 0),
        (HEADER.to_owned(), "no rows", 0),
        (
            format!("{HEADER}judgment\tx\tclinician"),
            "final newline",
            0,
        ),
    ] {
        cases.push(Case {
            bytes: text.into_bytes(),
            fault: Some((why, n)),
        });
    }
    for (line, why) in [
        ("#judgment\tday\tclinician", "comment"),
        ("judgment\tday", "field count"),
        ("judgment\tday\tclinician\t", "field count"),
        ("judgement\tday\tclinician", "kind"),
        ("judgment\t\twrong", "lemma"),
        ("judgment\ttwo words\tclinician", "lemma"),
        ("judgment\tx\u{1f}\tclinician", "lemma"),
        ("judgment\t\u{7f}\tclinician", "lemma"),
        ("judgment\tday\t", "judgment value"),
        ("judgment\tday\tClinician", "judgment value"),
        ("judgment\tday\tclinician ", "judgment value"),
        ("judgment\tword\tpatient", "judgment value"),
        ("judgment\tword\tclinician", "duplicate judgment"),
    ] {
        let text = format!("{HEADER}judgment\tword\tclinician\nunit\tday\tday\n{line}\n");
        cases.push(Case {
            bytes: text.into_bytes(),
            fault: Some((why, 3)),
        });
    }
    let mut bytes = HEADER.as_bytes().to_vec();
    bytes.extend_from_slice(b"judgment\t\xff\tclinician\n");
    cases.push(Case {
        bytes,
        fault: Some(("lemma", 1)),
    });
    // Each inherited kind once, judgment first and last. The frame nouns are also eligible.
    let old = concat!(
        "unit\tday\tday\nrelation\tfor\tduration\nspacing\tat\tinterval\nwindow\tduring\twindow\n",
        "frequency\tper\tperiod\napproximation\tapproximate\tabout\nrange\tto\tminimum\n",
        "strength\tstrong\tstrong\nevidence\thigh\thigh\npreference\tbest\tpreferred\n",
        "alternative\tover\talternative\nqualifier\tcarefully\tmanner\n",
        "scope\trecommendation\talpha\nexclusion\tapply\tscope\n",
        "supersession\tindex\t20240229 https://example.org/ Law\n",
        "superseded\tr2\t20240229 https://example.org/ Law\n",
    );
    assert_eq!(old.lines().count(), 16);
    let mut words: Vec<_> = old.lines().map(|l| l.split('\t').nth(1).unwrap()).collect();
    words.extend(["window", "interval", "!", "é", "Day", "x-y"]);
    let new = rows(&words);
    for bytes in [format!("{HEADER}{old}{new}"), format!("{HEADER}{new}{old}")] {
        cases.push(Case {
            bytes: bytes.into_bytes(),
            fault: None,
        });
    }
    cases
}
const VOC: &str = "guidelines/alpha/vocabulary.tsv";
fn table_fixture() -> Temp {
    let tmp = page_fixture();
    tmp.put(
        "guidelines/alpha/align/index.tsv",
        "0\tace\t0\tA\n0\tsrc\t0\tA\n",
    );
    tmp
}
#[test]
fn p2_table_grammar_and_all_kind_pairs() {
    let tmp = table_fixture();
    for (case, compiler) in &batch().grammar {
        tmp.put(VOC, &case.bytes);
        let got = tmp.ckc(&["check", "guideline", "alpha"]);
        if let Some((why, n)) = case.fault {
            let msg = if n == 0 {
                why.to_owned()
            } else {
                format!("{why} at row {n}")
            };
            let reason = why.replace(' ', "_");
            let term = if n == 0 {
                reason
            } else {
                format!("row({n},{reason})")
            };
            assert_eq!(got.rc, 1, "{msg}: {got:?}");
            assert!(got.err.is_empty(), "{got:?}");
            assert_eq!(got.out, format!("ckc: vocabulary: {VOC}: {msg}\n"));
            assert!(
                compiler.rc == 2
                    && compiler.out.is_empty()
                    && compiler.err.lines().count() == 1
                    && compiler.err.starts_with(&format!(
                        "ace_to_pl_error(vocabulary_load,error(vocabulary({term}),"
                    )),
                "{msg}: {compiler:?}"
            );
        } else {
            let text = std::str::from_utf8(&case.bytes).unwrap();
            let n = text.lines().count() - 1;
            // The tiny page fixture is partial; the first line is the table's complete verdict.
            assert!(
                got.out
                    .starts_with(&format!("ckc: vocabulary ok {VOC} {n} rows\n")),
                "{got:?}"
            );
            assert!(compiler.ok().contains(&digest(text)));
        }
    }
}
#[test]
fn p2_generated_lemmas_value_before_duplicate() {
    use proptest::prop_assert;
    let tmp = table_fixture();
    prop::check(128, ("[A-Za-z0-9_-]{1,18}", 0u8..=4), |(lemma, kind)| {
        let other = match kind {
            1 => format!("{lemma} "),
            2 | 3 => format!("{lemma}-other"),
            _ => lemma.clone(),
        };
        let val = if kind == 2 || kind == 4 {
            "clinician"
        } else {
            "other"
        };
        tmp.put(
            VOC,
            format!("{HEADER}judgment\t{lemma}\tclinician\njudgment\t{other}\t{val}\n"),
        );
        let got = tmp.ckc(&["check", "guideline", "alpha"]);
        let expected = match kind {
            1 => format!("ckc: vocabulary: {VOC}: lemma at row 2\n"),
            2 => format!("ckc: vocabulary ok {VOC} 2 rows\n"),
            4 => format!("ckc: vocabulary: {VOC}: duplicate judgment at row 2\n"),
            _ => format!("ckc: vocabulary: {VOC}: judgment value at row 2\n"),
        };
        prop_assert!(
            got.out.starts_with(&expected),
            "expected {expected}, got {got:?}"
        );
        Ok(())
    });
}

#[test]
fn p3_canonical_mutants_require_certification() {
    let d = &batch().boxes;
    let clean = reference(d.id, d.input(), &d.table);
    let t = Temp::new();
    d.certify(&t, &clean).ok();
    let rec = |s: usize, w: &str| format!("{JDG}test,{s},{w}).\n");
    let a = rec(1, "inspect");
    let b = rec(1, "dog");
    let ab = format!("{a}{b}");
    let date = "guideline_supersession(test,1,source('Law','https://example.org/'),20240101).\n";
    let dropped = clean.replacen(&a, "", 1);
    let moved = dropped.replacen("% S3: ", &format!("{a}% S3: "), 1);
    for (label, n, pl) in [
        ("drop", 1, dropped),
        ("double", 1, clean.replacen(&a, &a.repeat(2), 1)),
        ("swap", 1, clean.replacen(&ab, &format!("{b}{a}"), 1)),
        ("fact", 13, clean.clone() + &rec(13, "mouse")),
        (
            "consequent",
            1,
            clean.replacen("% S2: ", &format!("{}% S2: ", rec(1, "sleep")), 1),
        ),
        ("next sentence", 1, moved),
        (
            "before date",
            1,
            clean.replacen(&format!("{date}{a}"), &format!("{a}{date}"), 1),
        ),
        (
            "document",
            1,
            clean.replacen(&a, &a.replace("test,", "other,"), 1),
        ),
        ("number", 1, clean.replacen(&a, &rec(2, "inspect"), 1)),
        ("word", 1, clean.replacen(&a, &rec(1, "unused"), 1)),
    ] {
        assert!(pl != clean, "unplanted: {label}");
        t.put("input.pl", &pl);
        assert_eq!(t.ckc(&["v1", "check", "input.pl"]).ok(), "", "{label}");
        let got = d.certify(&t, &pl);
        got.refused(&format!("ckc: certify: test: clauses({n}).\n"));
    }
}

const UI_ACE: &str = "A recommendation is appropriate.\nIf a benefit outweighs a risk then a clinician tries a drug.\nIf a patient has a fever then it is false that a recommendation applies to the patient.\nA recommendation applies to a patient.\nOUTWEIGHS outweighs risks.\n";
const UI_ROWS: &str = "qualifier\tappropriate\tapplicability\nscope\trecommendation\talpha\nexclusion\tapply\tscope\n";
fn page_fixture() -> Temp {
    let t = Temp::new();
    for (path, bytes) in [
        ("README.md", "# Reading fixture\n"),
        ("ace/index.ace", UI_ACE),
        (
            "coverage.tsv",
            concat!(
                "# format: id<TAB>file<TAB>page<TAB>section<TAB>status\n",
                "# status: ace(<docid>) | restates(<id>) | uncovered(<class>: <one-clause reason>) | pending\n",
                "# uncovered classes: heading | process | external | aim | descriptive | notice | inexpressible\n",
                "r1\tsource/evidence.txt\tp1\tReading fixture\tace(index)\n"
            ),
        ),
        (
            "source/evidence.txt",
            "Reading fixture evidence\nRegion authority: identify the 1 payloads below\n\n[r1 | p1 | Reading fixture]\nA word.\n",
        ),
        (
            "audit/projection-notes.tsv",
            "# format: docid<TAB>region<TAB>kept<TAB>dropped\nindex\tr1\tword readings\tno material detail\n",
        ),
        (
            "pl/index.pl",
            "guideline_schema_version(2).\nguideline_document(index,ace_sha256(fixture),ulex(none),vocabulary(none)).\nguideline_entity(actual,x,cat,countable).\n",
        ),
    ] {
        t.put(&format!("guidelines/alpha/{path}"), bytes);
    }
    t
}
fn pages(t: &Temp, table: &str) -> [String; 2] {
    t.put(VOC, table);
    let manifest = t.ckc(&["derive-review-manifest", "guidelines/alpha"]);
    t.put("guidelines/alpha/audit/review-manifest.tsv", manifest.ok());
    ["/g/alpha/index.html", "/g/alpha/doc/index.html"].map(|path| {
        let response = t.ckc(&["ui", "request", "GET", path, ".", "--token", "tok"]);
        let page = response.ok();
        assert!(
            page.starts_with("HTTP 200\n"),
            "{path}: {}",
            page.lines().next().unwrap()
        );
        page.to_owned()
    })
}
// Reviewer-18 F2, F3, F5: a passive reads its verb; the row order moves neither the reading nor the
// review digest; a row whose word stands only as a participle is one of the document's rows; the
// exclusion verb stays plain outside exclusions although a judgment row names it.
#[test]
fn p6_passive_row_order_and_the_scope_pair() {
    let t = page_fixture();
    t.put(
        "guidelines/alpha/ace/index.ace",
        "If a dog is needed by a man and a plan is planned then the man waits.\nA man needs a dog and applies a plan.\n",
    );
    let see = |words: &[&str]| {
        let [_, doc] = pages(&t, &format!("{HEADER}{}{UI_ROWS}", rows(words)));
        let digest = doc.split_once("name=\"review_sha256\" value=\"").unwrap().1[..64].to_owned();
        let buttons: Vec<_> = doc
            .split(" class=\"rw\" aria-pressed=\"false\" data-w=\"")
            .skip(1)
            .map(|s| {
                s.split_once("</button>")
                    .unwrap()
                    .0
                    .split_once("\">")
                    .unwrap()
            })
            .map(|(lemma, word)| (lemma.to_owned(), word.to_owned()))
            .collect();
        (buttons, digest)
    };
    let pair = |l: &str, w: &str| (l.to_owned(), w.to_owned());
    let (buttons, _) = see(&["need", "plan", "apply"]);
    assert_eq!(
        buttons,
        [
            pair("need", "needed"),
            pair("plan", "plan"),
            pair("plan", "planned"),
            pair("need", "needs"),
            pair("plan", "plan"),
        ]
    );
    let both = see(&["needs", "need", "plan"]);
    assert_eq!(both.0[0], pair("need", "needed"));
    assert_eq!(both.0[3], pair("needs", "needs"));
    assert_eq!(both, see(&["plan", "need", "needs"]));
    for (lemma, participle) in [
        ("warrant", "warranted"),
        ("require", "required"),
        ("plan", "planned"),
        ("carry", "carried"),
        ("mimic", "mimicked"),
    ] {
        t.put(
            "guidelines/alpha/ace/index.ace",
            format!("If a dog is {participle} by a man then the man waits.\n"),
        );
        let (buttons, digest) = see(&[lemma]);
        assert_eq!(buttons, [pair(lemma, participle)]);
        assert_ne!(digest, see(&["want"]).1, "{participle}");
    }
}
#[test]
fn p6_without_judgments_matches_pre_unit_bytes() {
    // Full responses for this fixed fixture at 7aceb0178, the commit below the unit. No HEAD,
    // wall clock, random token or compiler output enters the comparison.
    let [index, doc] =
        pages(&page_fixture(), &format!("{HEADER}{UI_ROWS}")).map(|page| rvk::map(&page, false));
    assert_eq!(
        sha(&index),
        "f03d5e7f6f1b8a7b0d3fee682f306ed1867f89963c5d5aab82473d9c5698097e"
    );
    assert_eq!(
        sha(&doc),
        "1c27b6c468e7ad8e1f87ed74ceff35740fc6b6cf648d052b61a04a11b8d364d6"
    );
}
#[test]
fn p6_order_forms_suffix_and_scope_collision() {
    const J: &str = "a word that asks for a judgment when it stands in a condition";
    const Q: &str = "a qualifier: Condition of use";
    const N: &str = "every recommendation of this guideline";
    const E: &str = "the verb of a scope exclusion: when its condition holds, no recommendation of this guideline applies to the patient";
    let t = page_fixture();
    let words = [
        "try",
        "outweigh",
        "recommendation",
        "appropriate",
        "OUTWEIGHS",
        "trie",
        "unused",
    ];
    let table = format!("{HEADER}{}{UI_ROWS}", rows(&words));
    // A canonical fixture pairs the exclusion with line 3 only. This tests table readings,
    // including case and colliding regular forms, independently of the ACE parser's lexicon.
    let mut pl = include_str!("../../../tests/ur-ui/canonical-header.pl.in")
        .replace("@DOC@", "index")
        .replace("@ATOM@", "index")
        .replace("@ACE_SHA@", &atom(&sha(UI_ACE)))
        .replace("@TABLE_SHA@", &format!("sha256({})", atom(&sha(&table))))
        .replace(
            "guideline_schema_version(1).",
            "guideline_schema_version(2).",
        );
    for (i, line) in UI_ACE.lines().enumerate() {
        let fact = if i == 2 {
            "guideline_exclusion(alpha)."
        } else {
            "guideline_event(actual,e,wait)."
        };
        pl += &format!("% S{}: {line}\n{fact}\n", i + 1);
    }
    t.put("guidelines/alpha/pl/index.pl", pl);
    t.ckc(&["v1", "check", "guidelines/alpha/pl/index.pl"]).ok();
    let [index, doc] = pages(&t, &table);
    let rows = [("appropriate", Q), ("recommendation", N), ("apply", E)]
        .into_iter()
        .chain(words.map(|w| (w, J)))
        .map(|(w, reading)| format!("<tr><td>{w}</td><td>{reading}</td></tr>"))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        index
            .split_once("<h2>Word meanings</h2>")
            .unwrap()
            .1
            .contains(&format!("<tbody>{rows}</tbody>"))
    );
    assert!(index.contains("have a solid underline only in the sentences"));
    let buttons: Vec<_> = doc
        .split("<button type=\"button\" class=\"rw\" aria-pressed=\"false\" data-w=\"")
        .skip(1)
        .map(|s| {
            s.split_once("</button>")
                .unwrap()
                .0
                .split_once("\">")
                .unwrap()
        })
        .collect();
    assert_eq!(
        buttons,
        [
            ("appropriate", "appropriate"),
            ("outweigh", "outweighs"),
            ("trie", "tries"),
            ("recommendation", "recommendation"),
            ("apply", "applies"),
            ("OUTWEIGHS", "OUTWEIGHS"),
            ("outweigh", "outweighs")
        ]
    );
    for (lemma, reading) in [
        ("recommendation", format!("{N}, and as {J}")),
        ("appropriate", format!("{Q}, and as {J}")),
        ("outweigh", J.to_owned()),
        ("trie", J.to_owned()),
        ("apply", E.to_owned()),
        ("OUTWEIGHS", J.to_owned()),
    ] {
        let span = format!(
            "<span data-w=\"{lemma}\" hidden>In this guideline, the compiler reads {lemma} as {reading}.</span>"
        );
        assert_eq!(doc.matches(&span).count(), 1, "{span}");
    }
    assert_eq!(
        doc.matches(" hidden>In this guideline, the compiler reads ")
            .count(),
        6
    );
}

fn model(t: &Temp, rules: &str, person: &str) -> String {
    t.put("rules", rules);
    t.put("person", person);
    t.put("empty", "");
    t.put("world", "rules\tempty\nperson\tempty\n");
    t.ckc(&["v1", "model", "world"]).ok().to_owned()
}
#[test]
fn p5_model_checker_rejects_changed_or_missing_record() {
    let b = batch();
    let t = Temp::new();
    // Both inputs are compiled twice. Only CDC-style judgment rows change, leaving
    // a valid table for the independently compiled control.
    let before = model(&t, b.unmarked[0].ok(), b.unmarked[1].ok());
    let list = model(&t, b.paired.input(), b.patient.input());
    let marked = digest(&b.paired.table);
    let plain = digest(&without(&b.paired.table, "judgment\t"));
    assert_eq!(list.matches(&marked).count(), 2);
    assert_eq!(before.matches(&plain).count(), 2);
    assert_bytes(
        "patient world",
        &without(&list, JDG).replace(&marked, &plain),
        &before,
    );
    assert_eq!(
        records(&list),
        [
            "guideline_judgment(rules,1,need).",
            "guideline_judgment(rules,2,need)."
        ]
    );
    t.put("proposal", &list);
    assert_eq!(
        t.ckc(&["v1", "model-check", "world", "proposal"]).ok(),
        format!(
            "ace_to_pl model ok 2 documents {} facts\n",
            list.lines().count()
        )
    );
    for line in records(&list) {
        let n = list.lines().position(|row| row == line).unwrap() + 1;
        for forged in [
            list.replace(&format!("{line}\n"), ""),
            list.replace(line, &line.replace("need", "require")),
        ] {
            t.put("proposal", forged);
            t.ckc(&["v1", "model-check", "world", "proposal"])
                .refused(&format!("ace_to_pl_error(proof,model(line({n}))).\n"));
        }
    }
}
#[test]
fn p7_absent_and_present_judgment_reverse_only_the_rules() {
    let b = batch();
    b.paired.check();
    let t = Temp::new();
    let facts = b.patient.input();
    let need = facts
        .lines()
        .find(|l| l.starts_with("guideline_event(") && l.ends_with(",need)."))
        .unwrap();
    let missing = facts.replace(&format!("{need}\n"), "");
    assert_eq!(missing.lines().count() + 1, facts.lines().count());
    for (person, derived, blocked) in [
        (missing.as_str(), "sleep", "wait"),
        (facts, "wait", "sleep"),
    ] {
        let list = model(&t, b.paired.input(), person);
        assert_eq!(
            records(&list),
            [
                "guideline_judgment(rules,1,need).",
                "guideline_judgment(rules,2,need)."
            ]
        );
        let count = |verb: &str| {
            list.lines()
                .filter(|l| {
                    l.starts_with("guideline_event(actual,'$guideline_id'(product,rules,")
                        && l.ends_with(&format!(",{verb})."))
                })
                .count()
        };
        assert_eq!((count(derived), count(blocked)), (1, 0), "{list}");
    }
}
