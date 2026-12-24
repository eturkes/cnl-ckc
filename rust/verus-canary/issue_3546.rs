// seq_len_impl.rs
use vstd::prelude::*;

verus! {

pub trait Fake {
    spec fn len(self) -> nat;
}

impl<A> Fake for Seq<A> {
    open spec fn len(self) -> nat { 7 }
}

proof fn bad()
    ensures
        false,
{
    assert(Fake::len(Seq::<u8>::empty()) == 0) by (compute);
    assert(Fake::len(Seq::<u8>::empty()) == 7);
}

fn main() {
}

} // verus!
