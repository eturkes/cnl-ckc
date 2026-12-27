// Consumer recipe (contract cr): the tabling declaration of REFERENCE § Loading a whole
// knowledge base lets a standard engine answer over every committed document + one patient;
// a well-founded rerun (tnot over one predicate per `\+`, no search keys) must agree with no undefined
// answer. The section's guard before a foreign file loads (`ckc v1 check`; contract sec2 F8) is graded
// against SWI-Prolog's own reading of a comment line.
// Fixtures `tests/consumer/`; the dose world is the dose-arithmetic query fixture's.
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[path = "support/swi_load.rs"]
mod swi_load;
use swi_load::{consult_goal, quote};

const HEADING: &str = "### Loading a whole knowledge base\n";
const DOSE: &str = "tests/queries/green/dose-arithmetic/tree/guidelines/fx";

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

struct Scratch(PathBuf);
impl Scratch {
    fn new(name: &str) -> Self {
        let dir = root()
            .join("rust/target/consumer-recipe")
            .join(format!("{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Scratch(dir)
    }
    fn file(&self, name: &str, text: &str) -> PathBuf {
        let path = self.0.join(name);
        fs::write(&path, text).unwrap();
        path
    }
    fn fixture(&self, name: &str) -> PathBuf {
        let text = fs::read_to_string(root().join("tests/consumer").join(format!("{name}.in")));
        self.file(name, &text.unwrap())
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

// The section's `prolog` blocks (contracts id2 D5, wfc D11): [0] the identifier predicate's
// `multifile` declaration, [1] the one `:- table` directive, [2] the negations, [3] the search keys,
// [4] the post-load identifier check.
fn recipe_blocks() -> Vec<String> {
    let text = fs::read_to_string(root().join("docs/REFERENCE.md")).unwrap();
    let mut at = text.find(HEADING).expect("REFERENCE: no recipe heading") + HEADING.len();
    let end = at + text[at..].find("\n### ").unwrap_or(text.len() - at);
    let mut blocks = Vec::new();
    while let Some(i) = text[at..end].find("```prolog\n") {
        let from = at + i + 10;
        let to = from + text[from..].find("```\n").unwrap();
        blocks.push(text[from..to].to_owned());
        at = to + 4;
    }
    assert_eq!(
        blocks.len(),
        5,
        "REFERENCE recipe = declaration, table, negations, keys, check"
    );
    blocks
}

// A goal run the way a consumer runs a question: after the identifier check.
fn checked(goal: &str) -> String {
    format!("{}, {goal}", identifier_check())
}

// What a consumer loads before the first document.
fn recipe() -> String {
    recipe_blocks()[..4].concat()
}

// The post-load identifier check as a goal (its trailing `.` dropped).
fn identifier_check() -> String {
    recipe_blocks()[4]
        .trim_end()
        .strip_suffix('.')
        .expect("recipe check ends with `.`")
        .to_owned()
}

fn sorted(dir: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = match fs::read_dir(dir) {
        Ok(entries) => entries.map(|e| e.unwrap().path()).collect(),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => vec![],
        Err(e) => panic!("{}: {e}", dir.display()),
    };
    v.retain(|p| p.extension().is_some_and(|e| e == "pl"));
    v.sort();
    v
}

fn guidelines() -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = fs::read_dir(root().join("guidelines"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.is_dir())
        .collect();
    v.sort();
    v
}

// Every committed document of every guideline.
fn corpus() -> Vec<PathBuf> {
    guidelines()
        .iter()
        .flat_map(|g| sorted(&g.join("pl")))
        .collect()
}

const CDC: &str = "cdc-2022-opioid";

// The driver goal that prints one guideline's own row: its scope key + its documents name it.
fn share_goal(id: &str, docs: &[PathBuf]) -> String {
    let table = fs::read_to_string(root().join("guidelines").join(id).join("vocabulary.tsv"));
    let key = table
        .unwrap_or_default()
        .lines()
        .find_map(|l| Some(l.strip_prefix("scope\t")?.split_once('\t')?.1.to_owned()))
        .unwrap_or_else(|| "none".to_owned());
    let docs: Vec<String> = docs
        .iter()
        .map(|d| format!("'{}'", d.file_stem().unwrap().to_str().unwrap()))
        .collect();
    format!("share('{id}', '{key}', [{}])", docs.join(","))
}

// `share <guideline> <exclusion> <should> <must> <may>`: one guideline's row.
fn share(out: &str, id: &str) -> [usize; 4] {
    let row = out
        .lines()
        .find_map(|l| l.strip_prefix(&format!("share {id} ")))
        .unwrap_or_else(|| panic!("no share row of {id}\n{out}"));
    let row: Vec<usize> = row.split(' ').map(|n| n.parse().unwrap()).collect();
    row.try_into().unwrap()
}

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Plain,
    Recipe,
    WellFounded,
}

// Load order: the recipe (absent in Plain; its first two blocks under the well-founded rewrite,
// which reads the documents' own `\+`), the driver, guidelines/schema.pl, `documents`, then `extra`.
fn load(s: &Scratch, mode: Mode, documents: &[PathBuf], extra: &[PathBuf]) -> Vec<PathBuf> {
    let mut v = Vec::new();
    if mode == Mode::Recipe {
        v.push(s.file("recipe.pl", &recipe()));
    }
    if mode == Mode::WellFounded {
        v.push(s.file("recipe.pl", &recipe_blocks()[..2].concat()));
        v.push(s.fixture("wfs.pl"));
    }
    v.push(s.fixture("driver.pl"));
    v.push(root().join("guidelines/schema.pl"));
    v.extend(documents.iter().cloned());
    v.extend(extra.iter().cloned());
    v
}

// One SWI-Prolog process under a UTF-8 locale (LC_ALL=C adds source-load warnings).
fn run(s: &Scratch, files: &[PathBuf], goal: &str) -> std::process::Output {
    Command::new("timeout")
        .args([
            "--kill-after=5",
            "900",
            "swipl",
            "-q",
            "-f",
            "none",
            "-F",
            "none",
            "-g",
        ])
        .arg(consult_goal(&s.0, files, goal))
        .args(["-t", "halt"])
        .current_dir(&s.0)
        .env("LANG", "C.UTF-8")
        .env("LC_ALL", "C.UTF-8")
        .stdin(Stdio::null())
        .output()
        .unwrap()
}

// The load gate (contract sgw D7): REFERENCE promises that documents co-load with no
// warnings, so rc 0 + an empty stderr; a warning fails it like an error.
fn quiet(out: &std::process::Output) -> Result<(), String> {
    let stderr = String::from_utf8_lossy(&out.stderr);
    if out.status.success() && stderr.is_empty() {
        Ok(())
    } else {
        Err(format!("swipl rc {:?}: {stderr}", out.status.code()))
    }
}

// The gate's stdout.
fn swipl(s: &Scratch, files: &[PathBuf], goal: &str) -> String {
    let out = run(s, files, goal);
    if let Err(why) = quiet(&out) {
        panic!("{why}");
    }
    String::from_utf8(out.stdout).unwrap()
}

// D7 firing: the pre-SGW spelling of a formula document (its reading = the letter form, P3)
// prints `Singleton variables`, which the gate names with the file; the pre-SGW gate (ERROR
// lines only) passes the same load.
#[test]
fn warning_lines_fail_the_load_gate() {
    let s = Scratch::new("warning-gate");
    let doc = root().join("guidelines/cdc-2022-opioid/pl/cdc2022-opioid-s42-15.pl");
    let letters = ckc_kernel::contract::v1_read(&fs::read(&doc).unwrap());
    let pre = s.file("s42-15-letters.pl", &String::from_utf8(letters).unwrap());
    let files = [root().join("guidelines/schema.pl"), pre];
    let out = run(&s, &files, "true");
    let why = quiet(&out).expect_err("a warning passed the gate");
    assert!(
        why.contains("Singleton variables") && why.contains("s42-15-letters.pl"),
        "{why}"
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        out.status.success() && !stderr.lines().any(|l| l.starts_with("ERROR")),
        "the planted ERROR-only gate no longer passes the warning: {stderr}"
    );
    assert!(quiet(&run(&s, &files[..1], "true")).is_ok(), "schema alone");
}

// So many corpora in one load, three or more, that the file list fits no exec argument (E2BIG, os error
// 7): how many that takes follows from the length of the checkout's path.
#[test]
fn a_tripled_corpus_loads() {
    let s = Scratch::new("tripled");
    let mut files = load(&s, Mode::Plain, &corpus(), &[]);
    let refused = |files: &[PathBuf]| {
        let list: Vec<String> = files.iter().map(|p| quote(p)).collect();
        let spawned = Command::new("true").arg(list.join(",")).status();
        spawned.err().and_then(|e| e.raw_os_error()) == Some(7)
    };
    for copy in 2..10 {
        if copy > 3 && refused(&files) {
            break;
        }
        let dir = s.0.join(format!("copy-{copy}"));
        fs::create_dir(&dir).unwrap();
        for document in corpus() {
            let to = dir.join(document.file_name().unwrap());
            fs::copy(document, &to).unwrap();
            files.push(to);
        }
    }
    assert!(refused(&files), "the list fits one argument");
    swipl(&s, &files, "true");
}

// `enum <goal> <count> undefined <n> <hash>` rows by goal.
fn enums(out: &str) -> BTreeMap<String, (usize, usize, String)> {
    out.lines()
        .filter_map(|l| l.strip_prefix("enum "))
        .map(|l| {
            let f: Vec<&str> = l.split(' ').collect();
            assert!(f.len() == 5 && f[2] == "undefined", "enum row: {l}");
            (
                f[0].to_owned(),
                (
                    f[1].parse().unwrap(),
                    f[3].parse().unwrap(),
                    f[4].to_owned(),
                ),
            )
        })
        .collect()
}

fn world(s: &Scratch, name: &str) -> PathBuf {
    match name {
        "dose" => root().join(DOSE).join("pl/world.pl"),
        _ => s.fixture(&format!("{name}.pl")),
    }
}

#[test]
fn recipe_tables_every_schema_predicate() {
    let doc = sorted(&guidelines()[0].join("pl")).remove(0);
    let declared: Vec<String> = fs::read_to_string(&doc)
        .unwrap()
        .lines()
        .filter_map(|l| {
            l.strip_prefix(":- multifile(")?
                .strip_suffix(").")
                .map(str::to_owned)
        })
        .collect();
    let recipe = recipe_blocks().remove(1);
    let tabled: Vec<String> = recipe
        .trim_end()
        .strip_prefix(":- table ")
        .and_then(|r| r.strip_suffix('.'))
        .expect("recipe = one `:- table ….` directive")
        .split(',')
        .map(|p| p.trim().to_owned())
        .collect();
    assert_eq!(declared.len(), 24, "{}: schema declarations", doc.display());
    assert_eq!(
        tabled,
        declared,
        "recipe vs the declarations of {}",
        doc.display()
    );
}

// The driver goals of one guideline's committed questions.
fn question_goals(guideline: &Path) -> Vec<String> {
    sorted(&guideline.join("queries/pl"))
        .iter()
        .map(|q| {
            let a = guideline
                .join("queries/answers")
                .join(q.file_name().unwrap());
            format!("answer({}, {})", quote(q), quote(&a))
        })
        .collect()
}

// Each guideline's questions run over its own documents, the composition `ckc queries` answers.
#[test]
fn committed_questions_keep_their_answers_under_the_recipe() {
    let mut asked = 0;
    for g in guidelines() {
        let calls = question_goals(&g);
        if calls.is_empty() {
            continue;
        }
        let s = Scratch::new(&format!("questions-{asked}"));
        let documents = sorted(&g.join("pl"));
        let out = swipl(
            &s,
            &load(&s, Mode::Recipe, &documents, &[]),
            &checked(&calls.join(", ")),
        );
        let rows: Vec<&str> = out.lines().filter(|l| l.starts_with("answer ")).collect();
        assert_eq!(rows.len(), calls.len(), "{out}");
        assert!(rows.iter().all(|r| r.ends_with(" same")), "{out}");
        asked += calls.len();
    }
    assert!(asked > 0, "no committed question");
}

// A second guideline that recommends something for the CDC-excluded minor + adds an answer to a
// CDC question: each guideline's share stays its own, while the counts + answers over the whole
// composition (the oracles that expect one guideline alone) move.
#[test]
fn a_second_guideline_leaves_the_first_ones_expectations_alone() {
    let s = Scratch::new("second");
    let second = s.fixture("second.pl");
    let mut goals = question_goals(&root().join("guidelines").join(CDC));
    goals.push(share_goal(
        CDC,
        &sorted(&root().join("guidelines").join(CDC).join("pl")),
    ));
    goals.push(share_goal("second", std::slice::from_ref(&second)));
    goals.push("enum".to_owned());
    let files = load(&s, Mode::Recipe, &corpus(), &[second, world(&s, "minor")]);
    let out = swipl(&s, &files, &checked(&goals.join(", ")));
    assert_eq!(share(&out, CDC), [1, 0, 0, 0], "{out}");
    assert_eq!(share(&out, "second"), [0, 1, 0, 0], "{out}");
    assert!(enums(&out)["should"].0 > 0, "{out}");
    assert!(
        out.contains("answer 'category-a-recommendations' differs\n"),
        "{out}"
    );
}

// A goal that meets its own pattern inside a negation while no statement depends on its own
// negation (`recursion-check` passes the composition): the third block reads the finished table;
// SWI-Prolog stops the documents' own `\+` with an error (before 11.0.2: a wrong statement).
#[test]
fn a_negation_waits_for_the_table_it_reads() {
    let s = Scratch::new("call-loop");
    let docs = ["loop-kb.pl", "loop-patient.pl"].map(|f| s.fixture(f));
    let manifest = docs
        .iter()
        .map(|d| format!("{}\t{}\n", d.display(), d.display()))
        .collect::<String>();
    let gate = Command::new(env!("CARGO_BIN_EXE_ckc"))
        .args(["v1", "recursion-check"])
        .arg(s.file("manifest.tsv", &manifest))
        .output()
        .unwrap();
    assert!(gate.status.success(), "{gate:?}");
    let seen = |name: &str, blocks: &[usize]| {
        let all = recipe_blocks();
        let text = blocks.iter().map(|&b| all[b].as_str()).collect::<String>();
        let mut files = vec![s.file(name, &text), root().join("guidelines/schema.pl")];
        files.extend(docs.iter().cloned());
        run(
            &s,
            &files,
            "forall(guideline_property(actual, X, seen, pos), (arg(2, X, D), writeln(D)))",
        )
    };
    let out = seen("recipe.pl", &[0, 1, 2, 3]);
    quiet(&out).unwrap();
    assert_eq!(out.stdout, b"loop-patient\n");
    let out = seen("without-the-third.pl", &[0, 1, 3]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        !out.status.success() && stderr.contains("prunes a call to an incomplete table"),
        "plain \\+ does not stop here: the text is stale: {out:?}"
    );
}

// Each world: the recipe finishes every open goal; the well-founded run gives the same answer
// sets with no undefined answer; a scope exclusion silences every should/must/may box of its own
// guideline. The worlds are written for CDC, so another guideline brings its own rows.
#[test]
fn patient_worlds_finish_and_agree_with_the_well_founded_model() {
    let cases = [
        ("dose", CDC, false),
        ("adult", CDC, false),
        ("minor", CDC, true),
        ("cancer", CDC, true),
    ];
    let runs: Vec<_> = cases
        .iter()
        .flat_map(|&(w, id, _)| {
            [Mode::Recipe, Mode::WellFounded].map(|mode| {
                std::thread::spawn(move || {
                    let s = Scratch::new(&format!("{w}-{}", mode as u8));
                    let files = load(&s, mode, &corpus(), &[world(&s, w)]);
                    let own = sorted(&root().join("guidelines").join(id).join("pl"));
                    let goal = checked(&format!("enum, {}", share_goal(id, &own)));
                    (w, swipl(&s, &files, &goal))
                })
            })
        })
        .collect();
    let mut by_world: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for r in runs {
        let (w, out) = r.join().unwrap();
        by_world.entry(w).or_default().push(out);
    }
    for (w, id, excluded) in cases {
        let [a, b] = <[_; 2]>::try_from(by_world.remove(w).unwrap()).unwrap();
        let (ra, rb) = (enums(&a), enums(&b));
        assert_eq!(ra.len(), 7, "{w}: {a}");
        assert_eq!(ra, rb, "{w}: recipe vs well-founded\n{a}\n{b}");
        assert!(
            ra.values().all(|(_, u, _)| *u == 0),
            "{w}: undefined answers\n{b}"
        );
        let own = share(&a, id);
        assert_eq!(own, share(&b, id), "{w}: {id}\n{a}\n{b}");
        if excluded {
            assert_eq!(own, [1, 0, 0, 0], "{w}: {id} exclusion, boxes\n{a}");
        } else {
            assert_eq!(own[0], 0, "{w}: {id} exclusion\n{a}");
            assert!(own[1] > 0, "{w}: {id} no should box\n{a}");
        }
    }
}

// SUP3 (contract sup1 D3/D4): the superseded document's should/must/may boxes derive only for
// an evaluation date before its effective date; its records derive in every composition. The
// earlier date restores exactly the boxes the adult world derived before the table rows.
#[test]
fn superseded_document_blocks_by_default_and_an_earlier_date_restores_it() {
    const DOC: &str = "cdc2022-opioid-rec12-imp08";
    let cases = [
        ("none", None),
        ("before", Some(20221228)),
        ("on", Some(20221229)),
    ];
    let runs: Vec<_> = cases
        .iter()
        .map(|&(name, date)| {
            std::thread::spawn(move || {
                let s = Scratch::new(&format!("superseded-{name}"));
                let mut extra = vec![world(&s, "adult")];
                if let Some(d) = date {
                    extra.push(s.file(
                        "date.pl",
                        &format!(
                            ":- multifile(guideline_evaluation_date/1).\nguideline_evaluation_date({d}).\n"
                        ),
                    ));
                }
                let out = swipl(
                    &s,
                    &load(&s, Mode::Recipe, &corpus(), &extra),
                    &checked(&format!("doc_boxes('{DOC}')")),
                );
                let f: Vec<&str> = out
                    .lines()
                    .find_map(|l| l.strip_prefix("boxes "))
                    .unwrap_or_else(|| panic!("{name}: no boxes row\n{out}"))
                    .split(' ')
                    .collect();
                assert!(f.len() == 4 && f[0] == DOC && f[2] == "records", "{name}: {out}");
                (name, (f[1].parse::<usize>().unwrap(), f[3].parse::<usize>().unwrap()))
            })
        })
        .collect();
    let got: BTreeMap<_, _> = runs.into_iter().map(|r| r.join().unwrap()).collect();
    assert_eq!(
        got["none"],
        (0, 3),
        "no evaluation date: blocked, 3 records"
    );
    assert_eq!(got["on"], (0, 3), "the effective date itself: blocked");
    assert_eq!(got["before"], (2, 3), "an earlier date restores the boxes");
}

#[test]
fn dose_questions_answer_under_the_recipe_and_open_goals_diverge_without_it() {
    let s = Scratch::new("dose");
    let fx = root().join(DOSE);
    let calls: Vec<String> = ["q-mme", "q-mme-exact"]
        .iter()
        .map(|q| {
            let pl = fx.join(format!("queries/pl/{q}.pl"));
            let ans = fx.join(format!("queries/answers/{q}.pl"));
            format!("answer({}, {})", quote(&pl), quote(&ans))
        })
        .collect();
    let world = fx.join("pl/world.pl");
    let out = swipl(
        &s,
        &load(&s, Mode::Recipe, &corpus(), std::slice::from_ref(&world)),
        &checked(&calls.join(", ")),
    );
    assert_eq!(out.matches(" same\n").count(), 2, "{out}");
    // Firing: plain left-to-right search answers the targeted questions (binding-first bodies,
    // contract bf) but does not exhaust every should box of the same composition.
    let goal = "bounded(1, control, true), \
                bounded_all(20, plain, guideline_operator(actual, _, should))";
    let out = swipl(&s, &load(&s, Mode::Plain, &corpus(), &[world]), goal);
    let search = out.strip_prefix("bounded control yes\n");
    assert!(
        search.is_some_and(|out| unfinished(out, "plain")),
        "plain search exhausted every should box: the recipe text may be stale\n{out}"
    );
}

// Contract sec2 F8: `ckc v1 check` is the guard that the section names before a file from another
// source loads, and a comment line is the one place where a canonical file holds free text. So the
// kernel must refuse a comment wherever SWI-Prolog ends one before its line does: what follows
// there loads as program text. Oracle = SWI-Prolog over every code point: the fact behind a code
// point loads only if the comment ended at it.
#[test]
fn the_kernel_refuses_a_comment_wherever_swi_prolog_ends_one() {
    use ckc_kernel::EV1Verdict::{Ok as Accept, Reject};
    let s = Scratch::new("comment-end");
    let mut probe = String::from(":- dynamic(h/1).\n");
    for c in (1..=0x10_FFFF).filter_map(char::from_u32) {
        if c != '\n' {
            probe += &format!("% x{c}h({}).\n", c as u32);
        }
    }
    probe += "h(0).\n";
    let out = run(
        &s,
        &[s.file("probe.pl", &probe)],
        "forall(h(X), (write(X), nl))",
    );
    let mut ends: Vec<u32> = String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(|l| l.parse().unwrap())
        .collect();
    assert_eq!(ends.pop(), Some(0), "SWI-Prolog read the probe to its end");
    for known in ['\r', '\u{2028}'] {
        assert!(ends.contains(&(known as u32)), "the oracle found {ends:x?}");
    }
    let doc = root().join("guidelines/cdc-2022-opioid/pl/cdc2022-opioid-rec01-imp01.pl");
    let doc = fs::read_to_string(doc).unwrap();
    let at = doc.find("% S1: ").unwrap() + 6;
    assert!(matches!(
        ckc_kernel::contract::v1_check(doc.as_bytes()),
        Accept
    ));
    for end in ends.iter().map(|c| char::from_u32(*c).unwrap()) {
        let smuggled = format!("{}{end}:- halt(7).{end}% {}", &doc[..at], &doc[at..]);
        match ckc_kernel::contract::v1_check(smuggled.as_bytes()) {
            Reject { at: refused } => assert_eq!(refused, at, "U+{:04X}", end as u32),
            Accept => panic!("the kernel reads on over U+{:04X}", end as u32),
        }
    }
    // Outside the law: a tab, where SWI-Prolog reads on, + a carriage return that ends the comment
    // (a CRLF line: the line feed follows, so nothing loads between the two).
    assert!(!ends.contains(&('\t' as u32)), "the oracle found {ends:x?}");
    let eol = at + doc[at..].find('\n').unwrap();
    let kept = format!("{}\t{}\r{}", &doc[..at], &doc[at..eol], &doc[eol..]);
    assert!(matches!(
        ckc_kernel::contract::v1_check(kept.as_bytes()),
        Accept
    ));
    let load = run(&s, &[s.file("kept.pl", &kept)], "true");
    assert_eq!(load.status.code(), Some(0), "SWI-Prolog loads a CRLF line");
    // The published guard itself, on the file that SWI-Prolog would stop at.
    let file = s.file(
        "smuggled.pl",
        &format!("{}\r:- halt(7).\r% {}", &doc[..at], &doc[at..]),
    );
    let load = run(&s, std::slice::from_ref(&file), "true");
    assert_eq!(load.status.code(), Some(7), "SWI-Prolog ran the directive");
    let guard = Command::new(env!("CARGO_BIN_EXE_ckc"))
        .args(["v1", "check"])
        .arg(&file)
        .output()
        .unwrap();
    assert_eq!(guard.status.code(), Some(2), "ckc v1 check");
}

// The law's own table (contract sec2 R-F8) at the library seam, where no shell law reads first:
// each refused character, the two controls that stay + the neighbours of each refused range.
#[test]
fn the_kernel_refuses_a_comment_at_each_character_of_its_law() {
    use ckc_kernel::EV1Verdict::{Ok as Accept, Reject};
    let doc = root().join("guidelines/cdc-2022-opioid/pl/cdc2022-opioid-rec01-imp01.pl");
    let doc = fs::read_to_string(doc).unwrap();
    let at = doc.find("% S1: ").unwrap() + 6;
    let eol = at + doc[at..].find('\n').unwrap();
    let put = |i: usize, s: &str| format!("{}{s}{}", &doc[..i], &doc[i..]);
    let refused = (0..0x20)
        .filter(|c| ![0x09, 0x0A].contains(c))
        .chain([0x7F])
        .chain(0x80..=0x9F)
        .chain(0x2028..=0x202E)
        .chain(0x2066..=0x2069);
    for c in refused.map(|c| char::from_u32(c).unwrap()) {
        match ckc_kernel::contract::v1_check(put(at, &c.to_string()).as_bytes()) {
            Reject { at: place } => assert_eq!(place, at, "U+{:04X}", c as u32),
            Accept => panic!("the kernel reads on over U+{:04X}", c as u32),
        }
    }
    for kept in "\t ~\u{A0}\u{2027}\u{202F}\u{2065}\u{206A}".chars() {
        assert!(
            matches!(
                ckc_kernel::contract::v1_check(put(at, &kept.to_string()).as_bytes()),
                Accept
            ),
            "U+{:04X}",
            kept as u32
        );
    }
    // A carriage return: the last byte of a comment, never an earlier one.
    assert!(matches!(
        ckc_kernel::contract::v1_check(put(eol, "\r").as_bytes()),
        Accept
    ));
    for (text, place) in [("\r\r", eol), ("\r.", eol), ("\u{B}", eol)] {
        assert!(
            matches!(
                ckc_kernel::contract::v1_check(put(eol, text).as_bytes()),
                Reject { at } if at == place
            ),
            "{text:?}"
        );
    }
}

// A bounded run that did not finish: its one report line names the time limit or a resource
// error. Which one a divergent search hits first depends on the host (user ruling: either one).
fn unfinished(out: &str, name: &str) -> bool {
    out.strip_prefix(&format!("bounded {name} "))
        .and_then(|r| r.strip_suffix('\n'))
        .is_some_and(|r| {
            !r.contains('\n')
                && (r == "time_limit_exceeded" || r.starts_with("error(resource_error("))
        })
}

// Firing of the well-founded check: a recursion through negation reads undefined.
#[test]
fn well_founded_run_flags_recursion_through_negation() {
    let s = Scratch::new("negloop");
    let lp = s.file(
        "negloop.pl",
        ":- multifile(guideline_exclusion/1).\nguideline_exclusion(a) :- \\+ guideline_exclusion(b).\nguideline_exclusion(b) :- \\+ guideline_exclusion(a).\n",
    );
    let mut files = vec![
        s.file("recipe.pl", &recipe()),
        s.fixture("wfs.pl"),
        s.fixture("driver.pl"),
    ];
    files.extend([root().join("guidelines/schema.pl"), lp]);
    let out = swipl(&s, &files, "enum(exclusion, guideline_exclusion(_))");
    let row = enums(&out);
    assert_eq!(row["exclusion"].1, 2, "{out}");
}
