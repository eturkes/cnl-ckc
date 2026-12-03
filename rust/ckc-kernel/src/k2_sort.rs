use crate::k2_term::{ETermArena, term_lt};
#[cfg(verus_keep_ghost)]
use crate::k2_term::{arena_ok, root_ok, term_lt_irreflexive};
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

proof fn roots_ok_index(arena: &ETermArena, roots: Seq<usize>, i: int)
    requires
        roots_ok(arena, roots),
        0 <= i < roots.len(),
    ensures
        root_ok(arena, roots[i]),
{
    reveal(roots_ok);
    reveal(root_ok);
}

proof fn roots_ground_index(arena: &ETermArena, roots: Seq<usize>, i: int)
    requires
        roots_ground(arena, roots),
        0 <= i < roots.len(),
    ensures
        ckc_spec::term::ground(arena@[roots[i] as int]),
{
    reveal(roots_ground);
}

proof fn root_terms_index(arena: &ETermArena, roots: Seq<usize>, i: int)
    requires
        0 <= i < roots.len(),
    ensures
        root_terms(arena, roots)[i] == arena@[roots[i] as int],
{
    reveal(root_terms);
}

proof fn root_terms_subrange(arena: &ETermArena, roots: Seq<usize>, start: int, end: int)
    requires
        0 <= start <= end <= roots.len(),
    ensures
        root_terms(arena, roots.subrange(start, end)) == root_terms(arena, roots).subrange(
            start,
            end,
        ),
{
    reveal(root_terms);
    assert_seqs_equal!(
        root_terms(arena, roots.subrange(start, end))
            == root_terms(arena, roots).subrange(start, end)
    );
}

proof fn root_terms_push(arena: &ETermArena, roots: Seq<usize>, root: usize)
    ensures
        root_terms(arena, roots.push(root)) == root_terms(arena, roots).push(arena@[root as int]),
{
    reveal(root_terms);
    assert_seqs_equal!(
        root_terms(arena, roots.push(root)) == root_terms(arena, roots).push(arena@[root as int])
    );
}

proof fn roots_ok_push(arena: &ETermArena, roots: Seq<usize>, root: usize)
    requires
        roots_ok(arena, roots),
        root_ok(arena, root),
    ensures
        roots_ok(arena, roots.push(root)),
{
    reveal(roots_ok);
    reveal(root_ok);
    assert forall|j: int| 0 <= j < roots.push(root).len() implies roots.push(root)[j]
        < arena.nodes@.len() by {
        if j < roots.len() {
            assert(roots.push(root)[j] == roots[j]);
        }
    }
}

proof fn roots_ground_push(arena: &ETermArena, roots: Seq<usize>, root: usize)
    requires
        roots_ground(arena, roots),
        ckc_spec::term::ground(arena@[root as int]),
    ensures
        roots_ground(arena, roots.push(root)),
{
    reveal(roots_ground);
    assert forall|j: int| 0 <= j < roots.push(root).len() implies ckc_spec::term::ground(
        arena@[roots.push(root)[j] as int],
    ) by {
        if j < roots.len() {
            assert(roots.push(root)[j] == roots[j]);
        }
    }
}

proof fn bytes_order_total(a: Seq<u8>, b: Seq<u8>)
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

