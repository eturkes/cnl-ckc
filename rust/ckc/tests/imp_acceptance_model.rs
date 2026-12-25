// Intent + Decisions Patient answers acceptance; implementation source stays unread.
// A1–A3 + A5–A8; every outcome's exact bytes = contract wfc's suite C, `wf_cli.rs`.
// CKC_IMP_MODEL_TEST_BIN = another program.
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

#[path = "support/swi_load.rs"]
mod swi_load;
use swi_load::{consult_goal, quote};

const DOSE: &str = "tests/queries/green/dose-arithmetic/tree/guidelines/fx";
static SERIAL: Mutex<()> = Mutex::new(());
static ORACLES: OnceLock<Mutex<BTreeMap<String, Oracle>>> = OnceLock::new();

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}
fn fixture(name: &str) -> String {
    fs::read_to_string(root().join("tests/imp-acceptance/model").join(name)).unwrap()
}
fn program() -> PathBuf {
    std::env::var_os("CKC_IMP_MODEL_TEST_BIN")
        .map(PathBuf::from)
        .unwrap_or_else(|| root().join("rust/target/release/ckc"))
}
fn swipl() -> PathBuf {
    std::env::var_os("SWIPL")
        .map(PathBuf::from)
        .unwrap_or_else(|| "swipl".into())
}
fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|poison| poison.into_inner())
}

