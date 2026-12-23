// TA-T0's unbounded families. Infinitude is the induction below, never a
// timeout or an unfinished attempt to close an envelope.
use crate::{
    harness, mask,
    model::{BuiltinKind, atom, number},
    numbers::{self, Rational},
    support::*,
    witness::{
        self,
        Kind::{Admit, Negative},
        verify,
    },
};
use proptest::prelude::*;

fn pump(rule: &str, seeds: [&str; 2]) -> Result<(), String> {
    // Both positive schema inputs are missing, both can be patient facts.
    // For these two singleton carriers the patient powerset has four members.
    // 0 is the fixed guard, 1 the initial input, i+1 its ith successor.
    // The arithmetic/constructor inductions below show the projected nodes
    // are distinct. The prefix checks liveness, not termination.
    let chain = (2..=9)
        .map(|head| mask::Rule {
            head,
            positive: 1 | mask::bit(head - 1),
            negative: vec![],
        })
        .collect::<Vec<_>>();
    for bits in 0..4 {
        let mut program = chain.clone();
        program.extend(mask::facts(bits, 2));
        let expected = if bits == 3 { mask::bit(10) - 1 } else { bits };
        assert_eq!(mask::envelope(&program), expected);
        assert_eq!(mask::wfm(&program), (expected, expected));
    }
    let k = vec![raw("pump", rule)];
    let seeded = vec![raw("pump", &format!("{}\n{}\n{rule}", seeds[0], seeds[1]))];
    witness::growing(&k, &seeded)
}

fn arithmetic(divide: bool, factor: u8) -> Result<(), String> {
    assert!((2..=7).contains(&factor));
    let op = if divide {
        BuiltinKind::Quotient
    } else {
        BuiltinKind::Product
    };
    // E supplies exactly 1. After i rounds the count is exactly f^i or 1/f^i;
    // the same two premises hold again and the magnitude changes strictly.
    let mut x = Rational::new(1, 1);
    for i in 1..=12 {
        let (cmp, next) = numbers::arithmetic(
            op,
            &[
                atom("exactly"),
                crate::model::Term::Number(x),
                atom("exactly"),
                number(factor.into()),
            ],
        )
        .unwrap();
        assert_eq!(cmp, "exactly");
        let n = i128::from(factor).pow(i);
        assert_eq!(
            next,
            if divide {
                Rational::new(1, n)
            } else {
                Rational::new(n, 1)
            }
        );
        x = next;
    }
    pump(
        &format!(
            "guideline_cardinality(actual,measure,na,exactly,A) :- guideline_entity(actual,measure,unit,countable), guideline_cardinality(actual,measure,na,exactly,B), {}(exactly,B,exactly,{factor},exactly,A).",
            op.name()
        ),
        [
            "guideline_entity(actual,measure,unit,countable).",
            "guideline_cardinality(actual,measure,na,exactly,1).",
        ],
    )
}
fn identities(arity: usize) -> Result<(), String> {
    assert!((1..=7).contains(&arity));
    // E supplies a scalar of depth 0. Every application wraps the whole input
    // at least once, so depth is i after i rounds and constructor count grows.
    let mut size = 0;
    for _ in 0..8 {
        let next = 1 + arity * size;
        assert!(next > size);
        size = next;
    }
    let deps = vec!["A"; arity].join(",");
    pump(
        &format!(
            "guideline_entity(actual,'$guideline_id'(product,pump,2,ref(1),[{deps}]),patient,countable) :- guideline_property(actual,switch,enabled,pos), guideline_entity(actual,A,patient,countable)."
        ),
        [
            "guideline_property(actual,switch,enabled,pos).",
            "guideline_entity(actual,subject,patient,countable).",
        ],
    )
}

#[test]
fn generated_number_growth() {
    harness::check(24, (any::<bool>(), 2u8..8), |(divide, factor)| {
        prop_assert_eq!(arithmetic(divide, factor), Ok(()));
        Ok(())
    });
}
#[test]
fn generated_identity_growth() {
    harness::check(16, 1usize..8, |n| {
        prop_assert_eq!(identities(n), Ok(()));
        Ok(())
    });
}
#[test]
fn product_by_two() {
    arithmetic(false, 2).unwrap();
}
#[test]
fn quotient_by_two() {
    arithmetic(true, 2).unwrap();
}
#[test]
fn unary_constructor() {
    identities(1).unwrap();
}

fn activation(depth: usize) {
    let mut rules = vec![];
    for i in 1..=depth {
        rules.push(mask::Rule {
            head: i,
            positive: mask::bit(i - 1),
            negative: vec![],
        });
    }
    rules.push(mask::Rule {
        head: depth + 1,
        positive: mask::bit(depth),
        negative: vec![vec![mask::bit(depth + 1)]],
    });
    let n = depth + 2;
    assert!(!mask::negative_cycle(&rules, n));
    rules.extend(mask::facts(1, n));
    assert!(mask::negative_cycle(&rules, n));
    assert_eq!(
        mask::wfm(&rules),
        (mask::bit(depth + 1) - 1, mask::bit(n) - 1)
    );
}

