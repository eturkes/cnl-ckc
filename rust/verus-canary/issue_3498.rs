// decreases_type_args.rs
use vstd::prelude::*;

verus! {

pub trait T {
    spec fn sz() -> nat;
}

pub struct Zero;
pub struct One;

impl T for Zero {
    open spec fn sz() -> nat { 0 }
}

impl T for One {
    open spec fn sz() -> nat { 1 }
}

spec fn m<A: T>(n: nat) -> int {
    if A::sz() == 0 { 1 - n } else { n as int }
}

spec fn f<A: T>(n: nat) -> bool
    decreases m::<A>(n),
{
    if A::sz() == 0 {
        if n == 0 { !f::<One>(1) } else { true }
    } else {
        if n == 1 { f::<Zero>(0) } else { true }
    }
}

proof fn bad()
    ensures
        false,
{
    reveal_with_fuel(f, 2);
    assert(f::<Zero>(0) == !f::<One>(1));
    assert(f::<One>(1) == f::<Zero>(0));
}

fn main() {
}

} // verus!
