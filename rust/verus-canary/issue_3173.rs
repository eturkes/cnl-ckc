#![allow(non_snake_case)]
use vstd::prelude::*;
use verus_state_machines_macros::tokenized_state_machine;

tokenized_state_machine!{ X {
    fields { #[sharding(variable)] pub v: int, }
    init!{ initialize() { init v = 1; } }
    property!{ p() {
        let r#pre = State { v: 0 };
        assert(pre.v == 0);
    } }
}}

verus! {
proof fn bad() ensures false {
    let tracked (Tracked(inst), Tracked(tok)) = X::Instance::initialize();
    inst.p(&tok);
}
} // verus!
fn main() {}
