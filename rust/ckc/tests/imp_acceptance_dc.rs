// Acceptance source = .agent/spec.md Intent + Decisions Deontic conditions,
// Condition scope + Supersession at d3eca5fb. Implementation stays unread.
// CKC_IMP_DEONTIC_TEST_BIN = a prebuilt CLI. O1 (analysis surface) + O2 (full
// repository check) live in the tester report; tests use the existing diagnostic CLI.
#[path = "../../../tests/singletons/anonymize.rs"]
mod singletons;
#[path = "support/imp_deontic.rs"]
mod support;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Output;
use support::*;

pub const KEY: &str = "fx";
pub const DATE: i32 = 20221229;
pub fn fixtures() -> PathBuf {
    root().join("tests/imp-acceptance/dc")
}
pub fn fixture(name: &str) -> String {
    fs::read_to_string(fixtures().join(name)).unwrap()
}
pub fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        assert!(!entry.file_type().unwrap().is_symlink());
        if entry.file_type().unwrap().is_dir() {
            copy_tree(&entry.path(), &to.join(entry.file_name()));
        } else {
            fs::copy(entry.path(), to.join(entry.file_name())).unwrap();
        }
    }
}
pub fn swipl(cwd: &Path, goal: &str) -> Output {
    let program = std::env::var_os("SWIPL")
        .map(PathBuf::from)
        .unwrap_or_else(|| "swipl".into());
    run(
        &program,
        cwd,
        &[
            "-q", "-f", "none", "-F", "none", "-g", goal, "-t", "halt(9)",
        ],
        "",
    )
}
pub struct Guideline {
    pub scratch: Scratch,
    pub doc: PathBuf,
}
impl Guideline {
    pub fn new(label: &str, ace: &str, scoped: bool, superseded: bool) -> Self {
        let scratch = Scratch::new(label);
        copy_tree(&fixtures().join("tree"), &scratch.0);
        // Public CLI reads these roots; it stages the compiler before writing generated files.
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(root().join("vendor"), scratch.0.join("vendor")).unwrap();
            fs::create_dir_all(scratch.0.join("rust/ckc")).unwrap();
            std::os::unix::fs::symlink(
                root().join("rust/ckc/prolog"),
                scratch.0.join("rust/ckc/prolog"),
            )
            .unwrap();
        }
        let base = scratch.0.join("guidelines/fx");
        write(&base.join("ace/statement.ace"), ace);
        let mut table = String::from("# format: kind\tlemma\tvalue\nunit\thour\thour\n");
        if scoped {
            table.push_str(&format!(
                "scope\trecommendation\t{KEY}\nexclusion\tapply\tscope\n"
            ));
        }
        if superseded {
            table.push_str(&format!("supersession\tstatement\t{DATE} https://example.org/replacement Replacement guidance\n"));
        }
        write(&base.join("vocabulary.tsv"), table);
        Self {
            doc: base.join("pl/statement.pl"),
            scratch,
        }
    }
    pub fn compile(&self) {
        let out = native(&self.scratch.0, &["compile", "fx"]);
        ok(&out, "ckc compile fx");
        let out = native(&self.scratch.0, &["v1", "check", text(&self.doc)]);
        ok(&out, "native product reader");
    }
    pub fn certify(&self) {
        let out = native(&self.scratch.0, &["certify", "fx"]);
        ok(&out, "ckc certify fx (including replay)");
    }
    pub fn document(&self) -> String {
        fs::read_to_string(&self.doc).unwrap()
    }
}

pub fn parts(raw: &str) -> Vec<&str> {
    let (mut depth, mut quoted, mut escaped, mut start) = (0i32, false, false, 0);
    let mut parts = Vec::new();
    for (at, ch) in raw.char_indices() {
        if escaped {
            escaped = false;
        } else if quoted && ch == '\\' {
            escaped = true;
        } else if ch == '\'' {
            quoted = !quoted;
        } else if !quoted {
            match ch {
                '(' | '[' => depth += 1,
                ')' | ']' => depth -= 1,
                ',' if depth == 0 => {
                    parts.push(raw[start..at].trim());
                    start = at + 1;
                }
                _ => {}
            }
        }
    }
    parts.push(raw[start..].trim());
    parts
}
pub fn sentence_clauses(doc: &str, sentence: usize) -> Vec<&str> {
    let mut at = 0;
    doc.lines()
        .filter(|line| {
            if let Some(s) = line.strip_prefix("% S").and_then(|s| s.split_once(':')) {
                at = s.0.parse().unwrap();
            }
            at == sentence
                && line.starts_with("guideline_")
                && !line.starts_with("guideline_supersession(")
        })
        .collect()
}

