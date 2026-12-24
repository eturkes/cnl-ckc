use vstd::prelude::*;

verus! {

spec fn g(x: int, b: bool) -> bool {
    b ==> false
}

proof fn lemma(x: int, j: int)
    ensures
        g(7, seq![x, 1int][j] == 0) == !(seq![7int, 1int][j] == 0),
{
    assert(g(7, seq![x, 1int][j] == 0) == !(seq![7int, 1int][j] == 0)) by (compute);
}

proof fn bad()
    ensures
        false,
{
    lemma(0, 0);
    assert(seq![0int, 1int][0] == 0);
    assert(seq![7int, 1int][0] == 7);
}

} // verus!

fn main() {}
