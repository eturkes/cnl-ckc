// glob_use_pre.rs
#![allow(non_snake_case)]
use vstd::prelude::*;
use verus_state_machines_macros::tokenized_state_machine;

verus! {

pub mod m {
    pub struct S { pub v: u8 }
    #[allow(non_upper_case_globals)]
    pub const pre: S = S { v: 0 };
}

tokenized_state_machine!{ X {
    fields {
        #[sharding(variable)]
        pub v: u8,
    }

    init!{ initialize() { init v = 1; } }

    property!{ p() {
        // `use crate::m::pre;` here is rejected, the glob is not
        assert({ use crate::m::*; pre.v == 0 });
    } }
}}

proof fn bad() ensures false {
    let tracked (Tracked(inst), Tracked(tok)) = X::Instance::initialize();
    inst.p(&tok);  // ensures tok.value() == 0, but initialize made it 1
}

fn main() {}

} // verus!
