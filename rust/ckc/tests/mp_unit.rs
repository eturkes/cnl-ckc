// Contract mp core; diff-blind seed = 251fac9b. The oracle owns expected bytes.
#[path = "mp-unit/conformance.rs"]
mod conformance;
#[path = "mp-unit/fresh.rs"]
mod fresh;
#[path = "support/prop.rs"]
mod harness;
#[path = "mp-unit/kernel.rs"]
mod kernel;
#[path = "mp-unit/process.rs"]
mod process;
#[path = "mp-unit/shell.rs"]
mod shell;
#[path = "mp-unit/support.rs"]
mod support;
