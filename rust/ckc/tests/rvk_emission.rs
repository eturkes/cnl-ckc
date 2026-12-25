// rvk P0 (sample), P1–P4: E1–E9 through the compiler, DRS driver, certifier, SWI + v1 answer.
// CKC_RVK_ROOT selects the tree under test, including its built rust/target/release/ckc.
#[path = "../../../tests/rvk-emission/bounds.rs"]
mod bounds;
#[path = "support/compile_run.rs"]
pub mod compile_run;
#[path = "support/copy_tree.rs"]
mod copy_tree;
#[path = "support/prop.rs"]
mod prop;
#[path = "support/swi_load.rs"]
mod swi_load;

use compile_run::{Checks, Compiler, Observed, command, write};
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdout, Command, Stdio};
use std::sync::{Arc, Mutex, Weak};
use swi_load::{consult_goal, quote};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}
fn root() -> PathBuf {
    std::env::var_os("CKC_RVK_ROOT").map_or_else(repo, |r| fs::canonicalize(r).unwrap())
}
fn fixture() -> PathBuf {
    repo().join("guidelines/cdc-2022-opioid")
}
fn text(path: impl AsRef<Path>) -> String {
    fs::read_to_string(path).unwrap()
}
struct Dir(PathBuf);
impl Dir {
    fn new(label: &str) -> Self {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let path = repo().join(format!(
            ".scratch/rvk-{}-{label}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Dir {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
fn ok(run: Observed) -> String {
    assert!(run.ok(), "{}", run.describe());
    run.stdout
}
fn native(cwd: &Path, args: &[&str]) -> Observed {
    let argv = args.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    command(&root().join("rust/target/release/ckc"), cwd, &argv, b"")
}
fn swi(cwd: &Path, goal: &str) -> String {
    let args = [
        "-q", "-f", "none", "-F", "none", "-g", goal, "-t", "halt(9)",
    ]
    .map(String::from);
    ok(command(Path::new("swipl"), cwd, &args, b""))
}

// A fresh process per main/0, but parse APE + Clex once: a cold SWI start per input
// dominates the character and count tables. One valid sentence builds parser indexes
// before the fork. No child sees any other test input.
struct Worker(Child, BufReader<ChildStdout>);
impl Worker {
    fn new(dir: &Path, script: &Path) -> Self {
        let mut child = Command::new("swipl")
            .current_dir(dir)
            .args(["-q", "-f", "none", "-F", "none", "-s"])
            .arg(script)
            .args([
                "-g",
                "use_module(library(unix)),use_module('ape/prolog/parser/ace_to_drs.pl',[]),
                ace_to_drs:acetext_to_drs('A man sleeps.',off,off,_,_,_,[],_),
                prompt(_,''),repeat,read(Job),(Job==end_of_file -> halt;
                  Job=run(Dir,Args),fork(P),(P==child -> working_directory(_,Dir),
                    open(ace,read,I),open(out,write,O),open(err,write,E),set_prolog_IO(I,O,E),
                    set_prolog_flag(argv,Args),main,halt(9);
                    wait(P,S),writeln(S),flush_output,fail))",
                "-t",
                "halt(9)",
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let output = child.stdout.take().unwrap();
        Self(child, BufReader::new(output))
    }
    fn run(&mut self, dir: &Path, args: &str) -> Observed {
        writeln!(
            self.0.stdin.as_mut().unwrap(),
            "run({},[{args}]).",
            quote(dir)
        )
        .unwrap();
        let mut status = String::new();
        self.1.read_line(&mut status).unwrap();
        let code = status
            .trim()
            .strip_prefix("exited(")
            .and_then(|s| s.strip_suffix(')'))
            .unwrap_or_else(|| panic!("SWI child {status:?}"));
        Observed {
            rc: Some(code.parse().unwrap()),
            stdout: text(dir.join("out")),
            stderr: text(dir.join("err")),
        }
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        self.0.stdin.take();
        self.0.wait().unwrap();
    }
}
struct Stage {
    ape: Compiler,
    compiler: Mutex<Worker>,
    driver: Mutex<Worker>,
    _dir: Dir,
}
fn stage() -> Arc<Stage> {
    static SHARED: Mutex<Weak<Stage>> = Mutex::new(Weak::new());
    let mut shared = SHARED.lock().unwrap();
    if let Some(live) = shared.upgrade() {
        return live;
    }
    let dir = Dir::new("stage");
    let ape = Compiler::new(&dir.0);
    swi(
        &dir.0,
        "style_check(-discontiguous),qcompile('ape/prolog/lexicon/clex_lexicon.pl'),halt",
    );
    let live = Arc::new(Stage {
        compiler: Mutex::new(Worker::new(&dir.0, &ape.stage.join("prolog/ace_to_pl.pl"))),
        driver: Mutex::new(Worker::new(
            &dir.0,
            &root().join("rust/ckc/prolog/drs_dump.pl"),
        )),
        ape,
        _dir: dir,
    });
    *shared = Arc::downgrade(&live);
    live
}
const TIME: &str = "# format: kind\tlemma\tvalue\nunit\tday\tday\nunit\thour\thour\nunit\tweek\tweek\nunit\tmonth\tmonth\n";
const SCOPE: &str =
    "# format: kind\tlemma\tvalue\nscope\trecommendation\tscope-alpha\nexclusion\tapply\tscope\n";
struct Scene {
    dir: Dir,
    stage: Arc<Stage>,
}
impl Scene {
    fn new(label: &str, table: &str, lex: &str) -> Self {
        let dir = Dir::new(label);
        write(&dir.0.join("table"), table);
        write(&dir.0.join("lex"), lex);
        Self {
            dir,
            stage: stage(),
        }
    }
    fn path(&self) -> &Path {
        &self.dir.0
    }
    fn call(&self, mode: &str, ace: &str) -> Observed {
        write(&self.path().join("ace"), ace);
        let tree = quote(&self.stage.ape.stage);
        if mode == "dump" {
            return self
                .stage
                .driver
                .lock()
                .unwrap()
                .run(self.path(), &format!("{tree},lex"));
        }
        let q = if mode == "query" { "question," } else { "" };
        let proof = if mode == "proof" { ",proof" } else { "" };
        self.stage
            .compiler
            .lock()
            .unwrap()
            .run(self.path(), &format!("{q}{tree},rvk,table,lex{proof}"))
    }
    fn certify(&self, mode: &str, id: &str, pl: &str, dump: &str) -> Observed {
        write(&self.path().join("product"), pl);
        write(&self.path().join("dump"), dump);
        native(
            self.path(),
            &[
                "certify-one",
                mode,
                id,
                "ace",
                "lex",
                "dump",
                "product",
                "table",
            ],
        )
    }
    fn green(&self, mode: &str, ace: &str) -> String {
        let pl = ok(self.call(mode, ace));
        let dump = ok(self.call("dump", ace));
        let certified = ok(self.certify(mode, "rvk", &pl, &dump));
        if mode == "doc" {
            let proof = ok(self.call("proof", ace));
            assert!(!proof.is_empty());
            assert!(
                proof == certified,
                "{}",
                compile_run::difference(&proof, &certified)
            );
        }
        pl
    }
}
fn refuses(o: &Observed, detail: &str) -> bool {
    let prefix = format!("ace_to_pl_error({detail}");
    o.rc == Some(1)
        && o.stdout.is_empty()
        && o.stderr.lines().count() == 1
        && if detail.ends_with([',', '(']) {
            o.stderr.starts_with(&prefix) && o.stderr.ends_with(").\n")
        } else {
            o.stderr == format!("{prefix}).\n")
        }
}

#[test]
fn p0_committed_samples() {
    let g = fixture();
    let table = text(g.join("vocabulary.tsv"));
    let s = Scene::new("p0", &table, &text(g.join("lexicon.ulex")));
    for (mode, id, path) in [
        ("doc", "cdc2022-opioid-rec01", "ace"),
        ("doc", "cdc2022-opioid-rec12", "ace"),
        ("query", "recommendation-exists", "queries"),
    ] {
        let base = if mode == "doc" {
            g.clone()
        } else {
            g.join("queries")
        };
        let ace = text(g.join(format!("{path}/{id}.ace")));
        let got = ok(s.stage.ape.compile(s.path(), id, mode, &ace, Some(&table)));
        let expected = text(base.join(format!("pl/{id}.pl")));
        assert!(
            got == expected,
            "{id} {}",
            compile_run::difference(&expected, &got)
        );
        let dump = ok(s.call("dump", &ace));
        let certified = ok(s.certify(mode, id, &got, &dump));
        if mode == "doc" {
            let args = format!("{},'{}',table,lex,proof", quote(&s.stage.ape.stage), id);
            let proof = ok(s.stage.compiler.lock().unwrap().run(s.path(), &args));
            assert!(
                !proof.is_empty() && proof == certified,
                "{id} changed proof"
            );
        }
        if id == "cdc2022-opioid-rec01" {
            let wrong = got.replacen(",recommendation,countable).", ",other,countable).", 1);
            let rejection = s.certify(mode, id, &wrong, &dump);
            assert!(
                rejection.rc == Some(1) && rejection.stderr.contains("clauses(1)"),
                "{}",
                rejection.describe()
            );
        }
    }
}

fn bad_text(
    s: &Scene,
    checks: &mut Checks,
    mode: &str,
    pl: &str,
    ace: &str,
    detail: &str,
    line: Option<usize>,
) {
    let out = s.call(mode, ace);
    checks.require(
        refuses(&out, detail),
        format!("{mode} {ace:?}: expected {detail}, {}", out.describe()),
    );
    let dump = ok(s.call("dump", ace));
    if let Some(n) = line {
        let msg = format!(
            "messages([message(error,sentence,-({n},''),'','Every line must hold one sentence.')])."
        );
        checks.require(
            dump.lines().last() == Some(&msg),
            format!("{mode} {ace:?}: {dump}"),
        );
    }
    let cert = s.certify(mode, "rvk", pl, &dump);
    checks.require(
        cert.rc == Some(1)
            && cert.stderr == "ckc: certify: rvk: ape_messages.\n"
            && cert.stdout.is_empty(),
        format!("certify {mode} {ace:?}: {}", cert.describe()),
    );
}
#[test]
fn p1_tokenizer_doc_query_and_driver() {
    let s = Scene::new("tokenizer", TIME, "");
    let mut checks = Checks::new("E1");
    for (mode, base) in [
        ("doc", "A man owns 50 cats."),
        ("query", "Does a man own 50 cats?"),
    ] {
        let pl = ok(s.call(mode, &format!("{base}\n")));
        for token in [
            "50 %", "50%", "(50)%", "50‰", "−50", "≤50", "≥50", "50×", "50;", "50😺", "50Δ",
            "50漢", "50¡",
        ] {
            bad_text(
                &s,
                &mut checks,
                mode,
                &pl,
                &format!("{}\n", base.replace("50", token)),
                "ape_messages,",
                None,
            );
        }
        for suffix in [" /*", " \""] {
            bad_text(
                &s,
                &mut checks,
                mode,
                &pl,
                &format!("{base}{suffix}\n"),
                "ape_messages,",
                None,
            );
        }
    }
    let source =
        "If a man contains some cats X then the man includes some dogs Y and Y = X * 50.\n";
    let pl = ok(s.call("doc", source));
    for ace in [
        source.replace("50.", "50%."),
        "A dog sleeps.\nA man owns 50% cats.\n".into(),
    ] {
        bad_text(&s, &mut checks, "doc", &pl, &ace, "ape_messages,", None);
    }
    // Both phases diagnose; neither phase may clear or repeat the other's message.
    let mixed = "A foxz sleeps. %\n";
    let out = s.call("doc", mixed);
    let dump = ok(s.call("dump", mixed));
    for msg in [&out.stderr, &dump] {
        checks.require(
            msg.matches("message(warning,").count() == 1
                && msg.matches("message(error,word,").count() == 1
                && msg.matches("message(error,sentence,").count() == 1
                && msg.find("message(warning,") < msg.find("message(error,word,"),
            msg,
        );
    }
    checks.finish();
}

#[test]
fn p1_lexicon_reader_messages_stay_once() {
    for (lex, kind) in [
        ("bad_kind(book,book).\n", "error"),
        (
            "noun_sg(zorb,zorb,neutr).\nnoun_sg(zorb,zorb,neutr).\n",
            "warning",
        ),
    ] {
        let s = Scene::new("lexicon", TIME, lex);
        let ace = "A man sleeps.\n";
        let out = s.call("doc", ace);
        assert!(refuses(&out, "ape_messages,"), "{out:?}");
        let dump = ok(s.call("dump", ace));
        for text in [&out.stderr, &dump] {
            assert_eq!(text.matches("message(").count(), 1, "{text}");
            assert!(text.contains(&format!("message({kind},lexicon,")), "{text}");
        }
    }
}

#[test]
fn p1_bmp_outside_words() {
    let s = Scene::new("bmp", TIME, "");
    prop::check(24, proptest::char::range('\u{80}', '\u{ffff}'), |ch| {
        if ch != '°' && !(ch <= 'ÿ' && ch.is_alphabetic()) {
            let o = s.call("doc", &format!("A dog runs. {ch}\n"));
            proptest::prop_assert!(
                refuses(&o, "ape_messages,"),
                "U+{:04X}: {}",
                ch as u32,
                o.describe()
            );
        }
        Ok(())
    });
}
#[test]
fn p1_preserved_word_characters_and_quoted_words() {
    let s = Scene::new("words", TIME, "");
    let words = ["éclair", "a$b", "a°b", "a_b", "a-b", "a7", "`漢`", "`Δ`"];
    let ace = words.map(|w| format!("A n:{w} sleeps.\n")).concat();
    let pl = s.green("doc", &ace);
    for w in words {
        let noun = w.trim_matches('`');
        assert!(
            pl.lines().any(|l| l.starts_with("guideline_entity(")
                && (l.ends_with(&format!(",{noun},countable)."))
                    || l.ends_with(&format!(",'{noun}',countable).")))),
            "{w}"
        );
    }
}
#[test]
fn p1_line_correspondence() {
    let s = Scene::new("lines", TIME, "");
    let mut checks = Checks::new("E2");
    let pl = s.green(
        "doc",
        "A man sleeps. # comment\n\nA dog /* comment */ runs.\r\n",
    );
    for (n, ace) in [
        (1, "A man sleeps. A dog\nruns.\n"),
        (2, "A man sleeps.\n\nA dog runs. A cat\nsleeps.\n"),
        (1, "A man sleeps. /*\n/* */ A dog runs.\n"),
        (1, "A man sleeps. A dog eats \"hello\nworld\".\n"),
        (2, "A man sleeps.\n`<p>` A dog runs.\n"),
    ] {
        bad_text(
            &s,
            &mut checks,
            "doc",
            &pl,
            ace,
            &format!("sentence_lines,line({n})"),
            Some(n),
        );
    }
    for (ace, l, n) in [
        ("A man sleeps. A dog runs.\n", 1, 2),
        ("A dog eats \"hello\nworld\".\n", 2, 1),
    ] {
        let out = s.call("doc", ace);
        checks.require(
            refuses(
                &out,
                &format!("sentence_lines,counts(lines({l}),sentences({n}))"),
            ),
            out.describe(),
        );
    }
    let query = s.green("query", "Does a man sleep? # comment\r\n");
    bad_text(
        &s,
        &mut checks,
        "query",
        &query,
        "`<p>` Does a man sleep?\n",
        "sentence_lines,line(1)",
        Some(1),
    );
    checks.finish();
}
#[test]
fn p1_document_certification_refuses_hidden_changes() {
    let s = Scene::new("certify", TIME, "");
    let dir = s.path();
    let g = dir.join("guidelines/fx");
    let source = "A man sleeps.\nA dog runs.\n";
    write(&g.join("ace/rvk.ace"), source);
    write(&g.join("pl/rvk.pl"), ok(s.call("doc", source)));
    write(&g.join("lexicon.ulex"), "");
    write(&g.join("vocabulary.tsv"), TIME);
    fs::create_dir(g.join("queries")).unwrap();
    for part in ["vendor", "rust/ckc/prolog"] {
        copy_tree::copy_tree(&root().join(part), &dir.join(part));
    }
    let certify = || native(dir, &["certify", "fx"]);
    assert_eq!(ok(certify()), "ckc: certify ok fx 1 documents 0 queries\n");
    let mut checks = Checks::new("E1/E2 repository");
    for ace in [
        "A man sleeps.\nA dog runs. %\n",
        "A man sleeps. A dog\nruns.\n",
    ] {
        write(&g.join("ace/rvk.ace"), ace);
        let cert = certify();
        checks.require(
            cert.rc == Some(1) && cert.stderr.contains("rvk: ape_messages."),
            cert.describe(),
        );
    }
    checks.finish();
}

const ALL: &str = include_str!("../../../tests/s1-compiler/all.tsv");
const LEX: &str = include_str!("../../../tests/s1-compiler/lexicon.ulex");
fn product(sentence: usize, slot: usize) -> String {
    format!("'$guideline_id'(product,rvk,{sentence},ref({slot}),[])")
}
#[test]
fn e3_preference_in_both_copula_complements_not_on_a_subject() {
    let s = Scene::new("preference", ALL, LEX);
    let ace = "A dog is preferred.\nA dog is a preferred option.\nA preferred dog sleeps.\nA recommendation is a preferred category-A-recommendation.\n";
    let pl = s.green("doc", ace);
    let preferences = pl
        .lines()
        .filter(|l| l.starts_with("guideline_preference("))
        .collect::<Vec<_>>();
    assert_eq!(
        preferences,
        [1, 2, 4].map(|n| format!(
            "guideline_preference(actual,{},{},none).",
            product(n, 3),
            product(n, 1)
        ))
    );
    assert!(pl.contains(&format!(
        "guideline_grade(actual,{},strength,strong,{}).",
        product(4, 1),
        product(4, 2)
    )));
    let dump = ok(s.call("dump", ace));
    let wrong = pl.replace(
        &format!("{},none).", product(2, 1)),
        &format!("{},none).", product(2, 2)),
    );
    let cert = s.certify("doc", "rvk", &wrong, &dump);
    assert_eq!(cert.rc, Some(1));
    assert!(cert.stderr.contains("clauses(2)"), "{cert:?}");
}
#[test]
fn p2_grades_include_units_and_frames_preferences_do_not() {
    let s = Scene::new("grades", ALL, LEX);
    let mut checks = Checks::new("E4");
    for subject in ["A day", "An interval", "A window", "A recommendation"] {
        let ace = format!(
            "{subject} is a category-A-recommendation and is an evidence-type-1-recommendation.\n"
        );
        let pl = ok(s.call("doc", &ace));
        let grades = pl
            .lines()
            .filter(|l| l.starts_with("guideline_grade("))
            .collect::<Vec<_>>();
        let expected = [("strength,strong", 2), ("evidence,high", 4)].map(|(dimension, n)| {
            format!(
                "guideline_grade(actual,{},{dimension},{}).",
                product(1, 1),
                product(1, n)
            )
        });
        checks.require(
            grades == expected,
            format!("{subject}: {grades:?}, expected {expected:?}"),
        );
        let proof = ok(s.call("proof", &ace));
        let dump = ok(s.call("dump", &ace));
        let cert = s.certify("doc", "rvk", &pl, &dump);
        checks.require(
            cert.ok() && proof == cert.stdout,
            format!("{subject}: {}", cert.describe()),
        );
        if subject != "A recommendation" {
            let o = s.call("doc", &format!("{subject} is preferred.\n"));
            checks.require(
                refuses(&o, "unsupported,preference_shape(endpoint,1)"),
                format!("{subject}: {}", o.describe()),
            );
        }
    }
    let duplicate = s.call(
        "doc",
        "A day is a category-A-recommendation.\nAn interval is a category-B-recommendation.\n",
    );
    checks.require(
        refuses(&duplicate, "unsupported,grade_shape(duplicate_dimension,2)"),
        duplicate.describe(),
    );
    checks.finish();
}
#[test]
fn p2_counted_scope_denials() {
    let s = Scene::new("counts", SCOPE, "");
    let mut checks = Checks::new("E5");
    for prefix in ["exactly", "at least", "more than", "at most", "less than"] {
        for n in [1, 2] {
            let count = format!(
                "{prefix} {n} recommendation{}",
                if n == 1 { "" } else { "s" }
            );
            let mut root = count.clone();
            root[..1].make_ascii_uppercase();
            let verb = if n == 1 {
                "does not apply"
            } else {
                "do not apply"
            };
            let positive = if n == 1 { "applies" } else { "apply" };
            for (source, want) in [
                (
                    format!("{root} {verb}"),
                    if matches!(prefix, "at most" | "less than") {
                        "root_condition("
                    } else {
                        "scope_shape(root,2)"
                    },
                ),
                (
                    format!("If a dog runs then {count} {verb}"),
                    "scope_shape(subject,2)",
                ),
                (
                    format!("If a dog runs then it is false that {count} {positive}"),
                    "scope_shape(consequent,2)",
                ),
            ] {
                let ace = format!("A man sleeps.\n{source}.\n");
                let out = s.call("doc", &ace);
                checks.require(
                    refuses(&out, &format!("unsupported,{want}")),
                    format!("{source}: expected {want}, {}", out.describe()),
                );
            }
        }
    }
    let zero = s.call("doc", "Exactly 0 recommendations do not apply.\n");
    checks.require(
        refuses(&zero, "unsupported,root_condition("),
        zero.describe(),
    );
    let pl = s.green(
        "doc",
        "If a man sleeps then it is false that a recommendation can apply.\nIf a dog runs then it is false that a recommendation applies.\n");
    checks.require(pl.matches("\nguideline_exclusion(").count() == 1, pl);
    let bare = Scene::new("without-scope", TIME, "");
    let pl = bare.green(
        "doc",
        "Exactly 1 recommendation does not apply.\nIf a dog runs then at most 2 recommendations do not apply.\nIf a dog runs then it is false that less than 3 recommendations apply.\n");
    checks.require(!pl.contains("\nguideline_exclusion("), pl);
    checks.finish();
}
#[test]
fn p2_currying_stops_after_64_inner_rules() {
    let s = Scene::new("nested", TIME, "");
    let sentence = |n| {
        format!(
            "If a man sleeps then {}a bird sings.\n",
            "if a dog runs then ".repeat(n)
        )
    };
    let pl = s.green("doc", &sentence(64));
    let head = pl
        .lines()
        .find(|l| l.starts_with("guideline_event("))
        .unwrap();
    assert_eq!(head.matches(",run)").count(), 64);
    let o = s.call("doc", &sentence(65));
    assert!(
        refuses(&o, "unsupported,condition_shape("),
        "{}",
        o.describe()
    );
}
#[test]
fn p3_lexicon_atoms_keep_raw_quoted_unicode() {
    let lemmas = [
        "éclair",
        "naïve-patient",
        "α",
        "漢",
        "a\u{a0}b",
        "a\u{ad}b",
        "a\u{2028}b",
        r"é\u0000c\n",
    ];
    let mut lex = String::new();
    let mut ace = String::new();
    for (i, w) in lemmas.iter().enumerate() {
        lex.push_str(&format!("noun_sg(treat{i},'{w}',neutr).\n"));
        ace.push_str(&format!("A treat{i} sleeps.\n"));
    }
    let s = Scene::new("unicode", TIME, &lex);
    let pl = ok(s.call("doc", &ace));
    let dump = ok(s.call("dump", &ace));
    let mut checks = Checks::new("E8");
    for w in lemmas {
        let atom = format!(",'{w}',countable,");
        checks.require(
            pl.contains(&format!(",'{w}',countable).")) && dump.contains(&atom),
            format!("{w:?}: expected a quoted raw lemma"),
        );
    }
    let cert = s.certify("doc", "rvk", &pl, &dump);
    let proof = ok(s.call("proof", &ace));
    checks.require(cert.ok() && cert.stdout == proof, cert.describe());
    checks.finish();
}
#[test]
fn p4_malformed_numbers_fail_without_throwing() {
    let dir = Dir::new("arith");
    let mut goals = Vec::new();
    for (name, args, positions) in [
        ("satisfies", "exactly,1,geq,1", [1, 3]),
        ("satisfies", "exactly,1,day,geq,1,day", [1, 4]),
        ("product", "exactly,1,exactly,1,_,_", [1, 3]),
        ("quotient", "exactly,1,exactly,1,_,_", [1, 3]),
    ] {
        goals.push(format!("guideline_{name}({args})"));
        for pos in positions {
            for bad in ["rational()", "rational(1)", "foo()", "_"] {
                let mut fields = args.split(',').collect::<Vec<_>>();
                fields[pos] = bad;
                let call = format!("guideline_{name}({})", fields.join(","));
                goals.push(format!(
                    "catch(({call} -> writeln(unexpected_success({call})) ; true),_,writeln(raised({call})))"
                ));
            }
        }
    }
    let goal = consult_goal(
        &dir.0,
        &[root().join("guidelines/schema.pl")],
        &format!("{},writeln(ok),halt", goals.join(",")),
    );
    assert_eq!(swi(&dir.0, &goal), "ok\n");
}
