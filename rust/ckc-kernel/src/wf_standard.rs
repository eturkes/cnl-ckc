use crate::k2_engine::vec_equal;
#[cfg(verus_keep_ghost)]
use crate::k2_sort::term_order_total;
use crate::k2_term::*;
#[cfg(verus_keep_ghost)]
use crate::mc_order::{strict, term_lt_trans};
#[cfg(verus_keep_ghost)]
use crate::mc_patient::ground_all_at;
use crate::wf_rules::*;
use crate::wf_terms::*;
#[cfg(verus_keep_ghost)]
use ckc_spec::engine::{args_lt, term_lt as below};
use ckc_spec::term::Term;
#[cfg(verus_keep_ghost)]
use ckc_spec::term::ground;
use vstd::prelude::*;

verus! {

// The standard order over a store: one node per term, so equal arguments are equal numbers and the
// first pair that differs decides.
proof fn args_first(xs: Seq<Term>, ys: Seq<Term>, i: int)
    requires
        xs.len() == ys.len(),
        0 <= i < xs.len(),
        forall|q: int| 0 <= q < i ==> #[trigger] xs[q] == ys[q],
        xs[i] != ys[i],
    ensures
        args_lt(xs, ys) == below(xs[i], ys[i]),
    decreases i,
{
    if i > 0 {
        let (x, y) = (xs.drop_first(), ys.drop_first());
        assert(xs[0] == ys[0]);
        assert forall|q: int| 0 <= q < i - 1 implies #[trigger] x[q] == y[q] by {
            assert(xs[q + 1] == ys[q + 1]);
        }
        args_first(x, y, i - 1);
    }
}

// Whether the term at a stands before the term at b.
pub fn before(s: &ETerms, a: usize, b: usize) -> (r: bool)
    requires
        terms_ok(s),
        a < s.arena.nodes@.len(),
        b < s.arena.nodes@.len(),
        ground(term_of(s.arena.nodes@, a)),
        ground(term_of(s.arena.nodes@, b)),
    ensures
        r == below(term_of(s.arena.nodes@, a), term_of(s.arena.nodes@, b)),
    decreases a,
{
    let ghost nodes = s.arena.nodes@;
    let ghost (ta, tb) = (term_of(nodes, a), term_of(nodes, b));
    proof {
        terms_arena(s);
        reveal(node_ok);
        assert(node_ok(nodes, a as int));
        assert(node_ok(nodes, b as int));
        assert(s.arena@[a as int] == ta && s.arena@[b as int] == tb);
    }
    if a == b {
        proof {
            term_lt_irreflexive(ta);
        }
        return false;
    }
    match (&s.arena.nodes[a].kind, &s.arena.nodes[b].kind) {
        (
            ENodeKind::Comp { name: f, child_roots: x, .. },
            ENodeKind::Comp { name: g, child_roots: y, .. },
        ) => {
            if x.len() == y.len() && vec_equal(f, g) {
                let ghost (xs, ys) = (ta->Comp_1, tb->Comp_1);
                proof {
                    kids_ok(nodes, a);
                    kids_ok(nodes, b);
                    assert(kids(nodes, a) == x@ && kids(nodes, b) == y@);
                    assert(ta == Term::Comp(f@, xs) && tb == Term::Comp(g@, ys));
                }
                let mut k = 0usize;
                while k < x.len() && x[k] == y[k]
                    invariant
                        k <= x@.len(),
                        x@.len() == y@.len(),
                        forall|q: int| 0 <= q < k ==> #[trigger] x@[q] == y@[q],
                    decreases x@.len() - k,
                {
                    k += 1;
                }
                proof {
                    assert forall|q: int| 0 <= q < k implies #[trigger] xs[q] == ys[q] by {
                        assert(x@[q] == y@[q]);
                        assert(term_of(nodes, kids(nodes, a)[q]) == xs[q]);
                        assert(term_of(nodes, kids(nodes, b)[q]) == ys[q]);
                    }
                }
                if k == x.len() {
                    proof {
                        assert(xs =~= ys);
                        same_node(s, a as int, b as int);
                    }
                    return false;
                }
                proof {
                    let q = k as int;
                    assert(child_roots_before(x@, a as int));
                    assert(x@[q] < a);
                    assert(term_of(nodes, kids(nodes, a)[q]) == xs[q]);
                    assert(term_of(nodes, kids(nodes, b)[q]) == ys[q]);
                    if xs[q] == ys[q] {
                        same_node(s, x@[q] as int, y@[q] as int);
                    }
                    args_first(xs, ys, q);
                    ground_all_at(xs, q);
                    ground_all_at(ys, q);
                }
                return before(s, x[k], y[k]);
            }
        },
        _ => {},
    }
    term_lt(&s.arena, a, b)
}

