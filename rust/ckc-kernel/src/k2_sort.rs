use crate::k2_term::{ETermArena, term_lt};
#[cfg(verus_keep_ghost)]
use crate::k2_term::{arena_ok, root_ok, term_lt_irreflexive};
#[cfg(verus_keep_ghost)]
use crate::mc_order::{le, le_trans, msort_sorted, sorted, term_lt_trans};
#[cfg(verus_keep_ghost)]
use ckc_spec::term::Term;
#[cfg(verus_keep_ghost)]
use vstd::assert_seqs_equal;
use vstd::prelude::*;

verus! {

pub open spec fn root_terms(arena: &ETermArena, roots: Seq<usize>) -> Seq<Term> {
    roots.map_values(|root: usize| arena@[root as int])
}

pub open spec fn roots_ok(arena: &ETermArena, roots: Seq<usize>) -> bool {
    arena_ok(arena) && forall|i: int| 0 <= i < roots.len() ==> roots[i] < arena.nodes@.len()
}

pub open spec fn roots_ground(arena: &ETermArena, roots: Seq<usize>) -> bool {
    forall|i: int| 0 <= i < roots.len() ==> ckc_spec::term::ground(arena@[roots[i] as int])
}

pub proof fn bytes_order_total(a: Seq<u8>, b: Seq<u8>)
    ensures
        a == b || ckc_spec::engine::bytes_lt(a, b) || ckc_spec::engine::bytes_lt(b, a),
    decreases a.len() + b.len(),
{
    reveal_with_fuel(ckc_spec::engine::bytes_lt, 2);
    if a.len() == 0 {
    } else if b.len() == 0 {
    } else if a[0] == b[0] {
        bytes_order_total(a.drop_first(), b.drop_first());
        if a.drop_first() == b.drop_first() {
            assert_seqs_equal!(a == seq![a[0]] + a.drop_first());
            assert_seqs_equal!(b == seq![b[0]] + b.drop_first());
            assert_seqs_equal!(a == b);
        }
    } else if a[0] < b[0] {
    } else {
        assert(a[0] > b[0]);
    }
}

pub proof fn term_order_total(a: Term, b: Term)
    ensures
        a == b || ckc_spec::engine::term_lt(a, b) || ckc_spec::engine::term_lt(b, a),
    decreases a,
{
    reveal(ckc_spec::engine::rank);
    reveal_with_fuel(ckc_spec::engine::term_lt, 2);
    if ckc_spec::engine::rank(a) != ckc_spec::engine::rank(b) {
    } else {
        match (a, b) {
            (Term::Atom(x), Term::Atom(y)) => {
                bytes_order_total(x, y);
            },
            (Term::Comp(n, xs), Term::Comp(m, ys)) => {
                if xs.len() == ys.len() && n == m {
                    args_order_total(xs, ys);
                } else if xs.len() == ys.len() {
                    bytes_order_total(n, m);
                }
            },
            _ => {},
        }
    }
}

proof fn args_order_total(xs: Seq<Term>, ys: Seq<Term>)
    requires
        xs.len() == ys.len(),
    ensures
        xs == ys || ckc_spec::engine::args_lt(xs, ys) || ckc_spec::engine::args_lt(ys, xs),
    decreases xs,
{
    reveal_with_fuel(ckc_spec::engine::args_lt, 2);
    if xs.len() == 0 {
        assert_seqs_equal!(xs == ys);
    } else if xs[0] == ys[0] {
        args_order_total(xs.drop_first(), ys.drop_first());
        if xs.drop_first() == ys.drop_first() {
            assert_seqs_equal!(xs == seq![xs[0]] + xs.drop_first());
            assert_seqs_equal!(ys == seq![ys[0]] + ys.drop_first());
            assert_seqs_equal!(xs == ys);
        }
    } else {
        term_order_total(xs[0], ys[0]);
    }
}

pub fn term_equal(arena: &ETermArena, left: usize, right: usize) -> (equal: bool)
    requires
        root_ok(arena, left),
        root_ok(arena, right),
        ckc_spec::term::ground(arena@[left as int]),
        ckc_spec::term::ground(arena@[right as int]),
    ensures
        equal == (arena@[left as int] == arena@[right as int]),
{
    let less = term_lt(arena, left, right);
    if less {
        proof {
            if arena@[left as int] == arena@[right as int] {
                term_lt_irreflexive(arena@[left as int]);
            }
        }
        false
    } else {
        let greater = term_lt(arena, right, left);
        if greater {
            proof {
                if arena@[left as int] == arena@[right as int] {
                    term_lt_irreflexive(arena@[left as int]);
                }
            }
            false
        } else {
            proof {
                term_order_total(arena@[left as int], arena@[right as int]);
            }
            true
        }
    }
}

// --- merge sort (contract kca D2) ---
// Pushed roots keep the list's shape.
proof fn roots_push(arena: &ETermArena, roots: Seq<usize>, root: usize)
    requires
        roots_ok(arena, roots),
        roots_ground(arena, roots),
        root_ok(arena, root),
        ckc_spec::term::ground(arena@[root as int]),
    ensures
        roots_ok(arena, roots.push(root)),
        roots_ground(arena, roots.push(root)),
        root_terms(arena, roots.push(root)) == root_terms(arena, roots).push(arena@[root as int]),
{
    assert forall|i: int| 0 <= i < roots.push(root).len() implies roots.push(root)[i]
        < arena.nodes@.len() && ckc_spec::term::ground(arena@[roots.push(root)[i] as int]) by {
        if i < roots.len() {
            assert(roots.push(root)[i] == roots[i]);
        }
    }
    assert_seqs_equal!(root_terms(arena, roots.push(root)) == root_terms(arena, roots).push(arena@[root as int]));
}

proof fn insert_multiset(x: Term, s: Seq<Term>)
    ensures
        ckc_spec::engine::insert_sorted(x, s).to_multiset() =~= s.to_multiset().insert(x),
    decreases s.len(),
{
    broadcast use {vstd::multiset::group_multiset_axioms, vstd::seq_lib::group_to_multiset_ensures};

    reveal_with_fuel(ckc_spec::engine::insert_sorted, 1);
    if s.len() > 0 && ckc_spec::engine::term_lt(s[0], x) {
        let rest = s.drop_first();
        insert_multiset(x, rest);
        let tail = ckc_spec::engine::insert_sorted(x, rest);
        assert(seq![s[0]] + tail =~= tail.insert(0, s[0]));
        assert(s =~= rest.insert(0, s[0]));
    } else {
        assert(seq![x] + s =~= s.insert(0, x));
    }
}

proof fn msort_multiset(s: Seq<Term>)
    ensures
        ckc_spec::engine::msort(s).to_multiset() =~= s.to_multiset(),
    decreases s.len(),
{
    broadcast use {vstd::multiset::group_multiset_axioms, vstd::seq_lib::group_to_multiset_ensures};

    reveal_with_fuel(ckc_spec::engine::msort, 1);
    if s.len() > 0 {
        let rest = s.drop_first();
        msort_multiset(rest);
        insert_multiset(s[0], ckc_spec::engine::msort(rest));
        assert(s =~= rest.insert(0, s[0]));
    }
}

// The one sorted permutation: the spec's insertion sort, whatever algorithm found it.
proof fn msort_unique(s: Seq<Term>, out: Seq<Term>)
    requires
        sorted(out),
        out.to_multiset() == s.to_multiset(),
    ensures
        out == ckc_spec::engine::msort(s),
{
    let order = |a: Term, b: Term| le(a, b);
    msort_multiset(s);
    msort_sorted(s);
    assert(vstd::relations::total_ordering(order)) by {
        assert forall|a: Term, b: Term| #[trigger] order(a, b) && #[trigger] order(b, a) implies a
            == b by {
            if a != b {
                term_lt_trans(a, b, a);
                term_lt_irreflexive(a);
            }
        }
        assert forall|a: Term, b: Term, c: Term| #[trigger]
            order(a, b) && #[trigger] order(b, c) implies order(a, c) by {
            le_trans(a, b, c);
        }
        assert forall|a: Term, b: Term| #[trigger] order(a, b) || #[trigger] order(b, a) by {
            term_order_total(a, b);
        }
    }
    assert(vstd::relations::sorted_by(out, order));
    assert(vstd::relations::sorted_by(ckc_spec::engine::msort(s), order));
    vstd::seq_lib::lemma_sorted_unique(out, ckc_spec::engine::msort(s), order);
}

