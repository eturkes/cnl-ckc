use super::{
    checker::Files,
    harness,
    model::{Goal, Predicate, Program, Term, atom, clause, literal},
    oracle,
    reference::{self as r, query_text as query, raw_document as doc},
    support::*,
};
use ckc_kernel::{ESrc, contract};
use proptest::prelude::*;
use std::{
    ffi::OsStr,
    fs,
    os::unix::{
        ffi::OsStrExt,
        fs::{PermissionsExt, symlink},
    },
    process::Command,
};

pub const USAGE: &str = "usage: ckc v1 <check|render> <pl> | ckc v1 <aggregate-check|recursion-check|combination-check> <manifest> | ckc v1 answer <manifest> <query.pl> | ckc v1 trace <manifest> <query.pl> <answers.pl> | ckc v1 trace-check <manifest> <query.pl> <answers.pl> <traces.pl> | ckc v1 model <manifest> [<query.pl>] | ckc v1 model-check <manifest> <model>\n";
const KNOB_ERR: &str = "ckc: CKC_MODEL_DEADLINE_S: not a positive decimal integer";
const SHAPE: &str = "guideline_event(actual,f(X),see) :- guideline_event(actual,a,see)";
const SAFETY: &str = "guideline_event(actual,X,see) :- guideline_event(actual,a,see)";
const NEG: &str =
    r"guideline_exclusion(k) :- guideline_event(actual,a,see), \+ guideline_exclusion(k)";
const NEGATIVE: &str = "negative_cycle([edge(clause(n,2),naf(1,0),clause(n,2),neg)])";
const GROW: &str = "guideline_cardinality(actual,A,na,B,C) :- guideline_entity(actual,A,unit,countable), guideline_cardinality(actual,A,na,D,E), guideline_product(D,E,exactly,2,B,C)";
const GROWTH: &str = "growth_cycle([step(clause(g,2),item(1),[D,E])])";

fn bad_goal() -> Vec<u8> {
    query(
        "','(guideline_event(actual,X,see),guideline_satisfies(exactly,Y,geq,0))",
        "[answer(X,wh(what))]",
    )
}

#[track_caller]
fn same(docs: &Files, q: Option<&[u8]>, proposal: &[u8], expected: Row) {
    let s = Case::new(docs);
    s.put("list", proposal);
    let args = if let Some(q) = q {
        s.put("question", q);
        ASK
    } else {
        CHECK
    };
    let lib = library(docs, q, proposal, q.is_none());
    assert_eq!(lib, expected, "D3 fixture control");
    let verdict = s.twice(&mut s.fake(args, COPY), &lib);
    if q.is_none() {
        assert!(!s.log("probe").exists() && !s.log("run").exists());
        let lib = library(docs, None, proposal, false);
        if verdict.0 != 0 {
            assert_eq!(lib, verdict)
        }
        s.twice(&mut s.fake(MODEL, COPY), &lib);
    }
}

#[test]
fn argv_before_knob() {
    let s = Case::new(&[]);
    for args in [
        vec![],
        vec!["invalid"],
        vec!["model"],
        vec!["model", "a", "b", "c"],
        vec!["model-check"],
        vec!["model-check", "a"],
        vec!["model-check", "a", "b", "c"],
    ] {
        s.twice(s.command(&args).env(KNOB, "0"), &err(2, USAGE.trim_end()));
    }
}

#[test]
fn knob_before_manifest() {
    let s = Case::new(&[]);
    s.put("manifest", b"malformed");
    for value in [
        "",
        "0",
        "00",
        "01",
        "-1",
        "+1",
        " 1",
        "1 ",
        "1\n",
        "1.0",
        "1e2",
        "１２",
        "١",
        &format!("{}x", "8".repeat(128)),
    ] {
        for args in [MODEL, ASK, CHECK] {
            s.twice(s.command(args).env(KNOB, value), &err(2, KNOB_ERR));
        }
    }
    for args in [MODEL, CHECK] {
        s.twice(
            s.command(args).env(KNOB, OsStr::from_bytes(b"1\xff")),
            &err(2, KNOB_ERR),
        );
    }
}

