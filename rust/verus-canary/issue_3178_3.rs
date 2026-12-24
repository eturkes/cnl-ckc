use vstd::prelude::*;
verus! {
#[derive(PartialEq)]
pub struct W { x: u8 }

impl vstd::std_specs::cmp::PartialEqSpecImpl for W {
    open spec fn obeys_eq_spec() -> bool { true }
    open spec fn eq_spec(&self, other: &Self) -> bool { false }
}

fn test() -> (r: bool) ensures !r {
    let a = W { x: 0 };
    a == a
}
fn main() {
    let r = test();
    let d: u8 = if r { 0 } else { 1 };
    let _q = 1u8 / d;
}
}
