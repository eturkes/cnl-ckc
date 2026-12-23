use crate::{
    support::*,
    witness::{
        self,
        Kind::{Admit, Growth, Negative},
        verify,
    },
};
use std::fs;

macro_rules! plant_case {
    ($test:ident, $name:literal, $verdict:ident) => {
        #[test]
        fn $test() {
            verify(&vec![plant($name)], $verdict).unwrap();
        }
    };
}
plant_case!(l1, "L1", Negative);
plant_case!(l2, "L2", Negative);
plant_case!(l3, "L3", Negative);
plant_case!(l4, "L4", Negative);
plant_case!(l5, "L5", Negative);
plant_case!(c37, "C37", Negative);
plant_case!(g2, "G2", Growth);
plant_case!(p3, "P3", Admit);
plant_case!(p4, "P4", Admit);
plant_case!(p5, "P5", Admit);
plant_case!(p6, "P6", Admit);

#[test]
fn g1_load() {
    let docs = vec![plant("G1")];
    let want = proof("growth_cycle([step(clause(g1,2),item(0),[A])])");
    assert_eq!(witness::allowed(&docs), std::slice::from_ref(&want));
    check(&[want], &library(&docs)).unwrap();
}

#[test]
fn c35_c36_shape_and_valid_neighbours() {
    let mut cases = Census::default();
    for name in ["C35", "C36"] {
        let id = name.to_ascii_lowercase();
        let original = vec![plant(name)];
        let shape = proof(&format!("admission(shape,clause({id},3))"));
        cases.add(name, both(&original, &[shape]));
        // Move the dependency onto the quantity's *individual* slot; the
        // second constructor can now produce precisely the same identity.
        let body = fs::read_to_string(root().join(format!("tests/wf-gate/{name}.pl.in"))).unwrap();
        let fix = body.replace("[X]", if name == "C35" { "[A]" } else { "[Q]" });
        assert_ne!(fix, body);
        cases.add(
            id,
            verify(&vec![raw(&name.to_ascii_lowercase(), &fix)], Negative),
        );
    }
    cases.done();
}

#[test]
fn l5_split_pair() {
    let (a, b) = (plant("L5-A"), plant("L5-B"));
    for one in [&a, &b] {
        verify(&vec![one.clone()], Admit).unwrap();
    }
    let mut cases = Census::default();
    for docs in [vec![a.clone(), b.clone()], vec![b, a]] {
        cases.add("joint scope cycle", verify(&docs, Negative));
    }
    cases.done();
}

#[test]
fn consultant_pairs() {
    let mut cases = Census::default();
    for live in [false, true] {
        let expected = if live { Negative } else { Admit };
        let c17 = raw(
            "c17",
            &format!(
                r"guideline_entity(actual,'$guideline_id'(product,c17,1,ref(1),[]),alpha,countable).
guideline_exclusion(c17) :- guideline_entity(actual,'$guideline_id'(product,c17,1,ref(1),[]),beta,countable), \+ guideline_exclusion(c17).
{}",
                if live {
                    "guideline_entity(actual,'$guideline_id'(product,c17,1,ref(1),[]),beta,countable)."
                } else {
                    ""
                }
            ),
        );
        let slot = if live { 1 } else { 2 };
        let c18 = raw(
            "c18",
            &format!(
                r"guideline_entity(actual,'$guideline_id'(product,c18,1,ref({slot}),[]),q,countable).
guideline_property(actual,'$guideline_id'(product,c18,1,ref(1),[]),p,pos) :- guideline_entity(actual,'$guideline_id'(product,c18,1,ref(1),[]),q,countable), \+ guideline_property(actual,'$guideline_id'(product,c18,1,ref(1),[]),p,pos)."
            ),
        );
        cases.add(format!("C17 live={live}"), verify(&vec![c17], expected));
        cases.add(format!("C18 live={live}"), verify(&vec![c18], expected));
    }
    cases.done();
}

#[test]
fn p5e_per_goal_patient() {
    let entity = "guideline_entity(actual,actual,p,countable).";
    let rule = r"guideline_exclusion(k) :- guideline_entity(actual,X,p,countable), guideline_event(X,y,z), \+ guideline_exclusion(k).";
    let mut cases = Census::default();
    for (name, program, want) in [
        ("C-only X", format!("{entity}\n{rule}"), Negative),
        (
            "actual cannot be a patient individual",
            format!("{entity}\n{}", rule.replace(",y,z)", ",actual,z)")),
            Admit,
        ),
        (
            "same-goal X also at I",
            format!("{entity}\n{}", rule.replace("X,y,z)", "X,X,z)")),
            Negative,
        ),
        (
            "can supply both goals without the KB fact",
            rule.to_string(),
            Negative,
        ),
        (
            "remove the event",
            format!("{entity}\n{}", rule.replace("guideline_event(X,y,z), ", "")),
            Negative,
        ),
    ] {
        cases.add(name, verify(&vec![raw("per-goal", &program)], want));
    }
    cases.done();
}

