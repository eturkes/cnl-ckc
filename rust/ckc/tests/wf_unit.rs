// Contract wfc, suite A: public binding. The same exhaustive battery runs on the
// kernel test seam (including the programs D7 will refuse).
use ckc_kernel::{
    EAsk, EMcInput, ESrc, EV1Verdict, EWfOutcome, contract,
    contract::{wf_call as call, wf_load as load},
};
#[path = "wf-unit/admission.rs"]
mod admission;
#[path = "wf-unit/checker.rs"]
mod checker;
#[path = "sb-oracle/domain.rs"]
pub mod domain;
#[path = "wf-unit/exercise.rs"]
mod exercise;
#[path = "wf-unit/frozen.rs"]
mod frozen;
#[path = "wf-unit/generated.rs"]
mod generated;

#[path = "support/prop.rs"]
mod harness;
#[path = "sb-oracle/model.rs"]
pub mod model;
#[path = "sb-oracle/numbers.rs"]
pub mod numbers;
#[path = "sb-oracle/oracle.rs"]
pub mod oracle;
#[path = "wf-unit/questions.rs"]
mod questions;
#[path = "wf-unit/reference.rs"]
mod reference;
#[path = "wf-unit/scenes.rs"]
mod scenes;
#[path = "wf-unit/stages.rs"]
mod stages;

#[path = "wf-unit/warm.rs"]
mod warm;

#[test]
fn empty_composition() {
    let mut warm = checker::open(&vec![]).unwrap();
    assert_eq!(
        warm(&vec![], &vec![], &EAsk::Model(vec![])),
        checker::Outcome::Verified(0)
    );
}

#[test]
fn p1_p2_public_frozen() {
    for q in exercise::questions() {
        assert_eq!(questions::hash(&q.raw), q.sha);
    }
    harness::check(1, proptest::strategy::Just(()), |()| {
        frozen::run(false).map_err(proptest::test_runner::TestCaseError::fail)
    });
}
