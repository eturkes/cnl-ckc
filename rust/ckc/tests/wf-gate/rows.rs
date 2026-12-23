use crate::{
    checker::Files,
    harness,
    support::*,
    witness::{
        Kind::{Admit, Growth, Negative},
        allowed, verify,
    },
};
use proptest::prelude::*;

fn golden(docs: &Files, detail: &str) {
    let row = proof(detail);
    let rows = allowed(docs);
    assert_eq!(rows.as_slice(), std::slice::from_ref(&row));
    both(docs, &rows).unwrap();
}

fn cross(doc: &str, own: &str, other: &str) -> Vec<u8> {
    raw(
        doc,
        &format!(
            r"guideline_entity(actual,subject,patient,countable).
guideline_property(actual,subject,{own},pos) :- guideline_entity(actual,subject,patient,countable), \+ guideline_property(actual,subject,{other},pos)."
        ),
    )
}
const CROSS: &str = "negative_cycle([edge(clause('aa-z',3),naf(1,0),clause(zz,3),neg),edge(clause(zz,3),naf(1,0),clause('aa-z',3),neg)])";

#[test]
fn negative_rotation() {
    let a = cross("aa-z", "red", "blue");
    let b = cross("zz", "blue", "red");
    let mut results = Census::default();
    for one in [&a, &b] {
        verify(&vec![one.clone()], Admit).unwrap();
    }
    for docs in [vec![b.clone(), a.clone()], vec![a, b]] {
        let rows = allowed(&docs);
        assert_eq!(rows, [proof(CROSS)]);
        results.add("negative", both(&docs, &rows));
    }
    results.done();
}

#[test]
fn identity_rotation() {
    let a = raw(
        "ta-cats",
        r"guideline_entity(actual,'$guideline_id'(product,ta_cats,2,ref(1),[A]),dog,countable) :- guideline_entity(actual,A,cat,countable).",
    );
    let b = raw(
        "ta-dogs",
        r"guideline_entity(actual,'$guideline_id'(product,ta_dogs,1,ref(1),[A]),cat,countable) :- guideline_entity(actual,A,dog,countable).",
    );
    let mut results = Census::default();
    for one in [&a, &b] {
        verify(&vec![one.clone()], Admit).unwrap();
    }
    for docs in [vec![b.clone(), a.clone()], vec![a, b]] {
        let rows = allowed(&docs);
        assert_eq!(
            rows,
            [proof(
                "growth_cycle([step(clause('ta-cats',2),item(0),[A]),step(clause('ta-dogs',2),item(0),[A])])"
            )]
        );
        results.add("growth", both(&docs, &rows));
    }
    results.done();
}

#[test]
fn repeated_clause_distinct_nodes() {
    // A single source clause has two live instances; each has a different
    // whole witness. No patient can add links under the rigid context.
    let text = r"guideline_entity(ctx,a,p,countable).
guideline_entity(ctx,b,p,countable).
guideline_arg(ctx,a,1,b).
guideline_arg(ctx,b,2,a).
guideline_property(ctx,X,q,pos) :- guideline_entity(ctx,X,p,countable), \+ (guideline_arg(ctx,X,1,Y), guideline_property(ctx,Y,q,pos)), \+ (guideline_arg(ctx,X,2,Z), guideline_property(ctx,Z,q,pos)).";
    let doc = text
        .replace("ctx", "'$guideline_id'(context,tie,1,box(1),[])")
        .replace(",a,", ",'$guideline_id'(product,tie,1,ref(1),[]),")
        .replace(",b,", ",'$guideline_id'(product,tie,1,ref(2),[]),")
        .replace(",a).", ",'$guideline_id'(product,tie,1,ref(1),[])).")
        .replace(",b).", ",'$guideline_id'(product,tie,1,ref(2),[])).");
    golden(
        &vec![raw("tie", &doc)],
        "negative_cycle([edge(clause(tie,6),naf(1,1),clause(tie,6),neg),edge(clause(tie,6),naf(2,1),clause(tie,6),neg)])",
    );
}