struct Scratch(PathBuf);
impl Scratch {
    fn new(name: &str) -> Self {
        let dir = root().join(format!(
            "rust/target/imp-acceptance-model/{}-{name}",
            std::process::id()
        ));
        assert!(!dir.exists(), "scratch collision: {}", dir.display());
        fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
    fn file(&self, name: &str, bytes: impl AsRef<[u8]>) -> PathBuf {
        let path = self.0.join(name);
        fs::write(&path, bytes).unwrap();
        path
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

// Harness watchdog, not a model outcome or a performance requirement.
fn run(s: &Scratch, bin: &Path, args: &[String], env: &[(&str, &Path)]) -> Output {
    Command::new("timeout")
        .args(["--kill-after=5", "900"])
        .arg(bin)
        .args(args)
        .env("LANG", "C.UTF-8")
        .env("LC_ALL", "C.UTF-8")
        .env("CKC_JOBS", "1")
        .envs(env.iter().copied())
        .current_dir(&s.0)
        .stdin(Stdio::null())
        .output()
        .unwrap()
}
fn summary(out: &Output) -> String {
    let err = String::from_utf8_lossy(&out.stderr);
    format!(
        "rc={:?}, stdout={} B, stderr={:?}",
        out.status.code(),
        out.stdout.len(),
        err.chars().take(500).collect::<String>()
    )
}
fn native(s: &Scratch, label: &str, mode: &str, paths: &[PathBuf]) -> Output {
    native_env(s, label, mode, paths, &[])
}
fn native_env(
    s: &Scratch,
    label: &str,
    mode: &str,
    paths: &[PathBuf],
    env: &[(&str, &Path)],
) -> Output {
    let mut args = vec!["v1".into(), mode.into()];
    args.extend(paths.iter().map(|p| p.to_str().unwrap().to_owned()));
    let start = Instant::now();
    let out = run(s, &program(), &args, env);
    eprintln!(
        "case: {label}; command: ckc {}; {}; time={:.3} s",
        args.join(" "),
        summary(&out),
        start.elapsed().as_secs_f64()
    );
    out
}
fn quiet(label: &str, out: Output) -> Vec<u8> {
    assert!(
        out.status.success() && out.stderr.is_empty(),
        "{label}: {}",
        summary(&out)
    );
    out.stdout
}
fn swi(s: &Scratch, files: &[PathBuf], goal: &str) -> Output {
    static PIN: OnceLock<()> = OnceLock::new();
    PIN.get_or_init(|| {
        let out = run(
            s,
            &swipl(),
            &[
                "-q",
                "-f",
                "none",
                "-F",
                "none",
                "-g",
                "current_prolog_flag(version_data,V),write_canonical(V),nl,halt(0)",
                "-t",
                "halt(9)",
            ]
            .map(str::to_owned),
            &[],
        );
        let bytes = quiet("SWI pin", out);
        assert!(String::from_utf8_lossy(&bytes).starts_with("swi(11,0,4,"));
    });
    let mut args = ["-q", "-f", "none", "-F", "none", "-g"]
        .map(str::to_owned)
        .to_vec();
    args.extend([
        consult_goal(&s.0, files, &format!("({goal})->halt(0);halt(1)")),
        "-t".into(),
        "halt(9)".into(),
    ]);
    run(s, &swipl(), &args, &[])
}
fn driver(s: &Scratch) -> PathBuf {
    s.file("oracle.pl", fixture("oracle.pl.in"))
}
// The section's `prolog` blocks; its last one runs after the load, the others before it.
fn blocks() -> Vec<String> {
    let text = fs::read_to_string(root().join("docs/REFERENCE.md")).unwrap();
    let section = text
        .split_once("### Loading a whole knowledge base\n")
        .unwrap()
        .1;
    let section = section.split_once("\n### ").unwrap().0;
    section
        .split("```prolog\n")
        .skip(1)
        .map(|block| block.split_once("```\n").unwrap().0.to_owned())
        .collect()
}
fn recipe() -> String {
    let all = blocks();
    all[..all.len() - 1].concat()
}
// A goal run the way a consumer runs a question: after the recipe's identifier check.
fn checked(goal: &str) -> String {
    let all = blocks();
    let check = all.last().unwrap().trim_end().strip_suffix('.').unwrap();
    format!("{check},{goal}")
}
fn table() -> String {
    let mut all = blocks();
    all.retain(|block| block.starts_with(":- table "));
    all.concat()
}
fn indicators() -> String {
    table()
        .trim()
        .strip_prefix(":- table ")
        .unwrap()
        .strip_suffix('.')
        .unwrap()
        .to_owned()
}
fn sorted_pl(dir: &Path) -> Vec<PathBuf> {
    let mut paths: Vec<_> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|ext| ext == "pl"))
        .collect();
    paths.sort();
    assert!(!paths.is_empty(), "no documents: {}", dir.display());
    paths
}
fn composition(s: &Scratch, world: &str) -> Vec<PathBuf> {
    let mut docs = sorted_pl(&root().join("guidelines/cdc-2022-opioid/pl"));
    if world == "dose" {
        docs.extend(sorted_pl(&root().join(DOSE).join("pl")));
    } else if world == "dose-patient" {
        docs.push(root().join(DOSE).join("pl/world.pl"));
    } else {
        let raw = fs::read_to_string(root().join(format!("tests/consumer/{world}.pl.in"))).unwrap();
        docs.push(s.file(&format!("{world}.pl"), compiled_world(&raw)));
    }
    docs
}
// A world enters as a compiled document: contract wfc D9 keeps the v1 load law, whose canonical
// form opens with the compiler's header naming the docid (the world's `guideline_document`
// record); the fixture's leading `%` block gives way to it, sentence comments + facts unchanged.
fn compiled_world(raw: &str) -> String {
    let docid = raw
        .lines()
        .find_map(|l| l.strip_prefix("guideline_document("))
        .and_then(|r| r.split(',').next())
        .unwrap()
        .trim_matches('\'');
    let body: String = raw
        .lines()
        .skip_while(|l| l.starts_with('%'))
        .map(|l| format!("{l}\n"))
        .collect();
    format!(
        "% {docid}.pl compiled from ACE by ace_to_pl; regenerate via ckc compile; do not edit.\n{body}"
    )
}
// The payload column is readable but not parsed: model checks program clauses, not replay.
fn manifest(s: &Scratch, name: &str, docs: &[PathBuf]) -> PathBuf {
    let payload = s.file("readable.payload", b"");
    let rows: String = docs
        .iter()
        .map(|doc| format!("{}\t{}\n", doc.display(), payload.display()))
        .collect();
    s.file(name, rows)
}
fn schema_fact() -> String {
    fs::read_to_string(root().join(DOSE).join("pl/world.pl"))
        .unwrap()
        .lines()
        .find(|line| line.starts_with("guideline_schema_version("))
        .unwrap()
        .to_owned()
}
// Answers-file token: ID2 moved questions to `v2` and left answers at `v1` (Decisions Schema evolution).
const ANSWERS_VERSION: &str = "v1";
fn query_version() -> String {
    fs::read_to_string(root().join(DOSE).join("queries/pl/q-mme.pl"))
        .unwrap()
        .split_once("'$guideline_query'(")
        .unwrap()
        .1
        .split_once(',')
        .unwrap()
        .0
        .to_owned()
}
fn document(s: &Scratch, id: &str, body: &str) -> PathBuf {
    let decls: String = indicators()
        .split(',')
        .map(|i| format!(":- multifile({0}).\n:- discontiguous({0}).\n", i.trim()))
        .collect();
    let zero = "0".repeat(64);
    s.file(
        &format!("{id}.pl"),
        format!(
            "% {id}.pl compiled from ACE by ace_to_pl; regenerate via ckc compile; do not edit.\n\
             {decls}{}\n\
             guideline_document('{id}',ace_sha256('{zero}'),ulex(none),vocabulary(none)).\n\
             % S1: A seed exists.\n\
             guideline_entity(actual,seed,patient,countable).\n{}",
            schema_fact(),
            body.replace("@DOC@", id)
        ),
    )
}
fn query(s: &Scratch, op: &str) -> (PathBuf, String) {
    let id = format!("imp-open-{op}");
    let bytes = fixture("open-operator.query.in")
        .replace("@QID@", &id)
        .replace("@VERSION@", &query_version())
        .replace("@OP@", op);
    (s.file(&format!("{id}.pl"), bytes), id)
}
fn normalized(s: &Scratch, name: &str, bytes: &[u8]) -> Result<Vec<u8>, String> {
    let path = s.file(name, bytes);
    let out = swi(s, &[driver(s)], &format!("imp_normalize({})", quote(&path)));
    if out.status.success() && out.stderr.is_empty() {
        Ok(out.stdout)
    } else {
        Err(format!("model is not ground fact data: {}", summary(&out)))
    }
}
fn model_result(s: &Scratch, out: &Output, want: &[u8]) -> Result<(), String> {
    if !out.status.success() {
        return Err(summary(out));
    }
    let actual = normalized(s, "actual-model.pl", &out.stdout)?;
    let got: BTreeSet<_> = actual.split(|b| *b == b'\n').collect();
    let expected: BTreeSet<_> = want.split(|b| *b == b'\n').collect();
    if got != expected {
        return Err(format!(
            "model set mismatch: got={} expected={} missing={} added={}",
            got.len(),
            expected.len(),
            expected.difference(&got).count(),
            got.difference(&expected).count()
        ));
    }
    if out.stdout != actual {
        return Err(
            "model must have one canonical line per distinct fact in standard order".into(),
        );
    }
    Ok(())
}

#[derive(Clone)]
struct Oracle {
    model: Vec<u8>,
    answers: BTreeMap<String, Vec<u8>>,
}
fn patient_oracle(s: &Scratch, world: &str, docs: &[PathBuf]) -> Oracle {
    let mut cache = ORACLES
        .get_or_init(|| Mutex::new(BTreeMap::new()))
        .lock()
        .unwrap_or_else(|poison| poison.into_inner());
    if let Some(result) = cache.get(world) {
        return result.clone();
    }
    let mut files = vec![driver(s), s.file("recipe.pl", recipe())];
    files.push(root().join("guidelines/schema.pl"));
    files.extend_from_slice(docs);
    let mut goal = format!("imp_model([{}])", indicators());
    for op in ["should", "must", "may"] {
        goal.push_str(&format!(
            ",imp_enumeration({op},{})",
            quote(&s.0.join(format!("{op}.result")))
        ));
    }
    let start = Instant::now();
    let model = quiet("recipe model", swi(s, &files, &checked(&goal)));
    assert!(
        !model.is_empty(),
        "oracle positive control: model has facts"
    );
    // Existing fixture rewrites whole correlated NAF conjunctions to tabled WFS auxiliaries; it reads
    // the documents' own `\+`, so the tables alone stand before it.
    files[1] = s.file("table.pl", table());
    files.insert(
        2,
        s.file(
            "wfs.pl",
            fs::read(root().join("tests/consumer/wfs.pl.in")).unwrap(),
        ),
    );
    let well_founded = quiet("two-valued WFM", swi(s, &files, &goal));
    assert_eq!(
        hash(&model),
        hash(&well_founded),
        "{world}: recipe and WFM differ"
    );
    let answers = ["should", "must", "may"]
        .into_iter()
        .map(|op| {
            let bytes = fs::read(s.0.join(format!("{op}.result"))).unwrap();
            (op.to_owned(), bytes)
        })
        .collect();
    let result = Oracle { model, answers };
    eprintln!(
        "oracle: {world}; facts={} sha256={}; recipe=WFM; undefined=0; time={:.3} s",
        result.model.iter().filter(|b| **b == b'\n').count(),
        hash(&result.model),
        start.elapsed().as_secs_f64()
    );
    cache.insert(world.to_owned(), result.clone());
    result
}
fn patient_model(world: &str) {
    let _serial = serial();
    let s = Scratch::new(&format!("a1-{world}"));
    let docs = composition(&s, world);
    let oracle = patient_oracle(&s, world, &docs);
    let m = manifest(&s, "composition.tsv", &docs);
    let out = native(&s, &format!("A1 {world}"), "model", &[m]);
    model_result(&s, &out, &oracle.model).unwrap();
}
fn check_answers(
    s: &Scratch,
    out: &Output,
    q: &Path,
    id: &str,
    expected: &[u8],
) -> Result<(), String> {
    if !out.status.success() {
        return Err(summary(out));
    }
    let text = std::str::from_utf8(&out.stdout).map_err(|e| e.to_string())?;
    let lines: Vec<_> = text.lines().collect();
    if lines.len() != 2 || !lines[0].starts_with("% ") || !text.ends_with('\n') {
        return Err("answers-file format = a comment + one record, with final newline".into());
    }
    let file = s.file("actual-answers.pl", &out.stdout);
    let want = s.file("expected-result.pl", expected);
    let digest = hash(&fs::read(q).unwrap());
    let goal = format!(
        "imp_check_answers({},{},'{id}','{digest}',{})",
        quote(&file),
        ANSWERS_VERSION,
        quote(&want)
    );
    let checked = swi(s, &[driver(s)], &goal);
    if checked.status.success() && checked.stdout == b"verified_answers\n" {
        Ok(())
    } else {
        Err(format!("answer set/order/digest: {}", summary(&checked)))
    }
}
fn patient_questions(world: &str) {
    let _serial = serial();
    let s = Scratch::new(&format!("a2-{world}"));
    let docs = composition(&s, world);
    let oracle = patient_oracle(&s, world, &docs);
    let m = manifest(&s, "composition.tsv", &docs);
    let mut failures = Vec::new();
    for op in ["should", "must", "may"] {
        let (q, id) = query(&s, op);
        let out = native(
            &s,
            &format!("A2 {world} {op}"),
            "model",
            &[m.clone(), q.clone()],
        );
        if let Err(why) = check_answers(&s, &out, &q, &id, &oracle.answers[op]) {
            failures.push(format!("{op}: {why}"));
        }
    }
    assert!(failures.is_empty(), "{world}: {}", failures.join("\n"));
}
macro_rules! world_tests {
    ($model:ident, $questions:ident, $world:literal) => {
        #[test]
        fn $model() {
            patient_model($world);
        }
        #[test]
        fn $questions() {
            patient_questions($world);
        }
    };
}
world_tests!(a1_cdc_adult_model, a2_cdc_adult_questions, "adult");
world_tests!(a1_cdc_minor_model, a2_cdc_minor_questions, "minor");
world_tests!(a1_cdc_cancer_model, a2_cdc_cancer_questions, "cancer");
world_tests!(a1_cdc_dose_model, a2_cdc_dose_questions, "dose");
// The dose patient beside CDC alone, without the fixture's two rule documents: consumer_recipe's
// fourth world (contract wfc P9).
world_tests!(
    a1_cdc_dose_patient_model,
    a2_cdc_dose_patient_questions,
    "dose-patient"
);

fn dose_question(name: &str) {
    let _serial = serial();
    let s = Scratch::new(name);
    let fx = root().join(DOSE);
    let m = manifest(&s, "composition.tsv", &sorted_pl(&fx.join("pl")));
    let out = native(
        &s,
        &format!("A2 {name}"),
        "model",
        &[m, fx.join(format!("queries/pl/{name}.pl"))],
    );
    assert!(out.status.success(), "{}", summary(&out));
    assert_eq!(
        out.stdout,
        fs::read(fx.join(format!("queries/answers/{name}.pl"))).unwrap(),
        "committed dose answers"
    );
}
#[test]
fn a2_dose_mme_committed_answers() {
    dose_question("q-mme");
}
#[test]
fn a2_dose_exact_committed_answers() {
    dose_question("q-mme-exact");
}

// A refusal of the composition (REFERENCE § Verified statements): rc 1, no list, one line of the intended
// `kind` that names every document of the fault. A file that cannot be read = rc 2.
fn refusal(out: &Output, kind: &str, docs: &[PathBuf]) -> Result<(), String> {
    let said = String::from_utf8_lossy(&out.stderr);
    let named = docs
        .iter()
        .all(|doc| said.contains(doc.file_stem().unwrap().to_str().unwrap()));
    let intended = out.status.code() == Some(1)
        && out.stdout.is_empty()
        && said.lines().count() == 1
        && said.starts_with(&format!("ace_to_pl_error(proof,{kind}("))
        && named;
    if intended {
        Ok(())
    } else {
        Err(format!("no refusal {kind} of {docs:?}: {}", summary(out)))
    }
}
fn rejection_case(name: &str, kind: &str) {
    let _serial = serial();
    let s = Scratch::new(&format!("a3-{name}"));
    let doc = document(
        &s,
        &format!("imp-{name}"),
        &fixture(&format!("{name}.clauses.in")),
    );
    let docs = vec![doc];
    let m = manifest(&s, "composition.tsv", &docs);
    let mut failures = Vec::new();
    for mode in ["model", "model-check"] {
        let mut paths = vec![m.clone()];
        if mode == "model-check" {
            paths.push(s.file("untrusted-model", b"\0garbage\n"));
        }
        let out = native(&s, &format!("A3 {name} {mode}"), mode, &paths);
        if let Err(why) = refusal(&out, kind, &docs) {
            failures.push(format!("{mode}: {why}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
macro_rules! refusal_test {
    ($test:ident, $fixture:literal, $kind:expr) => {
        #[test]
        fn $test() {
            rejection_case($fixture, $kind);
        }
    };
}
const SAFETY: &str = "admission(safety,clause";
refusal_test!(a3_unsafe_naf_outer_variable, "unsafe-naf", SAFETY);
refusal_test!(a3_unsafe_head_variable, "unsafe-head", SAFETY);
refusal_test!(a3_unsafe_builtin_input, "unsafe-builtin", SAFETY);
refusal_test!(
    a3_foreign_head_constructor,
    "foreign-head",
    "admission(shape,clause"
);
refusal_test!(a3_skolem_growth_cycle, "growth-skolem", "growth_cycle");
refusal_test!(
    a3_arithmetic_growth_cycle,
    "growth-arithmetic",
    "growth_cycle"
);

fn negative_cycle(s: &Scratch) -> Vec<PathBuf> {
    ["negative-left", "negative-right"]
        .into_iter()
        .map(|name| {
            document(
                s,
                &format!("imp-{name}"),
                &fixture(&format!("{name}.clauses.in")),
            )
        })
        .collect()
}
#[test]
fn a6_model_requires_typed_analysis_of_the_whole_composition() {
    let _serial = serial();
    let s = Scratch::new("a6-model");
    let docs = negative_cycle(&s);
    let m = manifest(&s, "composition.tsv", &docs);
    let out = native(&s, "A3/A6 negative cycle model", "model", &[m]);
    refusal(&out, "negative_cycle", &docs).unwrap();
}
#[test]
fn a6_question_slice_cannot_bypass_whole_program_admission() {
    let _serial = serial();
    let s = Scratch::new("a6-question-slice");
    let docs = negative_cycle(&s);
    let m = manifest(&s, "composition.tsv", &docs);
    let (q, _) = query(&s, "should");
    let out = native(
        &s,
        "A6 question omits negative-cycle predicates",
        "model",
        &[m, q],
    );
    refusal(&out, "negative_cycle", &docs).unwrap();
}
#[test]
fn a6_model_check_admission_precedes_an_empty_or_malformed_list() {
    let _serial = serial();
    let s = Scratch::new("a6-model-check");
    let docs = negative_cycle(&s);
    let m = manifest(&s, "composition.tsv", &docs);
    let mut failures = Vec::new();
    for (name, bytes) in [("empty", &b""[..]), ("garbage", &b"\0not a list\xff\n"[..])] {
        let model = s.file("untrusted-model", bytes);
        let out = native(
            &s,
            &format!("A6 model-check {name}"),
            "model-check",
            &[m.clone(), model],
        );
        if let Err(why) = refusal(&out, "negative_cycle", &docs) {
            failures.push(format!("{name}: {why}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn a5_complete_empty_answer_is_a_success() {
    let _serial = serial();
    let s = Scratch::new("a5-empty");
    let m = manifest(&s, "empty.tsv", &[]);
    let (q, id) = query(&s, "should");
    let out = native(&s, "A5 complete empty", "model", &[m, q.clone()]);
    check_answers(&s, &out, &q, &id, b"solutions([]).\n").unwrap();
}
fn producer_failure(failing: bool) {
    let _serial = serial();
    let name = if failing { "failure" } else { "missing" };
    let s = Scratch::new(&format!("a5-{name}"));
    let doc = document(&s, "imp-producer-control", "");
    let m = manifest(&s, "composition.tsv", std::slice::from_ref(&doc));
    let control = native(
        &s,
        &format!("A5 {name} control"),
        "model",
        std::slice::from_ref(&m),
    );
    let hook = if failing {
        let script = s.file(
            "failing-swipl",
            format!(
                "#!/bin/sh\n\
                 if [ \"${{1-}}\" = --version ]; then\n\
                   printf 'SWI-Prolog version 11.0.4 for x86_64-linux\\n'\n\
                   exit 0\n\
                 fi\n\
                 : > '{}'\n\
                 printf 'guideline_entity(actual,forged,forged,countable).\\n'\n\
                 exit 23\n",
                s.0.join("producer-called").display()
            ),
        );
        fs::set_permissions(&script, fs::Permissions::from_mode(0o700)).unwrap();
        script
    } else {
        let absent = s.0.join("missing-swipl");
        assert!(!absent.exists(), "missing producer control");
        absent
    };
    let out = native_env(
        &s,
        &format!("A5 producer {name}"),
        "model",
        &[m],
        &[("SWIPL", &hook)],
    );
    assert!(
        control.status.success(),
        "positive control: {}",
        summary(&control)
    );
    assert!(
        !control.stdout.is_empty(),
        "positive control: a fact must print"
    );
    assert!(
        !out.status.success() && out.stdout.is_empty(),
        "{}",
        summary(&out)
    );
    if failing {
        assert!(
            s.0.join("producer-called").is_file(),
            "failure injection was not reached"
        );
    }
}
#[test]
fn a5_missing_producer_prints_no_model() {
    producer_failure(false);
}
#[test]
fn a5_failing_producer_prints_no_partial_or_forged_model() {
    producer_failure(true);
}

// Small ground stratified programs: independent bottom-up reduct oracle. Self-supporting
// positive loops derive nothing without an external support; negative edges point down.
#[derive(Clone)]
struct Rule {
    head: usize,
    positive: Vec<usize>,
    negative: Vec<usize>,
}
fn fact(i: usize) -> String {
    format!("guideline_entity(actual,node{i},kind{i},countable)")
}
fn ground_program(seed: u64) -> (Vec<Rule>, BTreeSet<usize>) {
    let mut state = seed + 1;
    let mut next = || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        state
    };
    let mut rules = Vec::new();
    let mut initial = BTreeSet::new();
    for head in 0..10 {
        if next() % 4 == 0 {
            initial.insert(head);
        }
        rules.push(Rule {
            head,
            positive: vec![head],
            negative: vec![],
        });
        if head > 0 {
            for _ in 0..2 {
                let positive = vec![(next() % head as u64) as usize];
                let negative = if next() % 2 == 0 {
                    vec![(next() % head as u64) as usize]
                } else {
                    vec![]
                };
                rules.push(Rule {
                    head,
                    positive,
                    negative,
                });
            }
        }
    }
    (rules, initial)
}
fn reduct_model(rules: &[Rule], initial: &BTreeSet<usize>) -> BTreeSet<usize> {
    let mut model = initial.clone();
    for stratum in 0..10 {
        loop {
            let before = model.len();
            for rule in rules.iter().filter(|r| r.head == stratum) {
                if rule.positive.iter().all(|n| model.contains(n))
                    && rule.negative.iter().all(|n| !model.contains(n))
                {
                    model.insert(rule.head);
                }
            }
            if model.len() == before {
                break;
            }
        }
    }
    model
}
fn render_ground(rules: &[Rule], initial: &BTreeSet<usize>, reverse: bool) -> String {
    let mut lines: Vec<String> = initial.iter().map(|i| format!("{}.", fact(*i))).collect();
    for rule in rules {
        let mut body: Vec<String> = rule.positive.iter().map(|n| fact(*n)).collect();
        body.extend(rule.negative.iter().map(|n| format!("\\+ {}", fact(*n))));
        lines.push(format!("{} :- {}.", fact(rule.head), body.join(", ")));
    }
    if reverse {
        lines.reverse();
    }
    lines
        .iter()
        .enumerate()
        .map(|(i, line)| format!("% S{}: Finite stratified graph.\n{line}\n", i + 2))
        .collect()
}
#[test]
fn a7_generated_stratified_models_equal_an_independent_reduct_oracle() {
    let _serial = serial();
    let s = Scratch::new("a7-generated");
    let mut failures = Vec::new();
    for seed in 0..24 {
        let (rules, initial) = ground_program(seed);
        let model = reduct_model(&rules, &initial);
        for reverse in [false, true] {
            let body = render_ground(&rules, &initial, reverse);
            let doc = document(&s, "imp-generated", &body);
            let mut expected: String = fs::read_to_string(&doc)
                .unwrap()
                .lines()
                .filter(|l| {
                    l.starts_with("guideline_schema_version(")
                        || l.starts_with("guideline_document(")
                })
                .map(|l| format!("{l}\n"))
                .collect();
            expected.push_str("guideline_entity(actual,seed,patient,countable).\n");
            expected.extend(model.iter().map(|i| format!("{}.\n", fact(*i))));
            let expected = normalized(&s, "expected-model.pl", expected.as_bytes()).unwrap();
            let files = [driver(&s), s.file("recipe.pl", recipe()), doc.clone()];
            let swi_model = quiet(
                "generated recipe oracle",
                swi(
                    &s,
                    &files,
                    &checked(&format!("imp_model([{}])", indicators())),
                ),
            );
            assert_eq!(
                hash(&swi_model),
                hash(&expected),
                "oracle seed {seed}, reverse={reverse}"
            );
            let m = manifest(&s, "composition.tsv", &[doc]);
            let out = native(
                &s,
                &format!("A7 seed={seed} reverse={reverse}"),
                "model",
                &[m],
            );
            if let Err(why) = model_result(&s, &out, &expected) {
                failures.push(format!("seed={seed} reverse={reverse}: {why}"));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn a8_naf_checks_a_whole_correlated_conjunction_with_existential_locals() {
    let _serial = serial();
    let s = Scratch::new("a8-correlated-naf");
    let mut failures = Vec::new();
    for mask in 0..8 {
        let mut body = String::from(
            "% S2: Two patients and independent event witnesses.\n\
             guideline_entity(actual,alice,patient,countable).\n\
             guideline_entity(actual,bob,patient,countable).\n\
             guideline_event(actual,block,block).\n\
             guideline_event(actual,other,permit).\n\
             guideline_arg(actual,other,1,alice).\n",
        );
        if mask & 1 != 0 {
            body.push_str("guideline_arg(actual,block,1,alice).\n");
        }
        if mask & 2 != 0 {
            body.push_str("guideline_arg(actual,block,1,bob).\n");
        }
        if mask & 4 != 0 {
            body.push_str("guideline_arg(actual,other,1,bob).\n");
        }
        body.push_str(
            "% S3: A block must concern this patient, through the same event.\n\
             guideline_property(actual,A,eligible,pos) :- guideline_entity(actual,A,patient,countable), \\+ (guideline_event(actual,B,block), guideline_arg(actual,B,1,A)).\n",
        );
        let doc = document(&s, "imp-correlated-naf", &body);
        let mut expected: String = fs::read_to_string(&doc)
            .unwrap()
            .lines()
            .filter(|l| !l.starts_with('%') && !l.starts_with(":-") && !l.contains(" :- "))
            .map(|l| format!("{l}\n"))
            .collect();
        expected.push_str("guideline_property(actual,seed,eligible,pos).\n");
        for (patient, bit) in [("alice", 1), ("bob", 2)] {
            if mask & bit == 0 {
                expected.push_str(&format!(
                    "guideline_property(actual,{patient},eligible,pos).\n"
                ));
            }
        }
        let expected = normalized(&s, "expected-model.pl", expected.as_bytes()).unwrap();
        let files = [driver(&s), s.file("recipe.pl", recipe()), doc.clone()];
        let oracle = quiet(
            "correlated NAF oracle",
            swi(
                &s,
                &files,
                &checked(&format!("imp_model([{}])", indicators())),
            ),
        );
        assert_eq!(hash(&oracle), hash(&expected), "correlation mask {mask}");
        let m = manifest(&s, "composition.tsv", &[doc]);
        let out = native(&s, &format!("A8 mask={mask}"), "model", &[m]);
        if let Err(why) = model_result(&s, &out, &expected) {
            failures.push(format!("mask={mask}: {why}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