#[test]
fn positive_decimal_any_width() {
    let s = Case::new(&[]);
    fs::remove_file(s.path("manifest")).unwrap();
    let valid = |v: String| {
        for args in [MODEL, CHECK] {
            s.twice(s.command(args).env(KNOB, &v), &load_err("unreadable"));
        }
    };
    for n in [1, DEADLINE_S, u64::MAX] {
        valid(n.to_string());
    }
    valid("9".repeat(4096));
    harness::check(12, "[1-9][0-9]{0,128}", |v| {
        valid(v);
        Ok(())
    });
}
fn manifest_err(why: &str) -> Row {
    load_err(&format!(
        "error(aggregate_manifest({why}),context(:(ace_to_pl,/(aggregate_read_manifest,3)),manifest))"
    ))
}
#[test]
fn manifest_cells_canonical_stage_three_then_extra_file() {
    // Both commands: place each later fault before its higher-priority neighbour.
    let good = doc("k", &[GOOD]);
    let s = Case::new(&[good.clone(), good, doc("n", &[NEG])]);
    s.put("broken", b"junk");
    s.put("query", query(GOOD, "[]"));
    fs::remove_file(s.path("list")).unwrap();
    for (text, want) in [
        ("missing\tabsent", manifest_err("missing_final_newline")),
        ("missing\tabsent\nx\n", manifest_err("line(x)")),
        (
            "broken\tabsent\nmissing\tpayload\nlater\tpayload\n",
            manifest_err("unreadable(missing)"),
        ),
        (
            "broken\tabsent\ndoc0\tlater\n",
            manifest_err("unreadable(absent)"),
        ),
        (
            "doc0\tpayload\ndoc0\tpayload\nbroken\tpayload\n",
            load_err("noncanonical(broken)"),
        ),
        (
            "doc0\tpayload\ndoc0\tpayload\n",
            proof("document_records(2,1)"),
        ),
        (
            "doc0\tpayload\ndoc1\tpayload\n",
            proof("document_records(2,1)"),
        ),
        ("query\tpayload\n", proof("document_records(1,0)")),
        ("doc2\tpayload\n", load_err("unreadable")),
    ] {
        s.put("manifest", text);
        for args in [ASK, CHECK] {
            s.twice(&mut s.command(args), &want);
        }
    }
    for name in ["list", "question"] {
        fs::create_dir(s.path(name)).unwrap();
    }
    for args in [ASK, CHECK] {
        s.twice(&mut s.command(args), &load_err("unreadable"));
    }
}
// The binding is the claim's edge: a caller that read another number of cells than the manifest has
// rows gets no document out of it.
#[test]
fn cells_beside_the_rows_open_no_document() {
    let cells = |n: usize| {
        (0..n)
            .map(|i| ESrc::Bytes(doc(&format!("k{i}"), &[GOOD])))
            .collect::<Vec<_>>()
    };
    let defect = err(3, "ace_to_pl_error(indeterminate,internal(unsettled)).");
    for rows in 0..3 {
        let lines: String = (0..rows).map(|i| format!("doc{i}\tpayload\n")).collect();
        let manifest = ESrc::Bytes(lines.into_bytes());
        for (pls, pys) in (0..16).map(|i| (i / 4, i % 4)) {
            let got = contract::wf_documents(b"m", &manifest, &cells(pls), &cells(pys))
                .map(|docs| docs.len())
                .map_err(|o| Row(i32::from(o.rc), o.out, String::from_utf8(o.err).unwrap()));
            let want = if (pls, pys) == (rows, rows) {
                Ok(rows)
            } else {
                Err(defect.clone())
            };
            assert_eq!(got, want, "{rows} rows, {pls} + {pys} cells");
        }
    }
}

