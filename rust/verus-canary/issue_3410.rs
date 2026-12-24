use vstd::prelude::*;

verus! {

fn needs_true(g: Ghost<&mut Ghost<bool>>)
    requires final(g@)@ == true,
    ensures final(g@)@ == true,
{}

// Accepted as non-prophetic, but depends on final(r).
spec fn pre(r: &mut Ghost<bool>) -> bool {
    call_requires(needs_true, (Ghost(r),))
}

fn test(r: &mut Ghost<bool>) {
    let ghost r0 = r;
    *r = Ghost(!pre(r0));   // writes a value that depends on final(r)
    needs_true(Ghost(r0));
    assert(false);          // verifies
}

fn main() {}

} // verus!
