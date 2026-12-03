use crate::{core, producer};
use core::analysis::Certificate;
use core::growth::Sources;

// Two rules, two head variables each, every variable bound by its own goal and
// forwarded an identity type: four source rows in two clause runs.
const PAIRS: &str = "guideline_entity(actual,'$guideline_id'(product,d,1,ref(1),[]),s,countable).\nguideline_entity(actual,'$guideline_id'(product,d,2,ref(1),[]),q,countable).\nguideline_entity(actual,'$guideline_id'(product,d,3,ref(1),[X,Y]),pair,countable) :- guideline_entity(actual,X,s,countable), guideline_entity(actual,Y,q,countable).\nguideline_entity(actual,'$guideline_id'(product,d,4,ref(1),[X,Y]),pair2,countable) :- guideline_entity(actual,X,q,countable), guideline_entity(actual,Y,s,countable).\n";

fn proposal(omit: Option<(usize, usize)>) -> (core::Program, Certificate) {
    let mut s = sb1_ta::source::Program::new();
    s.add("pairs".into(), PAIRS.into(), false).unwrap();
    let mut h = sb1_ta::hints::export(&s, sb1_ta::hints::analyze(&s).unwrap()).unwrap();
    if let Some((clause, variable)) = omit {
        h.flow
            .sources
            .iter_mut()
            .find(|r| r.clause == clause && r.variable == variable)
            .unwrap()
            .sources = std::rc::Rc::from([]);
    }
    let p = producer::program(s);
    let c = producer::decode(&p, h).unwrap();
    (p, c)
}
// Census order keeps a clause's rows contiguous; sorting by variable first
// interleaves the two rules, so every row starts a fresh clause run.
fn interleave(p: &core::Program, c: &mut Certificate) {
    let mut rows = c.flow.sources.rows.clone();
    rows.sort_by_key(|r| (r.variable, r.clause));
    assert!(rows.windows(2).all(|w| w[0].clause != w[1].clause));
    c.flow.sources = Sources::new(p, &c.flow.types, rows).unwrap();
}
fn verdict(p: core::Program, c: Certificate) -> Result<Vec<(usize, usize, bool)>, String> {
    core::analysis::check(p, c, &mut core::Budget::default())
        .map(|checked| {
            let g = &checked.graph;
            (0..g.nodes())
                .flat_map(|i| g.row(i).iter().map(move |e| (i, (e >> 1) as usize, e & 1 != 0)))
                .collect()
        })
        .map_err(|e| format!("{e:?}"))
}

#[test]
fn clause_runs_keep_admission_edges_and_each_rows_refusal() {
    let (p, c) = proposal(None);
    let rows = c
        .flow
        .sources
        .rows
        .iter()
        .map(|r| (r.clause, r.variable))
        .collect::<Vec<_>>();
    assert_eq!(rows, vec![(2, 0), (2, 1), (3, 0), (3, 1)]);
    let control = verdict(p, c).expect("unplanted pairs admitted");
    assert!(!control.is_empty());
    for interleaved in [false, true] {
        let (p, mut c) = proposal(None);
        if interleaved {
            interleave(&p, &mut c);
        }
        assert_eq!(verdict(p, c).as_ref(), Ok(&control), "interleaved={interleaved}");
        for &(clause, variable) in &rows {
            let (p, mut c) = proposal(Some((clause, variable)));
            if interleaved {
                interleave(&p, &mut c);
            }
            let expected = format!("{} variable {variable} missing forwarding source", p.label(clause));
            let refusal = verdict(p, c).expect_err("an omitted forwarding source was admitted");
            assert!(
                refusal.starts_with("Certificate(") && refusal.contains(&expected),
                "interleaved={interleaved} row=({clause}, {variable}): {refusal}"
            );
        }
    }
}

// One goal binds both head variables (argument positions 0 and 1), each forwarded an identity type.
const ONE_GOAL: &str = "guideline_entity('$guideline_id'(product,d,1,ref(1),[]),'$guideline_id'(product,d,2,ref(1),[]),seed,countable).\nguideline_entity(C,X,out,countable) :- guideline_entity(C,X,seed,countable).\n";

fn one_goal(omit: Option<usize>) -> (core::Program, Certificate) {
    let mut s = sb1_ta::source::Program::new();
    s.add("one".into(), ONE_GOAL.into(), false).unwrap();
    let mut h = sb1_ta::hints::export(&s, sb1_ta::hints::analyze(&s).unwrap()).unwrap();
    if let Some(variable) = omit {
        h.flow
            .sources
            .iter_mut()
            .find(|r| r.clause == 1 && r.variable == variable)
            .unwrap()
            .sources = std::rc::Rc::from([]);
    }
    let p = producer::program(s);
    let c = producer::decode(&p, h).unwrap();
    (p, c)
}

#[test]
fn one_binder_at_two_argument_positions_refuses_each_omission_by_its_row() {
    let (p, c) = one_goal(None);
    let binders = c
        .flow
        .sources
        .rows
        .iter()
        .map(|r| (r.clause, r.variable, r.binder))
        .collect::<Vec<_>>();
    assert_eq!(binders, vec![(1, 0, Some((0, 0))), (1, 1, Some((0, 1)))]);
    verdict(p, c).expect("unplanted one-goal rule admitted");
    for variable in [0, 1] {
        let (p, c) = one_goal(Some(variable));
        let expected = format!("{} variable {variable} missing forwarding source", p.label(1));
        let refusal = verdict(p, c).expect_err("an omitted forwarding source was admitted");
        assert!(refusal.starts_with("Certificate(") && refusal.contains(&expected), "{refusal}");
    }
}

#[test]
fn an_exhausted_search_budget_ends_indeterminate_never_a_verdict() {
    // Every limit below the admitted run's own use ends Indeterminate; that use and above admit.
    let (p, c) = proposal(None);
    let mut budget = core::Budget::default();
    core::analysis::check(p, c, &mut budget).expect("unplanted pairs admitted");
    let used = budget.used;
    assert!(used > 1);
    for limit in [0, 1, used / 2, used - 1] {
        let (p, c) = proposal(None);
        let outcome = core::analysis::check(p, c, &mut core::Budget { used: 0, limit });
        assert!(
            matches!(outcome, Err(core::Failure::Indeterminate(_))),
            "limit {limit} of {used}: {}",
            match outcome { Ok(_) => "admitted".to_string(), Err(e) => format!("{e:?}") }
        );
    }
    let (p, c) = proposal(None);
    core::analysis::check(p, c, &mut core::Budget { used: 0, limit: used }).expect("its own use admits");
}