#[test]
fn unreadable_before_admission_and_oversize_at_list_position() {
    for body in [SHAPE, NEG] {
        let s = Case::new(&[doc("k", &[body])]);
        for name in ["list", "question"] {
            s.put(name, b"");
            fs::set_permissions(s.path(name), fs::Permissions::from_mode(0o000)).unwrap();
        }
        for args in [CHECK, ASK] {
            s.twice(&mut s.command(args), &load_err("unreadable"));
        }
        fs::remove_file(s.path("list")).unwrap();
        fs::File::create(s.path("list"))
            .unwrap()
            .set_len(LIST_CAP + 1)
            .unwrap();
        s.twice(&mut s.command(CHECK), &limit("memory"));
        s.put("doc0", b"junk");
        s.twice(&mut s.command(CHECK), &load_err("noncanonical(doc0)"));
    }
}
#[test]
fn custody_before_admission() {
    let bad = vec![doc("bad", &[SHAPE])];
    for (q, why) in [
        (query("foreign(a)", "[]"), "goal_foreign(foreign,1)"),
        (query(GOOD, "[answer(X,wh(what))]"), "answer_var(1,absent)"),
        (
            query("guideline_event(actual,X,see)", "[answer(X,wh(when))]"),
            "answer_desc(1)",
        ),
        ([query(GOOD, "[]"), vec![b' ']].concat(), "noncanonical"),
    ] {
        same(&bad, Some(&q), b"", load_err(&format!("query_file({why})")));
    }
    let s = Case::new(&bad);
    s.put("question", b"abc\xff");
    s.twice(&mut s.command(ASK),&load_err("error(syntax_error(invalid_utf8),context(:(ace_to_pl,/(read_utf8_input,3)),byte_offset(3)))"));
}

#[test]
fn clause_order_shape_before_safety_before_gate() {
    for (first, second, why) in [(SHAPE, SAFETY, "shape"), (SAFETY, SHAPE, "safety")] {
        let docs = vec![
            doc("n", &[NEG]),
            doc("first-doc", &[GOOD, first, second]),
            doc("other", &[second]),
        ];
        let want = proof(&format!("admission({why},clause('first-doc',3))"));
        same(&docs, None, b"\xff", want.clone());
        same(&docs, Some(&bad_goal()), b"", want);
    }
}
#[test]
fn negative_before_growth_before_question_or_list() {
    let growth = doc("g", &[GROW]);
    for (docs, detail) in [
        (vec![growth.clone(), doc("n", &[NEG])], NEGATIVE),
        (vec![growth], GROWTH),
    ] {
        same(&docs, None, b"\xff", proof(detail));
        same(&docs, Some(&bad_goal()), b"", proof(detail));
    }
}
#[test]
fn question_before_scratch_or_probe() {
    let docs = tiny().0;
    let q = bad_goal();
    let want = proof("question(goal(2))");
    same(&docs, Some(&q), b"", want.clone());
    let s = Case::new(&docs);
    s.put("question", q);
    for root in [s.path("payload"), s.path("tmp")] {
        s.twice(s.fake(ASK, "sys.exit(23)").env("TMPDIR", root), &want);
        assert!(inventory(&s.path("log")).is_empty());
    }
}

// P7, every pair: one fault a stage, in the order in which the stages run. A command that holds two
// faults prints the row of the earlier one.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Fault {
    Argv,
    Knob,
    Manifest,
    Document,
    Payload,
    Canonical,
    Records,
    File,
    Oversize,
    Custody,
    Shape,
    Cycle,
    Goal,
    Create,
    Write,
    Missing,
    Version,
    Exit,
    List,
}

struct Planted {
    case: Case,
    cmd: Command,
    rows: usize,
}

