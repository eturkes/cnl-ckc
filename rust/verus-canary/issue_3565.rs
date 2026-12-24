// let_side_effect.rs
use vstd::prelude::*;
use verus_state_machines_macros::state_machine;

verus! {

state_machine!{ M {
    fields { pub x: int, }

    transition!{
        tr() {
            let mut a: int = 1;
            {
                // no assert in this block, so the relation leaves out this `let`
                let b: int = { a = 2; 0 };
            }
            assert(a == 2);
        }
    }
}}

proof fn bad() ensures false {
    let post = M::take_step::tr(M::State { x: 0 });  // ensures 1 == 2
}

fn main() {}

} // verus!