fn scene(shape: &str, op: &str) -> String {
    let scenes = fixture("scenes.tsv");
    let template = scenes
        .lines()
        .find_map(|line| {
            line.split_once('\t')
                .filter(|(name, _)| *name == shape)
                .map(|(_, ace)| ace)
        })
        .unwrap();
    format!("{}\n", template.replace("@op@", op))
}
fn admission(shape: &str, op: &str) {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let g = Guideline::new(&format!("d1-{shape}-{op}"), &scene(shape, op), true, false);
    g.compile();
    g.certify();
}
macro_rules! admission_tests {
    ($($name:ident => ($shape:literal, $op:literal)),+ $(,)?) => {
        $(#[test] fn $name() { admission($shape, $op); })+
    };
}
admission_tests! {
    d1_condition_should => ("condition", "should"),
    d1_condition_must => ("condition", "must"),
    d1_condition_may => ("condition", "may"),
    d1_negated_consequent_should => ("negated", "should"),
    d1_negated_consequent_must => ("negated", "must"),
    d1_negated_consequent_may => ("negated", "may"),
    d1_root_should => ("root", "should"),
    d1_root_must => ("root", "must"),
    d1_root_may => ("root", "may"),
}

fn guard_errors(doc: &str, sentence: usize, scoped: bool, dated: bool) -> Vec<String> {
    let clauses = sentence_clauses(doc, sentence);
    assert!(
        !clauses.is_empty(),
        "positive control: statement emits clauses"
    );
    let guard = format!("\\+ guideline_exclusion({KEY})");
    let mut errors = Vec::new();
    for line in clauses {
        let goals = line
            .trim_end_matches('.')
            .split_once(" :- ")
            .map_or_else(Vec::new, |(_, body)| parts(body));
        let scope_count = goals
            .iter()
            .filter(|g| g.starts_with("\\+ guideline_exclusion("))
            .count();
        if (scoped && (goals.last().copied() != Some(guard.as_str()) || scope_count != 1))
            || (!scoped && scope_count != 0)
        {
            errors.push(format!(
                "scope={scoped}, last scope guard required on {line}"
            ));
        }
        if dated {
            let date = goals
                .iter()
                .position(|g| g.starts_with("guideline_evaluation_date("));
            let comparison = goals.iter().position(|g| {
                g.starts_with("guideline_satisfies(exactly,")
                    && g.contains(&format!(",less,{DATE})"))
            });
            let scope = goals.iter().position(|g| **g == guard);
            if !matches!((date, comparison), (Some(d), Some(c)) if d < c)
                || (scoped && !matches!((comparison, scope), (Some(c), Some(s)) if c < s))
            {
                errors.push(format!(
                    "date then comparison then scope required on {line}"
                ));
            }
        }
    }
    for line in doc.lines().filter(|line| {
        line.starts_with("guideline_document(")
            || line.starts_with("guideline_schema_version(")
            || line.starts_with("guideline_supersession(")
    }) {
        if line.contains(" :- ") {
            errors.push(format!("unguarded metadata required: {line}"));
        }
    }
    errors
}
fn whole_statement(op: &str) {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut failures = Vec::new();
    // Property: every emitted clause of every deontic variant has the final guard;
    // a second, nondeontic statement in the same document remains unguarded.
    for shape in [
        "consequent",
        "new_entity",
        "nested",
        "split",
        "condition",
        "negated",
        "root",
    ] {
        let ace = format!("{}A cat sleeps.\n", scene(shape, op));
        let g = Guideline::new(&format!("d2-{shape}-{op}"), &ace, true, false);
        let out = native(&g.scratch.0, &["compile", "fx"]);
        if !out.status.success() {
            failures.push(format!(
                "{shape}/{op}: compile rc={:?} {}",
                out.status.code(),
                String::from_utf8_lossy(&out.stderr)
            ));
            continue;
        }
        let check = native(&g.scratch.0, &["v1", "check", text(&g.doc)]);
        ok(&check, "D2 product reader");
        failures.extend(guard_errors(&g.document(), 1, true, false));
        failures.extend(guard_errors(&g.document(), 2, false, false));
    }
    assert!(failures.is_empty(), "D2 {op}:\n{}", failures.join("\n"));
}
#[test]
fn d2_every_should_clause_ends_in_the_scope_guard() {
    whole_statement("should");
}
#[test]
fn d2_every_must_clause_ends_in_the_scope_guard() {
    whole_statement("must");
}
#[test]
fn d2_every_may_clause_ends_in_the_scope_guard() {
    whole_statement("may");
}

#[test]
fn d2_only_the_split_variant_holding_a_deontic_condition_is_guarded() {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    for op in ["should", "must", "may"] {
        let g = Guideline::new(
            &format!("d2-mixed-{op}"),
            &scene("mixed_arms", op),
            true,
            false,
        );
        g.compile();
        let document = g.document();
        let mut counts = [0usize; 2];
        for line in sentence_clauses(&document, 1) {
            let (_, body) = line
                .trim_end_matches('.')
                .split_once(" :- ")
                .expect("split variants are rules");
            let goals = parts(body);
            let deontic = goals.iter().any(|goal| {
                goal.starts_with("guideline_operator(") && goal.ends_with(&format!(",{op})"))
            });
            counts[usize::from(deontic)] += 1;
            let guards: Vec<_> = goals
                .iter()
                .filter(|goal| goal.starts_with("\\+ guideline_exclusion("))
                .collect();
            if deontic {
                assert_eq!(guards.len(), 1, "deontic arm: {line}");
                assert_eq!(
                    goals.last().copied(),
                    Some("\\+ guideline_exclusion(fx)"),
                    "deontic arm: {line}"
                );
            } else {
                assert!(guards.is_empty(), "ordinary arm stays unguarded: {line}");
            }
        }
        assert!(
            counts.iter().all(|n| *n > 0),
            "positive control: both variant arms must emit clauses: {counts:?}"
        );
    }
}

#[test]
fn d2_unscoped_and_nondeontic_statements_stay_unguarded() {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    for op in ["should", "must", "may"] {
        for shape in [
            "consequent",
            "new_entity",
            "nested",
            "split",
            "condition",
            "negated",
            "root",
        ] {
            let g = Guideline::new(
                &format!("d2-unscoped-{shape}-{op}"),
                &scene(shape, op),
                false,
                false,
            );
            g.compile();
            let errors = guard_errors(&g.document(), 1, false, false);
            assert!(errors.is_empty(), "{}", errors.join("\n"));
        }
    }
    let g = Guideline::new("d2-can", &scene("nondeontic", "can"), true, false);
    g.compile();
    g.certify();
    let errors = guard_errors(&g.document(), 1, false, false);
    assert!(errors.is_empty(), "{}", errors.join("\n"));
}
#[test]
fn d2_date_guards_precede_the_final_whole_statement_scope_guard() {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut failures = Vec::new();
    for op in ["should", "must", "may"] {
        let g = Guideline::new(
            &format!("d2-dated-{op}"),
            &scene("new_entity", op),
            true,
            true,
        );
        g.compile();
        failures.extend(guard_errors(&g.document(), 1, true, true));
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

fn date_world(g: &Guideline, op: &str, date: Option<i32>, expected: bool) {
    let mut files = vec![g.scratch.0.join("guidelines/schema.pl"), g.doc.clone()];
    if let Some(date) = date {
        files.push(g.scratch.file(
            "evaluation.pl",
            format!(
                ":- multifile(guideline_evaluation_date/1).\nguideline_evaluation_date({date}).\n"
            ),
        ));
    }
    let paths: Vec<_> = files.iter().map(|p| quote(text(p))).collect();
    let goal = format!(
        "load_files([{}],[silent(true)]),(guideline_operator(actual,_,{op})->write(yes);write(no)),nl,halt(0)",
        paths.join(",")
    );
    let out = swipl(&g.scratch.0, &goal);
    assert_eq!(
        ok(&out, "D3 portable date query"),
        if expected { "yes\n" } else { "no\n" },
        "date={date:?}"
    );
}
fn proof(g: &Guideline, ace: &str) -> String {
    let ape = g.scratch.0.join("ape");
    copy_tree(&root().join("vendor/ape"), &ape);
    fs::copy(
        root().join("vendor/clex/clex_lexicon.pl"),
        ape.join("prolog/lexicon/clex_lexicon.pl"),
    )
    .unwrap();
    let fit = swipl(
        &g.scratch.0,
        &format!(
            "working_directory(_,{}),[fit_to_plp],halt(0)",
            quote(text(&ape.join("prolog/parser")))
        ),
    );
    assert!(fit.status.success(), "APE public driver setup: {fit:?}");
    let clex = swipl(
        &g.scratch.0,
        &format!(
            "style_check(-discontiguous),qcompile({}),halt(0)",
            quote(text(&ape.join("prolog/lexicon/clex_lexicon.pl")))
        ),
    );
    ok(&clex, "Clex stage");
    let script = ape.join("prolog/ace_to_pl.pl");
    let table = g.scratch.0.join("guidelines/fx/vocabulary.tsv");
    let ulex = g.scratch.0.join("guidelines/fx/lexicon.ulex");
    let program = std::env::var_os("SWIPL")
        .map(PathBuf::from)
        .unwrap_or_else(|| "swipl".into());
    let out = run(
        &program,
        &g.scratch.0,
        &[
            "-q",
            "-f",
            "none",
            "-F",
            "none",
            "-s",
            text(&script),
            "-g",
            "main",
            "-t",
            "halt(9)",
            "--",
            text(&ape),
            "statement",
            text(&table),
            text(&ulex),
            "proof",
        ],
        ace,
    );
    ok(&out, "D3 proof payload").to_owned()
}
fn superseded_root(op: &str, scoped: bool) {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let ace = scene("root", op);
    let g = Guideline::new(&format!("d3-root-{op}-{scoped}"), &ace, scoped, true);
    g.compile();
    let errors = guard_errors(&g.document(), 1, scoped, true);
    assert!(errors.is_empty(), "{}", errors.join("\n"));
    let payload = proof(&g, &ace);
    assert!(
        payload.contains(&format!("guideline_evaluation_date({})", DATE - 1)),
        "root witness needs Date-1: {payload}"
    );
    g.certify();
    for (date, expected) in [
        (None, false),
        (Some(DATE - 1), true),
        (Some(DATE), false),
        (Some(DATE + 1), false),
    ] {
        date_world(&g, op, date, expected);
    }
}
#[test]
fn d3_superseded_should_root_requires_an_earlier_date_and_replays() {
    superseded_root("should", false);
}
#[test]
fn d3_superseded_must_root_requires_an_earlier_date_and_replays() {
    superseded_root("must", false);
}
#[test]
fn d3_superseded_may_root_requires_an_earlier_date_and_replays() {
    superseded_root("may", false);
}
#[test]
fn d3_superseded_scoped_should_root_has_both_guards_and_replays() {
    superseded_root("should", true);
}
#[test]
fn d3_superseded_scoped_must_root_has_both_guards_and_replays() {
    superseded_root("must", true);
}
#[test]
fn d3_superseded_scoped_may_root_has_both_guards_and_replays() {
    superseded_root("may", true);
}
#[test]
fn d3_existing_superseded_rule_is_a_date_and_replay_control() {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let ace = "If there is a man then the man should sleep.\n";
    let g = Guideline::new("d3-rule-control", ace, false, true);
    g.compile();
    g.certify();
    let payload = proof(&g, ace);
    assert!(payload.contains(&format!("guideline_evaluation_date({})", DATE - 1)));
    // The rule needs one patient's facts in addition to the date.
    let man = "guideline_entity(actual,'$guideline_id'(product,patient,1,ref(1),[]),man,countable).\nguideline_cardinality(actual,'$guideline_id'(product,patient,1,ref(1),[]),na,eq,1).\n";
    let body = format!("% S1: A man exists.\n{man}");
    let world = g.scratch.file("patient.pl", raw_document("patient", &body));
    let mut document = g.document();
    document.push_str(
        &fs::read_to_string(world)
            .unwrap()
            .lines()
            .filter(|l| {
                l.starts_with("guideline_entity(") || l.starts_with("guideline_cardinality(")
            })
            .map(|l| format!("{l}\n"))
            .collect::<String>(),
    );
    write(&g.doc, document);
    for (date, expected) in [
        (None, false),
        (Some(DATE - 1), true),
        (Some(DATE), false),
        (Some(DATE + 1), false),
    ] {
        date_world(&g, "should", date, expected);
    }
}