fn plant(args: &[&str], faults: &[Fault]) -> Planted {
    use Fault::*;
    let has = |f| faults.contains(&f);
    let (docs, list) = tiny();
    let s = Case::new(&docs);
    let mut rows = vec![format!(
        "doc0\t{}",
        if has(Payload) { "absent" } else { "payload" }
    )];
    for (fault, name, text) in [
        (Shape, "s", doc("s", &[SHAPE])),
        (Cycle, "n", doc("n", &[NEG])),
        (Records, "norecord", query(GOOD, "[]")),
        (Canonical, "broken", b"junk".to_vec()),
    ] {
        if has(fault) {
            s.put(name, text);
            rows.push(format!("{name}\tpayload"));
        }
    }
    if has(Document) {
        rows.push("missing\tpayload".into());
    }
    let end = if has(Manifest) { "" } else { "\n" };
    s.put("manifest", rows.join("\n") + end);

    let mut q = if has(Goal) {
        bad_goal()
    } else {
        query(GOOD, "[]")
    };
    if has(Custody) {
        q.push(b' ');
    }
    let ask = args == ASK;
    let right = if ask { answers(&q, "yes") } else { list };
    s.put("question", &q);
    s.put("list", if has(List) { vec![] } else { right });
    let file = s.path(if ask { "question" } else { "list" });
    if has(Oversize) {
        let f = fs::OpenOptions::new().write(true).open(&file).unwrap();
        f.set_len(LIST_CAP + 1).unwrap();
    }
    if has(File) {
        fs::set_permissions(&file, fs::Permissions::from_mode(0o000)).unwrap();
    }

    let script = s.script(
        if has(Version) { "sys.exit(0)" } else { "" },
        &format!("{COPY}\n{}", if has(Exit) { "sys.exit(23)" } else { "" }),
    );
    if has(Missing) {
        fs::set_permissions(&script, fs::Permissions::from_mode(0o600)).unwrap();
    }
    let mut words = args.to_vec();
    if has(Argv) {
        words.resize(4, "extra");
    }
    let shell = if has(Write) {
        "ulimit -f 0; trap '' XFSZ"
    } else {
        ""
    };
    let mut cmd = s.wrap(&words, shell);
    cmd.env("SWIPL", script);
    if has(Knob) {
        cmd.env(KNOB, "0");
    }
    if has(Create) {
        cmd.env("TMPDIR", s.path("payload"));
    }
    Planted {
        case: s,
        cmd,
        rows: rows.len(),
    }
}

fn row_of(args: &[&str], fault: Fault, rows: usize) -> Row {
    use Fault::*;
    match fault {
        Argv => err(2, USAGE.trim_end()),
        Knob => err(2, KNOB_ERR),
        Manifest => manifest_err("missing_final_newline"),
        Document => manifest_err("unreadable(missing)"),
        Payload => manifest_err("unreadable(absent)"),
        Canonical => load_err("noncanonical(broken)"),
        Records => proof(&format!("document_records({rows},{})", rows - 1)),
        File => load_err("unreadable"),
        Oversize => limit("memory"),
        Custody => load_err("query_file(noncanonical)"),
        Shape => proof("admission(shape,clause(s,2))"),
        Cycle => proof(NEGATIVE),
        Goal => proof("question(goal(2))"),
        Create => err(2, "ckc: scratch: cannot create"),
        Write => err(2, "ckc: scratch: cannot write"),
        Missing => producer("missing"),
        Version => producer("version"),
        Exit => producer("exit(23)"),
        List if args == ASK => proof("answers(line(1))"),
        List => proof("model(line(1))"),
    }
}

fn every_pair(args: &[&str], stages: &[Fault]) {
    let Planted { case, mut cmd, .. } = plant(args, &[]);
    assert_eq!(
        case.run(&mut cmd).0,
        0,
        "{args:?}: the call without a fault"
    );
    for (i, first) in stages.iter().enumerate() {
        for second in &stages[i..] {
            let Planted {
                case,
                mut cmd,
                rows,
            } = plant(args, &[*first, *second]);
            let want = row_of(args, *first, rows);
            assert_eq!(case.run(&mut cmd), want, "{args:?}: {first:?}, {second:?}");
        }
    }
}
#[test]
fn every_pair_of_faults_with_a_question() {
    use Fault::*;
    every_pair(
        ASK,
        &[
            Argv, Knob, Manifest, Document, Payload, Canonical, Records, File, Custody, Shape,
            Cycle, Goal, Create, Write, Missing, Version, Exit, List,
        ],
    );
}
#[test]
fn every_pair_of_faults_of_model() {
    use Fault::*;
    every_pair(
        MODEL,
        &[
            Argv, Knob, Manifest, Document, Payload, Canonical, Records, Shape, Cycle, Create,
            Write, Missing, Version, Exit, List,
        ],
    );
}
#[test]
fn every_pair_of_faults_of_model_check() {
    use Fault::*;
    every_pair(
        CHECK,
        &[
            Argv, Knob, Manifest, Document, Payload, Canonical, Records, File, Oversize, Shape,
            Cycle, List,
        ],
    );
}

