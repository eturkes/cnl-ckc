// Contract nt1 P1/P2/P4/P5-certify; diff-blind to the implementation.
// CKC_NT1_TEST_BIN / CKC_NT1_SCHEMA_FILE select the implementation under test; CKC_NT1_REPORT_ALL =
// report every failed case.
#[path = "../../../tests/nt1/certify.rs"]
mod certify;
#[path = "../../../tests/nt1/codec.rs"]
mod codec;
#[path = "../../../tests/da1/common.rs"]
mod common;
#[path = "../../../tests/nt1/composition.rs"]
mod composition;
#[path = "../../../tests/nt1/oracle.rs"]
mod oracle;
#[path = "../../../tests/nt1/relation.rs"]
mod relation;
#[path = "../../../tests/bf/reorder.rs"]
mod reorder;

const AREA: &str = "nt1";
const QUESTION: &str = "numeric";
const BIN: &str = "CKC_NT1_TEST_BIN";
const REPORT_ALL: &str = "CKC_NT1_REPORT_ALL";