#[test]
fn written_positions_and_whole_witness() {
    let doc = raw(
        "positions",
        r"guideline_exclusion(k) :- guideline_satisfies(exactly,0,greater,1), guideline_property(actual,person,p,pos).
guideline_property(actual,person,p,pos) :- guideline_satisfies(exactly,1,day,geq,2,week), \+ (guideline_product(exactly,1,exactly,2,exactly,0), guideline_event(actual,E,visit), guideline_exclusion(k)).",
    );
    golden(
        &vec![doc],
        "negative_cycle([edge(clause(positions,2),item(1),clause(positions,3),pos),edge(clause(positions,3),naf(1,2),clause(positions,2),neg)])",
    );
}

fn bare_origin_control(doc: Vec<u8>, invalid: &str) {
    let docs = vec![doc];
    let wrong = crate::witness::bare_mutant(&docs);
    assert_eq!(wrong, [proof(invalid)]);
    let rows = allowed(&docs);
    assert_eq!(rows, [Row::Green]);
    assert!(grade(&rows, &wrong[0]).is_err());
    both(&docs, &rows).unwrap();
}

const ONE_ORIGIN: &str = r"guideline_entity(actual,'$guideline_id'(product,tag,1,ref(1),[]),p,countable).
guideline_entity(actual,'$guideline_id'(product,tag,1,ref(1),[X]),q,countable) :- guideline_satisfies(exactly,1,geq,0), guideline_entity(actual,X,p,countable), guideline_entity(actual,X,p,countable).";
const ONE_STEP: &str = "growth_cycle([step(clause(tag,3),item(1),[A])])";

#[test]
fn identity_value_not_bare_origin() {
    // O([O]) → O([]) cannot continue. Projecting away Deps makes it a loop.
    bare_origin_control(raw("tag", ONE_ORIGIN), ONE_STEP);
}

fn identity_live(program: &str) {
    let seeded = vec![raw("tag", program)];
    assert_eq!(allowed(&seeded), [proof(ONE_STEP)]);
    let rules = program.split_once('\n').unwrap().1;
    crate::witness::growing(&vec![raw("tag", rules)], &seeded).unwrap();
}

#[test]
fn identity_value_self_cycle() {
    let live = ONE_ORIGIN.replace(",q,countable)", ",p,countable)");
    identity_live(&live);
}

#[test]
fn identity_uses_first_binder_across_forwarding() {
    // The source read is p. The next constructor builds its value under q.
    // The forwarding clause is not itself a step of the identity cycle.
    let live = format!(
        "{ONE_ORIGIN}\nguideline_entity(actual,X,p,countable) :- guideline_entity(actual,X,q,countable)."
    );
    identity_live(&live);
}

// s9-05 shape: a duration defines acute pain, and an acute pain gets a
// duration. Patient facts may name a pain that is already acute. They cannot
// state that a newly constructed acute pain is an ordinary pain.
const PAIN: &str = r"guideline_entity(actual,'$guideline_id'(product,duration,1,ref(1),[D]),acute,countable) :- guideline_pp(actual,X,for,D), guideline_entity(actual,X,pain,countable).
guideline_pp(actual,X,for,'$guideline_id'(product,duration,1,ref(2),[X])) :- guideline_entity(actual,X,acute,countable).";
const BOTH_STEPS: &str =
    "growth_cycle([step(clause(duration,2),item(0),[A]),step(clause(duration,3),item(0),[A])])";

#[test]
fn duration_dead_value_pair() {
    // D([A]) → A([D]) → D([patient]) stops, even though D → A → D.
    bare_origin_control(raw("duration", PAIN), BOTH_STEPS);
}

#[test]
fn duration_live_value_pair() {
    // Now X may be the newly constructed A. A([D]) → D([A]) closes.
    let live = PAIN.replace(",pain,countable)", ",acute,countable)");
    golden(&vec![raw("duration", &live)], BOTH_STEPS);
}

