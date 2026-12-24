#![feature(proc_macro_hygiene)]
use vstd::prelude::*;

// The closure's `#[verus_spec(r: u8 => ...)]` return annotation is the only thing that fixes
// the type of the literal `255`: u8 in the verified program, i32 in the compiled program.
#[verus_spec(r => ensures r == 0)]
fn f() -> u64 {
    let c = #[verus_spec(r: u8 => ensures r == 255u8)]
    || 255;
    let v = c();
    proof!{ assert(!v == 0) by (bit_vector) requires v == 255u8; }
    (!v) as u64
}

fn main() { println!("f() = {} (verified: == 0)", f()); }
