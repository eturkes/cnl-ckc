// Path order of a release's members (contract rsp D1): a merge sort over positions. `sort_members` puts a
// member behind every later one of the same path, so a merge that meets a tie takes the right part's first.
use crate::k4_bytes::less;
#[cfg(verus_keep_ghost)]
use crate::{k2_sort::bytes_order_total, mc_order::bytes_lt_trans};
#[cfg(verus_keep_ghost)]
use ckc_spec::engine::bytes_lt;
use ckc_spec::release::*;
use vstd::prelude::*;

verus! {

spec fn merged(a: Seq<Member>, b: Seq<Member>) -> Seq<Member>
    decreases a.len() + b.len(),
{
    if a.len() == 0 {
        b
    } else if b.len() == 0 {
        a
    } else if bytes_lt(a[0].path, b[0].path) {
        seq![a[0]] + merged(a.drop_first(), b)
    } else {
        seq![b[0]] + merged(a, b.drop_first())
    }
}

proof fn insert_cons(x: Member, h: Member, t: Seq<Member>)
    ensures
        insert_member(x, seq![h] + t) == if bytes_lt(x.path, h.path) {
            seq![x] + (seq![h] + t)
        } else {
            seq![h] + insert_member(x, t)
        },
{
    reveal_with_fuel(insert_member, 1);
    assert((seq![h] + t).drop_first() =~= t);
}

proof fn merged_cons(a: Member, p: Seq<Member>, b: Member, q: Seq<Member>)
    ensures
        merged(seq![a] + p, seq![b] + q) == if bytes_lt(a.path, b.path) {
            seq![a] + merged(p, seq![b] + q)
        } else {
            seq![b] + merged(seq![a] + p, q)
        },
{
    reveal_with_fuel(merged, 1);
    assert((seq![a] + p).drop_first() =~= p);
    assert((seq![b] + q).drop_first() =~= q);
}

// One step of the insertion sort runs before the merge or after it: the order is total + transitive,
// neither part has to be sorted.
proof fn insert_merged(x: Member, p: Seq<Member>, q: Seq<Member>)
    ensures
        insert_member(x, merged(p, q)) == merged(insert_member(x, p), q),
    decreases p.len() + q.len(),
{
    if q.len() == 0 {
        reveal_with_fuel(merged, 1);
        reveal_with_fuel(insert_member, 1);
    } else if p.len() == 0 {
        let (b, rest) = (q[0], q.drop_first());
        assert(q =~= seq![b] + rest);
        assert(insert_member(x, p) == seq![x]) by {
            reveal_with_fuel(insert_member, 1);
        }
        assert(seq![x] =~= seq![x] + p);
        merged_cons(x, p, b, rest);
        insert_cons(x, b, rest);
        insert_merged(x, p, rest);
        reveal_with_fuel(merged, 1);
    } else {
        let (a, b) = (p[0], q[0]);
        let (l, r) = (p.drop_first(), q.drop_first());
        assert(p =~= seq![a] + l);
        assert(q =~= seq![b] + r);
        merged_cons(a, l, b, r);
        insert_cons(x, a, l);
        let behind = insert_member(x, l);
        if bytes_lt(a.path, b.path) {
            insert_cons(x, a, merged(l, q));
            insert_merged(x, l, q);
            merged_cons(a, behind, b, r);
            if bytes_lt(x.path, a.path) {
                bytes_lt_trans(x.path, a.path, b.path);
                merged_cons(x, p, b, r);
            }
        } else {
            insert_cons(x, b, merged(p, r));
            insert_merged(x, p, r);
            if bytes_lt(x.path, b.path) {
                bytes_order_total(a.path, b.path);
                if b.path != a.path {
                    bytes_lt_trans(x.path, b.path, a.path);
                }
                merged_cons(x, p, b, r);
            } else if bytes_lt(x.path, a.path) {
                merged_cons(x, p, b, r);
            } else {
                merged_cons(a, behind, b, r);
            }
        }
    }
}

proof fn sort_split(a: Seq<Member>, b: Seq<Member>)
    ensures
        sort_members(a + b) == merged(sort_members(a), sort_members(b)),
    decreases a.len(),
{
    reveal_with_fuel(sort_members, 1);
    if a.len() == 0 {
        assert(a + b =~= b);
        reveal_with_fuel(merged, 1);
    } else {
        assert((a + b).drop_first() =~= a.drop_first() + b);
        sort_split(a.drop_first(), b);
        insert_merged(a[0], sort_members(a.drop_first()), sort_members(b));
    }
}

spec fn at(ms: Seq<EMember>, order: Seq<usize>) -> Seq<Member> {
    order.map_values(|k: usize| ms[k as int]@)
}

spec fn within(ms: Seq<EMember>, order: Seq<usize>) -> bool {
    forall|i: int| 0 <= i < order.len() ==> (#[trigger] order[i]) < ms.len()
}

fn merge(ms: &Vec<EMember>, a: &Vec<usize>, b: &Vec<usize>) -> (out: Vec<usize>)
    requires
        within(ms@, a@),
        within(ms@, b@),
    ensures
        within(ms@, out@),
        at(ms@, out@) == merged(at(ms@, a@), at(ms@, b@)),
{
    let ghost (p, q) = (at(ms@, a@), at(ms@, b@));
    let mut out: Vec<usize> = Vec::new();
    let (mut i, mut j) = (0usize, 0usize);
    proof {
        assert(p.skip(0) =~= p && q.skip(0) =~= q);
        assert(at(ms@, out@) + merged(p, q) =~= merged(p, q));
    }
    while i < a.len() || j < b.len()
        invariant
            within(ms@, a@),
            within(ms@, b@),
            p == at(ms@, a@),
            q == at(ms@, b@),
            i <= a.len(),
            j <= b.len(),
            within(ms@, out@),
            at(ms@, out@) + merged(p.skip(i as int), q.skip(j as int)) == merged(p, q),
        decreases (a.len() - i) + (b.len() - j),
    {
        let left = if i >= a.len() {
            false
        } else if j >= b.len() {
            true
        } else {
            less(&ms[a[i]].path, &ms[b[j]].path)
        };
        let k = if left {
            a[i]
        } else {
            b[j]
        };
        let ghost (was, x) = (at(ms@, out@), ms@[k as int]@);
        let ghost (l, r) = (p.skip(i as int), q.skip(j as int));
        out.push(k);
        proof {
            reveal_with_fuel(merged, 2);
            assert(at(ms@, out@) =~= was.push(x));
            let rest = if left {
                assert(l[0] == x);
                assert(l.drop_first() =~= p.skip(i + 1));
                merged(l.drop_first(), r)
            } else {
                assert(r[0] == x);
                assert(r.drop_first() =~= q.skip(j + 1));
                merged(l, r.drop_first())
            };
            assert(merged(l, r) =~= seq![x] + rest);
            assert(was.push(x) + rest =~= was + (seq![x] + rest));
        }
        if left {
            i += 1;
        } else {
            j += 1;
        }
    }
    proof {
        reveal_with_fuel(merged, 1);
        assert(merged(p.skip(i as int), q.skip(j as int)) =~= Seq::empty());
    }
    out
}

fn sort_part(ms: &Vec<EMember>, lo: usize, hi: usize) -> (out: Vec<usize>)
    requires
        lo < hi <= ms.len(),
    ensures
        within(ms@, out@),
        at(ms@, out@) == sort_members(members(ms@).subrange(lo as int, hi as int)),
    decreases hi - lo,
{
    let ghost all = members(ms@);
    if hi - lo == 1 {
        let out = vec![lo];
        proof {
            let one = all.subrange(lo as int, hi as int);
            reveal_with_fuel(sort_members, 2);
            reveal_with_fuel(insert_member, 1);
            assert(one.drop_first() =~= Seq::empty());
            assert(at(ms@, out@) =~= seq![one[0]]);
        }
        return out;
    }
    let mid = lo + (hi - lo) / 2;
    let a = sort_part(ms, lo, mid);
    let b = sort_part(ms, mid, hi);
    proof {
        let (x, y) = (all.subrange(lo as int, mid as int), all.subrange(mid as int, hi as int));
        assert(all.subrange(lo as int, hi as int) =~= x + y);
        sort_split(x, y);
    }
    merge(ms, &a, &b)
}

pub fn sorted(ms: &Vec<EMember>) -> (r: Vec<EMember>)
    ensures
        members(r@) == sort_members(members(ms@)),
{
    let mut r = Vec::new();
    if ms.len() == 0 {
        proof {
            reveal_with_fuel(sort_members, 1);
            assert(members(r@) =~= members(ms@));
        }
        return r;
    }
    let order = sort_part(ms, 0, ms.len());
    proof {
        assert(members(ms@).subrange(0, ms.len() as int) =~= members(ms@));
    }
    let mut i = 0usize;
    while i < order.len()
        invariant
            i <= order.len(),
            within(ms@, order@),
            members(r@) =~= at(ms@, order@).take(i as int),
        decreases order.len() - i,
    {
        let x = crate::release_rows::clone_member(&ms[order[i]]);
        let ghost was = members(r@);
        r.push(x);
        proof {
            let all = at(ms@, order@);
            assert(members(r@) =~= was.push(x@));
            assert(all.take(i + 1) =~= all.take(i as int).push(all[i as int]));
        }
        i += 1;
    }
    proof {
        assert(at(ms@, order@).take(i as int) =~= at(ms@, order@));
    }
    r
}

} // verus!