// Every term of `out` stands at or before entry k of the sorted list.
spec fn below_rest(out: Seq<Term>, list: Seq<Term>, k: int) -> bool {
    forall|q: int| 0 <= q < out.len() && 0 <= k < list.len() ==> le(#[trigger] out[q], list[k])
}

proof fn below_push(out: Seq<Term>, x: Term, list: Seq<Term>, k: int, to: int)
    requires
        sorted(list),
        below_rest(out, list, k),
        0 <= k <= to,
        k < list.len() ==> le(x, list[k]),
    ensures
        below_rest(out.push(x), list, to),
{
    let o = out.push(x);
    if to < list.len() {
        assert forall|q: int| 0 <= q < o.len() implies le(#[trigger] o[q], list[to]) by {
            if q < out.len() {
                assert(o[q] == out[q]);
            }
            assert(le(o[q], list[k]));
            if k < to {
                assert(le(list[k], list[to]));
                le_trans(o[q], list[k], list[to]);
            }
        }
    }
}

proof fn sorted_push(out: Seq<Term>, x: Term)
    requires
        sorted(out),
        forall|q: int| 0 <= q < out.len() ==> le(#[trigger] out[q], x),
    ensures
        sorted(out.push(x)),
{
    let o = out.push(x);
    assert forall|i: int, j: int| 0 <= i < j < o.len() implies le(
        #[trigger] o[i],
        #[trigger] o[j],
    ) by {
        assert(o[i] == out[i]);
        if j < out.len() {
            assert(o[j] == out[j]);
        }
    }
}

proof fn take_multiset(s: Seq<Term>, i: int)
    requires
        0 <= i < s.len(),
    ensures
        s.take(i + 1).to_multiset() == s.take(i).to_multiset().insert(s[i]),
{
    broadcast use vstd::seq_lib::group_to_multiset_ensures;

    assert(s.take(i + 1) =~= s.take(i).push(s[i]));
}

fn merge(arena: &ETermArena, a: &Vec<usize>, b: &Vec<usize>) -> (out: Vec<usize>)
    requires
        roots_ok(arena, a@),
        roots_ground(arena, a@),
        roots_ok(arena, b@),
        roots_ground(arena, b@),
        sorted(root_terms(arena, a@)),
        sorted(root_terms(arena, b@)),
    ensures
        roots_ok(arena, out@),
        roots_ground(arena, out@),
        sorted(root_terms(arena, out@)),
        root_terms(arena, out@).to_multiset() == root_terms(arena, a@).to_multiset().add(
            root_terms(arena, b@).to_multiset(),
        ),
{
    let ghost (ta, tb) = (root_terms(arena, a@), root_terms(arena, b@));
    let mut out: Vec<usize> = Vec::new();
    let (mut i, mut j) = (0usize, 0usize);
    proof {
        broadcast use {
            vstd::multiset::group_multiset_axioms,
            vstd::seq_lib::group_to_multiset_ensures,
        };

        assert(root_terms(arena, out@) =~= Seq::empty());
        assert(ta.take(0) =~= Seq::empty() && tb.take(0) =~= Seq::empty());
        assert(root_terms(arena, out@).to_multiset() =~= ta.take(0).to_multiset().add(
            tb.take(0).to_multiset(),
        ));
    }
    while i < a.len() || j < b.len()
        invariant
            roots_ok(arena, a@),
            roots_ground(arena, a@),
            roots_ok(arena, b@),
            roots_ground(arena, b@),
            ta == root_terms(arena, a@),
            tb == root_terms(arena, b@),
            sorted(ta),
            sorted(tb),
            i <= a.len(),
            j <= b.len(),
            roots_ok(arena, out@),
            roots_ground(arena, out@),
            sorted(root_terms(arena, out@)),
            below_rest(root_terms(arena, out@), ta, i as int),
            below_rest(root_terms(arena, out@), tb, j as int),
            root_terms(arena, out@).to_multiset() == ta.take(i as int).to_multiset().add(
                tb.take(j as int).to_multiset(),
            ),
        decreases (a.len() - i) + (b.len() - j),
    {
        let left = if i >= a.len() {
            false
        } else if j >= b.len() {
            true
        } else {
            !term_lt(arena, b[j], a[i])
        };
        let ghost was = root_terms(arena, out@);
        let root = if left {
            a[i]
        } else {
            b[j]
        };
        let ghost x = arena@[root as int];
        proof {
            if left {
                assert(x == ta[i as int]);
                take_multiset(ta, i as int);
                if j < b.len() {
                    assert(tb[j as int] == arena@[b@[j as int] as int]);
                    term_order_total(x, tb[j as int]);
                }
                below_push(was, x, ta, i as int, i as int + 1);
                below_push(was, x, tb, j as int, j as int);
            } else {
                assert(x == tb[j as int]);
                take_multiset(tb, j as int);
                if i < a.len() {
                    assert(ta[i as int] == arena@[a@[i as int] as int]);
                }
                below_push(was, x, ta, i as int, i as int);
                below_push(was, x, tb, j as int, j as int + 1);
            }
            sorted_push(was, x);
            roots_push(arena, out@, root);
        }
        out.push(root);
        proof {
            broadcast use {
                vstd::multiset::group_multiset_axioms,
                vstd::seq_lib::group_to_multiset_ensures,
            };

            let (ma, mb) = (ta.take(i as int).to_multiset(), tb.take(j as int).to_multiset());
            assert(root_terms(arena, out@).to_multiset() =~= ma.add(mb).insert(x));
            if left {
                assert(ma.add(mb).insert(x) =~= ma.insert(x).add(mb));
            } else {
                assert(ma.add(mb).insert(x) =~= ma.add(mb.insert(x)));
            }
        }
        if left {
            i += 1;
        } else {
            j += 1;
        }
    }
    proof {
        assert(ta.take(i as int) =~= ta && tb.take(j as int) =~= tb);
    }
    out
}

fn sort_part(arena: &ETermArena, roots: &Vec<usize>, lo: usize, hi: usize) -> (out: Vec<usize>)
    requires
        roots_ok(arena, roots@),
        roots_ground(arena, roots@),
        lo < hi <= roots.len(),
    ensures
        roots_ok(arena, out@),
        roots_ground(arena, out@),
        sorted(root_terms(arena, out@)),
        root_terms(arena, out@).to_multiset() == root_terms(arena, roots@).subrange(
            lo as int,
            hi as int,
        ).to_multiset(),
    decreases hi - lo,
{
    let ghost terms = root_terms(arena, roots@);
    if hi - lo == 1 {
        let mut out: Vec<usize> = Vec::new();
        out.push(roots[lo]);
        proof {
            assert(root_terms(arena, out@) =~= terms.subrange(lo as int, hi as int));
        }
        return out;
    }
    let mid = lo + (hi - lo) / 2;
    let a = sort_part(arena, roots, lo, mid);
    let b = sort_part(arena, roots, mid, hi);
    let out = merge(arena, &a, &b);
    proof {
        let (x, y) = (terms.subrange(lo as int, mid as int), terms.subrange(mid as int, hi as int));
        assert(terms.subrange(lo as int, hi as int) =~= x + y);
        vstd::seq_lib::lemma_multiset_commutative(x, y);
    }
    out
}

pub fn msort(arena: &ETermArena, roots: &Vec<usize>) -> (out: Vec<usize>)
    requires
        roots_ok(arena, roots@),
        roots_ground(arena, roots@),
    ensures
        roots_ok(arena, out@),
        roots_ground(arena, out@),
        root_terms(arena, out@) == ckc_spec::engine::msort(root_terms(arena, roots@)),
{
    if roots.len() == 0 {
        let out: Vec<usize> = Vec::new();
        proof {
            reveal_with_fuel(ckc_spec::engine::msort, 1);
            assert(root_terms(arena, out@) =~= Seq::empty());
        }
        return out;
    }
    let out = sort_part(arena, roots, 0, roots.len());
    proof {
        let terms = root_terms(arena, roots@);
        assert(terms.subrange(0, roots.len() as int) =~= terms);
        msort_unique(terms, root_terms(arena, out@));
    }
    out
}

proof fn dedup_step(x: Term, tail: Seq<Term>)
    ensures
        ckc_spec::engine::dedup(seq![x] + tail) == if tail.len() == 0 {
            seq![x]
        } else if x == tail[0] {
            ckc_spec::engine::dedup(tail)
        } else {
            seq![x] + ckc_spec::engine::dedup(tail)
        },
{
    reveal_with_fuel(ckc_spec::engine::dedup, 2);
    if tail.len() > 0 {
        assert((seq![x] + tail).drop_first() == tail);
    }
}

fn dedup_roots(arena: &ETermArena, sorted: &Vec<usize>) -> (out: Vec<usize>)
    requires
        roots_ok(arena, sorted@),
        roots_ground(arena, sorted@),
    ensures
        roots_ok(arena, out@),
        roots_ground(arena, out@),
        root_terms(arena, out@) == ckc_spec::engine::dedup(root_terms(arena, sorted@)),
{
    let ghost terms = root_terms(arena, sorted@);
    let mut out: Vec<usize> = Vec::new();
    let mut i = 0usize;
    proof {
        assert(terms.skip(0) =~= terms);
        assert(root_terms(arena, out@) + ckc_spec::engine::dedup(terms) =~= ckc_spec::engine::dedup(
            terms,
        ));
    }
    while i < sorted.len()
        invariant
            roots_ok(arena, sorted@),
            roots_ground(arena, sorted@),
            terms == root_terms(arena, sorted@),
            i <= sorted.len(),
            roots_ok(arena, out@),
            roots_ground(arena, out@),
            root_terms(arena, out@) + ckc_spec::engine::dedup(terms.skip(i as int))
                == ckc_spec::engine::dedup(terms),
        decreases sorted.len() - i,
    {
        let repeated = i + 1 < sorted.len() && term_equal(arena, sorted[i], sorted[i + 1]);
        let ghost (was, tail) = (root_terms(arena, out@), terms.skip(i as int + 1));
        proof {
            let x = terms[i as int];
            assert(terms.skip(i as int) =~= seq![x] + tail);
            dedup_step(x, tail);
            if i + 1 < sorted.len() {
                assert(tail[0] == terms[i as int + 1]);
            } else {
                assert(tail =~= Seq::empty());
                reveal_with_fuel(ckc_spec::engine::dedup, 1);
            }
            roots_push(arena, out@, sorted@[i as int]);
        }
        if !repeated {
            out.push(sorted[i]);
            proof {
                let x = terms[i as int];
                assert(was.push(x) + ckc_spec::engine::dedup(tail) =~= was + (seq![x]
                    + ckc_spec::engine::dedup(tail)));
            }
        }
        i += 1;
    }
    proof {
        assert(terms.skip(i as int) =~= Seq::empty());
        reveal_with_fuel(ckc_spec::engine::dedup, 1);
        assert(root_terms(arena, out@) + Seq::<Term>::empty() =~= root_terms(arena, out@));
    }
    out
}

#[verifier::rlimit(5000)]
pub fn sort_unique(arena: &ETermArena, roots: &Vec<usize>) -> (out: Vec<usize>)
    requires
        roots_ok(arena, roots@),
        roots_ground(arena, roots@),
    ensures
        roots_ok(arena, out@),
        roots_ground(arena, out@),
        root_terms(arena, out@) == ckc_spec::engine::sort_unique(root_terms(arena, roots@)),
{
    let sorted = msort(arena, roots);
    let out = dedup_roots(arena, &sorted);
    proof {
        reveal(ckc_spec::engine::sort_unique);
    }
    out
}

pub proof fn insert_property(x: Term, terms: Seq<Term>, p: spec_fn(Term) -> bool)
    requires
        p(x),
        forall|i: int| 0 <= i < terms.len() ==> p(#[trigger] terms[i]),
    ensures
        forall|i: int|
            0 <= i < ckc_spec::engine::insert_sorted(x, terms).len() ==> p(
                #[trigger] ckc_spec::engine::insert_sorted(x, terms)[i],
            ),
    decreases terms.len(),
{
    reveal_with_fuel(ckc_spec::engine::insert_sorted, 1);
    if terms.len() > 0 && ckc_spec::engine::term_lt(terms[0], x) {
        insert_property(x, terms.drop_first(), p);
    }
    assert forall|i: int| 0 <= i < ckc_spec::engine::insert_sorted(x, terms).len() implies p(
        #[trigger] ckc_spec::engine::insert_sorted(x, terms)[i],
    ) by {
        if terms.len() > 0 && ckc_spec::engine::term_lt(terms[0], x) {
            if i == 0 {
                assert(ckc_spec::engine::insert_sorted(x, terms)[i] == terms[0]);
            } else {
                assert(ckc_spec::engine::insert_sorted(x, terms)[i]
                    == ckc_spec::engine::insert_sorted(x, terms.drop_first())[i - 1]);
            }
        } else {
            if i == 0 {
                assert(ckc_spec::engine::insert_sorted(x, terms)[i] == x);
            } else {
                assert(ckc_spec::engine::insert_sorted(x, terms)[i] == terms[i - 1]);
            }
        }
    }
}

proof fn msort_property(terms: Seq<Term>, p: spec_fn(Term) -> bool)
    requires
        forall|i: int| 0 <= i < terms.len() ==> p(#[trigger] terms[i]),
    ensures
        forall|i: int|
            0 <= i < ckc_spec::engine::msort(terms).len() ==> p(
                #[trigger] ckc_spec::engine::msort(terms)[i],
            ),
    decreases terms.len(),
{
    reveal_with_fuel(ckc_spec::engine::msort, 1);
    if terms.len() > 0 {
        msort_property(terms.drop_first(), p);
        insert_property(terms[0], ckc_spec::engine::msort(terms.drop_first()), p);
    }
}

pub proof fn dedup_property(terms: Seq<Term>, p: spec_fn(Term) -> bool)
    requires
        forall|i: int| 0 <= i < terms.len() ==> p(#[trigger] terms[i]),
    ensures
        forall|i: int|
            0 <= i < ckc_spec::engine::dedup(terms).len() ==> p(
                #[trigger] ckc_spec::engine::dedup(terms)[i],
            ),
    decreases terms.len(),
{
    reveal_with_fuel(ckc_spec::engine::dedup, 1);
    if terms.len() >= 2 {
        dedup_property(terms.drop_first(), p);
    }
    assert forall|i: int| 0 <= i < ckc_spec::engine::dedup(terms).len() implies p(
        #[trigger] ckc_spec::engine::dedup(terms)[i],
    ) by {
        if terms.len() < 2 {
            assert(ckc_spec::engine::dedup(terms)[i] == terms[i]);
        } else if terms[0] == terms[1] {
            assert(ckc_spec::engine::dedup(terms)[i] == ckc_spec::engine::dedup(
                terms.drop_first(),
            )[i]);
        } else if i == 0 {
            assert(ckc_spec::engine::dedup(terms)[i] == terms[0]);
        } else {
            assert(ckc_spec::engine::dedup(terms)[i] == ckc_spec::engine::dedup(
                terms.drop_first(),
            )[i - 1]);
        }
    }
}

pub proof fn sort_unique_property(terms: Seq<Term>, p: spec_fn(Term) -> bool)
    requires
        forall|i: int| 0 <= i < terms.len() ==> p(#[trigger] terms[i]),
    ensures
        forall|i: int|
            0 <= i < ckc_spec::engine::sort_unique(terms).len() ==> p(
                #[trigger] ckc_spec::engine::sort_unique(terms)[i],
            ),
{
    msort_property(terms, p);
    dedup_property(ckc_spec::engine::msort(terms), p);
}

} // verus!
