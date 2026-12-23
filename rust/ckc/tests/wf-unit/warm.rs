use super::{
    EAsk,
    checker::{Files, Outcome, open, refused},
    harness,
    questions::propose,
    reference::{query_text, raw_document},
};
use proptest::prelude::*;

const RULE: &str =
    "guideline_exclusion(eligible) :- guideline_exclusion(base), \\+ guideline_exclusion(blocked)";
const BASE: &str = "guideline_exclusion(base)";
const BLOCKED: &str = "guideline_exclusion(blocked)";
const ELIGIBLE: &str = "guideline_exclusion(eligible)";

fn kb() -> Files {
    vec![raw_document("k", &[BASE, RULE])]
}
fn one(f: &str) -> Files {
    vec![f.as_bytes().to_vec()]
}

// For these tiny models only: arity 1 exclusions precede the version, then
// arity 3 events, then arity 4 documents. Labels have no quoting or numbers.
fn model(labels: &[&str], events: &[&str], docs: &[&str]) -> (EAsk, Outcome) {
    let mut labels = labels.to_vec();
    labels.sort_unstable();
    labels.dedup();
    let mut lines = labels
        .iter()
        .map(|x| format!("guideline_exclusion({x}).\n"))
        .collect::<String>();
    lines.push_str("guideline_schema_version(2).\n");
    for e in events {
        lines.push_str(&format!("{e}.\n"));
    }
    for d in docs {
        lines.push_str(&format!(
            "guideline_document({d},ace_sha256('{}'),ulex(none),vocabulary(none)).\n",
            "0".repeat(64)
        ));
    }
    (
        EAsk::Model(lines.into_bytes()),
        Outcome::Verified(1 + labels.len() + events.len() + docs.len()),
    )
}

#[test]
fn p3a_split_before_or_after_the_same_patient_documents() {
    harness::check(64, proptest::collection::vec(0u8..3, 0..6), |suffix| {
        let mut labels = vec!["base"];
        let mut names = vec!["k".to_owned()];
        let mut patients = vec![];
        for (i, choice) in suffix.into_iter().enumerate() {
            let name = format!("p{i}");
            let (label, fact) = match choice {
                0 => ("blocked", BLOCKED),
                1 => ("eligible", ELIGIBLE),
                _ => ("base", BASE),
            };
            labels.push(label);
            patients.push(raw_document(&name, &[fact]));
            names.push(name);
        }
        if !labels.contains(&"blocked") {
            labels.push("eligible");
        }
        let (exact, want) = model(
            &labels,
            &[],
            &names.iter().map(String::as_str).collect::<Vec<_>>(),
        );
        let mut split = open(&kb()).unwrap();
        let mut joint = open(&[kb(), patients.clone()].concat()).unwrap();
        let q = query_text(ELIGIBLE, "[]");
        let yes = labels.contains(&"eligible");
        for (ask, want) in [
            (EAsk::Admit(None), Outcome::Admitted),
            (
                propose(q.clone(), if yes { "yes" } else { "no(finite_failure)" }),
                want.clone(),
            ),
            (
                propose(q, if yes { "no(finite_failure)" } else { "yes" }),
                refused("answers(line(2))"),
            ),
            (EAsk::Model(vec![]), refused("model(line(1))")),
            (exact, want),
        ] {
            let left = split(&patients, &vec![], &ask);
            let right = joint(&vec![], &vec![], &ask);
            prop_assert_eq!(&left, &right);
            prop_assert_eq!(left, want);
        }
        Ok(())
    });
}

