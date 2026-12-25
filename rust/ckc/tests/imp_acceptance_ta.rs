// Acceptance source = .agent/spec.md Intent + Decisions Deontic conditions,
// Condition scope + Supersession at d3eca5fb. Implementation stays unread.
// CKC_IMP_DEONTIC_TEST_BIN = a prebuilt CLI. O1 (analysis surface) + O2 (full
// repository check) live in the tester report; tests use the existing diagnostic CLI.
#[path = "../../../tests/singletons/anonymize.rs"]
mod singletons;
#[path = "support/imp_deontic.rs"]
mod support;
use std::fs;
use std::path::PathBuf;
use std::process::Output;
use support::*;

pub fn fixtures() -> PathBuf {
    root().join("tests/imp-acceptance/ta")
}
pub fn fixture(name: &str) -> String {
    fs::read_to_string(fixtures().join(name)).unwrap()
}
// Refused by the named stage: a refusal of an earlier one (an unreadable file, plain left recursion) names
// the planted document too + says nothing about the analysis under test.
pub fn refused(out: &Output, kind: &str, docs: &[&str]) {
    let diagnostic = String::from_utf8_lossy(&out.stderr);
    let head = format!("ace_to_pl_error(proof,{kind}(");
    let named = |l: &str| l.starts_with(&head) && docs.iter().any(|id| l.contains(id));
    assert!(
        out.status.code() == Some(1) && diagnostic.lines().any(named),
        "{kind} over {docs:?} required; got {out:?}"
    );
}

pub fn manifest(s: &Scratch, name: &str, docs: &[PathBuf]) -> PathBuf {
    let payload = s.file("readable.payload", "unused by recursion-check\n");
    let rows: String = docs
        .iter()
        .map(|p| format!("{}\t{}\n", p.display(), payload.display()))
        .collect();
    s.file(name, rows)
}
pub fn install(s: &Scratch, id: &str, body: &str) -> PathBuf {
    let path = s.file(
        &format!("guidelines/{id}/pl/{id}.pl"),
        raw_document(id, body),
    );
    let out = native(&s.0, &["v1", "check", text(&path)]);
    ok(&out, &format!("canonical fixture {id}"));
    path
}
pub fn analysis(s: &Scratch, docs: &[PathBuf]) -> Output {
    let m = manifest(s, "composition.tsv", docs);
    native(&s.0, &["v1", "recursion-check", text(&m)])
}

fn loop_body(name: &str, id: &str, op: &str) -> String {
    let template = fixture(&format!(
        "{}.pl.in",
        if name == "l3c" { "l3" } else { name }
    ));
    let template = if name == "l3c" {
        let anchor = "guideline_operator(actual,A,-), guideline_cardinality(A,B,na,geq,3)";
        assert!(template.contains(anchor), "L3c barrier anchor");
        template.replace(anchor, "guideline_operator(actual,A,-), \\+ guideline_property(actual,'$guideline_id'(product,@DOC@,1,ref(1),[]),absent,pos), guideline_cardinality(A,B,na,geq,3)")
    } else {
        template
    };
    template
        .replace("@DOC@", id)
        .replace("@op@", op)
        .replace("@noun@", "cat")
}
fn negative_loop(name: &str) {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    for op in ["should", "must", "may"] {
        let s = Scratch::new(&format!("d4-{name}-{op}"));
        let id = format!("{name}{op}");
        let body = loop_body(name, &id, op);
        let path = install(&s, &id, &body);
        let out = analysis(&s, &[path]);
        refused(&out, "negative_cycle", &[&id]);
    }
}
#[test]
fn d4_l1_deontic_condition_actual_content_exclusion_loop_is_refused() {
    negative_loop("l1");
}
#[test]
fn d4_l2_deontic_condition_inside_an_exclusion_is_refused() {
    negative_loop("l2");
}
#[test]
fn d4_l3_fallback_negation_box_and_guarded_negation_edge_loop_is_refused() {
    negative_loop("l3");
}
#[test]
fn d4_l3b_payload_first_negation_box_loop_is_refused() {
    negative_loop("l3b");
}
#[test]
fn d4_l3c_ground_naf_barrier_keeps_the_negation_box_loop_visible() {
    negative_loop("l3c");
}
#[test]
fn d4_l4_variable_headed_feature_producer_loop_is_refused() {
    negative_loop("l4");
}
#[test]
fn d4_l5_cross_guideline_negative_cycle_is_found_only_when_composed() {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let s = Scratch::new("d4-cross");
    let make = |id: &str, other: &str| {
        fixture("cross.pl.in")
            .replace("@DOC@", id)
            .replace("@OTHER@", other)
            .replace("@op@", "should")
    };
    let a = install(&s, "alpha", &make("alpha", "beta"));
    let b = install(&s, "beta", &make("beta", "alpha"));
    for doc in [&a, &b] {
        let out = analysis(&s, std::slice::from_ref(doc));
        ok(&out, "each guideline alone");
    }
    for docs in [vec![a.clone(), b.clone()], vec![b, a]] {
        let out = analysis(&s, &docs);
        refused(&out, "negative_cycle", &["alpha", "beta"]);
    }
}

