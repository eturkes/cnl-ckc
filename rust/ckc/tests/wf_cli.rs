// Contract wfc P7–P10. The CLI and the Prolog program are separate black boxes, each replaced by
// CKC_WF_CLI_BIN | CKC_WF_CLI_PRODUCER; the suite sets CKC_MODEL_DEADLINE_S for the commands it runs.
use ckc_kernel::{
    EAsk, EMcInput, EV1Verdict, EWfOutcome, contract,
    contract::{wf_call as call, wf_load as load},
};

#[path = "wf-unit/checker.rs"]
pub mod checker;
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

#[path = "wf-cli/bounds.rs"]
mod bounds;
#[path = "wf-cli/process.rs"]
mod process;
#[path = "wf-cli/producer.rs"]
mod producer;
#[path = "wf-cli/program.rs"]
mod program;
#[path = "wf-cli/rows.rs"]
mod rows;
#[path = "wf-cli/support.rs"]
mod support;
