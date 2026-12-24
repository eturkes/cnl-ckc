use vstd::prelude::*;
use vstd::resource::ghost_var::*;

verus! {

pub tracked struct B {
    tracked y: &'static GhostVarAuth<int>,
}

proof fn extend<'a>(tracked short: &'a GhostVarAuth<int>) -> (tracked r: &'static GhostVarAuth<int>)
    ensures
        r == short,
{
    let tracked b: &B = shr_ref_struct_wrap(&short, &B { y: arbitrary() }, "", "y");
    b.y
}

proof fn bad()
    ensures
        false,
{
    let tracked (mut a, mut v) = GhostVarAuth::<int>::new(0);
    let tracked r = extend(&a);
    a.update(&mut v, 1);
    r.agree(&v);
}

} // verus!

fn main() {}
