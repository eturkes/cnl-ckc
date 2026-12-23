use super::{
    EAsk, ESrc,
    checker::{Outcome, open, refused},
    harness,
    model::{BuiltinKind, Goal, Predicate, Program, Term, atom, clause, number},
    numbers, oracle,
    reference::{self as r, pos, query_text, raw_document, unary},
};
use proptest::prelude::*;
use sha2::{Digest, Sha256};

pub fn hash(q: &[u8]) -> String {
    Sha256::digest(q)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
pub fn propose(q: Vec<u8>, result: &str) -> EAsk {
    let qsha = hash(&q);
    EAsk::Answers(
        ESrc::Bytes(q),
        qsha.as_bytes().to_vec(),
        r::answers(&qsha, result),
    )
}

#[test]
fn p2_empty_model_yes_no_empty_and_computed_answers() {
    let mut warm = open(&vec![]).unwrap();
    for (goal, rows, result) in [
        (
            "guideline_satisfies(exactly,2,day,geq,48,hour)",
            "[]",
            "yes",
        ),
        ("guideline_unit(actual,u,X)", "[]", "no(finite_failure)"),
        (
            "guideline_unit(actual,u,X)",
            "[answer(X,wh(what))]",
            "solutions([])",
        ),
        (
            "guideline_quotient(exactly,1,exactly,2,S,N)",
            "[answer(N,wh(what)),answer(S,wh(what))]",
            "solutions([sol([rational(1,2),exactly])])",
        ),
        (
            "guideline_product(exactly,3,exactly,2,S,S)",
            "[answer(S,wh(what))]",
            "solutions([])",
        ),
    ] {
        let q = query_text(goal, rows);
        assert_eq!(
            warm(&vec![], &vec![], &propose(q.clone(), result)),
            Outcome::Verified(0)
        );
        assert_eq!(
            warm(&vec![], &vec![], &propose(q, "indeterminate(limit)")),
            refused("answers(line(2))")
        );
    }
}

#[test]
fn p2_projection_order_dedup_and_standard_sort() {
    let docs = vec![raw_document(
        "k",
        &[
            "guideline_preference(actual,e,z,2)",
            "guideline_preference(actual,e,a,10)",
            "guideline_preference(actual,e,b,-1)",
            "guideline_preference(actual,e,a,10)",
            "guideline_preference(actual,e,h,2)",
            "guideline_preference(actual,e,h,word)",
            "guideline_preference(actual,e,u,rational(-1,2))",
        ],
    )];
    let mut warm = open(&docs).unwrap();
    let goal = "guideline_preference(actual,e,X,Y)";
    let q = query_text(goal, "[answer(Y,wh(what)),answer(X,wh(what))]");
    let result = "solutions([sol([-1,b]),sol([2,h]),sol([2,z]),sol([10,a]),sol([word,h]),sol([rational(-1,2),u])])";
    assert_eq!(
        warm(&vec![], &vec![], &propose(q.clone(), result)),
        Outcome::Verified(8)
    );
    let qsha = hash(&q);
    let good = r::answers(&qsha, result);
    r::canonical(&good);
    for (line, bytes) in [
        (
            2,
            r::answers(
                &qsha,
                &result.replace("sol([2,h]),sol([2,z])", "sol([2,z]),sol([2,h])"),
            ),
        ),
        (
            2,
            r::answers(
                &qsha,
                &result.replace("sol([2,h])", "sol([2,h]),sol([2,h])"),
            ),
        ),
        (2, r::answers(&"0".repeat(64), result)),
        (2, r::answers(&qsha, "solutions([])")),
        (2, good[..good.len() - 1].to_vec()),
        (
            2,
            String::from_utf8(good.clone())
                .unwrap()
                .replace("v1,q,", "v1,r,")
                .into_bytes(),
        ),
        (1, [vec![0xff], good[1..].to_vec()].concat()),
        (
            1,
            String::from_utf8(good.clone())
                .unwrap()
                .replace("% q ", "% r ")
                .into_bytes(),
        ),
        (3, [good.clone(), vec![0xff]].concat()),
    ] {
        let a = EAsk::Answers(ESrc::Bytes(q.clone()), qsha.as_bytes().to_vec(), bytes);
        assert_eq!(
            warm(&vec![], &vec![], &a),
            refused(&format!("answers(line({line}))"))
        );
    }
    let q = query_text(goal, "[answer(Y,wh(what))]");
    assert_eq!(
        warm(
            &vec![],
            &vec![],
            &propose(
                q,
                "solutions([sol([-1]),sol([2]),sol([10]),sol([word]),sol([rational(-1,2)])])"
            )
        ),
        Outcome::Verified(8)
    );
}

#[test]
fn p2_generated_bound_inputs_chained_outputs_comparison() {
    harness::check(
        48,
        (-32_i16..33, 1_i16..9, -4_i16..5, -16_i16..17),
        |(n, d, divisor, bound)| {
            let n = i128::from(n);
            let mut p = Program::new("question", 0, &[atom("a"), atom("b")]);
            p.clauses.extend([
                clause(unary(Predicate::P, number(n)), vec![]),
                clause(unary(Predicate::P, number(n + 1)), vec![]),
                clause(unary(Predicate::P, number(n)), vec![]),
            ]);
            let goals = vec![
                pos(Predicate::P, Term::Var(0)),
                Goal::Builtin(
                    BuiltinKind::Product,
                    vec![
                        atom("exactly"),
                        Term::Var(0),
                        atom("exactly"),
                        Term::Number(numbers::Rational::new(1, i128::from(d))),
                        Term::Var(4),
                        Term::Var(5),
                    ],
                ),
                Goal::Builtin(
                    BuiltinKind::Quotient,
                    vec![
                        Term::Var(4),
                        Term::Var(5),
                        atom("exactly"),
                        number(i128::from(divisor)),
                        Term::Var(2),
                        Term::Var(3),
                    ],
                ),
                Goal::Builtin(
                    BuiltinKind::Satisfies4,
                    vec![
                        Term::Var(2),
                        Term::Var(3),
                        atom("greater"),
                        number(i128::from(bound)),
                    ],
                ),
            ];
            let projection = vec![Term::Var(3), Term::Var(0), Term::Var(2)];
            let doc = r::doc(&p);
            let m = oracle::evaluate(&p).truth;
            let result = r::answer_oracle(&m, &goals, &projection, &doc);
            let q = r::query(&goals, &projection, &doc);
            let mut warm = open(&vec![r::document(&p)]).unwrap();
            prop_assert_eq!(
                warm(&vec![], &vec![], &propose(q, &result)),
                Outcome::Verified(m.len())
            );
            Ok(())
        },
    );
}
