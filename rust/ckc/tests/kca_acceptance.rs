// Contract kca P1 + P6: composition commands and bindings vs pre-unit bytes, engine
// traces, opener precedence + handle isolation. CKC_KCA_TEST_BIN selects the CLI.
#[path = "support/prop.rs"]
mod prop;

use ckc_kernel::{EOut, ESrc, contract::*};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

const QUERY: &str = "% scale compiled from ACE question by ace_to_pl question mode; do not edit.\n\
    '$guideline_query'(v2,scale,ace_sha256(aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa),ulex(none),vocabulary(none)).\n\
    % Q1: Which results?\n\
    '$guideline_query_projection'(goal(guideline_cardinality(actual,result,na,exactly,A)),answers([answer(A,wh(what))])).\n";
const RULE: &str = "guideline_cardinality(actual,result,na,exactly,A) :- guideline_evaluation_date(B), \\+ guideline_exclusion(block), guideline_product(exactly,B,exactly,2,exactly,A).\n";
const MANIFEST: &str = "facts\tp\nrules\tr\nmore\ts\n";
const MODES: [&str; 5] = [
    "aggregate-check",
    "recursion-check",
    "answer",
    "trace",
    "trace-check",
];

fn sha(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn digest_atom(bytes: &[u8]) -> String {
    let h = sha(bytes);
    if h.as_bytes()[0].is_ascii_digit() {
        format!("'{h}'")
    } else {
        h
    }
}

fn fact(x: u16) -> String {
    format!("guideline_evaluation_date({x}).\n")
}

type Output = (u8, String, String);
fn ok(out: &str) -> Output {
    (0, out.into(), String::new())
}
fn rejected(rc: u8, why: &str) -> Output {
    let class = match rc {
        1 => "proof",
        2 => "check_load",
        _ => unreachable!(),
    };
    (
        rc,
        String::new(),
        format!("ace_to_pl_error({class},{why}).\n"),
    )
}
fn result(out: EOut) -> Output {
    (
        out.rc,
        String::from_utf8(out.out).unwrap(),
        String::from_utf8(out.err).unwrap(),
    )
}
fn meter(nodes: usize) -> Output {
    ok(&format!("ckc: trace-check ok scale nodes={nodes}\n"))
}

// Closed-form oracle for this family: two clause nodes per distinct number,
// one negation + one computed leaf. 'facts' precedes 'more' even for the same
// number. Only duplicates in the resolving sentence count against the join.
fn artifacts(xs: Option<&[u16]>) -> (String, String, Output) {
    let mut counts = BTreeMap::new();
    if let Some(xs) = xs {
        for &x in xs {
            *counts.entry(x).or_insert(0) += 1;
        }
        counts.entry(3).or_insert(0);
    }
    let mut answers = vec![];
    let mut proofs = vec![];
    let rule = digest_atom(RULE.as_bytes());
    for (&x, &count) in &counts {
        let y = 2 * x;
        let doc = if count == 0 { "more" } else { "facts" };
        let hash = digest_atom(fact(x).as_bytes());
        answers.push(format!("sol([{y}])"));
        proofs.push(format!("sol([{y}],proved([clause(sentence(rules,1),clause_sha256({rule}),[clause(sentence({doc},1),clause_sha256({hash}),[]),naf(guideline_exclusion(block)),builtin(guideline_product(exactly,{x},exactly,2,exactly,{y}))])]))"));
    }
    let q = digest_atom(QUERY.as_bytes());
    let a = format!(
        "% scale answered against the loaded composition by ckc queries; do not edit.\n\
        '$guideline_answers'(v1,scale,query_sha256({q}),result(solutions([{}]))).\n",
        answers.join(",")
    );
    let h = digest_atom(a.as_bytes());
    let t = format!(
        "% scale traced against the loaded composition by ckc queries; do not edit.\n\
        '$guideline_traces'(v1,scale,query_sha256({q}),answers_sha256({h}),result(solutions([{}]))).\n",
        proofs.join(",")
    );
    let check = if counts.is_empty() {
        rejected(1, "trace_check(non_demo)")
    } else if let Some(n) = counts.values().find(|&&n| n > 1) {
        rejected(1, &format!("trace_check(join(sentence(facts,1),{n}))"))
    } else {
        meter(counts.len() * 2)
    };
    (a, t, check)
}

struct Files(BTreeMap<&'static str, String>);
struct Stage(PathBuf);
impl Drop for Stage {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn world(xs: &[u16]) -> Files {
    let header = include_str!("../../../tests/certify-one/doc/pl.txt.in")
        .split_once("% S1:")
        .unwrap()
        .0;
    let (a, t, _) = artifacts(Some(xs));
    let mut files = BTreeMap::from([
        ("m", MANIFEST.into()),
        ("q", QUERY.into()),
        ("a", a),
        ("t", t),
    ]);
    for (id, payload, body) in [
        (
            "facts",
            "p",
            xs.iter().copied().map(fact).collect::<String>(),
        ),
        ("rules", "r", RULE.into()),
        ("more", "s", fact(3)),
    ] {
        let head = format!(
            "guideline_entity(actual,'$guideline_id'(product,{id},1,ref(1),[]),item,countable)"
        );
        let preamble = header.replace("'fx-doc'", id).replace("fx-doc", id);
        files.insert(id, format!("{preamble}% S1: Items.\n{head}.\n{body}"));
        files.insert(
            payload,
            format!("'$guideline_proof'({id},1,variant(1),witness([]),prove([{head}])).\n"),
        );
    }
    Files(files)
}

fn hashes(lines: &[Vec<u8>]) -> Vec<Vec<u8>> {
    lines.iter().map(|l| sha(l).into_bytes()).collect()
}

impl Files {
    fn src(&self, name: &str) -> ESrc {
        self.0
            .get(name)
            .map_or(ESrc::Missing, |s| ESrc::Bytes(s.as_bytes().to_vec()))
    }
    fn digest(&self, name: &str) -> Vec<u8> {
        self.0
            .get(name)
            .map_or_else(Vec::new, |s| sha(s.as_bytes()).into_bytes())
    }
    fn cells(&self) -> (ESrc, Vec<ESrc>, Vec<ESrc>) {
        let m = self.src("m");
        let mut pl = vec![];
        let mut py = vec![];
        if let Ok(rows) = v1_manifest(b"m", &m) {
            for row in rows {
                pl.push(self.src(std::str::from_utf8(&row.pl).unwrap()));
                py.push(self.src(std::str::from_utf8(&row.payload).unwrap()));
            }
        }
        (m, pl, py)
    }
    // Our fixtures use canonical variable spellings; each loaded line includes its LF.
    fn lines(&self) -> Vec<Vec<u8>> {
        self.0["m"]
            .lines()
            .flat_map(|s| {
                let name = s.split_once('\t').unwrap().0;
                self.0[name]
                    .split_inclusive('\n')
                    .filter(|l| l.starts_with("guideline_"))
                    .map(|l| l.as_bytes().to_vec())
            })
            .collect()
    }
    fn binding(&self, mode: &str) -> EOut {
        let (m, pl, py) = self.cells();
        let q = self.src("q");
        let qsha = self.digest("q");
        match mode {
            "aggregate-check" => v1_aggregate_check(b"m", &m, &pl, &py),
            "recursion-check" => v1_recursion_check(b"m", &m, &pl, &py),
            "answer" => v1_answer(b"m", &m, &pl, &py, &q, &qsha),
            "trace" | "trace-check" => {
                let run = match v1_trace_open(b"m", &m, &pl, &py, &q, &qsha, &self.src("a")) {
                    Ok(run) => run,
                    Err(out) => return out,
                };
                let lines = v1_trace_lines(&run);
                assert_eq!(lines, self.lines());
                let digests = hashes(&lines);
                if mode == "trace" {
                    v1_trace(run, &self.digest("a"), &digests)
                } else {
                    v1_trace_check(run, &self.digest("a"), &self.src("t"), &digests)
                }
            }
            _ => unreachable!(),
        }
    }
    fn expect(&self, mode: &str, expected: Output) {
        static SERIAL: AtomicUsize = AtomicUsize::new(0);
        let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
            "kca-{}-{}",
            std::process::id(),
            SERIAL.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        let stage = Stage(root);
        for (name, bytes) in &self.0 {
            fs::write(stage.0.join(name), bytes).unwrap();
        }
        let bin = std::env::var_os("CKC_KCA_TEST_BIN")
            .map(PathBuf::from)
            .unwrap_or_else(|| env!("CARGO_BIN_EXE_ckc").into());
        let mut cmd = Command::new(bin.canonicalize().unwrap());
        cmd.current_dir(&stage.0).args(["v1", mode, "m"]);
        match mode {
            "answer" => {
                cmd.arg("q");
            }
            "trace" => {
                cmd.args(["q", "a"]);
            }
            "trace-check" => {
                cmd.args(["q", "a", "t"]);
            }
            _ => (),
        }
        let output = cmd.output().unwrap();
        let rc = u8::try_from(output.status.code().unwrap()).unwrap();
        assert_eq!(
            result(EOut {
                rc,
                out: output.stdout,
                err: output.stderr
            }),
            expected,
            "CLI {mode}"
        );
        assert_eq!(result(self.binding(mode)), expected, "binding {mode}");
    }
    fn check_world(&self, check: Output) {
        let (docs, rules) = if self.0["m"].is_empty() {
            (0, 0)
        } else {
            (3, 1)
        };
        self.expect(
            "aggregate-check",
            ok(&format!(
                "ace_to_pl aggregate ok {docs} documents {docs} obligations\n"
            )),
        );
        self.expect(
            "recursion-check",
            ok(&format!(
                "ace_to_pl recursion ok {docs} documents {rules} rule clauses\n"
            )),
        );
        self.expect("answer", ok(&self.0["a"]));
        self.expect("trace", ok(&self.0["t"]));
        self.expect("trace-check", check);
    }
}

#[test]
fn generated_compositions() {
    prop::check(32, proptest::collection::vec(0u16..=40, 0..25), |xs| {
        world(&xs).check_world(artifacts(Some(&xs)).2);
        Ok(())
    });
}

#[test]
fn empty_and_duplicate_joins() {
    let mut f = world(&[]);
    f.check_world(meter(2));
    let (a, t, check) = artifacts(None);
    f.0.extend([("m", String::new()), ("a", a), ("t", t)]);
    f.check_world(check);
    world(&[7, 7, 7, 3, 3]).check_world(rejected(1, "trace_check(join(sentence(facts,1),2))"));
}

#[test]
fn sixty_five_answers() {
    let f = world(&(1..=65).rev().collect::<Vec<_>>());
    // Pre-kca binary: two proofs for 6, only the first in the trace.
    for (file, size, pin) in [
        (
            "a",
            871,
            "4d9cd0cd2d48a0fbe0263c0bcfc782cba80f1b9b98dde7102e8e4ee2591c0c0e",
        ),
        (
            "t",
            21887,
            "a69e152300b70ac4d8bad9a0ec1c1f66435951b0bdae9ca4cf6b16da7419c2b9",
        ),
    ] {
        assert_eq!(f.0[file].matches("sol([").count(), 65);
        assert_eq!(f.0[file].len(), size);
        assert_eq!(sha(f.0[file].as_bytes()), pin);
    }
    f.check_world(meter(130));
}

#[test]
fn committed_engine_traces() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/cix");
    let mut checked = 0;
    for row in include_str!("../../../tests/cix/cases.tsv").lines().skip(1) {
        let cols = row.split('\t').collect::<Vec<_>>();
        let [case, "trace", question, pin] = cols[..] else {
            continue;
        };
        let read = |p: &str| fs::read_to_string(root.join(case).join(p)).unwrap();
        let q = question.strip_suffix(".pl").unwrap();
        let files = Files(BTreeMap::from([
            ("m", read("manifest.tsv.in")),
            ("doc.pl", read("doc.pl.in")),
            ("payload.pl", read("payload.pl.in")),
            ("q", read(&format!("{question}.in"))),
            ("a", read(&format!("expect/{q}.answer.stdout"))),
        ]));
        files.expect("trace", ok(&read(&format!("expect/{pin}.stdout"))));
        checked += 1;
    }
    assert_eq!(checked, 23);
}

#[test]
fn repeated_path_per_command() {
    let mut f = world(&[1, 2]);
    f.0.insert("m", format!("{MANIFEST}rules\tr\n"));
    for mode in MODES {
        if mode == "recursion-check" {
            f.expect(
                mode,
                ok("ace_to_pl recursion ok 4 documents 1 rule clauses\n"),
            );
        } else {
            f.expect(mode, rejected(1, "document_records(4,3)"));
        }
    }
    // Only the binding can supply different cells for one repeated path.
    let (m, mut pl, py) = f.cells();
    pl[3] = ESrc::Bad(0);
    let run = |pl: &Vec<ESrc>| result(v1_recursion_check(b"m", &m, pl, &py));
    assert_eq!(
        run(&pl),
        ok("ace_to_pl recursion ok 4 documents 1 rule clauses\n")
    );
    pl.swap(1, 3);
    assert_eq!(run(&pl), rejected(2, "noncanonical(rules)"));
    pl.swap(1, 3);
    pl[3] = ESrc::Missing;
    assert_eq!(run(&pl), rejected(2, &manifest_error("unreadable(rules)")));
}

fn manifest_error(why: &str) -> String {
    format!("error(aggregate_manifest({why}),context(:(ace_to_pl,/(aggregate_read_manifest,3)),m))")
}

#[test]
fn opener_order_double_faults() {
    let both = |f: &Files, why: &str| {
        for mode in ["trace", "trace-check"] {
            f.expect(mode, rejected(2, why));
        }
    };
    let mut f = world(&[1]);
    f.0.insert("facts", "bad".into());
    f.0.remove("q");
    both(&f, "unreadable");
    f.0.insert("q", QUERY.into());
    f.0.insert("t", "bad".into());
    both(&f, "noncanonical(facts)");
    let mut f = world(&[1]);
    f.0.insert("m", format!("{MANIFEST}rules\tr\n"));
    f.0.insert("a", "bad".into());
    both(&f, "answers_file(noncanonical)");
    f.0.insert("q", "bad".into());
    both(&f, "query_file(noncanonical)");
    f.0.insert("m", format!("{MANIFEST}rules\tz\n"));
    both(&f, &manifest_error("unreadable(z)"));
    f.0.remove("p");
    f.0.remove("more");
    both(&f, &manifest_error("unreadable(more)"));
    f.0.insert("m", MANIFEST.trim_end().into());
    both(&f, &manifest_error("missing_final_newline"));
}

#[test]
fn coverage_missing_before_extra() {
    let mut f = world(&[1]);
    let orig = f.0["p"].clone();
    let extra = orig.replace("(facts,1,variant", "(aaa,1,variant");
    for (payload, error) in [
        (extra.clone(), "missing_obligation(facts,1)"),
        (format!("{orig}{extra}"), "extra_obligation(aaa,1)"),
        (orig.repeat(2), "duplicate_obligation(facts,1,variant(1))"),
    ] {
        f.0.insert("p", payload);
        f.expect("aggregate-check", rejected(1, error));
    }
}

#[test]
fn trace_check_refusals() {
    let mut f = world(&[7, 7]);
    let orig = f.0["t"].clone();
    // The ambiguous join must lose to stale, and stale to a custody error.
    let stale = orig.replace("sentence(rules,1)", "sentence(rules,2)");
    for (trace, error) in [
        (stale.clone(), rejected(1, "trace_check(stale)")),
        (
            orig.trim_end().to_owned(),
            rejected(2, "trace_file(noncanonical)"),
        ),
        (
            stale.replace("scale", "foreign"),
            rejected(2, "trace_file(qid_mismatch)"),
        ),
        (
            world(&[1]).0["t"].clone(),
            rejected(2, "trace_file(answers_sha256_mismatch)"),
        ),
    ] {
        f.0.insert("t", trace);
        f.expect("trace-check", error);
    }
}

#[test]
fn overlapping_trace_handles() {
    // The two compositions have the same layout, with a different first fact.
    let worlds = [world(&[1]), world(&[2])];
    let open = |f: &Files| {
        let (m, pl, py) = f.cells();
        v1_trace_open(b"m", &m, &pl, &py, &f.src("q"), &f.digest("q"), &f.src("a"))
            .unwrap_or_else(|e| panic!("open: {:?}", result(e)))
    };
    for (a, b, x, y) in [
        (&worlds[0], &worlds[1], 1, 2),
        (&worlds[1], &worlds[0], 2, 1),
    ] {
        let first = open(a);
        let second = open(b);
        let left = a.lines();
        let right = b.lines();
        assert_eq!(v1_trace_lines(&second), right);
        assert_eq!(v1_trace_lines(&first), left);
        let (da, db) = (hashes(&left), hashes(&right));
        assert_eq!(result(v1_trace(first, &a.digest("a"), &da)), ok(&a.0["t"]));
        assert_eq!(v1_trace_lines(&second), right);
        assert_eq!(
            result(v1_trace_check(second, &b.digest("a"), &b.src("t"), &db)),
            meter(4)
        );
        // Missing clause digests are empty atoms, not a precondition breach.
        // The trace is still canonical but its first node cannot be joined.
        let missing = [RULE.as_bytes(), fact(x).as_bytes(), fact(3).as_bytes()]
            .into_iter()
            .fold(a.0["t"].clone(), |t, line| {
                t.replace(&digest_atom(line), "''")
            });
        assert_eq!(
            result(v1_trace(open(a), &a.digest("a"), &vec![])),
            ok(&missing)
        );
        assert_eq!(
            result(v1_trace_check(
                open(a),
                &a.digest("a"),
                &ESrc::Bytes(missing.into_bytes()),
                &vec![]
            )),
            rejected(1, "trace_check(node_shape)")
        );
        let first = open(a);
        let second = open(b);
        drop(first);
        assert_eq!(result(v1_trace(second, &b.digest("a"), &db)), ok(&b.0["t"]));
        let first = open(a);
        let second = open(b);
        // Only the digest is substituted. The proof's value and the coordinates
        // still belong to a; checking its original trace must therefore fail.
        let switched = a.0["t"].replace(
            &digest_atom(fact(x).as_bytes()),
            &digest_atom(fact(y).as_bytes()),
        );
        assert_ne!(switched, a.0["t"]);
        assert_eq!(
            result(v1_trace_check(second, &b.digest("a"), &b.src("t"), &da)),
            rejected(1, "trace_check(stale)")
        );
        assert_eq!(result(v1_trace(first, &a.digest("a"), &db)), ok(&switched));
        assert_eq!(
            result(v1_trace_check(
                open(a),
                &a.digest("a"),
                &ESrc::Bytes(switched.into_bytes()),
                &db
            )),
            meter(4)
        );
    }
}
