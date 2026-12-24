// closure_spec_read.rs
use vstd::prelude::*;

verus! {

fn main() {
    let mut g: Ghost<int> = Ghost(0);
    let r = &mut g;
    let f = || -> (z: Ghost<int>)
        ensures
            z@ == g@,
    {
        let ghost h = |u: int| g@;
        Ghost(h(0))
    };
    let z = f();
    *r = Ghost(z@ + 1);
    assert(false);
}

} // verus!
