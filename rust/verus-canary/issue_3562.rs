// pred_args.rs
use vstd::prelude::*;
use vstd::atomic::*;

verus! {

fn f(x: u8)
    atomically (au) {
        type FPred,
        (a: ()) -> (b: ()),
    },
{
    let _r = try_open_atomic_update!(au, v => { Tracked(v) });
}

fn main() {
    f(1) atomically |upd| { upd(()); };
    f(2) atomically |upd| { upd(()); };
    assert(false);
}

} // verus!
