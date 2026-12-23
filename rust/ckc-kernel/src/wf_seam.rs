// Contract wfc P6: only the load skips D7 here; the checks go through wf_call, or through
// call_within where a test sets the work bound.
use crate::{contract, contract::wf_call as call, wf_warm::load_ungated as load};
use ckc_spec::{
    model::EMcInput,
    replay::ESrc,
    v1text::EV1Verdict,
    wfm::{EAsk, EWfOutcome},
};
#[path = "../../ckc/tests/wf-unit/checker.rs"]
mod checker;
#[path = "../../ckc/tests/sb-oracle/domain.rs"]
pub mod domain;
#[path = "../../ckc/tests/wf-unit/exercise.rs"]
mod exercise;
#[path = "../../ckc/tests/wf-unit/frozen.rs"]
mod frozen;
#[path = "../../ckc/tests/sb-oracle/model.rs"]
pub mod model;
#[path = "../../ckc/tests/sb-oracle/numbers.rs"]
pub mod numbers;
#[path = "../../ckc/tests/sb-oracle/oracle.rs"]
pub mod oracle;
#[path = "../../ckc/tests/wf-unit/reference.rs"]
mod reference;
#[path = "../../ckc/tests/wf-unit/scenes.rs"]
mod scenes;

#[test]
fn p1_generated_grid() {
    scenes::grid().unwrap();
}

#[test]
fn p1_p2_ungated_frozen() {
    frozen::run(true).unwrap();
}

use model::{Clause, Goal, Program, atom};
use std::collections::BTreeSet;

// G has no variables or built-ins. Drop negations, close the positives from
// nothing, then keep edges only from live rules and WHOLE available witnesses.
fn live_cycle(cs: &[Clause]) -> bool {
    let mut env = BTreeSet::new();
    let ready = |c: &Clause, e: &BTreeSet<_>| {
        c.body.iter().all(|g| match g {
            Goal::Positive(l) => e.contains(l),
            Goal::Negative(_) => true,
            _ => unreachable!(),
        })
    };
    loop {
        let before = env.len();
        for c in cs {
            if ready(c, &env) {
                env.insert(c.head.clone());
            }
        }
        if before == env.len() {
            break;
        }
    }
    let mut live = cs
        .iter()
        .filter(|c| ready(c, &env))
        .cloned()
        .collect::<Vec<_>>();
    for c in &mut live {
        c.body.retain(|g| match g {
            Goal::Negative(gs) => gs
                .iter()
                .all(|x| matches!(x,Goal::Positive(l) if env.contains(l))),
            _ => true,
        });
    }
    !domain::ground_stratified(&live)
}

#[test]
fn p6_raw_negative_cycles() {
    let pool = domain::ground_catalogue();
    assert_eq!(pool.len(), 66);
    let mut classes = [0; 3];
    let mut excluded = [0; 4];
    let mut accepted = [0; 4];
    let mut failures = [0; 3];
    let mut first: [Option<String>; 3] = [None, None, None];
    let mut grade = |ids: &[usize]| {
        let cs = ids.iter().map(|i| pool[*i].clone()).collect::<Vec<_>>();
        if domain::ground_stratified(&cs) {
            accepted[ids.len()] += 1;
            return;
        }
        let mut p = Program::new("raw", excluded.iter().sum(), &[atom("a"), atom("b")]);
        excluded[ids.len()] += 1;
        let live = live_cycle(&cs);
        p.clauses.extend(cs);
        let o = oracle::evaluate(&p);
        let class = if o.undefined.is_empty() {
            usize::from(live)
        } else {
            assert!(live);
            2
        };
        classes[class] += 1;
        if let Err(e) = exercise::check(&p, &vec![], &o) {
            failures[class] += 1;
            first[class].get_or_insert_with(|| format!("{} {ids:?}: {e}", p.id()));
        }
    };
    grade(&[]);
    for a in 0..66 {
        grade(&[a]);
    }
    for a in 0..66 {
        for b in a + 1..66 {
            grade(&[a, b]);
        }
    }
    for a in 0..66 {
        for b in a + 1..66 {
            for c in b + 1..66 {
                grade(&[a, b, c]);
            }
        }
    }
    assert_eq!(accepted, [1, 48, 933, 9_865]);
    assert_eq!(excluded, [0, 18, 1_212, 35_895]);
    assert_eq!(excluded.iter().sum::<usize>(), 37_125);
    assert_eq!(classes, [22_950, 2_928, 11_247]);
    eprintln!("dead,live two-valued,undefined: {classes:?}; failures {failures:?}");
    assert_eq!(failures, [0; 3], "first per class: {first:?}");
}