#[test]
fn one_level_dependencies_preserve_origins() {
    let mut results = Census::default();
    for (slot, kind) in [(2, Admit), (1, Negative)] {
        let s=format!(r"guideline_arg(ctx,anchor,1,'$guideline_id'(product,one,1,ref(1),[])).
guideline_arg(ctx,anchor,2,'$guideline_id'(product,one,1,ref({slot}),[])).
guideline_entity(ctx,'$guideline_id'(product,one,1,ref(3),[X]),a,countable) :- guideline_arg(ctx,anchor,1,X).
guideline_entity(ctx,'$guideline_id'(product,one,1,ref(3),[X]),b,countable) :- guideline_arg(ctx,anchor,2,X).
guideline_exclusion(k) :- guideline_entity(ctx,X,a,countable), guideline_entity(ctx,X,b,countable), \+ guideline_exclusion(k).").replace("ctx","'$guideline_id'(context,one,1,box(1),[])");
        results.add(slot, verify(&vec![raw("one", &s)], kind));
    }
    results.done();
}

const NUMBERS: &str = r"guideline_cardinality(actual,X,copy,S,N) :- guideline_entity(actual,X,p,countable), guideline_cardinality(actual,X,calc,S,N).
guideline_cardinality(actual,X,calc,S,N) :- guideline_satisfies(exactly,1,geq,0), guideline_cardinality(actual,X,copy,P,Q), guideline_product(P,Q,exactly,2,S,N).";
const STEPS: &str =
    "growth_cycle([step(clause(num,2),item(1),[B,C]),step(clause(num,3),item(1),[D,E])])";

#[test]
fn numeric_weak_forward_and_strict() {
    golden(&vec![raw("num", NUMBERS)], STEPS);
}

#[test]
fn numeric_copy_and_unused_product() {
    let rule = r"guideline_cardinality(actual,X,na,S,N) :- guideline_entity(actual,X,p,countable), guideline_cardinality(actual,X,na,S,N)";
    let mut results = Census::default();
    for (tail, kind) in [
        ("", Admit),
        (", guideline_satisfies(S,N,geq,1)", Admit),
        (r", \+ guideline_product(S,N,exactly,2,Out,Value)", Admit),
        (", guideline_product(S,N,exactly,2,Out,Value)", Growth),
    ] {
        let docs = vec![raw("copy", &format!("{rule}{tail}."))];
        results.add(tail, verify(&docs, kind));
    }
    results.done();
}

#[test]
fn first_occurrence_sources() {
    // The positive schema read, not the head or built-in, chooses the
    // source order; repeated variables contribute once and '_' has a letter.
    let mut cases = Census::default();
    for (inputs, expected) in [("Y,X", "B,A"), ("Y,Y", "B"), ("Y,Lone", "B,C")] {
        let rule = format!(
            "guideline_cardinality(actual,m,na,X,Y) :- guideline_product(exactly,1,exactly,1,X,Y), guideline_cardinality(actual,m,na,{inputs})."
        );
        let docs = vec![raw("sources", &rule)];
        let rows = allowed(&docs);
        assert_eq!(
            rows,
            [proof(&format!(
                "growth_cycle([step(clause(sources,2),item(1),[{expected}])])"
            ))]
        );
        cases.add(inputs, both(&docs, &rows));
    }
    cases.done();
}

#[test]
fn corruptions_rejected() {
    let docs = vec![cross("aa-z", "red", "blue"), cross("zz", "blue", "red")];
    let neg = allowed(&docs);
    let num = allowed(&[raw("num", NUMBERS)]);
    check(&neg, &proof(CROSS)).unwrap();
    check(&num, &proof(STEPS)).unwrap();
    let malformed = [
CROSS.replace(",neg)",",pos)"),
        CROSS.replace("naf(1,0)","item(0)"),
        CROSS.replace("naf(1,0)","naf(1,1)"),
        CROSS.replace("zz,3","zz,2"),
        CROSS.replace("zz,3","zz,99"),
        CROSS.replacen("zz,3","'aa-z',3",1),
        CROSS.replace("zz,3","'aa-z',3"),
        "negative_cycle([edge(clause(zz,3),naf(1,0),clause('aa-z',3),neg),edge(clause('aa-z',3),naf(1,0),clause(zz,3),neg)])".into(),
    ];
    for bad in malformed {
        assert!(grade(&neg, &proof(&bad)).is_err(), "{bad}");
    }
    for bad in [
        STEPS.replace("B,C", "C,B"),
        STEPS.replace("B,C", "B"),
        STEPS.replace("B,C", "A,B,C"),
        STEPS.replace("D,E", "D,D,E"),
        STEPS.replace("item(1)", "item(0)"),
        STEPS.replace("num,2", "num,3"),
        STEPS.replace("growth", "negative"),
    ] {
        assert!(grade(&num, &proof(&bad)).is_err(), "{bad}");
    }
    // Green control goes through the same load comparator and constant wrong gate.
    verify(&vec![docs[0].clone()], Admit).unwrap();
}

#[test]
fn p10_multiple_witnesses() {
    harness::check(12, (2usize..6, any::<bool>()), |(count, growth)| {
        let mut lines = vec![];
        for i in 0..count {
            lines.push(if growth {
                format!("guideline_unit(actual,v{i},Y) :- guideline_event(actual,Q,hook), guideline_unit(actual,v{i},X), guideline_product(exactly,X,exactly,2,exactly,Y).")
            } else {
                format!(r"guideline_exclusion(k{i}) :- guideline_event(actual,subject,active), \+ guideline_exclusion(k{i}).")
            });
        }
        let docs = vec![raw("multiple", &lines.join("\n"))];
        let rows = allowed(&docs);
        prop_assert_eq!(rows.len(), count);
        prop_assert_eq!(both(&docs, &rows), Ok(()));
        Ok(())
    });
}

#[test]
fn two_negative_cycles() {
    let doc = raw(
        "multiple",
        r"guideline_exclusion(k0) :- guideline_event(actual,subject,active), \+ guideline_exclusion(k0).
guideline_exclusion(k1) :- guideline_event(actual,subject,active), \+ guideline_exclusion(k1).",
    );
    verify(&vec![doc], Negative).unwrap();
}

#[test]
fn payload_guard_feeds_exclusion() {
    let doc = raw(
        "ta-guard",
        r"guideline_entity(actual,subject,patient,countable).
guideline_property(actual,subject,active,pos) :- guideline_entity(actual,subject,patient,countable), \+ guideline_exclusion(ta_guard).
guideline_exclusion(ta_guard) :- guideline_property(actual,subject,active,pos).",
    );
    verify(&vec![doc], Negative).unwrap();
}

#[test]
fn rigid_negative_bytes() {
    let doc = raw(
        "ta-negative",
        r"guideline_entity(actual,'$guideline_id'(product,ta_negative,1,ref(1),[]),patient,countable).
guideline_property(actual,'$guideline_id'(product,ta_negative,1,ref(1),[]),ready,pos) :- guideline_entity(actual,'$guideline_id'(product,ta_negative,1,ref(1),[]),patient,countable), \+ guideline_property(actual,'$guideline_id'(product,ta_negative,1,ref(1),[]),ready,pos).",
    );
    golden(
        &vec![doc],
        "negative_cycle([edge(clause('ta-negative',3),naf(1,0),clause('ta-negative',3),neg)])",
    );
}

#[test]
fn number_cycle_only_together() {
    let (copy, calc) = NUMBERS.split_once('\n').unwrap();
    let a = raw("zz", copy);
    let b = raw("aa", calc);
    for one in [&a, &b] {
        verify(&vec![one.clone()], Admit).unwrap();
    }
    let mut results = Census::default();
    for docs in [vec![a.clone(), b.clone()], vec![b, a]] {
        results.add("quantity", verify(&docs, Growth));
    }
    results.done();
}

#[test]
fn singleton_positions_cross_z() {
    // Head Y is A; 26 distinct positive singletons consume B through A1.
    let prefix = (0..26)
        .map(|i| format!("guideline_event(actual,V{i},flag), "))
        .collect::<String>();
    let doc = raw(
        "letters",
        &format!(
            "guideline_unit(actual,m,Y) :- {prefix}guideline_unit(actual,m,X), guideline_product(exactly,X,exactly,2,exactly,Y)."
        ),
    );
    golden(
        &vec![doc],
        "growth_cycle([step(clause(letters,2),item(26),[B1])])",
    );
}

#[test]
fn correlated_rigid_pair() {
    let mut cases = Census::default();
    let origin = "'$guideline_id'(product,shared,1,ref(1),[])";
    for live in [false, true] {
        let second = if live { origin } else { "patient" };
        let doc = raw(
            "shared",
            &format!(
                r"guideline_entity(actual,{origin},patient,countable).
guideline_property(actual,{second},b,pos).
guideline_property(actual,{origin},p,pos) :- guideline_entity(actual,{origin},patient,countable), \+ (guideline_property(actual,A,p,pos), guideline_property(actual,A,b,pos))."
            ),
        );
        cases.add(
            live,
            verify(&vec![doc], if live { Negative } else { Admit }),
        );
    }
    cases.done();
}
