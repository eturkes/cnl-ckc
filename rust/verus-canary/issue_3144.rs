// item_path_collision.rs
use vstd::pervasive::print_u64;
use vstd::prelude::*;

// Outside verus!: Verus ignores this function.
mod m {
    pub fn g() -> u8 {
        2
    }
}

verus! {

// A function named like the module, with a nested function named like the module's function.
fn m() {
    fn g() -> (r: u8)
        ensures
            r == 1,
    {
        1
    }
}

fn main() {
    // rustc resolves `m::g` to the function in the module.
    let x = m::g();
    assert(x == 1);
    print_u64(x as u64);
}

} // verus!
