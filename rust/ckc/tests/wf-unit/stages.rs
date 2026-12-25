use super::{
    EAsk, ESrc,
    checker::{Outcome, open, refused},
    contract,
    questions::{hash, propose},
    reference::{query_text, raw_document},
};

fn query_error(why: &str) -> Outcome {
    Outcome::Query(
        2,
        vec![],
        format!("ace_to_pl_error(check_load,{why}).\n").into_bytes(),
    )
}
fn custody(src: &ESrc) -> Option<Outcome> {
    contract::wf_custody(src).map(|x| Outcome::Query(x.rc, x.out, x.err))
}

#[test]
fn p2_d9_custody_bytes_are_returned_intact() {
    let mut cases = vec![
        (ESrc::Missing, query_error("unreadable")),
        (
            ESrc::Bad(3),
            query_error(
                "error(syntax_error(invalid_utf8),context(:(ace_to_pl,/(read_utf8_input,3)),byte_offset(3)))",
            ),
        ),
        (
            ESrc::Bytes(raw_document("k", &[GOOD])),
            query_error("query_file(term_count(49))"),
        ),
        (
            ESrc::Bytes([query_text(GOOD, "[]"), b" ".to_vec()].concat()),
            query_error("query_file(noncanonical)"),
        ),
    ];
    for (goal, rows, why) in [
        ("X", "[]", "goal_variable"),
        ("foreign(x)", "[]", "goal_foreign(foreign,1)"),
        (
            "guideline_schema_version(2)",
            "[]",
            "goal_foreign(guideline_schema_version,1)",
        ),
        (
            "\\+(guideline_entity(actual,X,p,countable))",
            "[answer(X,wh(what))]",
            "goal_foreign(\\+,1)",
        ),
        ("','(bad(x),worse(x))", "atom", "goal_foreign(bad,1)"),
        (GOOD, "atom", "answers_list"),
        (GOOD, "[wrong]", "answer_shape(1)"),
        (GOOD, "[answer(a,wh(who))]", "answer_var(1,nonvar)"),
        (GOOD, "[answer(X,wh(what))]", "answer_var(1,absent)"),
        (
            "guideline_event(actual,X,v)",
            "[answer(X,wh(who)),answer(X,wh(what))]",
            "answer_var(2,duplicate)",
        ),
        (
            "guideline_event(actual,X,v)",
            "[answer(X,wh(when))]",
            "answer_desc(1)",
        ),
    ] {
        cases.push((
            ESrc::Bytes(query_text(goal, rows)),
            query_error(&format!("query_file({why})")),
        ));
    }
    for (src, expected) in cases {
        assert_eq!(custody(&src), Some(expected.clone()));
        let mut warm = open(&vec![]).unwrap();
        let digest = match &src {
            ESrc::Bytes(q) => hash(q).into_bytes(),
            _ => vec![],
        };
        assert_eq!(
            warm(&vec![], &vec![], &EAsk::Answers(src, digest, vec![])),
            expected
        );
    }
}

const GOOD: &str = "guideline_event(actual,a,v)";
const SHAPE: &str = "guideline_event(actual,f(X),v) :- guideline_event(actual,X,w)";
const SAFETY: &str = "guideline_event(actual,X,v) :- guideline_event(actual,a,w)";
const G3: &str = "guideline_event(actual,actual,v)";
const BOTH: &str = "guideline_event(actual,f(X),v) :- guideline_event(actual,a,w)";

#[test]
fn p4_d9_document_and_fact_decode_indices() {
    let good = raw_document("k", &[GOOD]);
    for bad in [
        vec![],
        vec![0xff],
        b"no".to_vec(),
        query_text(GOOD, "[]"),
        good[..good.len() - 1].to_vec(),
    ] {
        let docs = vec![good.clone(), bad.clone(), vec![]];
        assert_eq!(open(&docs).err(), Some(Outcome::Document(1)));
        let mut warm = open(&vec![good.clone()]).unwrap();
        assert_eq!(
            warm(
                &vec![raw_document("p", &[GOOD]), bad, vec![]],
                &vec![],
                &EAsk::Admit(None)
            ),
            Outcome::Document(1)
        );
    }
    let mut warm = open(&vec![good]).unwrap();
    for bad in [
        vec![],
        vec![0xff],
        b"(".to_vec(),
        format!("{GOOD}.\n").into_bytes(),
        b"guideline_event(actual,A,v)".to_vec(),
        b"guideline_event(actual, a,v)".to_vec(),
        b"guideline_event(actual,'a',v)".to_vec(),
    ] {
        let facts = vec![GOOD.as_bytes().to_vec(), bad, vec![]];
        assert_eq!(warm(&vec![], &facts, &EAsk::Admit(None)), Outcome::Fact(1));
    }
}

#[test]
fn d9_load_order_and_in_clause_precedence() {
    for (bad, second, why) in [
        (SHAPE, SAFETY, "shape"),
        (SAFETY, SHAPE, "safety"),
        (BOTH, GOOD, "shape"),
    ] {
        let first = raw_document("first-doc", &[GOOD, bad, second]);
        let last = raw_document("last", &[second]);
        let docs = vec![first, last];
        // A later document's decoding fault precedes an earlier admission fault.
        assert_eq!(
            open(&[docs.clone(), vec![vec![]]].concat()).err(),
            Some(Outcome::Document(2))
        );
        let want = refused(&format!("admission({why},clause('first-doc',3))"));
        assert_eq!(open(&docs).err(), Some(want.clone()));
        let mut warm = open(&vec![]).unwrap();
        assert_eq!(warm(&docs, &vec![], &EAsk::Admit(None)), want);
    }
    let duplicated = raw_document("same", &[GOOD]);
    assert!(
        open(&vec![duplicated.clone(), duplicated]).is_ok(),
        "document uniqueness is a CLI stage"
    );
}