// Contract mc D8 (spike): a merge sort behind msort's insertion-sort spec (a sorted permutation of
// the input = that spec: mc_order::msort_unique); O(n log n), where one insertion per root was
// quadratic in the answer list (31,984 q-all rows at F3 x100).
fn merge(arena: &ETermArena, l: &Vec<usize>, r: &Vec<usize>) -> (out: Vec<usize>)
    requires
        roots_ok(arena, l@),
        roots_ground(arena, l@),
        roots_ok(arena, r@),
        roots_ground(arena, r@),
        crate::mc_order::sorted(root_terms(arena, l@)),
        crate::mc_order::sorted(root_terms(arena, r@)),
    ensures
        roots_ok(arena, out@),
        roots_ground(arena, out@),
        crate::mc_order::sorted(root_terms(arena, out@)),
        root_terms(arena, out@).to_multiset() == root_terms(arena, l@).to_multiset().add(
            root_terms(arena, r@).to_multiset(),
        ),
{
    let ghost lt = root_terms(arena, l@);
    let ghost rt = root_terms(arena, r@);
    let mut out: Vec<usize> = Vec::new();
    let mut i = 0usize;
    let mut j = 0usize;
    proof {
        reveal(roots_ok);
        reveal(roots_ground);
        reveal(root_terms);
        assert(root_terms(arena, out@) =~= Seq::<Term>::empty());
        assert(lt.subrange(0, 0) =~= Seq::<Term>::empty());
        assert(rt.subrange(0, 0) =~= Seq::<Term>::empty());
        crate::mc_order::ms_empty();
    }
    while i < l.len() || j < r.len()
        invariant
            roots_ok(arena, l@),
            roots_ground(arena, l@),
            roots_ok(arena, r@),
            roots_ground(arena, r@),
            lt == root_terms(arena, l@),
            rt == root_terms(arena, r@),
            crate::mc_order::sorted(lt),
            crate::mc_order::sorted(rt),
            i <= l@.len(),
            j <= r@.len(),
            roots_ok(arena, out@),
            roots_ground(arena, out@),
            crate::mc_order::sorted(root_terms(arena, out@)),
            root_terms(arena, out@).to_multiset() == lt.subrange(0, i as int).to_multiset().add(
                rt.subrange(0, j as int).to_multiset(),
            ),
            out@.len() > 0 && i < l@.len() ==> crate::mc_order::le(
                root_terms(arena, out@).last(),
                lt[i as int],
            ),
            out@.len() > 0 && j < r@.len() ==> crate::mc_order::le(
                root_terms(arena, out@).last(),
                rt[j as int],
            ),
        decreases l@.len() + r@.len() - i - j,
    {
        let ghost ob = out@;
        let ghost o = root_terms(arena, ob);
        let ghost i0 = i as int;
        let ghost j0 = j as int;
        if i < l.len() {
            proof {
                roots_ok_index(arena, l@, i0);
                roots_ground_index(arena, l@, i0);
                root_terms_index(arena, l@, i0);
            }
        }
        if j < r.len() {
            proof {
                roots_ok_index(arena, r@, j0);
                roots_ground_index(arena, r@, j0);
                root_terms_index(arena, r@, j0);
            }
        }
        let take_l = if i < l.len() && j < r.len() {
            !term_lt(arena, r[j], l[i])
        } else {
            i < l.len()
        };
        let x = if take_l {
            l[i]
        } else {
            r[j]
        };
        out.push(x);
        proof {
            let xt = arena@[x as int];
            root_terms_push(arena, ob, x);
            roots_ok_push(arena, ob, x);
            roots_ground_push(arena, ob, x);
            if take_l {
                assert(xt == lt[i0]);
                if j0 < r@.len() {
                    term_order_total(lt[i0], rt[j0]);
                    assert(crate::mc_order::le(xt, rt[j0]));
                }
                if i0 + 1 < l@.len() {
                    assert(crate::mc_order::le(lt[i0], lt[i0 + 1]));
                }
                crate::mc_order::ms_step_left(o, lt.subrange(0, i0), rt.subrange(0, j0), xt);
                assert(lt.subrange(0, i0 + 1) =~= lt.subrange(0, i0).push(xt));
            } else {
                assert(xt == rt[j0]);
                if i0 < l@.len() {
                    assert(crate::mc_order::le(xt, lt[i0]));
                }
                if j0 + 1 < r@.len() {
                    assert(crate::mc_order::le(rt[j0], rt[j0 + 1]));
                }
                crate::mc_order::ms_step_right(o, lt.subrange(0, i0), rt.subrange(0, j0), xt);
                assert(rt.subrange(0, j0 + 1) =~= rt.subrange(0, j0).push(xt));
            }
            crate::mc_order::sorted_push(o, xt);
        }
        if take_l {
            i += 1;
        } else {
            j += 1;
        }
    }
    proof {
        assert(lt.subrange(0, l@.len() as int) =~= lt);
        assert(rt.subrange(0, r@.len() as int) =~= rt);
    }
    out
}

