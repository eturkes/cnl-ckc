use vstd::prelude::*;
verus! {

#[derive(PartialEq)]
pub struct W { f: f64 }

unsafe impl Structural for W {}

pub fn test(x: f64) -> (r: bool)
    ensures r,
{
    let a = W { f: x };
    a == a
}

} // verus!

// Unverified driver: only supplies an input.
fn main() {
    let r = test(f64::NAN);
    println!("test(NaN) = {r}  (verified postcondition says true)");
}
