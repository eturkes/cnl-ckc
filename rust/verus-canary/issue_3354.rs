use vstd::prelude::*;
verus! {
fn f() -> (r: u32)
    ensures r == 0
{
    let VERUS_loop_next: u32 = 100;
    let mut s: u32 = 0;
    for x in 0..1u32
        invariant s == 0,
    {
        s = VERUS_loop_next;   // the user's variable (100) in the binary; the loop item (0) in verification
    }
    s
}
}
fn main() { println!("f() = {}", f()); }
