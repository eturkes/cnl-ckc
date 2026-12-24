use vstd::prelude::*;
verus! {
pub spec const S: bool = true;
const C: u8 = if S { 1 } else { 2 };
fn get() -> (r: u8)
    ensures r == 1
{
    C
}
}
fn main() {
    println!("get() = {} (verified: == 1)", get());
}
