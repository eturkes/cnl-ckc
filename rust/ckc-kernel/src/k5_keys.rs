// Byte strings by position (contract rsm D1): a hash routes, the exact bytes decide.
#[cfg(verus_keep_ghost)]
use crate::k2_index::{fold_bytes, increasing};
use crate::{k2_buckets::*, k2_index::fold_exec, k5_bytes as b};
use vstd::prelude::*;

verus! {

pub struct EKeys {
    pub keys: Vec<Vec<u8>>,
    pub at: EBuckets,
}

pub open spec fn hashes(xs: Seq<Seq<u8>>) -> Seq<u64> {
    xs.map_values(|x: Seq<u8>| fold_bytes(x, 0))
}

pub open spec fn keyed(k: EKeys) -> bool {
    bucketed(k.at, hashes(b::views(k.keys@)))
}

pub fn keys(xs: Vec<Vec<u8>>) -> (out: EKeys)
    ensures
        keyed(out),
        out.keys@ == xs@,
{
    let mut at = no_buckets();
    let ghost all = hashes(b::views(xs@));
    proof {
        assert(all.take(0) =~= Seq::empty());
    }
    let mut i = 0usize;
    while i < xs.len()
        invariant
            i <= xs.len(),
            all == hashes(b::views(xs@)),
            bucketed(at, all.take(i as int)),
        decreases xs.len() - i,
    {
        let h = fold_exec(&xs[i], 0);
        put(&mut at, h, i, Ghost(all.take(i as int)));
        proof {
            assert(all.take(i as int + 1) =~= all.take(i as int).push(h));
        }
        i += 1;
    }
    proof {
        assert(all.take(i as int) =~= all);
    }
    EKeys { keys: xs, at }
}

// The first two positions of x, as far as there are any.
pub open spec fn positions(xs: Seq<Seq<u8>>, x: Seq<u8>, r: (Option<usize>, bool)) -> bool {
    match r.0 {
        Some(i) => {
            &&& i < xs.len()
            &&& xs[i as int] == x
            &&& forall|j: int| 0 <= j < i ==> xs[j] != x
            &&& r.1 == exists|j: int| i < j < xs.len() && xs[j] == x
        },
        None => !r.1 && forall|j: int| 0 <= j < xs.len() ==> xs[j] != x,
    }
}

pub fn find(k: &EKeys, x: &Vec<u8>) -> (out: (Option<usize>, bool))
    requires
        keyed(*k),
    ensures
        positions(b::views(k.keys@), x@, out),
{
    let ghost xs = b::views(k.keys@);
    let ghost hs = hashes(xs);
    let h = fold_exec(x, 0);
    let list = match listed(&k.at, h) {
        Some(list) => list,
        None => {
            proof {
                assert(exact(bucket(k.at, h), hs, h));
                assert forall|j: int| 0 <= j < xs.len() implies xs[j] != x@ by {
                    if xs[j] == x@ {
                        assert(hs[j] == h);
                    }
                }
            }
            return (None, false);
        },
    };
    proof {
        assert(exact(bucket(k.at, h), hs, h));
    }
    let mut first: Option<usize> = None;
    let ghost mut at: int = 0;
    let mut p = 0usize;
    while p < list.len()
        invariant
            keyed(*k),
            xs == b::views(k.keys@),
            hs == hashes(xs),
            h == fold_bytes(x@, 0),
            exact(list@, hs, h),
            p <= list.len(),
            match first {
                Some(i) => 0 <= at < p && list@[at] == i && xs[i as int] == x@,
                None => true,
            },
            forall|q: int|
                0 <= q < p && !(first is Some && q == at) ==> xs[(#[trigger] list@[q]) as int]
                    != x@,
        decreases list.len() - p,
    {
        let i = list[p];
        proof {
            assert((list@[p as int] as int) < hs.len());
        }
        if b::equal(&k.keys[i], x) {
            if first.is_some() {
                proof {
                    let f = first->0;
                    assert(f < i);
                    assert forall|j: int| 0 <= j < f implies xs[j] != x@ by {
                        if xs[j] == x@ {
                            before(list@, hs, xs, h, x@, j);
                            let q = choose|q: int| 0 <= q < list@.len() && list@[q] == j as usize;
                            assert(list@[q] < list@[at]);
                            assert(q < at);
                        }
                    }
                }
                return (first, true);
            }
            first = Some(i);
            proof {
                at = p as int;
            }
        }
        p += 1;
    }
    proof {
        assert forall|j: int| 0 <= j < xs.len() && !(first is Some && j == first->0) implies xs[j]
            != x@ by {
            if xs[j] == x@ {
                before(list@, hs, xs, h, x@, j);
                let q = choose|q: int| 0 <= q < list@.len() && list@[q] == j as usize;
                assert(xs[list@[q] as int] == x@);
            }
        }
    }
    (first, false)
}

proof fn before(list: Seq<usize>, hs: Seq<u64>, xs: Seq<Seq<u8>>, h: u64, x: Seq<u8>, j: int)
    requires
        hs == hashes(xs),
        h == fold_bytes(x, 0),
        exact(list, hs, h),
        hs.len() <= usize::MAX,
        0 <= j < xs.len(),
        xs[j] == x,
    ensures
        list.contains(j as usize),
{
    assert(hs[j] == h);
}

} // verus!
