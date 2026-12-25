// Contract wfc P1, P5, P6 (public), P7 and P10: the load's static gate.
// CKC_WF_GATE_TEST_BIN selects a prebuilt binary.
use ckc_kernel::{
    EAsk, EMcInput, EV1Verdict, EWfOutcome, contract,
    contract::{wf_call as call, wf_load as load},
};

#[path = "wf-unit/checker.rs"]
pub mod checker;
#[path = "sb-oracle/domain.rs"]
pub mod domain;
#[path = "support/prop.rs"]
mod harness;
#[path = "sb-oracle/model.rs"]
pub mod model;
#[path = "sb-oracle/numbers.rs"]
pub mod numbers;
#[path = "sb-oracle/oracle.rs"]
pub mod oracle;
#[path = "wf-unit/reference.rs"]
pub mod reference;

#[path = "wf-gate/frozen.rs"]
mod frozen;
#[path = "wf-gate/mask.rs"]
pub mod mask;
#[path = "wf-gate/patients.rs"]
mod patients;
#[path = "wf-gate/plants.rs"]
mod plants;
#[path = "wf-gate/pumps.rs"]
mod pumps;
#[path = "wf-gate/rows.rs"]
mod rows;
#[path = "wf-gate/stages.rs"]
mod stages;
#[path = "wf-gate/support.rs"]
mod support;
#[path = "wf-gate/witness.rs"]
mod witness;
