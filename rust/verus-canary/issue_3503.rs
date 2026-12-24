// size_of_in_proof_fn.rs
use vstd::prelude::*;

verus! {

proof fn p() {
    verus!(global size_of usize == 4;);
}

fn main() {
    let m = usize::MAX;
    vstd::pervasive::runtime_assert(m == 4294967295);
}

} // verus!