fn edit(docs: &Files, q: Option<&[u8]>, correct: &[u8], changed: &[u8]) {
    assert_ne!(correct, changed);
    let n = 1 + correct
        .iter()
        .zip(changed)
        .take_while(|(a, b)| a == b)
        .filter(|(a, _)| **a == b'\n')
        .count();
    let kind = if q.is_some() { "answers" } else { "model" };
    same(docs, q, changed, proof(&format!("{kind}(line({n}))")));
}
#[test]
fn list_byte_edits() {
    let (d, m) = tiny();
    let l = std::str::from_utf8(&m)
        .unwrap()
        .split_inclusive('\n')
        .collect::<Vec<_>>();
    for text in [
        l[1..].concat(),
        [l[0], l[2], l[1]].concat(),
        [l[0], l[1], l[1], l[2]].concat(),
        l.concat().replace("see", "seen"),
        l.concat().replace(".\n", ".\r\n"),
        l.concat().replace(",a,", ",'a',"),
    ] {
        edit(&d, None, &m, text.as_bytes());
    }
    for b in [
        vec![],
        vec![0xff],
        m[..m.len() - 1].to_vec(),
        [m.clone(), vec![0]].concat(),
    ] {
        edit(&d, None, &m, &b);
    }
    harness::check(
        12,
        (0..=m.len(), proptest::collection::vec(any::<u8>(), 1..8)),
        |(i, mut patch)| {
            patch.extend_from_slice(&m[i..]);
            edit(&d, None, &m, &[&m[..i], &patch].concat());
            Ok(())
        },
    );
}
#[test]
fn answers_byte_edits() {
    let (docs, _) = tiny();
    let q = query(GOOD, "[]");
    let m = answers(&q, "yes");
    let wrong = answers(&q, "no(finite_failure)");
    for changed in [
        [vec![0xff], m[1..].to_vec()].concat(),
        wrong,
        r::answers(&"0".repeat(64), "yes"),
        m[..m.len() - 1].to_vec(),
        [m.clone(), vec![0xff]].concat(),
    ] {
        edit(&docs, Some(&q), &m, &changed);
    }
}

#[track_caller]
fn real(docs: &Files, q: Option<&[u8]>, want: &[u8]) {
    let s = Case::new(docs);
    let args = if let Some(q) = q {
        s.put("question", q);
        ASK
    } else {
        MODEL
    };
    let lib = library(docs, q, want, false);
    assert_eq!(lib, ok(want));
    let output = s.twice(&mut s.command(args), &lib);
    if q.is_none() {
        s.put("list", output.1);
        let n = want.iter().filter(|x| **x == b'\n').count();
        let check = library(docs, None, want, true);
        assert_eq!(check, meter(docs.len(), n));
        s.twice(
            s.command(CHECK)
                .env("SWIPL", s.path("absent"))
                .env("PATH", s.path("empty")),
            &check,
        );
        s.twice(&mut s.fake(CHECK, "sys.exit(23)"), &check);
        assert!(
            inventory(&s.path("log")).is_empty(),
            "standalone command ran SWI"
        );
    }
}
#[test]
fn empty_model_and_questions() {
    real(&vec![], None, b"");
    for (goal, rows, result) in [
        (GOOD, "[]", "no(finite_failure)"),
        (
            "guideline_event(actual,X,see)",
            "[answer(X,wh(what))]",
            "solutions([])",
        ),
        (
            "guideline_satisfies(exactly,2,day,geq,48,hour)",
            "[]",
            "yes",
        ),
        (
            "guideline_quotient(exactly,1,exactly,2,S,N)",
            "[answer(N,wh(what)),answer(S,wh(what))]",
            "solutions([sol([rational(1,2),exactly])])",
        ),
    ] {
        let q = query(goal, rows);
        real(&vec![], Some(&q), &answers(&q, result));
    }
}
#[test]
fn real_model_round_trip_standalone() {
    let docs = vec![
        doc("z", &[GOOD, GOOD, "guideline_event(actual,10,see)"]),
        doc(
            "a",
            &[
                "guideline_event(actual,2,see)",
                "guideline_property(actual,X,seen,pos) :- guideline_event(actual,X,see)",
            ],
        ),
    ];
    let want = format!(
        "{VERSION}guideline_event(actual,2,see).\nguideline_event(actual,10,see).\n{GOOD}.\n{}{}guideline_property(actual,2,seen,pos).\nguideline_property(actual,10,seen,pos).\nguideline_property(actual,a,seen,pos).\n",
        record("a"),
        record("z")
    );
    real(&docs, None, want.as_bytes());
    let q = query(
        "guideline_property(actual,X,seen,pos)",
        "[answer(X,wh(what))]",
    );
    real(
        &docs,
        Some(&q),
        &answers(&q, "solutions([sol([2]),sol([10]),sol([a])])"),
    );
}

