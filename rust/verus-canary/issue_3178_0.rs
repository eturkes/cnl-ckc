use vstd::prelude::*;
verus! {
#[derive(Default)]
pub struct A { i: u64 }
impl A {
    #[verifier::type_invariant]
    spec fn wf(self) -> bool { self.i == 1 }
}

fn test() -> (r: u64) ensures r == 1 {
    let a = A::default();
    proof { use_type_invariant(&a); }
    a.i
}
} // verus!
fn main() {
    let r = test();
    println!("test() returned {} (verified postcondition says 1)", r);
}
