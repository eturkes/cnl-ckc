// Expected verification result: reject the program; `test` must not verify.
// Why: `eq` below returns false, but `test` claims `a.eq(&a)` returns true. The impl is written
// outside verus!, so nothing checks it against the PartialEqSpecImpl that says eq_spec is true.
// Obtained verification result (6d85179): verification results:: 1 verified, 0 errors
// Runtime output: false
use vstd::prelude::*;
use vstd::std_specs::cmp::{PartialEqSpec, PartialEqSpecImpl};

verus! {
pub struct S {
    pub x: u8,
}
} // verus!

impl PartialEq for S {
    fn eq(&self, other: &S) -> bool {
        false
    }
}

verus! {
impl PartialEqSpecImpl for S {
    open spec fn obeys_eq_spec() -> bool {
        true
    }

    open spec fn eq_spec(&self, other: &S) -> bool {
        true
    }
}

fn test() -> (r: bool)
    ensures
        r,
{
    let a = S { x: 1 };
    a.eq(&a)
}
} // verus!

fn main() {
    println!("{}", test());
}