fn generated(mask: u8, rev: bool) {
    use Predicate::*;
    let mut p = Program::new("cli", 0, &[atom("a"), atom("b")]);
    let edge = |a, b| literal(E, vec![a, b]);
    let (x, y) = (Term::Var(0), Term::Var(1));
    for (i, f) in [
        r::unary(P, atom("a")),
        r::unary(P, atom("b")),
        edge(atom("a"), atom("b")),
        edge(atom("b"), atom("a")),
    ]
    .into_iter()
    .enumerate()
    {
        if mask & (1 << i) != 0 {
            p.clauses.push(clause(f, vec![]));
        }
    }
    p.clauses.extend([
        clause(r::unary(Q, x.clone()), vec![r::pos(P, x.clone())]),
        clause(r::unary(P, x.clone()), vec![r::pos(Q, x.clone())]),
        clause(
            r::unary(R, x.clone()),
            vec![
                r::pos(D, x.clone()),
                Goal::Negative(vec![
                    Goal::Positive(edge(x.clone(), y.clone())),
                    r::pos(Q, y),
                ]),
            ],
        ),
    ]);
    if rev {
        p.clauses[3..].reverse();
    }
    let m = oracle::evaluate(&p);
    assert!(m.undefined.is_empty());
    let id = r::doc(&p);
    let docs = vec![r::document(&p)];
    let list = r::lines(&m.truth, &id).concat();
    real(&docs, None, list.as_bytes());
    let goals = [r::pos(R, x.clone())];
    let result = r::answer_oracle(&m.truth, &goals, std::slice::from_ref(&x), &id);
    let q = r::query(&goals, &[x], &id);
    real(&docs, Some(&q), &answers(&q, &result));
}
#[test]
fn generated_wfm_and_projection() {
    harness::check(10, (0_u8..16, any::<bool>()), |(mask, rev)| {
        generated(mask, rev);
        Ok(())
    });
}
#[test]
fn unfounded_positive_loop() {
    generated(0, false);
}

#[test]
fn relative_rows_and_quoted_paths() {
    let (docs, m) = tiny();
    let s = Case::new(&docs);
    let name = "a 'quote' \" \u{5c} 雪";
    let man = format!("{name}\nmanifest");
    let doc_path = format!("{name}.pl");
    let q_path = format!("{name}\nquestion");
    let payload = format!("{name}.proof");
    let q = query(GOOD, "[]");
    s.put(&q_path, &q);
    s.put(&doc_path, &docs[0]);
    s.put(&payload, b"\xff");
    s.put(&man, format!("{doc_path}\t{payload}\n"));
    s.put(name, &m);
    for (args, want) in [
        (vec!["model", &man], ok(&m)),
        (vec!["model", &man, &q_path], ok(answers(&q, "yes"))),
        (vec!["model-check", &man, name], meter(1, 3)),
    ] {
        s.twice(&mut s.command(&args), &want);
    }
    let script = s.script("", "sys.exit(23)");
    let name = format!("{name} swipl");
    symlink(script, s.path(&name)).unwrap();
    s.twice(
        s.command(MODEL).env("SWIPL", format!("./{name}")),
        &producer("exit(23)"),
    );
}