// n events answer the first goal, none the second, and no argument tells them apart: n + n * n
// candidate reads for the empty answer. Every read counts, matched or not (contract wfc D5).
#[test]
fn d5_reads_that_match_nothing_count() {
    use crate::wf_warm::call_within;
    let ask = exercise::questions()[9].ask("no(finite_failure)");
    let n = 32usize;
    let facts = (0..n)
        .map(|i| format!("guideline_event(actual,{i},v)").into_bytes())
        .collect::<Vec<_>>();
    let mut k = load(&vec![]).ok().unwrap();
    for (work, verified) in [(4 * n * n, true), (n + n * n - 1, false), (4 * n * n, true)] {
        let (next, o) = call_within(k, &vec![], &facts, &ask, work);
        k = next;
        let got = checker::observe(o);
        let want = if verified {
            checker::Outcome::Verified(n)
        } else {
            checker::indeterminate("resource(work)")
        };
        assert_eq!(got, want, "work {work}");
    }
}

// This thread's CPU time: a wall clock reads the host's load as well.
fn cpu() -> std::time::Duration {
    let s = std::fs::read_to_string("/proc/thread-self/schedstat").unwrap();
    std::time::Duration::from_nanos(s.split(' ').next().unwrap().parse().unwrap())
}

// No absolute threshold is part of D5. Each loop is dormant at load and
// grows only for the middle call; a cap trip must restore the handle too.
#[test]
fn p3_d9_cap_then_fresh() {
    use checker::{Outcome, indeterminate, open};
    let start = cpu();
    for (reason, rule, seed) in [
        (
            "number_size",
            "guideline_unit(actual,u,Y) :- guideline_unit(actual,u,X), guideline_product(exactly,X,exactly,2,exactly,Y)",
            "guideline_unit(actual,u,1)",
        ),
        (
            "term_size",
            "guideline_event(actual,'$guideline_id'(product,k,1,ref(1),[X]),v) :- guideline_event(actual,X,v)",
            "guideline_event(actual,a,v)",
        ),
    ] {
        let docs = vec![reference::raw_document("k", &[rule])];
        let mut warm = open(&docs).unwrap();
        let small = vec![b"guideline_exclusion(visit)".to_vec()];
        let record = format!(
            "guideline_exclusion(visit).\nguideline_schema_version(2).\nguideline_document(k,ace_sha256('{}'),ulex(none),vocabulary(none)).\n",
            "0".repeat(64)
        );
        let correct = EAsk::Model(record.into_bytes());
        let fresh = open(&docs).unwrap()(&vec![], &small, &correct);
        assert_eq!(fresh, Outcome::Verified(3));
        assert_eq!(warm(&vec![], &small, &correct), fresh);
        // A size limit is its own kind, never `work` (contract wfc D5, D9).
        let trip = warm(&vec![], &vec![seed.as_bytes().to_vec()], &correct);
        assert_eq!(
            trip,
            indeterminate(&format!("resource({reason})")),
            "{rule}"
        );
        assert_eq!(warm(&vec![], &small, &correct), fresh);
    }
    let elapsed = cpu() - start;
    assert!(
        elapsed < std::time::Duration::from_secs(5),
        "cap recovery: {elapsed:?}"
    );
}