#[test]
fn d9_patient_first_fault_in_document_order_then_direct() {
    for (first, second) in [(G3, SHAPE), (G3, SAFETY), (SHAPE, SAFETY), (SAFETY, SHAPE)] {
        let mut warm = open(&vec![]).unwrap();
        let patient = vec![
            raw_document("p", &[GOOD, first, second]),
            raw_document("q", &[second]),
        ];
        let want = match first {
            G3 => refused("namespace_collision(clause(p,3))"),
            SHAPE => refused("admission(shape,clause(p,3))"),
            _ => refused("admission(safety,clause(p,3))"),
        };
        assert_eq!(
            warm(&patient, &vec![b"atom".to_vec()], &EAsk::Admit(None)),
            want
        );
    }
    let mut warm = open(&vec![]).unwrap();
    for (first, second, why) in [
        (G3, "atom", "namespace_collision(clause('',0))"),
        ("atom", G3, "admission(shape,clause('',0))"),
    ] {
        assert_eq!(
            warm(
                &vec![],
                &vec![first.as_bytes().to_vec(), second.as_bytes().to_vec()],
                &EAsk::Admit(None)
            ),
            refused(why)
        );
    }
}

#[test]
fn d9_and_admit_each_reachable_call_stage_pair() {
    // All subsets, including each isolated fault and all pairs. The question's
    // absent answer variable and the unbound comparison input coexist.
    for (admission, expected) in [
        (BOTH, "admission(shape,clause(p,2))"),
        (SAFETY, "admission(safety,clause(p,2))"),
        (G3, "namespace_collision(clause(p,2))"),
    ] {
        let mut warm = open(&vec![]).unwrap();
        for mask in 0u8..64 {
            let fault = |i| mask & (1u8 << i) != 0u8;
            let goal = if fault(4) {
                "guideline_satisfies(exactly,X,geq,0)"
            } else {
                "guideline_satisfies(exactly,1,geq,0)"
            };
            let q = query_text(
                goal,
                if fault(0) {
                    "[answer(Y,wh(what))]"
                } else {
                    "[]"
                },
            );
            let mut patients = vec![];
            if fault(3) {
                patients.push(raw_document("p", &[admission]));
            }
            let invalid_doc = patients.len();
            if fault(1) {
                patients.push(vec![]);
            }
            let facts = if fault(2) { vec![vec![]] } else { vec![] };
            let early = if fault(0) {
                Some(query_error("query_file(answer_var(1,absent))"))
            } else if fault(1) {
                Some(Outcome::Document(invalid_doc))
            } else if fault(2) {
                Some(Outcome::Fact(0))
            } else if fault(3) {
                Some(refused(expected))
            } else {
                None
            };
            let before = early
                .clone()
                .or_else(|| fault(4).then(|| refused("question(goal(1))")));
            let answer = propose(
                q.clone(),
                if fault(5) {
                    "no(finite_failure)"
                } else {
                    "yes"
                },
            );
            let want = before.clone().unwrap_or_else(|| {
                if fault(5) {
                    refused("answers(line(2))")
                } else {
                    Outcome::Verified(0)
                }
            });
            assert_eq!(warm(&patients, &facts, &answer), want, "Answers {mask:b}");
            assert_eq!(
                warm(&patients, &facts, &EAsk::Admit(Some(ESrc::Bytes(q)))),
                before.unwrap_or(Outcome::Admitted),
                "Admit(query) {mask:b}"
            );
            if !fault(0) && !fault(4) {
                let model = EAsk::Model(if fault(5) { vec![0xff] } else { vec![] });
                let want = early.clone().unwrap_or_else(|| {
                    if fault(5) {
                        refused("model(line(1))")
                    } else {
                        Outcome::Verified(0)
                    }
                });
                assert_eq!(warm(&patients, &facts, &model), want, "Model {mask:b}");
                assert_eq!(
                    warm(&patients, &facts, &EAsk::Admit(None)),
                    early.unwrap_or(Outcome::Admitted),
                    "Admit {mask:b}"
                );
            }
        }
    }
}

#[test]
fn p2_first_unbound_input_not_the_projection_row() {
    for (goal, rows, n) in [
        (
            "guideline_product(exactly,X,exactly,1,exactly,Y)",
            "[answer(X,wh(what)),answer(Y,wh(what))]",
            1,
        ),
        (
            "guideline_satisfies(exactly,X,geq,0)",
            "[answer(X,wh(what))]",
            1,
        ),
        (
            "','(guideline_entity(actual,X,p,countable),guideline_product(exactly,Y,exactly,1,exactly,Z))",
            "[answer(Z,wh(what)),answer(Y,wh(what))]",
            2,
        ),
        (
            "','(','(guideline_unit(actual,u,X),guideline_satisfies(exactly,X,geq,0)),','(guideline_satisfies(exactly,1,Y,geq,0,day),guideline_satisfies(exactly,Z,leq,0)))",
            "[]",
            3,
        ),
    ] {
        let q = query_text(goal, rows);
        let want = refused(&format!("question(goal({n}))"));
        let mut warm = open(&vec![]).unwrap();
        assert_eq!(custody(&ESrc::Bytes(q.clone())), None);
        assert_eq!(warm(&vec![], &vec![], &propose(q.clone(), "yes")), want);
        assert_eq!(
            warm(&vec![], &vec![], &EAsk::Admit(Some(ESrc::Bytes(q)))),
            want
        );
    }
}