#[test]
fn d5_acyclic_deontic_conditions_are_admitted() {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    for op in ["should", "must", "may"] {
        let s = Scratch::new(&format!("d5-condition-{op}"));
        let id = format!("safe{op}");
        let body = loop_body("l1", &id, op).replace("active,pos).", "unrelated,pos).");
        let path = install(&s, &id, &body);
        let out = analysis(&s, &[path]);
        ok(&out, "acyclic deontic condition");
    }
}
#[test]
fn d5_bound_negation_box_exclusion_is_admitted_without_a_loop() {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let s = Scratch::new("d5-negation");
    let id = "safenegation";
    let body = "\
% S1: An independent classical-negation box holds.\n\
guideline_operator(actual,'$guideline_id'(context,safenegation,1,box(1),[]),-).\n\
guideline_event('$guideline_id'(context,safenegation,1,box(1),[]),'$guideline_id'(product,safenegation,1,ref(1),[]),wait).\n\
% S2: A separate deontic statement has the scope guard.\n\
guideline_operator(actual,'$guideline_id'(context,safenegation,2,box(1),[]),should) :- \\+ guideline_exclusion(safenegation).\n\
guideline_event('$guideline_id'(context,safenegation,2,box(1),[]),'$guideline_id'(product,safenegation,2,ref(1),[]),sleep) :- \\+ guideline_exclusion(safenegation).\n\
% S3: Its exclusion binds a negation box through its payload first.\n\
guideline_exclusion(safenegation) :- guideline_event(A,B,wait), guideline_operator(actual,A,-).\n";
    let path = install(&s, id, body);
    let out = analysis(&s, &[path]);
    ok(&out, "bound negation-box exclusion");
}
#[test]
fn d5_guarded_negated_deontics_and_roots_are_admitted_without_loops() {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    for op in ["should", "must", "may"] {
        let s = Scratch::new(&format!("d5-root-{op}"));
        let id = "saferoot";
        let body = loop_body("l2", id, op).replace(
            &format!("guideline_operator(actual,A,{op}), guideline_event(A,B,sleep), \\+ guideline_exclusion({id})"),
            "guideline_property(actual,A,unrelated,pos)",
        );
        let root = install(&s, id, &body);
        let out = analysis(&s, &[root]);
        ok(&out, "acyclic guarded root");
        let nested = body.replace(
            &format!("guideline_operator(actual,'$guideline_id'(context,{id},1,box(1),[]),{op})"),
            &format!("guideline_operator('$guideline_id'(context,{id},1,box(2),[]),'$guideline_id'(context,{id},1,box(1),[]),{op})"));
        assert!(nested.contains("% S2:"), "nested-root statement boundary");
        let nested = nested.replacen("% S2:", &format!(
            "guideline_operator(actual,'$guideline_id'(context,{id},1,box(2),[]),-) :- \\+ guideline_exclusion({id}).\n% S2:"
        ), 1);
        let path = install(&s, id, &nested);
        let out = analysis(&s, &[path]);
        ok(&out, "acyclic guarded negated-deontic path");
    }
}
#[test]
fn d5_committed_cdc_is_admitted_pending_any_new_cycle_ruling() {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let s = Scratch::new("d5-cdc");
    let mut docs: Vec<_> = fs::read_dir(root().join("guidelines/cdc-2022-opioid/pl"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "pl"))
        .collect();
    docs.sort();
    assert!(
        !docs.is_empty(),
        "positive control: committed CDC documents"
    );
    println!("IMP-DEONTIC CDC documents={}", docs.len());
    let out = analysis(&s, &docs);
    ok(
        &out,
        "CDC admission; a remaining typed cycle needs a user ruling before refusal",
    );
}

#[test]
fn d6_mutual_noun_conversions_with_skolem_dependencies_are_refused() {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let s = Scratch::new("d6-skolem");
    let a = install(
        &s,
        "cats",
        "\
% S1: A cat exists.\n\
guideline_entity(actual,'$guideline_id'(product,cats,1,ref(1),[]),cat,countable).\n\
% S2: Cats mint dogs.\n\
guideline_entity(actual,'$guideline_id'(product,cats,2,ref(2),[A]),dog,countable) :- guideline_entity(actual,A,cat,countable).\n",
    );
    let b = install(
        &s,
        "dogs",
        "\
% S1: Dogs mint cats.\n\
guideline_entity(actual,'$guideline_id'(product,dogs,1,ref(2),[A]),cat,countable) :- guideline_entity(actual,A,dog,countable).\n",
    );
    for doc in [&a, &b] {
        let out = analysis(&s, std::slice::from_ref(doc));
        ok(&out, "one-way noun conversion");
    }
    for docs in [vec![a.clone(), b.clone()], vec![b, a]] {
        let out = analysis(&s, &docs);
        refused(&out, "growth_cycle", &["cats", "dogs"]);
    }
}
#[test]
fn d6_arithmetic_target_feeding_its_own_operand_is_refused() {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let s = Scratch::new("d6-arithmetic");
    let body = "\
% S1: An exact quantity starts at one.\n\
guideline_cardinality(actual,'$guideline_id'(product,arithmetic,1,ref(1),[]),na,exactly,1).\n\
% S2: Its product is its next operand.\n\
guideline_cardinality(actual,'$guideline_id'(product,arithmetic,1,ref(1),[]),na,exactly,A) :- guideline_cardinality(actual,'$guideline_id'(product,arithmetic,1,ref(1),[]),na,exactly,B), guideline_product(exactly,B,exactly,2,exactly,A).\n";
    let path = install(&s, "arithmetic", body);
    let out = analysis(&s, &[path]);
    // The earlier recursion law refuses this shape before the analysis reads it.
    refused(&out, "left_recursive", &["arithmetic"]);
}