#[test]
fn comparison_activation() {
    activation(1);
    let doc = raw(
        "threshold",
        r"guideline_property(actual,subject,eligible,pos) :- guideline_cardinality(actual,measure,na,exactly,A), guideline_satisfies(exactly,A,geq,2).
guideline_property(actual,subject,cycle,pos) :- guideline_property(actual,subject,eligible,pos), \+ guideline_property(actual,subject,cycle,pos).",
    );
    verify(&vec![doc], Negative).unwrap();
}

// The TA suite extracted a nested Deps slot, or copied N into I. Grade the
// old clauses themselves first, then move the binding to a legal slot.
#[test]
fn binder_shapes_and_analogues() {
    let mut cases = Census::default();
    for nested in [false, true] {
        for depth in 1..=if nested { 5 } else { 4 } {
            activation(depth);
            let mut body = String::new();
            for i in 1..=depth {
                let prev = i - 1;
                body.push_str(&if nested {
                    format!("guideline_entity(actual,'$guideline_id'(product,bind,{i},ref(1),[X]),n{i},countable) :- guideline_entity(actual,X,n{prev},countable).\n")
                } else {
                    format!("guideline_cardinality(actual,m{i},na,exactly,X) :- guideline_cardinality(actual,m{prev},na,exactly,Y), guideline_product(exactly,Y,exactly,2,exactly,X).\n")
                });
            }
            let positive = if nested {
                format!(
                    "guideline_entity(actual,'$guideline_id'(product,bind,{depth},ref(1),[X]),n{depth},countable)"
                )
            } else {
                format!("guideline_cardinality(actual,m{depth},na,exactly,X)")
            };
            let seen = "guideline_property(actual,X,seen,pos)";
            let old = format!(r"{body}{seen} :- {positive}, \+ {seen}.");
            let valid = if nested {
                old.replace(
                    &positive,
                    &format!("guideline_entity(actual,X,n{depth},countable)"),
                )
            } else {
                old.replace(seen, "guideline_unit(actual,subject,X)")
            };
            let seed = if nested {
                "guideline_entity(actual,subject,n0,countable).\n"
            } else {
                "guideline_cardinality(actual,m0,na,exactly,1).\n"
            };
            for prefix in ["", seed] {
                let original = vec![raw("bind", &format!("{prefix}{old}"))];
                let ordinal = 2 + depth + usize::from(!prefix.is_empty());
                let want = proof(&format!("admission(shape,clause(bind,{ordinal}))"));
                cases.add(
                    format!("shape nested={nested} depth={depth}"),
                    both(&original, &[want]),
                );
                let analogue = vec![raw("bind", &format!("{prefix}{valid}"))];
                cases.add(
                    format!("cycle nested={nested} depth={depth}"),
                    verify(&analogue, Negative),
                );
            }
        }
    }
    assert_eq!(cases.count, 36);
    cases.done();
}

#[test]
fn typed_activation_requires_patient() {
    let mut results = Census::default();
    for depth in 1..=4 {
        activation(depth);
        let mut identity = String::new();
        let mut arithmetic = String::new();
        for i in 1..=depth {
            let prev = i - 1;
            // Every derived input has a rigid context. A patient can seed only
            // layer zero, e.g. an empty-Deps patient id and a positive count.
            let ctx = if i == 1 { "actual" } else { "rigid" };
            identity.push_str(&format!("guideline_entity(rigid,'$guideline_id'(product,chain,{i},ref(1),[X]),n{i},countable) :- guideline_entity({ctx},X,n{prev},countable).\n"));
            arithmetic.push_str(&format!("guideline_cardinality(rigid,m,u{i},exactly,X) :- guideline_cardinality({ctx},m,u{prev},exactly,Y), guideline_product(exactly,Y,exactly,2,exactly,X).\n"));
        }
        identity.push_str(&format!(r"guideline_property(rigid,X,seen,pos) :- guideline_entity(rigid,X,n{depth},countable), \+ guideline_property(rigid,X,seen,pos)."));
        arithmetic.push_str(&format!(r"guideline_unit(rigid,m,X) :- guideline_cardinality(rigid,m,u{depth},exactly,X), \+ guideline_unit(rigid,m,X)."));
        for text in [identity, arithmetic] {
            let input = text.replace("rigid", "'$guideline_id'(context,chain,1,box(1),[])");
            let docs = vec![raw("chain", &input)];
            results.add(depth, verify(&docs, Negative));
        }
    }
    results.done();
}

#[test]
fn rigid_namespace_missing() {
    let doc = raw(
        "rigid",
        r"guideline_property(actual,subject,cycle,pos) :- guideline_entity(actual,'$guideline_id'(product,rigid,1,ref(1),[]),seed,countable), \+ guideline_property(actual,subject,cycle,pos).",
    );
    verify(&vec![doc], Admit).unwrap();
}
