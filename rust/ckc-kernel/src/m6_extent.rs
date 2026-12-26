// Contract den: the extent of each denied box, right after its operator edge.
use crate::k2_term::ETermArena;
#[cfg(verus_keep_ghost)]
use crate::k2_term::arena_ok;
use crate::m6_compare::denied;
use crate::m6_compare_refs::{is_object_cmp, unit_of};
#[cfg(verus_keep_ghost)]
use crate::m6_drs::term_opt;
use crate::m6_flat::slot;
use crate::m6_model::*;
use crate::m6_symbols::Sym;
#[cfg(verus_keep_ghost)]
use crate::m6_symbols::symbol;
use crate::m6_term::equal;
use crate::m6_term::*;
#[cfg(verus_keep_ghost)]
use crate::m7_annotate::opt_model;
use crate::m7_annotate::{arg_at, obj_of_exec};
use crate::m7_strength::event_pred;
use ckc_spec::emit as spec;
use ckc_spec::term::Term;
use vstd::prelude::*;

verus! {

fn stands_in(arena: &ETermArena, it: &I, b: &T) -> (out: bool)
    requires
        arena_ok(arena),
        item_valid(arena.nodes@, it),
        valid(arena.nodes@, b),
    ensures
        out == spec::stands_in(it@, b@),
{
    match &it.kind {
        Kind::Anch(c, _) => equal(arena, c, b),
        Kind::Op { outer, .. } => equal(arena, outer, b),
        Kind::Naf { .. } => false,
    }
}

fn records(arena: &ETermArena, it: &I) -> (out: usize)
    requires
        arena_ok(arena),
        item_valid(arena.nodes@, it),
    ensures
        out as nat == spec::records(it@),
{
    match &it.kind {
        Kind::Anch(_, inner) => crate::m6_safety::expanded_len(arena, inner),
        _ => 1,
    }
}

fn extent(arena: &ETermArena, items: &Vec<I>, b: &T) -> (out: usize)
    requires
        arena_ok(arena),
        items_valid(arena.nodes@, items@),
        valid(arena.nodes@, b),
    ensures
        out as nat == spec::extent(item_models(items@), b@),
{
    let ghost ms = item_models(items@);
    // One unit a record: the length of a vector is a `usize`, a sum need not be.
    let mut tally: Vec<()> = Vec::new();
    let mut i = 0usize;
    proof {
        assert(ms.skip(0) =~= ms);
    }
    while i < items.len()
        invariant
            i <= items@.len(),
            arena_ok(arena),
            items_valid(arena.nodes@, items@),
            valid(arena.nodes@, b),
            ms == item_models(items@),
            ms.len() == items@.len(),
            tally@.len() + spec::extent(ms.skip(i as int), b@) == spec::extent(ms, b@),
        decreases items@.len() - i,
    {
        proof {
            items_at(arena.nodes@, items@, i as int);
            assert(ms.skip(i as int)[0] == ms[i as int]);
            assert(ms[i as int] == items@[i as int]@);
            assert(ms.skip(i as int).drop_first() =~= ms.skip(i + 1));
        }
        if stands_in(arena, &items[i], b) {
            let n = records(arena, &items[i]);
            let ghost before = tally@.len();
            let mut k = 0usize;
            while k < n
                invariant
                    k <= n,
                    tally@.len() == before + k,
                decreases n - k,
            {
                tally.push(());
                k += 1;
            }
        }
        i += 1;
    }
    proof {
        assert(ms.skip(i as int).len() == 0);
    }
    tally.len()
}

fn things_apart(arena: &ETermArena, items: &Vec<I>, b: &T, x: &T, y: &T) -> (out: bool)
    requires
        arena_ok(arena),
        items_valid(arena.nodes@, items@),
        valid(arena.nodes@, b),
        valid(arena.nodes@, x),
        valid(arena.nodes@, y),
    ensures
        out == spec::things_apart(item_models(items@), b@, x@, y@),
{
    let (o, p) = match (obj_of_exec(arena, items, b, x), obj_of_exec(arena, items, b, y)) {
        (Some(o), Some(p)) => (o, p),
        _ => return false,
    };
    let ghost ms = item_models(items@);
    let bounded = is_object_cmp(arena, &o) || is_object_cmp(arena, &p);
    if bounded && unit_of(arena, items, x).is_some() && unit_of(arena, items, y).is_some() {
        return false;
    }
    let end: usize = if bounded {
        4
    } else {
        6
    };
    let mut k = 1usize;
    while k < end
        invariant
            1 <= k <= end <= 6,
            arena_ok(arena),
            valid(arena.nodes@, &o),
            valid(arena.nodes@, &p),
            spec::is_comp(o@, "object"@, 6),
            spec::is_comp(p@, "object"@, 6),
            ms == item_models(items@),
            spec::obj_of(ms, b@, x@) == Some(o@),
            spec::obj_of(ms, b@, y@) == Some(p@),
            bounded == (spec::is_object_cmp(o@) || spec::is_object_cmp(p@)),
            end == if bounded {
                4int
            } else {
                6int
            },
            !(bounded && spec::unit_of(ms, x@) is Some && spec::unit_of(ms, y@) is Some),
            forall|j: int|
                1 <= j < k ==> #[trigger] ckc_spec::replay::arg(o@, j) == ckc_spec::replay::arg(
                    p@,
                    j,
                ),
        decreases end - k,
    {
        let left = arg_at(arena, &o, k);
        let right = arg_at(arena, &p, k);
        if !equal(arena, &left, &right) {
            proof {
                assert(ckc_spec::replay::arg(o@, k as int) != ckc_spec::replay::arg(p@, k as int));
            }
            return true;
        }
        k += 1;
    }
    false
}

