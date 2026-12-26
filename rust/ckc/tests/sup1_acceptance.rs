// SUP1 P3/P4/P5(a): independent products, finite worlds, trace trees + byte-frontier oracle.
// CKC_SUP1_TEST_BIN selects the seed or candidate binary; the fork comes from this tree.
// CKC_SUP1_REPORT_ALL = print every failed case, CKC_SUP1_KEEP_CASES = keep each case's files.
#[path = "../../../tests/sup1-acceptance/certification.rs"]
mod certification;
#[path = "../../../tests/sup1-acceptance/codec.rs"]
mod codec;
#[path = "../../../tests/sup1-acceptance/composition.rs"]
mod composition;
#[path = "../../../tests/den/extents.rs"]
mod extents;
#[path = "../../../tests/sup1-acceptance/model.rs"]
mod model;
#[path = "../../../tests/sup1-acceptance/support.rs"]
mod support;
