use super::{conformance, harness, support::*};
use ckc_kernel::{EMcInput, EMcOutcome, EProducerKind, EResource, ESrc, contract};
use proptest::prelude::*;

#[track_caller]
fn refuses(c: &Case, admission: &str, details: &[String]) {
    let choices = details
        .iter()
        .map(|s| Bytes::error(1, "proof", s))
        .collect::<Vec<_>>();
    let reference = render_mc(c, c.check(), admission);
    assert!(
        choices.contains(&reference),
        "MC control {reference:?} is outside {choices:?}"
    );
    let first = mp_bytes(c.mp_check());
    assert!(
        choices.contains(&first),
        "expected {choices:?}, got {first:?}"
    );
    assert_eq!(first, mp_bytes(c.mp_check()), "P5 kernel determinism");
    assert_eq!(first, reference, "P6 independent D2 renderer over MC");
    assert_eq!(
        mp_bytes(c.mp_model()),
        reference,
        "model and model-check refusal parity"
    );
    let q = query(
        "guideline_entity(actual,A,p,countable)",
        "[answer(A,wh(what))]",
    );
    assert_eq!(
        mp_bytes(c.mp_answer(&q)),
        reference,
        "answer refusal parity"
    );
}
fn single(c: &Case, kind: &str, detail: &str) {
    refuses(c, kind, &[detail.into()]);
}

#[test]
fn control_chain_decoded_certificate_verifies_in_mc() {
    verified(&chain());
}
#[test]
fn control_empty_decoded_certificate_verifies_in_mc() {
    verified(&Case::empty());
}
#[test]
fn control_renderer_distinguishes_empty_model_and_deadline() {
    assert_ne!(
        Bytes::ok([]),
        Bytes::error(3, "indeterminate", "resource(deadline)")
    );
    assert_eq!(
        render_mc(&Case::empty(), Case::empty().check(), "safety"),
        Bytes::ok("ace_to_pl model ok 0 documents 0 facts\n")
    );
}

#[test]
fn p1_admission_shape_uses_original_document_ordinal() {
    single(
        &Case::raw("mp", &["guideline_entity(actual,foreign(a),p,countable)"]),
        "shape",
        "admission(shape,clause(mp,2))",
    );
}
#[test]
fn p1_admission_safety_uses_original_document_ordinal() {
    single(
        &Case::raw(
            "mp",
            &["guideline_entity(actual,A,p,countable) :- guideline_entity(actual,a,q,countable)"],
        ),
        "safety",
        "admission(safety,clause(mp,2))",
    );
}
#[test]
fn p1_direct_fact_shape_prints_the_empty_atom_and_zero_based_index() {
    let mut c = chain();
    c.facts = vec![b"guideline_entity(actual,foreign(a),p,countable)".to_vec()];
    single(&c, "shape", "admission(shape,clause('',0))");
}
#[test]
fn p1_non_ground_direct_fact_is_an_input_error_before_admission() {
    let mut c = chain();
    c.facts = vec![b"guideline_entity(actual,A,p,countable)".to_vec()];
    assert!(matches!(c.check(), Err(EMcInput::Fact(0))));
    match c.mp_check() {
        Err(EMcInput::Fact(0)) => (),
        Err(e) => panic!("expected Fact(0), got {}", input_name(e)),
        Ok(o) => panic!("expected Fact(0), got {:?}", Bytes::from(o)),
    }
}
#[test]
fn p1_namespace_direct_bare_atom_prints_empty_docid() {
    let mut c = chain();
    c.facts = vec![b"guideline_entity(actual,mp,patient,countable)".to_vec()];
    single(&c, "namespace", "namespace_collision(clause('',0))");
}
#[test]
fn p1_namespace_hidden_identity_namespace_is_collected() {
    let mut c = Case::fact_doc(
        "mp",
        &[entity("'$guideline_id'(product,hidden,1,ref(1),[])", "p")],
    );
    c.facts = vec![
        b"guideline_entity(actual,'$guideline_id'(product,hidden,2,ref(2),[]),patient,countable)"
            .to_vec(),
    ];
    single(&c, "namespace", "namespace_collision(clause('',0))");
}
#[test]
fn p1_namespace_patient_document_keeps_its_docid_and_ordinal() {
    let mut c = chain();
    c.docs.push(document(
        "patient",
        &["guideline_entity(actual,mp,patient,countable)".into()],
    ));
    single(&c, "namespace", "namespace_collision(clause(patient,2))");
}
#[test]
fn p1_namespace_patient_rule_is_g3_not_shape_or_safety() {
    let mut c = chain();
    c.docs.push(document("patient", &[
        "guideline_entity(actual,A,patient,countable) :- guideline_entity(actual,A,p,countable)".into(),
    ]));
    single(&c, "namespace", "namespace_collision(clause(patient,2))");
}
#[test]
fn p1_patient_nonempty_dependency_is_shape_before_g3() {
    let mut c = chain();
    c.facts = vec![
        b"guideline_entity(actual,'$guideline_id'(product,patient,1,ref(1),[a]),patient,countable)"
            .to_vec(),
    ];
    // G1 admits Deps lists of variables alone; a ground nonempty list fails shape first.
    single(&c, "shape", "admission(shape,clause('',0))");
}

