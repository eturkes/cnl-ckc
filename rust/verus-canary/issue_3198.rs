use vstd::prelude::*;

verus! {

spec fn r(x: i8, n: i8) -> i8 {
    x >> n
}

// The interpreter unfolds r(4, -1) to r's body `x >> n` with r's own parameter
// names, which are the same as this function's parameters.
proof fn leak(x: i8, n: i8)
    ensures
        r(4i8, -1i8) == (x >> n),
{
    assert(r(4i8, -1i8) == (x >> n)) by (compute_only);
}

proof fn bad()
    ensures
        false,
{
    leak(0, 0);
    leak(1, 0);
    assert((0i8 >> 0i8) == 0i8) by (bit_vector);
    assert((1i8 >> 0i8) == 1i8) by (bit_vector);
}

fn main() {
}

} // verus!
