// statement_macro_post.rs
use vstd::prelude::*;
use verus_state_machines_macros::state_machine;

verus! {

macro_rules! neg_x {
    ($t:ident, $s:ident) => { let $t = !$s.x; };
}

state_machine!{ M {
    fields { pub x: bool, }

    transition!{
        tr() {
            // `post` cannot be written directly here; inside the statement macro it is not checked
            update x = { neg_x!(t, post); t };
        }
    }
}}

proof fn bad() ensures false {
    let post = M::take_step::tr(M::State { x: true });  // ensures post.x == !post.x
}

fn main() {}

} // verus!
