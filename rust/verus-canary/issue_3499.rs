// subst_inner_binder.rs
use vstd::prelude::*;

verus! {

spec fn f(x: int) -> int { x }

#[verifier::inline]
spec fn inl(b: int) -> bool {
    forall|x: int| #[trigger] f(x) == f(b)
}

proof fn bad()
    ensures
        false,
{
    assert(forall|x: int| { let y = x; inl(y) }) by (compute);
    assert(inl(0));
    assert(f(1) == f(0));
}

fn main() {
}

} // verus!