#[test]
fn p1_question_goal_position_is_one_based() {
    let c = chain();
    let q = query(
        "guideline_product(exactly,A,exactly,1,exactly,B)",
        "[answer(B,wh(what))]",
    );
    let expected = Bytes::error(1, "proof", "question(goal(1))");
    assert_eq!(render_mc(&c, c.mc_answer(&q), "safety"), expected);
    assert_eq!(mp_bytes(c.mp_answer(&q)), expected);
}
#[test]
fn p1_question_row_is_a_member_of_the_first_failure_set() {
    let c = chain();
    let q = query(
        "guideline_satisfies(exactly,A,geq,0)",
        "[answer(A,wh(what))]",
    );
    let choices = [
        Bytes::error(1, "proof", "question(goal(1))"),
        Bytes::error(1, "proof", "question(row(1))"),
    ];
    let library = render_mc(&c, c.mc_answer(&q), "safety");
    assert!(choices.contains(&library));
    let printed = mp_bytes(c.mp_answer(&q));
    assert!(choices.contains(&printed));
    assert_eq!(printed, library);
    assert_eq!(printed, mp_bytes(c.mp_answer(&q)));
}
#[test]
fn p1_question_custody_is_returned_as_its_own_input_outcome() {
    let c = chain();
    let r = contract::mp_answer(
        &c.docs,
        &c.facts,
        c.patient,
        &c.identity,
        &c.all_ids(),
        &c.model_bytes(),
        &c.cert(),
        &ESrc::Missing,
        b"",
    );
    match r {
        Err(EMcInput::Query(o)) => {
            assert_eq!(Bytes::from(o), Bytes::error(2, "check_load", "unreadable"))
        }
        Ok(o) => panic!("expected custody input, got {:?}", Bytes::from(o)),
        Err(e) => panic!("{}", input_name(e)),
    }
}
#[test]
fn p1_identity_precedes_coverage_and_claims() {
    let mut c = chain();
    c.cert_id = b"foreign".to_vec();
    c.claims.clear();
    single(&c, "safety", "identity(composition)");
}
#[test]
fn p1_coverage_fact_quotes_the_unclaimed_fact() {
    let mut c = chain();
    let f = c.claims.remove(2).fact;
    single(&c, "safety", &format!("coverage(fact({f}))"));
}
#[test]
fn p1_coverage_outside_claim_prints_one_based_position() {
    let mut c = chain();
    let k = c.claims.len() + 1;
    c.claims.push(Claim::fact(&entity("invented", "p"), 2));
    single(&c, "safety", &format!("coverage(claim({k}))"));
}
#[test]
fn p1_coverage_duplicate_names_the_later_claim() {
    let mut c = chain();
    let k = c.claims.len() + 1;
    c.claims.push(c.claims[0].clone());
    single(&c, "safety", &format!("coverage(claim({k}))"));
}
#[test]
fn p1_claim_prints_one_based_position() {
    let mut c = chain();
    let i = c.position(&entity("a", "q"));
    c.claims[i].level = 0;
    single(&c, "safety", &format!("claim({})", i + 1));
}
#[test]
fn p1_claim_valuation_and_positive_level_are_rechecked() {
    let mut c = chain();
    let i = c.position(&entity("a", "q"));
    c.claims[i].valuation[0].1 = "b".into();
    single(&c, "safety", &format!("claim({})", i + 1));
}
#[test]
fn p1_closure_names_original_document_clause_and_head() {
    let mut c = chain();
    c.remove(&entity("a", "r"));
    single(
        &c,
        "safety",
        &format!("closure(clause(mp,4),{})", entity("a", "r")),
    );
}
#[test]
fn p1_direct_fact_closure_uses_its_empty_docid_and_index() {
    let mut c = Case::empty();
    c.facts = vec![entity("patient", "person").into_bytes()];
    single(
        &c,
        "safety",
        &format!("closure(clause('',0),{})", entity("patient", "person")),
    );
}
#[test]
fn p1_several_failing_items_keep_membership_and_determinism() {
    let mut c = chain();
    c.claims.remove(0);
    c.claims.remove(0);
    refuses(
        &c,
        "safety",
        &[
            "coverage(fact(guideline_schema_version(2)))".into(),
            format!("coverage(fact({}))", record("mp")),
        ],
    );
}
#[test]
fn p1_admission_precedes_identity_and_claims() {
    let mut c = Case::raw(
        "mp",
        &["guideline_entity(actual,A,p,countable) :- guideline_entity(actual,a,q,countable)"],
    );
    c.cert_id = b"other".to_vec();
    single(&c, "safety", "admission(safety,clause(mp,2))");
}