#[test]
fn p3b_other_patients_failures_and_replay_match_fresh_handles() {
    harness::check(48, proptest::collection::vec(0u8..10, 0..18), |middle| {
        let mut warm = open(&kb()).unwrap();
        for step in [0, 1, 0, 2, 3, 4, 5, 6, 7, 8, 9]
            .into_iter()
            .chain(middle)
            .chain([1, 0])
        {
            let (normal, ok) = model(&["base", "eligible"], &[], &["k"]);
            let (blocked, blocked_ok) = model(&["base", "blocked"], &[], &["k"]);
            let (p, f, ask, want) = match step {
                0 => (vec![], vec![], normal, ok),
                1 => (vec![], one(BLOCKED), blocked, blocked_ok),
                2 => (vec![], one(BLOCKED), normal, refused("model(line(2))")),
                3 => (vec![], one("("), blocked, Outcome::Fact(0)),
                4 => (vec![vec![]], one(BLOCKED), normal, Outcome::Document(0)),
                5 => (
                    vec![],
                    one("guideline_exclusion(k)"),
                    normal,
                    refused("namespace_collision(clause('',0))"),
                ),
                6 => (
                    vec![],
                    one(BLOCKED),
                    propose(query_text(ELIGIBLE, "[]"), "no(finite_failure)"),
                    blocked_ok,
                ),
                7 => (
                    vec![],
                    vec![],
                    propose(query_text(ELIGIBLE, "[]"), "yes"),
                    ok,
                ),
                8 => (vec![], one(BASE), normal, ok),
                _ => (vec![], one(BLOCKED), EAsk::Admit(None), Outcome::Admitted),
            };
            let fresh = open(&kb()).unwrap()(&p, &f, &ask);
            let got = warm(&p, &f, &ask);
            prop_assert_eq!(&got, &fresh, "step {}", step);
            prop_assert_eq!(got, want, "step {}", step);
        }
        Ok(())
    });
}

#[test]
fn p3c_unit_builtin_naf_joins_and_recursive_support_pins() {
    let check = |clauses: &[&str], facts: &[&str], expected: &[&str], events: &[&str]| {
        let docs = vec![raw_document("k", clauses)];
        let mut warm = open(&docs).unwrap();
        let facts = facts
            .iter()
            .map(|f| f.as_bytes().to_vec())
            .collect::<Files>();
        let (list, want) = model(expected, events, &["k"]);
        assert_eq!(warm(&vec![], &facts, &list), want, "{clauses:?}, {facts:?}");
    };
    check(&[BASE], &[], &["base"], &[]);
    check(&[BASE], &[BASE], &["base"], &[]);
    check(&[BASE, RULE], &[ELIGIBLE], &["base", "eligible"], &[]);
    check(
        &[
            "guideline_exclusion(a) :- guideline_product(exactly,2,exactly,3,exactly,6)",
            "guideline_exclusion(b) :- guideline_satisfies(exactly,1,greater,3)",
            "guideline_exclusion(c) :- \\+ guideline_exclusion(b)",
            "guideline_exclusion(d) :- \\+ guideline_exclusion(c)",
            "guideline_exclusion(e) :- \\+ guideline_exclusion(d)",
            "guideline_exclusion(f) :- \\+ guideline_quotient(exactly,1,exactly,2,S,N)",
        ],
        &[],
        &["a", "c", "e"],
        &[],
    );
    check(
        &[
            BASE,
            "guideline_exclusion(p) :- guideline_exclusion(base), guideline_exclusion(q)",
        ],
        &["guideline_exclusion(q)"],
        &["base", "p", "q"],
        &[],
    );
    for (first, second) in [("q", "r"), ("r", "q")] {
        let p = format!(
            "guideline_exclusion(p) :- guideline_exclusion({first}), guideline_exclusion({second})"
        );
        let r = "guideline_exclusion(r) :- guideline_exclusion(q)";
        for clauses in [[&*p, r], [r, &*p]] {
            check(&clauses, &["guideline_exclusion(q)"], &["p", "q", "r"], &[]);
        }
    }
    let witness = [
        "guideline_event(actual,a,p)",
        "guideline_exclusion(clear) :- \\+ (guideline_event(actual,X,p), guideline_event(actual,X,q))",
    ];
    check(
        &witness,
        &["guideline_event(actual,a,q)"],
        &[],
        &[witness[0], "guideline_event(actual,a,q)"],
    );
    check(
        &witness,
        &["guideline_event(actual,b,q)"],
        &["clear"],
        &[witness[0], "guideline_event(actual,b,q)"],
    );
    check(
        &[
            "guideline_exclusion(p) :- guideline_exclusion(p)",
            "guideline_exclusion(p) :- guideline_exclusion(q)",
            "guideline_exclusion(dead) :- guideline_exclusion(dead)",
        ],
        &["guideline_exclusion(q)"],
        &["p", "q"],
        &[],
    );
}
