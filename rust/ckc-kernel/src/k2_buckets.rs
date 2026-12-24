// Positions by the hash of what stands there (contract kca D9): a bucket only routes, its reader
// compares the exact keys, so a collision costs time, never a result.
#[cfg(verus_keep_ghost)]
use crate::k2_index::increasing;
use crate::ord_map::OrdMap;
use vstd::prelude::*;

verus! {

pub struct EBuckets {
    pub lists: OrdMap<u64, Vec<usize>>,
}

pub open spec fn bucket(b: EBuckets, h: u64) -> Seq<usize> {
    if b.lists@.contains_key(h) {
        b.lists@[h]@
    } else {
        Seq::empty()
    }
}

// The positions of h among the hashes, rising.
pub open spec fn exact(list: Seq<usize>, hs: Seq<u64>, h: u64) -> bool {
    &&& increasing(list)
    &&& forall|i: int|
        0 <= i < list.len() ==> (#[trigger] list[i] as int) < hs.len() && hs[list[i] as int] == h
    &&& forall|k: int| 0 <= k < hs.len() && #[trigger] hs[k] == h ==> list.contains(k as usize)
}

pub open spec fn bucketed(b: EBuckets, hs: Seq<u64>) -> bool {
    &&& hs.len() <= usize::MAX
    &&& forall|h: u64| exact(#[trigger] bucket(b, h), hs, h)
}

pub fn no_buckets() -> (b: EBuckets)
    ensures
        bucketed(b, Seq::empty()),
{
    let b = EBuckets { lists: OrdMap::new() };
    proof {
        assert forall|h: u64| exact(#[trigger] bucket(b, h), Seq::<u64>::empty(), h) by {
            assert(bucket(b, h) =~= Seq::<usize>::empty());
        }
    }
    b
}

// Position n, the next one, has hash h.
pub fn put(b: &mut EBuckets, h: u64, n: usize, Ghost(hs): Ghost<Seq<u64>>)
    requires
        bucketed(*old(b), hs),
        n == hs.len(),
        n < usize::MAX,
    ensures
        bucketed(*final(b), hs.push(h)),
{
    let ghost before = *b;
    let mut list = match b.lists.remove(&h) {
        Some(list) => list,
        None => Vec::new(),
    };
    let ghost was = list@;
    proof {
        assert(was =~= bucket(before, h));
        assert(exact(was, hs, h));
    }
    list.push(n);
    let ghost now = list@;
    let _ = b.lists.insert(h, list);
    proof {
        let hs2 = hs.push(h);
        assert forall|g: u64| exact(#[trigger] bucket(*b, g), hs2, g) by {
            let l = bucket(*b, g);
            if g == h {
                assert(l == now);
                assert forall|i: int| 0 <= i < l.len() implies (#[trigger] l[i] as int) < hs2.len()
                    && hs2[l[i] as int] == g by {
                    if i < was.len() {
                        assert(l[i] == was[i]);
                    }
                }
                assert forall|k: int|
                    0 <= k < hs2.len() && #[trigger] hs2[k] == g implies l.contains(k as usize) by {
                    if k < hs.len() {
                        assert(hs[k] == g);
                        let i = choose|i: int| 0 <= i < was.len() && was[i] == k as usize;
                        assert(l[i] == k as usize);
                    } else {
                        assert(l[was.len() as int] == n);
                    }
                }
            } else {
                assert(l == bucket(before, g));
                assert(exact(l, hs, g));
                assert forall|k: int|
                    0 <= k < hs2.len() && #[trigger] hs2[k] == g implies l.contains(k as usize) by {
                    assert(hs[k] == g);
                }
            }
        }
    }
}

pub fn listed(b: &EBuckets, h: u64) -> (out: Option<&Vec<usize>>)
    ensures
        match out {
            Some(list) => list@ == bucket(*b, h),
            None => bucket(*b, h).len() == 0,
        },
{
    b.lists.get(&h)
}

} // verus!