macro_rules! resource_test {
    ($name:ident, $kind:ident, $text:literal) => {
        #[test]
        fn $name() {
            assert_eq!(
                Bytes::from(contract::mp_indeterminate(&EResource::$kind)),
                Bytes::error(3, "indeterminate", concat!("resource(", $text, ")"))
            );
        }
    };
}
resource_test!(p1_render_deadline, Deadline, "deadline");
resource_test!(p1_render_memory, Memory, "memory");
resource_test!(p1_render_term_size, TermSize, "term_size");
resource_test!(p1_render_number_size, NumberSize, "number_size");
macro_rules! producer_render {
    ($name:ident, $kind:expr, $text:literal) => {
        #[test]
        fn $name() {
            assert_eq!(
                Bytes::from(contract::mp_producer(&$kind)),
                Bytes::error(3, "indeterminate", concat!("model_producer(", $text, ")"))
            );
        }
    };
}
producer_render!(
    p1_render_producer_missing,
    EProducerKind::Missing,
    "missing"
);
producer_render!(
    p1_render_producer_version,
    EProducerKind::Version,
    "version"
);
producer_render!(p1_render_producer_exit, EProducerKind::Exit(23), "exit(23)");
producer_render!(
    p1_render_producer_signal,
    EProducerKind::Signal(15),
    "signal(15)"
);
producer_render!(
    p1_render_producer_protocol,
    EProducerKind::Protocol,
    "protocol"
);
producer_render!(
    p1_render_producer_undefined,
    EProducerKind::Undefined,
    "undefined"
);
producer_render!(
    p1_render_producer_memory,
    EProducerKind::Reported(EResource::Memory),
    "resource(memory)"
);
producer_render!(
    p1_render_producer_term_size,
    EProducerKind::Reported(EResource::TermSize),
    "resource(term_size)"
);
producer_render!(
    p1_render_producer_number_size,
    EProducerKind::Reported(EResource::NumberSize),
    "resource(number_size)"
);

