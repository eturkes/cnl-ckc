// DC P1–P6: CLI contract tests; oracle inputs = ACE scenes + APE DRS, never implementation.
// CKC_DC_TEST_BIN selects a prebuilt binary.
#[path = "../../../tests/cs1-surface/model.rs"]
mod base;
#[path = "../../../tests/bf/reorder.rs"]
mod binding_first;
#[path = "../../../tests/dc-contract/certification.rs"]
mod certification;
#[path = "../../../tests/dc-contract/composition.rs"]
mod composition;
#[path = "support/prop.rs"]
mod harness;
#[path = "../../../tests/dc-contract/model.rs"]
mod model;
#[path = "../../../tests/singletons/anonymize.rs"]
mod singletons;
#[path = "../../../tests/dc-contract/support.rs"]
mod support;
#[path = "../../../tests/dc-contract/surface.rs"]
mod surface;