// --- sorted lists of nodes ---
pub open spec fn listed(nodes: Seq<ENode>, v: Seq<usize>) -> bool {
    forall|i: int|
        0 <= i < v.len() ==> (#[trigger] v[i]) < nodes.len() && ground(term_of(nodes, v[i]))
}

pub open spec fn terms_in(nodes: Seq<ENode>, v: Seq<usize>) -> Seq<Term> {
    v.map_values(|i: usize| term_of(nodes, i))
}

// Ground nodes in strictly increasing standard order.
pub open spec fn rising(nodes: Seq<ENode>, v: Seq<usize>) -> bool {
    listed(nodes, v) && strict(terms_in(nodes, v))
}

pub proof fn rising_grow(a: Seq<ENode>, b: Seq<ENode>, v: Seq<usize>)
    requires
        a.is_prefix_of(b),
        rising(a, v),
    ensures
        rising(b, v),
        terms_in(b, v) == terms_in(a, v),
{
    assert forall|i: int| 0 <= i < v.len() implies (#[trigger] v[i]) < b.len() && term_of(b, v[i])
        == term_of(a, v[i]) by {
        assert(b[v[i] as int] == a[v[i] as int]);
    }
    assert(terms_in(b, v) =~= terms_in(a, v));
}

// Every one of the first k is held.
spec fn kept(a: Seq<usize>, k: int, out: Seq<usize>) -> bool {
    forall|q: int| 0 <= q < k ==> out.contains(#[trigger] a[q])
}

spec fn drawn(out: Seq<usize>, a: Seq<usize>, b: Seq<usize>) -> bool {
    forall|q: int| 0 <= q < out.len() ==> a.contains(#[trigger] out[q]) || b.contains(out[q])
}

proof fn kept_push(a: Seq<usize>, k: int, out: Seq<usize>, x: usize)
    requires
        kept(a, k, out),
    ensures
        kept(a, k, out.push(x)),
        0 <= k < a.len() && a[k] == x ==> kept(a, k + 1, out.push(x)),
{
    let o = out.push(x);
    assert(o[out.len() as int] == x);
    assert forall|q: int| 0 <= q < k implies o.contains(#[trigger] a[q]) by {
        let w = choose|w: int| 0 <= w < out.len() && out[w] == a[q];
        assert(o[w] == a[q]);
    }
}

proof fn strict_push(ts: Seq<Term>, x: Term)
    requires
        strict(ts),
        ts.len() == 0 || below(ts.last(), x),
    ensures
        strict(ts.push(x)),
{
    let b = ts.push(x);
    assert forall|i: int, j: int| 0 <= i < j < b.len() implies below(
        #[trigger] b[i],
        #[trigger] b[j],
    ) by {
        if j < ts.len() {
            assert(below(ts[i], ts[j]));
        } else if i < ts.len() - 1 {
            assert(below(ts[i], ts[ts.len() - 1]));
            term_lt_trans(ts[i], ts.last(), x);
        }
    }
}

// The last of out stands before entry i of a.
spec fn ahead(nodes: Seq<ENode>, out: Seq<usize>, a: Seq<usize>, i: int) -> bool {
    out.len() > 0 && 0 <= i < a.len() ==> below(term_of(nodes, out.last()), term_of(nodes, a[i]))
}

// The union of two sorted lists, sorted, each node once.
pub fn merge(s: &ETerms, a: &Vec<usize>, b: &Vec<usize>) -> (out: Vec<usize>)
    requires
        terms_ok(s),
        rising(s.arena.nodes@, a@),
        rising(s.arena.nodes@, b@),
    ensures
        rising(s.arena.nodes@, out@),
        forall|x: usize| #[trigger] out@.contains(x) <==> a@.contains(x) || b@.contains(x),
{
    let ghost nodes = s.arena.nodes@;
    let ghost (ta, tb) = (terms_in(nodes, a@), terms_in(nodes, b@));
    let mut out: Vec<usize> = Vec::new();
    let (mut i, mut j) = (0usize, 0usize);
    proof {
        assert(terms_in(nodes, out@) =~= Seq::empty());
    }
    while i < a.len() || j < b.len()
        invariant
            terms_ok(s),
            nodes == s.arena.nodes@,
            rising(nodes, a@),
            rising(nodes, b@),
            ta == terms_in(nodes, a@),
            tb == terms_in(nodes, b@),
            rising(nodes, out@),
            i <= a@.len(),
            j <= b@.len(),
            ahead(nodes, out@, a@, i as int),
            ahead(nodes, out@, b@, j as int),
            kept(a@, i as int, out@),
            kept(b@, j as int, out@),
            drawn(out@, a@, b@),
        decreases (a@.len() - i) + (b@.len() - j),
    {
        let ghost o0 = out@;
        let (x, da, db) = if j >= b.len() {
            (a[i], true, false)
        } else if i >= a.len() {
            (b[j], false, true)
        } else if a[i] == b[j] {
            (a[i], true, true)
        } else if before(s, a[i], b[j]) {
            (a[i], true, false)
        } else {
            proof {
                let (t, u) = (term_of(nodes, a@[i as int]), term_of(nodes, b@[j as int]));
                term_order_total(t, u);
                if t == u {
                    same_node(s, a@[i as int] as int, b@[j as int] as int);
                }
            }
            (b[j], false, true)
        };
        out.push(x);
        proof {
            let t = term_of(nodes, x);
            assert(terms_in(nodes, out@) =~= terms_in(nodes, o0).push(t));
            if o0.len() > 0 {
                assert(terms_in(nodes, o0).last() == term_of(nodes, o0.last()));
            }
            strict_push(terms_in(nodes, o0), t);
            kept_push(a@, i as int, o0, x);
            kept_push(b@, j as int, o0, x);
            assert forall|q: int| 0 <= q < out@.len() implies a@.contains(#[trigger] out@[q])
                || b@.contains(out@[q]) by {
                if q < o0.len() {
                    assert(out@[q] == o0[q]);
                }
            }
            if da && i + 1 < a@.len() {
                assert(below(ta[i as int], ta[i + 1]));
            }
            if db && j + 1 < b@.len() {
                assert(below(tb[j as int], tb[j + 1]));
            }
        }
        if da {
            i += 1;
        }
        if db {
            j += 1;
        }
    }
    proof {
        assert forall|x: usize| #[trigger]
            out@.contains(x) <==> a@.contains(x) || b@.contains(x) by {
            if out@.contains(x) {
                let q = choose|q: int| 0 <= q < out@.len() && out@[q] == x;
                assert(a@.contains(out@[q]) || b@.contains(out@[q]));
            }
            if a@.contains(x) {
                let q = choose|q: int| 0 <= q < a@.len() && a@[q] == x;
                assert(out@.contains(a@[q]));
            }
            if b@.contains(x) {
                let q = choose|q: int| 0 <= q < b@.len() && b@[q] == x;
                assert(out@.contains(b@[q]));
            }
        }
    }
    out
}

spec fn among(v: Seq<usize>, lo: int, hi: int, x: usize) -> bool {
    exists|q: int| lo <= q < hi && #[trigger] v[q] == x
}

fn sort_part(s: &ETerms, v: &Vec<usize>, lo: usize, hi: usize) -> (out: Vec<usize>)
    requires
        terms_ok(s),
        listed(s.arena.nodes@, v@),
        lo < hi <= v@.len(),
    ensures
        rising(s.arena.nodes@, out@),
        forall|x: usize| #[trigger] out@.contains(x) <==> among(v@, lo as int, hi as int, x),
    decreases hi - lo,
{
    if hi - lo == 1 {
        let mut out: Vec<usize> = Vec::new();
        out.push(v[lo]);
        proof {
            assert forall|x: usize| #[trigger]
                out@.contains(x) <==> among(v@, lo as int, hi as int, x) by {
                assert(out@[0] == v@[lo as int]);
            }
        }
        return out;
    }
    let mid = lo + (hi - lo) / 2;
    let a = sort_part(s, v, lo, mid);
    let b = sort_part(s, v, mid, hi);
    let out = merge(s, &a, &b);
    proof {
        assert forall|x: usize| #[trigger]
            out@.contains(x) <==> among(v@, lo as int, hi as int, x) by {
            assert(out@.contains(x) <==> a@.contains(x) || b@.contains(x));
            assert(a@.contains(x) <==> among(v@, lo as int, mid as int, x));
            assert(b@.contains(x) <==> among(v@, mid as int, hi as int, x));
        }
    }
    out
}

// The nodes of v in standard order, each once.
pub fn sort(s: &ETerms, v: &Vec<usize>) -> (out: Vec<usize>)
    requires
        terms_ok(s),
        listed(s.arena.nodes@, v@),
    ensures
        rising(s.arena.nodes@, out@),
        forall|x: usize| #[trigger] out@.contains(x) <==> v@.contains(x),
{
    if v.len() == 0 {
        let out: Vec<usize> = Vec::new();
        proof {
            assert(terms_in(s.arena.nodes@, out@) =~= Seq::empty());
            assert(out@ =~= v@);
        }
        return out;
    }
    let out = sort_part(s, v, 0, v.len());
    proof {
        assert forall|x: usize| #[trigger] out@.contains(x) <==> v@.contains(x) by {
            assert(out@.contains(x) <==> among(v@, 0, v@.len() as int, x));
        }
    }
    out
}

} // verus!