#[test]
fn scoped_modal_conditions() {
    let mut cases = Census::default();
    for op in ["should", "must", "may"] {
        let doc = raw(
            "scope",
            &format!(
                r"guideline_exclusion(scope) :- guideline_event(actual,X,deny).
guideline_property(actual,P,recommendation,pos) :- guideline_entity(actual,P,patient,countable), guideline_operator(actual,C,{op}), guideline_arg(C,E,1,P), \+ guideline_exclusion(scope)."
            ),
        );
        cases.add(op, verify(&vec![doc], Admit));
    }
    cases.done();
}

#[test]
fn classical_positive_recursion() {
    let doc = raw(
        "classical",
        r"guideline_entity(actual,subject,patient,countable).
guideline_operator(actual,outer,-) :- guideline_entity(actual,subject,patient,countable), guideline_operator(outer,inner,should).
guideline_operator(outer,inner,should) :- guideline_entity(actual,subject,patient,countable), guideline_operator(actual,outer,-).",
    );
    verify(&vec![doc], Admit).unwrap();
}

#[test]
fn clinical_unions() {
    let pain = raw(
        "pain-guideline",
        r"guideline_property(actual,A,pain_recommendation,pos) :- guideline_entity(actual,A,patient,countable), guideline_property(actual,A,opioid,pos).",
    );
    let safety = raw(
        "safety-guideline",
        r"guideline_property(actual,A,safety_recommendation,pos) :- guideline_entity(actual,A,patient,countable), guideline_property(actual,A,opioid,pos).
guideline_property(actual,A,monitoring,pos) :- guideline_entity(actual,A,patient,countable), guideline_property(actual,A,pain_recommendation,pos), guideline_property(actual,A,safety_recommendation,pos).",
    );
    let patient = raw(
        "clinical-patient",
        r"guideline_entity(actual,subject,patient,countable).
guideline_property(actual,subject,opioid,pos).",
    );
    for (a, b) in [(plant("P5-A"), plant("P5-B")), (pain, safety)] {
        for mut docs in [vec![a.clone(), b.clone()], vec![b, a]] {
            verify(&docs, Admit).unwrap();
            docs.push(patient.clone());
            verify(&docs, Admit).unwrap();
        }
    }
}

#[test]
fn corpus_and_consumer_worlds() {
    let mut paths = fs::read_dir(root().join("guidelines/cdc-2022-opioid/pl"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "pl"))
        .collect::<Vec<_>>();
    paths.sort();
    assert!(!paths.is_empty(), "no CDC documents");
    let mut docs = paths
        .iter()
        .map(|p| fs::read(p).unwrap())
        .collect::<Vec<_>>();
    for name in ["", "adult", "minor", "cancer", "world"] {
        if !name.is_empty() {
            let world = if name == "world" {
                fs::read(
                    root()
                        .join("tests/queries/green/dose-arithmetic/tree/guidelines/fx/pl/world.pl"),
                )
                .unwrap()
            } else {
                // Only the recipe banner differs from a canonical document (suite A).
                let s = fs::read_to_string(root().join(format!("tests/consumer/{name}.pl.in")))
                    .unwrap();
                let body = &s[s.find(":- multifile(").unwrap()..];
                format!("% {name}.pl compiled from ACE by ace_to_pl; regenerate via ckc compile; do not edit.\n{body}").into_bytes()
            };
            crate::reference::canonical(&world);
            docs.push(world);
        }
        check(&[Row::Green], &library(&docs)).unwrap();
        check(&[Row::Green], &Manifest::new(&docs).cli(&docs, false)).unwrap();
        docs.truncate(paths.len());
    }
}

#[test]
fn p5e_forced_context() {
    // In P5(e) a patient can also supply both goals with the same non-actual X.
    // A rigid event here forces X=actual before a patient-only C read.
    let source = r"guideline_arg(actual,'$guideline_id'(product,rigid,1,ref(1),[]),1,actual).
guideline_exclusion(k) :- guideline_arg(actual,'$guideline_id'(product,rigid,1,ref(1),[]),1,X), guideline_event(X,y,z), \+ guideline_exclusion(k).";
    let mut cases = Census::default();
    for (read, verdict) in [("X,y,z", Negative), ("X,X,z", Admit), ("X,actual,z", Admit)] {
        let doc = raw("rigid", &source.replace("X,y,z", read));
        cases.add(read, verify(&vec![doc], verdict));
    }
    cases.done();
}
