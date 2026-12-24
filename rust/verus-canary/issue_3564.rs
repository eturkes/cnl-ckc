// forge_instance.rs
use vstd::prelude::*;
use verus_state_machines_macros::tokenized_state_machine;

verus! {

tokenized_state_machine!{ X {
    fields {
        #[sharding(variable)]
        pub v: int,
    }

    #[invariant]
    pub spec fn inv(&self) -> bool { false }

    property!{ boom() { assert(false); } }

    pub proof fn forge() -> (tracked i: Instance) {
        Instance { send_sync: arbitrary(), state: None, location: 0 }
    }
}}

proof fn bad() ensures false {
    let tracked inst = X::State::forge();
    inst.boom();
}

fn main() {}

} // verus!