fn events_apart(arena: &ETermArena, items: &Vec<I>, b: &T, x: &T, y: &T) -> (out: bool)
    requires
        arena_ok(arena),
        items_valid(arena.nodes@, items@),
        valid(arena.nodes@, b),
        valid(arena.nodes@, x),
        valid(arena.nodes@, y),
    ensures
        out == spec::events_apart(item_models(items@), b@, x@, y@),
{
    let (left, right) = match (event_pred(arena, items, b, x), event_pred(arena, items, b, y)) {
        (Some(p), Some(q)) => (args(arena, &p), args(arena, &q)),
        _ => return false,
    };
    let ghost ms = item_models(items@);
    let ghost p = models(left@);
    let ghost q = models(right@);
    if !equal(arena, &left[1], &right[1]) {
        proof {
            assert(p[1] == left@[1]@ && q[1] == right@[1]@);
        }
        return true;
    }
    proof {
        assert(p[1] == left@[1]@ && q[1] == right@[1]@);
    }
    let mut k = 2usize;
    while k < left.len() && k < right.len()
        invariant
            2 <= k,
            arena_ok(arena),
            items_valid(arena.nodes@, items@),
            valid(arena.nodes@, b),
            valid_all(arena.nodes@, left@),
            valid_all(arena.nodes@, right@),
            ms == item_models(items@),
            p == models(left@),
            q == models(right@),
            spec::events_apart(ms, b@, x@, y@) == exists|j: int|
                2 <= j < p.len() && j < q.len() && spec::things_apart(
                    ms,
                    b@,
                    #[trigger] p[j],
                    q[j],
                ),
            forall|j: int|
                2 <= j < k && j < p.len() && j < q.len() ==> !spec::things_apart(
                    ms,
                    b@,
                    #[trigger] p[j],
                    q[j],
                ),
        decreases left.len() - k,
    {
        proof {
            assert(p[k as int] == left@[k as int]@ && q[k as int] == right@[k as int]@);
        }
        if things_apart(arena, items, b, &left[k], &right[k]) {
            return true;
        }
        k += 1;
    }
    false
}

fn apart(arena: &ETermArena, items: &Vec<I>, b: &T, x: &T, y: &T) -> (out: bool)
    requires
        arena_ok(arena),
        items_valid(arena.nodes@, items@),
        valid(arena.nodes@, b),
        valid(arena.nodes@, x),
        valid(arena.nodes@, y),
    ensures
        out == spec::apart(item_models(items@), b@, x@, y@),
{
    let left = is_var(arena, x);
    let right = is_var(arena, y);
    if left && right {
        things_apart(arena, items, b, x, y) || events_apart(arena, items, b, x, y)
    } else {
        !left && !right && !equal(arena, x, y)
    }
}

