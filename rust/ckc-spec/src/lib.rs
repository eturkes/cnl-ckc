// Ghost erasure hides the spec-only uses of these imports from rustc.
#![allow(unused_imports)]
// Trusted surface. Certification = read this crate (+ the manifest-pinned
// kernel binding files) + run `cargo verus verify --workspace --locked
// --offline -- --no-cheating` + `ckc trust-audit`. Nothing else is human-read.
pub mod align;
pub mod answers;
pub mod arith;
pub mod check;
pub mod compare;
pub mod emit;
pub mod engine;
pub mod model;
pub mod mp;
pub mod release;
pub mod replay;
pub mod ta;
pub mod term;
pub mod trace;
pub mod ui;
pub mod v1text;
pub mod vocabulary;
pub mod witness;
