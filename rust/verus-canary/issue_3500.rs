// au_break.rs
use vstd::prelude::*;
use vstd::invariant::*;
use vstd::simple_pptr::*;
use vstd::atomic::*;
use vstd::pervasive::runtime_assert;

verus! {

pub struct PtrPred;
impl InvariantPredicate<PPtr<u64>, PointsTo<u64>> for PtrPred {
    open spec fn inv(k: PPtr<u64>, v: PointsTo<u64>) -> bool {
        v.pptr() == k
    }
}

exec fn f(p: PPtr<u64>, inv: Tracked<&LocalInvariant<PPtr<u64>, PointsTo<u64>, PtrPred>>)
    atomically (au) {
        () -> (),
    },
    requires inv@.constant() == p,
{
    let tracked mut stolen: Option<PointsTo<u64>> = None;
    loop
        invariant inv@.constant() == p,
        ensures stolen is Some, stolen->0.pptr() == p,
        decreases 0int,
    {
        open_local_invariant!(inv.borrow() => perm => {
            proof { stolen = Some(perm); }
            let _r = try_open_atomic_update!(au, x => { break; });
        });
    }
    open_local_invariant!(inv.borrow() => perm => {
        proof {
            broadcast use vstd::layout::layout_of_primitives;
            let tracked mut s = stolen.tracked_unwrap();
            s.is_distinct(&perm);
        }
    });
    runtime_assert(false);
}

fn main() {
    let (p, Tracked(perm)) = PPtr::<u64>::new(7u64);
    let tracked inv = LocalInvariant::<PPtr<u64>, PointsTo<u64>, PtrPred>::new(p, perm, 0);
    f(p, Tracked(&inv)) atomically |upd| {
        upd(());
    };
}

} // verus!