#[test]
fn d3_empty_model_prints_no_stdout_but_meter_is_a_success() {
    let c = Case::empty();
    verified(&c);
    assert_eq!(mp_bytes(c.mp_model()), Bytes::ok([]));
    assert_eq!(
        mp_bytes(c.mp_check()),
        Bytes::ok("ace_to_pl model ok 0 documents 0 facts\n")
    );
}
#[test]
fn d3_model_standard_order_and_distinct_meter_use_swi_msort() {
    let facts = [
        "guideline_evaluation_date(10)",
        "guideline_evaluation_date(-10)",
        "guideline_evaluation_date(2)",
        "guideline_exclusion('a b')",
        "guideline_exclusion('a\\'b')",
        "guideline_exclusion(z)",
        "guideline_exclusion('')",
        "guideline_exclusion(rational(1,2))",
        "guideline_entity(actual,'$guideline_id'(product,mp,1,ref(1),[]),p,countable)",
    ]
    .map(str::to_owned);
    let mut c = Case::fact_doc("mp", &facts);
    c.model.reverse();
    c.model.push(c.model[0].clone());
    c.claims.reverse();
    verified(&c);
    let want = conformance::standard_lines(&c.model);
    assert_eq!(mp_bytes(c.mp_model()), Bytes::ok(want));
    assert_eq!(
        mp_bytes(c.mp_check()),
        Bytes::ok(format!(
            "ace_to_pl model ok 1 documents {} facts\n",
            c.claims.len()
        ))
    );
}
#[test]
fn d3_meter_counts_documents_even_when_records_duplicate() {
    let mut c = Case::fact_doc("mp", &[entity("a", "p")]);
    c.add_fact_doc("mp", &[entity("a", "p")]);
    c.patient = 2;
    verified(&c);
    assert_eq!(
        mp_bytes(c.mp_check()),
        Bytes::ok("ace_to_pl model ok 2 documents 3 facts\n")
    );
}
#[test]
fn d3_answers_file_hashes_raw_question_and_keeps_v1() {
    let c = chain();
    let q = query(
        "guideline_entity(actual,A,p,countable)",
        "[answer(A,wh(what))]",
    );
    let result = b"solutions([sol([a])])";
    assert!(matches!(c.mc_answer(&q), Ok(EMcOutcome::VerifiedResult(ref b)) if b == result));
    assert_eq!(mp_bytes(c.mp_answer(&q)), Bytes::ok(answers(&q, result)));
}
#[test]
fn d3_yes_no_and_empty_solutions_are_not_indeterminate() {
    let c = Case::empty();
    for (goal, rows, result) in [
        (
            "guideline_entity(actual,A,p,countable)",
            "[answer(A,wh(what))]",
            &b"solutions([])"[..],
        ),
        (
            "guideline_entity(actual,a,p,countable)",
            "[]",
            &b"no(finite_failure)"[..],
        ),
        ("guideline_satisfies(exactly,1,geq,0)", "[]", &b"yes"[..]),
    ] {
        let q = query(goal, rows);
        assert!(matches!(c.mc_answer(&q), Ok(EMcOutcome::VerifiedResult(ref b)) if b == result));
        assert_eq!(mp_bytes(c.mp_answer(&q)), Bytes::ok(answers(&q, result)));
    }
}
#[test]
fn d3_answers_projection_sort_dedup_and_computed_value() {
    let c = Case::fact_doc(
        "mp",
        &[
            entity("10", "p"),
            entity("2", "p"),
            entity("-1", "p"),
            entity("10", "p"),
        ],
    );
    let q = query(
        "','(guideline_entity(actual,A,p,countable),guideline_quotient(exactly,A,exactly,2,B,C))",
        "[answer(C,wh(what)),answer(A,wh(what)),answer(B,wh(what))]",
    );
    let result =
        b"solutions([sol([1,2,exactly]),sol([5,10,exactly]),sol([rational(-1,2),-1,exactly])])";
    assert!(matches!(c.mc_answer(&q), Ok(EMcOutcome::VerifiedResult(ref b)) if b == result));
    assert_eq!(mp_bytes(c.mp_answer(&q)), Bytes::ok(answers(&q, result)));
}
#[test]
fn p6_generated_document_and_direct_fact_indices_match_d2_renderer() {
    harness::check(24, (0_usize..4, 0_usize..4), |(docs, prefix)| {
        let mut c = Case::empty();
        for i in 0..docs {
            c.add_fact_doc(&format!("d{i}"), &[entity("a", "p")]);
        }
        c.patient = docs;
        c.facts = (0..prefix)
            .map(|i| entity(&format!("patient{i}"), "person").into_bytes())
            .collect();
        c.facts.push(entity("foreign(a)", "person").into_bytes());
        let expected = Bytes::error(1, "proof", &format!("admission(shape,clause('',{prefix}))"));
        prop_assert_eq!(render_mc(&c, c.check(), "shape"), expected.clone());
        prop_assert_eq!(mp_bytes(c.mp_check()), expected);
        Ok(())
    });
}
#[test]
fn p6_minimal_direct_shape_counterexample() {
    let mut c = Case::empty();
    c.facts.push(entity("foreign(a)", "person").into_bytes());
    single(&c, "shape", "admission(shape,clause('',0))");
}
#[test]
fn d3_generated_model_order_permutation_and_duplicate_invariance() {
    harness::check(
        24,
        proptest::collection::vec(-20_i16..21, 0..12),
        |numbers| {
            let facts = numbers
                .iter()
                .map(|n| format!("guideline_evaluation_date({n})"))
                .collect::<Vec<_>>();
            let mut c = Case::fact_doc("mp", &facts);
            c.model.reverse();
            if let Some(first) = c.model.first().cloned() {
                c.model.push(first);
            }
            let expected = conformance::standard_lines(&c.model);
            verified(&c);
            prop_assert_eq!(mp_bytes(c.mp_model()), Bytes::ok(expected));
            Ok(())
        },
    );
}
#[test]
fn d3_minimal_generated_model_counterexample() {
    let c = Case::fact_doc("mp", &[]);
    verified(&c);
    assert_eq!(
        mp_bytes(c.mp_model()),
        Bytes::ok(conformance::standard_lines(&c.model))
    );
}