fn coincide(arena: &ETermArena, items: &Vec<I>, b: &T, i: &I, j: &I) -> (out: bool)
    requires
        arena_ok(arena),
        items_valid(arena.nodes@, items@),
        valid(arena.nodes@, b),
        item_valid(arena.nodes@, i),
        item_valid(arena.nodes@, j),
    ensures
        out == spec::coincide(item_models(items@), b@, i@, j@),
{
    let (s, t) = match (&i.kind, &j.kind) {
        (Kind::Op { op: f, .. }, Kind::Op { op: g, .. }) => return bytes_eq(f, g),
        (Kind::Anch(_, s), Kind::Anch(_, t)) => (s, t),
        _ => return false,
    };
    let (f, xs, g, ys) = match (parts(arena, s), parts(arena, t)) {
        (Some((f, xs)), Some((g, ys))) => (f, xs, g, ys),
        _ => return false,
    };
    if !bytes_eq(&f, &g) {
        return false;
    }
    let object = has_name(&f, &Sym::Object);
    let ghost ms = item_models(items@);
    let ghost p = models(xs@);
    let ghost q = models(ys@);
    let mut k = 0usize;
    while k < xs.len() && k < ys.len() && (k == 0 || !object)
        invariant
            arena_ok(arena),
            items_valid(arena.nodes@, items@),
            valid(arena.nodes@, b),
            valid_all(arena.nodes@, xs@),
            valid_all(arena.nodes@, ys@),
            ms == item_models(items@),
            p == models(xs@),
            q == models(ys@),
            object == (f@ == ckc_spec::v1text::ascii("object"@)),
            spec::coincide(ms, b@, i@, j@) == forall|n: int|
                0 <= n < p.len() && n < q.len() && (n == 0 || f@ != ckc_spec::v1text::ascii(
                    "object"@,
                )) ==> !spec::apart(ms, b@, #[trigger] p[n], q[n]),
            forall|n: int|
                0 <= n < k && n < p.len() && n < q.len() ==> !spec::apart(
                    ms,
                    b@,
                    #[trigger] p[n],
                    q[n],
                ),
        decreases xs.len() - k,
    {
        proof {
            assert(p[k as int] == xs@[k as int]@ && q[k as int] == ys@[k as int]@);
        }
        if apart(arena, items, b, &xs[k], &ys[k]) {
            return false;
        }
        k += 1;
    }
    true
}

fn coinciding(arena: &ETermArena, items: &Vec<I>, b: &T) -> (out: bool)
    requires
        arena_ok(arena),
        items_valid(arena.nodes@, items@),
        valid(arena.nodes@, b),
    ensures
        out == spec::coinciding(item_models(items@), b@),
{
    let ghost ms = item_models(items@);
    let mut j = 0usize;
    while j < items.len()
        invariant
            j <= items@.len(),
            arena_ok(arena),
            items_valid(arena.nodes@, items@),
            valid(arena.nodes@, b),
            ms == item_models(items@),
            ms.len() == items@.len(),
            forall|p: int, q: int|
                0 <= p < q < j && spec::stands_in(#[trigger] ms[p], b@) && spec::stands_in(
                    #[trigger] ms[q],
                    b@,
                ) ==> !spec::coincide(ms, b@, ms[p], ms[q]),
        decreases items@.len() - j,
    {
        proof {
            items_at(arena.nodes@, items@, j as int);
            assert(ms[j as int] == items@[j as int]@);
        }
        if stands_in(arena, &items[j], b) {
            let mut i = 0usize;
            while i < j
                invariant
                    i <= j < items@.len(),
                    arena_ok(arena),
                    items_valid(arena.nodes@, items@),
                    valid(arena.nodes@, b),
                    item_valid(arena.nodes@, &items@[j as int]),
                    ms == item_models(items@),
                    ms.len() == items@.len(),
                    ms[j as int] == items@[j as int]@,
                    spec::stands_in(ms[j as int], b@),
                    forall|p: int|
                        0 <= p < i && spec::stands_in(#[trigger] ms[p], b@) ==> !spec::coincide(
                            ms,
                            b@,
                            ms[p],
                            ms[j as int],
                        ),
                decreases j - i,
            {
                proof {
                    items_at(arena.nodes@, items@, i as int);
                    assert(ms[i as int] == items@[i as int]@);
                }
                if stands_in(arena, &items[i], b) && coincide(
                    arena,
                    items,
                    b,
                    &items[i],
                    &items[j],
                ) {
                    return true;
                }
                i += 1;
            }
        }
        j += 1;
    }
    false
}

fn denied_box(arena: &ETermArena, scope: &Vec<I>, it: &I) -> (out: Option<T>)
    requires
        arena_ok(arena),
        items_valid(arena.nodes@, scope@),
        item_valid(arena.nodes@, it),
    ensures
        out is Some == spec::denied_box(item_models(scope@), it@),
        out matches Some(b) ==> valid(arena.nodes@, &b) && b@ == it@->Op_2,
{
    match &it.kind {
        Kind::Op { inner, .. } => if denied(arena, scope, inner, scope.len()) {
            Some(inner.cp())
        } else {
            None
        },
        _ => None,
    }
}

pub fn extents(arena: &mut ETermArena, w: &W, items: Vec<I>) -> (out: Result<Vec<I>, T>)
    requires
        arena_ok(old(arena)),
        items_valid(old(arena).nodes@, items@),
    ensures
        arena_ok(final(arena)),
        old(arena).nodes@.is_prefix_of(final(arena).nodes@),
        match out {
            Ok(v) => items_valid(final(arena).nodes@, v@) && spec::extents(w@, item_models(items@))
                == Ok::<Seq<spec::Item>, Term>(item_models(v@)),
            Err(t) => valid(final(arena).nodes@, &t) && spec::extents(w@, item_models(items@))
                == Err::<Seq<spec::Item>, Term>(t@),
        },
{
    let ghost start = arena.nodes@;
    let ghost ms = item_models(items@);
    let condition = match w {
        W::Antecedent => true,
        _ => false,
    };
    let mut out: Vec<I> = Vec::new();
    let mut i = 0usize;
    proof {
        assert(ms.skip(0) =~= ms);
        assert(item_models(out@) =~= Seq::<spec::Item>::empty());
        assert(Seq::<spec::Item>::empty() + spec::extended(ms, ms) =~= spec::extended(ms, ms));
    }
    while i < items.len()
        invariant
            i <= items@.len(),
            arena_ok(arena),
            start == old(arena).nodes@,
            start.is_prefix_of(arena.nodes@),
            items_valid(arena.nodes@, items@),
            items_valid(arena.nodes@, out@),
            ms == item_models(items@),
            ms.len() == items@.len(),
            condition == (w@ is Antecedent),
            item_models(out@) + spec::extended(ms, ms.skip(i as int)) == spec::extended(ms, ms),
            condition ==> forall|j: int|
                0 <= j < i && spec::denied_box(ms, #[trigger] ms[j]) ==> !spec::coinciding(
                    ms,
                    ms[j]->Op_2,
                ),
        decreases items@.len() - i,
    {
        let ghost before = arena.nodes@;
        let ghost done = item_models(out@);
        proof {
            items_at(arena.nodes@, items@, i as int);
            assert(ms.skip(i as int)[0] == ms[i as int]);
            assert(ms[i as int] == items@[i as int]@);
            assert(ms.skip(i as int).drop_first() =~= ms.skip(i + 1));
        }
        let mut next = crate::m6_compare::one_item(arena, copy_item(arena, &items[i]));
        if let Some(b) = denied_box(arena, &items, &items[i]) {
            if condition && coinciding(arena, &items, &b) {
                let e = named(arena, &Sym::DenialShape);
                proof {
                    crate::k2_load::prefix_chain(start, before, arena.nodes@);
                }
                return Err(e);
            }
            let n = extent(arena, &items, &b);
            let inner = slot(arena, &Sym::DollarGuidelineExtent, n);
            proof {
                prefix(before, arena.nodes@, &b);
                items_prefix(before, arena.nodes@, items@);
                items_prefix(before, arena.nodes@, out@);
                items_prefix(before, arena.nodes@, next@);
                crate::k2_load::prefix_chain(start, before, arena.nodes@);
            }
            let ghost edge = item_models(next@);
            let mut size = crate::m6_compare::one_item(arena, anch(arena, &b, &inner));
            proof {
                items_concat(arena.nodes@, next@, size@);
                assert(item_models(next@ + size@) =~= edge + item_models(size@));
            }
            next.append(&mut size);
        }
        let ghost added = item_models(next@);
        proof {
            reveal_with_fuel(spec::extended, 1);
            items_concat(arena.nodes@, out@, next@);
            assert(item_models(out@ + next@) =~= done + added);
            assert(spec::extended(ms, ms.skip(i as int)) =~= added + spec::extended(
                ms,
                ms.skip(i + 1),
            ));
            assert(done + (added + spec::extended(ms, ms.skip(i + 1))) =~= (done + added)
                + spec::extended(ms, ms.skip(i + 1)));
        }
        out.append(&mut next);
        i += 1;
    }
    proof {
        assert(ms.skip(i as int).len() == 0);
        assert(item_models(out@) + Seq::<spec::Item>::empty() =~= item_models(out@));
    }
    Ok(out)
}

} // verus!
