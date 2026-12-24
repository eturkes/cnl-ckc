use vstd::prelude::*;

#[verus_spec(r =>
    with Ghost(g): Ghost<u8>
    ensures r == 1
)]
pub fn f(x: u8) -> u8 { 1 }

#[verus_spec(r => ensures r == 1)]
pub fn call() -> u8 {
    // A block-local item named `f` shadows the outer `f`, but not `_VERUS_VERIFIED_f`.
    #[verus_spec(r => ensures r == 0)]
    fn f(x: u8) -> u8 { 0 }

    proof_with!{Ghost(0u8)}
    f(7)
}

fn main() {
    println!("call() = {} (verified: == 1)", call());
}