fn msort_range(arena: &ETermArena, roots: &Vec<usize>, lo: usize, hi: usize) -> (out: Vec<usize>)
    requires
        roots_ok(arena, roots@),
        roots_ground(arena, roots@),
        lo <= hi <= roots@.len(),
    ensures
        roots_ok(arena, out@),
        roots_ground(arena, out@),
        crate::mc_order::sorted(root_terms(arena, out@)),
        root_terms(arena, out@).to_multiset() == root_terms(arena, roots@).subrange(
            lo as int,
            hi as int,
        ).to_multiset(),
    decreases hi - lo,
{
    if hi - lo <= 1 {
        let mut out: Vec<usize> = Vec::new();
        if lo < hi {
            proof {
                roots_ok_index(arena, roots@, lo as int);
                roots_ground_index(arena, roots@, lo as int);
            }
            out.push(roots[lo]);
        }
        proof {
            reveal(roots_ok);
            reveal(roots_ground);
            reveal(root_terms);
            assert(root_terms(arena, out@) =~= root_terms(arena, roots@).subrange(
                lo as int,
                hi as int,
            ));
        }
        out
    } else {
        let mid = lo + (hi - lo) / 2;
        let l = msort_range(arena, roots, lo, mid);
        let r = msort_range(arena, roots, mid, hi);
        let out = merge(arena, &l, &r);
        proof {
            let t = root_terms(arena, roots@);
            assert(t.subrange(lo as int, hi as int) =~= t.subrange(lo as int, mid as int)
                + t.subrange(mid as int, hi as int));
            vstd::seq_lib::lemma_multiset_commutative(
                t.subrange(lo as int, mid as int),
                t.subrange(mid as int, hi as int),
            );
        }
        out
    }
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
    let out = msort_range(arena, roots, 0, roots.len());
    proof {
        let t = root_terms(arena, roots@);
        assert(t.subrange(0, roots@.len() as int) =~= t);
        crate::mc_order::msort_unique(t, root_terms(arena, out@));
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

// r = d reversed.
pub open spec fn reversed(r: Seq<Term>, d: Seq<Term>) -> bool {
    &&& r.len() == d.len()
    &&& forall|k: int| 0 <= k < d.len() ==> #[trigger] r[k] == d[d.len() - 1 - k]
}

// Contract mc D8 (spike): the kept roots collect last-first, then one reversal (a front insert
// per kept root was quadratic).
fn dedup_roots(arena: &ETermArena, sorted: &Vec<usize>) -> (out: Vec<usize>)
    requires
        roots_ok(arena, sorted@),
        roots_ground(arena, sorted@),
    ensures
        roots_ok(arena, out@),
        roots_ground(arena, out@),
        root_terms(arena, out@) == ckc_spec::engine::dedup(root_terms(arena, sorted@)),
{
    let ghost t = root_terms(arena, sorted@);
    let n = sorted.len();
    let mut rev: Vec<usize> = Vec::new();
    let mut i = n;
    proof {
        reveal_with_fuel(ckc_spec::engine::dedup, 2);
        reveal(roots_ok);
        reveal(roots_ground);
        reveal(root_terms);
        assert(t.subrange(n as int, n as int) =~= Seq::<Term>::empty());
        assert(root_terms(arena, rev@) =~= Seq::<Term>::empty());
    }
    while i > 0
        invariant
            roots_ok(arena, sorted@),
            roots_ground(arena, sorted@),
            roots_ok(arena, rev@),
            roots_ground(arena, rev@),
            t == root_terms(arena, sorted@),
            n == sorted@.len(),
            i <= n,
            reversed(
                root_terms(arena, rev@),
                ckc_spec::engine::dedup(t.subrange(i as int, n as int)),
            ),
        decreases i,
    {
        i -= 1;
        proof {
            roots_ok_index(arena, sorted@, i as int);
            roots_ground_index(arena, sorted@, i as int);
            root_terms_index(arena, sorted@, i as int);
        }
        let keep = if i + 1 == n {
            true
        } else {
            proof {
                roots_ok_index(arena, sorted@, i as int + 1);
                roots_ground_index(arena, sorted@, i as int + 1);
                root_terms_index(arena, sorted@, i as int + 1);
            }
            !term_equal(arena, sorted[i], sorted[i + 1])
        };
        let ghost rb = rev@;
        if keep {
            rev.push(sorted[i]);
        }
        proof {
            let x = t[i as int];
            let suffix = t.subrange(i as int + 1, n as int);
            let d = ckc_spec::engine::dedup(suffix);
            let d2 = ckc_spec::engine::dedup(t.subrange(i as int, n as int));
            let r0 = root_terms(arena, rb);
            assert(t.subrange(i as int, n as int) =~= seq![x] + suffix);
            dedup_step(x, suffix);
            if suffix.len() > 0 {
                assert(suffix[0] == t[i as int + 1]);
            }
            if keep {
                root_terms_push(arena, rb, sorted@[i as int]);
                roots_ok_push(arena, rb, sorted@[i as int]);
                roots_ground_push(arena, rb, sorted@[i as int]);
                assert(d2 == seq![x] + d) by {
                    if suffix.len() == 0 {
                        reveal_with_fuel(ckc_spec::engine::dedup, 1);
                        assert(d == suffix);
                        assert(seq![x] + d =~= seq![x]);
                    }
                }
                assert forall|k: int| 0 <= k < d2.len() implies #[trigger] r0.push(x)[k]
                    == d2[d2.len() - 1 - k] by {
                    if k < r0.len() {
                        assert(r0.push(x)[k] == r0[k]);
                        assert(r0[k] == d[d.len() - 1 - k]);
                        assert(d2[d2.len() - 1 - k] == d[d.len() - 1 - k]);
                    } else {
                        assert(r0.push(x)[k] == x);
                        assert(d2[d2.len() - 1 - k] == d2[0]);
                    }
                }
                assert(reversed(r0.push(x), d2));
            } else {
                assert(d2 == d);
            }
        }
    }
    let ghost dd = ckc_spec::engine::dedup(t);
    let mut out: Vec<usize> = Vec::new();
    let mut k = 0usize;
    proof {
        assert(t.subrange(0, n as int) =~= t);
        assert(root_terms(arena, out@) =~= dd.subrange(0, 0));
    }
    while k < rev.len()
        invariant
            roots_ok(arena, rev@),
            roots_ground(arena, rev@),
            roots_ok(arena, out@),
            roots_ground(arena, out@),
            reversed(root_terms(arena, rev@), dd),
            k <= rev@.len(),
            root_terms(arena, out@) == dd.subrange(0, k as int),
        decreases rev.len() - k,
    {
        let p = rev.len() - 1 - k;
        proof {
            roots_ok_index(arena, rev@, p as int);
            roots_ground_index(arena, rev@, p as int);
            root_terms_index(arena, rev@, p as int);
        }
        let ghost ob = out@;
        out.push(rev[p]);
        proof {
            root_terms_push(arena, ob, rev@[p as int]);
            roots_ok_push(arena, ob, rev@[p as int]);
            roots_ground_push(arena, ob, rev@[p as int]);
            assert(root_terms(arena, rev@)[p as int] == dd[dd.len() - 1 - p]);
            assert(dd.subrange(0, k as int + 1) =~= dd.subrange(0, k as int).push(dd[k as int]));
        }
        k += 1;
    }
    proof {
        assert(dd.subrange(0, rev@.len() as int) =~= dd);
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
