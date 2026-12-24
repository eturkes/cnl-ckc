use vstd::prelude::*;
verus! {
fn f(y: u64) -> u64 {
    #[verifier::ghost_block_wrapped] { 10 / y }
}
fn main() {
    let _a = f(1);
    let _b = f(0);
}
}
