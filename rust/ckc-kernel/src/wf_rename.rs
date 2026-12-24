#[cfg(verus_keep_ghost)]
use crate::mc_model::apply_compose;
#[cfg(verus_keep_ghost)]
use crate::mc_subst::*;
#[cfg(verus_keep_ghost)]
use crate::wf_settled::*;
#[cfg(verus_keep_ghost)]
use ckc_spec::engine::occurs;
use ckc_spec::model::*;
use ckc_spec::term::*;
use ckc_spec::v1text::{BodyItem, DocClause};
use ckc_spec::wfm::*;
use vstd::prelude::*;

verus! {

// Clauses that differ in their variables' names alone say the same: a settled envelope of the
// renamed program settles the program itself (contract wfc D5: one rule per body up to renaming).
// r names variable x of a clause `r[x]`, a variable of its own for each.
pub open spec fn renames(r: Map<nat, Term>, n: nat) -> bool {
    &&& forall|x: nat| #[trigger] r.contains_key(x) <==> x < n
    &&& forall|x: nat| #[trigger] r.contains_key(x) ==> r[x] is Var
    &&& forall|x: nat, y: nat|
        #![trigger r[x], r[y]]
        r.contains_key(x) && r.contains_key(y) && r[x] == r[y] ==> x == y
}

pub open spec fn rename_item(it: BodyItem, r: Map<nat, Term>) -> BodyItem {
    match it {
        BodyItem::Pos(l) => BodyItem::Pos(apply(l, r)),
        BodyItem::Naf(gs) => BodyItem::Naf(apply_all(gs, r)),
    }
}

pub open spec fn rename_clause(c: DocClause, r: Map<nat, Term>) -> DocClause {
    DocClause { head: apply(c.head, r), body: c.body.map_values(|it: BodyItem| rename_item(it, r)) }
}

pub open spec fn clause_below(c: DocClause, n: nat) -> bool {
    &&& forall|x: nat| #[trigger] occurs(x, c.head) ==> x < n
    &&& forall|j: int, x: nat|
        0 <= j < c.body.len() && #[trigger] item_vars(c.body[j]).contains(x) ==> x < n
}

// The numbers below n.
pub open spec fn upto(n: nat) -> Set<nat>
    decreases n,
{
    if n == 0 {
        Set::empty()
    } else {
        upto((n - 1) as nat).insert((n - 1) as nat)
    }
}

pub proof fn upto_has(n: nat, x: nat)
    ensures
        upto(n).contains(x) <==> x < n,
    decreases n,
{
    if n > 0 {
        upto_has((n - 1) as nat, x);
    }
}

// The valuation of the renamed variables: r[x] ↦ m[x], x below n.
pub open spec fn push(r: Map<nat, Term>, n: nat, m: Map<nat, Term>) -> Map<nat, Term>
    decreases n,
{
    if n == 0 {
        Map::empty()
    } else {
        let x = (n - 1) as nat;
        let p = push(r, x, m);
        if m.contains_key(x) {
            p.insert(r[x]->Var_0, m[x])
        } else {
            p
        }
    }
}

// Back: x ↦ m[r[x]].
pub open spec fn pull(r: Map<nat, Term>, n: nat, m: Map<nat, Term>) -> Map<nat, Term> {
    Map::new(upto(n).filter(|x: nat| m.contains_key(r[x]->Var_0)), |x: nat| m[r[x]->Var_0])
}

proof fn pull_at(r: Map<nat, Term>, n: nat, m: Map<nat, Term>, x: nat)
    ensures
        pull(r, n, m).contains_key(x) <==> x < n && m.contains_key(r[x]->Var_0),
        pull(r, n, m).contains_key(x) ==> pull(r, n, m)[x] == m[r[x]->Var_0],
{
    upto_has(n, x);
}

// Every key of push comes from one variable below n.
pub proof fn push_from(r: Map<nat, Term>, k: nat, n: nat, m: Map<nat, Term>, y: nat) -> (x: nat)
    requires
        renames(r, n),
        k <= n,
        push(r, k, m).contains_key(y),
    ensures
        x < k,
        m.contains_key(x),
        r[x] == Term::Var(y),
        push(r, k, m)[y] == m[x],
    decreases k,
{
    let z = (k - 1) as nat;
    assert(r.contains_key(z));
    if m.contains_key(z) && r[z]->Var_0 == y {
        z
    } else {
        push_from(r, z, n, m, y)
    }
}

proof fn push_has(r: Map<nat, Term>, k: nat, n: nat, m: Map<nat, Term>, x: nat)
    requires
        renames(r, n),
        k <= n,
        x < k,
        m.contains_key(x),
    ensures
        push(r, k, m).contains_key(r[x]->Var_0),
        push(r, k, m)[r[x]->Var_0] == m[x],
    decreases k,
{
    let z = (k - 1) as nat;
    assert(r.contains_key(z) && r.contains_key(x));
    if x < z {
        push_has(r, z, n, m, x);
        assert(r[z] != r[x]);
    }
}

pub proof fn push_at(r: Map<nat, Term>, n: nat, m: Map<nat, Term>, x: nat)
    requires
        renames(r, n),
        x < n,
    ensures
        push(r, n, m).contains_key(r[x]->Var_0) <==> m.contains_key(x),
        m.contains_key(x) ==> push(r, n, m)[r[x]->Var_0] == m[x],
{
    assert(r.contains_key(x));
    if m.contains_key(x) {
        push_has(r, n, n, m, x);
    }
    if push(r, n, m).contains_key(r[x]->Var_0) {
        let z = push_from(r, n, n, m, r[x]->Var_0);
        assert(r.contains_key(z));
        assert(r[z] == r[x]);
    }
}

// a over t = b over the renamed t wherever they agree through r.
pub proof fn apply_through(t: Term, r: Map<nat, Term>, n: nat, a: Map<nat, Term>, b: Map<nat, Term>)
    requires
        renames(r, n),
        forall|x: nat| #[trigger]
            occurs(x, t) ==> x < n && a.contains_key(x) && b.contains_key(r[x]->Var_0) && a[x]
                == b[r[x]->Var_0],
    ensures
        apply(apply(t, r), b) == apply(t, a),
    decreases t,
{
    match t {
        Term::Var(k) => {
            assert(occurs(k, t));
            assert(r.contains_key(k));
        },
        Term::Comp(f, args) => {
            apply_all_index(args, r);
            apply_all_index(apply_all(args, r), b);
            apply_all_index(args, a);
            assert forall|q: int| 0 <= q < args.len() implies apply_all(apply_all(args, r), b)[q]
                == apply_all(args, a)[q] by {
                assert forall|x: nat| #[trigger] occurs(x, args[q]) implies x < n && a.contains_key(
                    x,
                ) && b.contains_key(r[x]->Var_0) && a[x] == b[r[x]->Var_0] by {
                    occurs_in_arg(f, args, q, x);
                }
                apply_through(args[q], r, n, a, b);
            }
            assert(apply_all(apply_all(args, r), b) =~= apply_all(args, a));
        },
        _ => {},
    }
}

// The renamed term's variables = the names of the term's.
pub proof fn occurs_through(t: Term, r: Map<nat, Term>, n: nat, y: nat)
    requires
        renames(r, n),
        forall|x: nat| #[trigger] occurs(x, t) ==> x < n,
    ensures
        occurs(y, apply(t, r)) <==> exists|x: nat| #[trigger] occurs(x, t) && r[x] == Term::Var(y),
    decreases t,
{
    match t {
        Term::Var(k) => {
            assert(occurs(k, t));
            assert(r.contains_key(k));
            if occurs(y, apply(t, r)) {
                assert(r[k] == Term::Var(y));
            }
        },
        Term::Comp(f, args) => {
            apply_all_index(args, r);
            let bs = apply_all(args, r);
            crate::mc_safe::occurs_all_any(y, bs);
            assert forall|q: int| 0 <= q < args.len() implies (occurs(y, bs[q]) <==> exists|x: nat|
             #[trigger]
                occurs(x, args[q]) && r[x] == Term::Var(y)) by {
                assert forall|x: nat| #[trigger] occurs(x, args[q]) implies x < n by {
                    occurs_in_arg(f, args, q, x);
                }
                occurs_through(args[q], r, n, y);
            }
            if occurs(y, apply(t, r)) {
                let q = choose|q: int| 0 <= q < bs.len() && #[trigger] occurs(y, bs[q]);
                assert(occurs(y, bs[q]));
                let x = choose|x: nat| #[trigger] occurs(x, args[q]) && r[x] == Term::Var(y);
                occurs_in_arg(f, args, q, x);
            }
            if exists|x: nat| #[trigger] occurs(x, t) && r[x] == Term::Var(y) {
                let x = choose|x: nat| #[trigger] occurs(x, t) && r[x] == Term::Var(y);
                crate::mc_safe::occurs_all_any(x, args);
                let q = choose|q: int| 0 <= q < args.len() && #[trigger] occurs(x, args[q]);
                assert(occurs(y, bs[q]));
            }
        },
        _ => {},
    }
}

// An item's variables, renamed.
proof fn item_vars_through(it: BodyItem, r: Map<nat, Term>, n: nat, x: nat)
    requires
        renames(r, n),
        forall|z: nat| #[trigger] item_vars(it).contains(z) ==> z < n,
        x < n,
    ensures
        item_vars(rename_item(it, r)).contains(r[x]->Var_0) <==> item_vars(it).contains(x),
{
    let y = r[x]->Var_0;
    assert(r.contains_key(x));
    match it {
        BodyItem::Pos(l) => {
            assert forall|z: nat| #[trigger] occurs(z, l) implies z < n by {
                crate::mc_safe::vars_occurs(l, z);
                assert(item_vars(it).contains(z));
            }
            occurs_through(l, r, n, y);
            crate::mc_safe::vars_occurs(l, x);
            crate::mc_safe::vars_occurs(apply(l, r), y);
            if occurs(y, apply(l, r)) {
                let z = choose|z: nat| #[trigger] occurs(z, l) && r[z] == Term::Var(y);
                assert(r.contains_key(z));
                assert(r[z] == r[x]);
            }
        },
        BodyItem::Naf(gs) => {
            apply_all_index(gs, r);
            let hs = apply_all(gs, r);
            crate::mc_safe::vars_all_any(gs, x);
            crate::mc_safe::vars_all_any(hs, y);
            assert forall|q: int| 0 <= q < gs.len() implies (occurs(y, hs[q]) <==> occurs(
                x,
                gs[q],
            )) by {
                assert forall|z: nat| #[trigger] occurs(z, gs[q]) implies z < n by {
                    crate::mc_safe::vars_all_any(gs, z);
                    assert(item_vars(it).contains(z));
                }
                occurs_through(gs[q], r, n, y);
                if occurs(y, hs[q]) {
                    let z = choose|z: nat| #[trigger] occurs(z, gs[q]) && r[z] == Term::Var(y);
                    assert(r.contains_key(z));
                    assert(r[z] == r[x]);
                }
            }
            if vars_all(gs).contains(x) {
                let q = choose|q: int| 0 <= q < gs.len() && #[trigger] occurs(x, gs[q]);
                assert(occurs(y, hs[q]));
            }
            if vars_all(hs).contains(y) {
                let q = choose|q: int| 0 <= q < hs.len() && #[trigger] occurs(y, hs[q]);
                assert(occurs(x, gs[q]));
            }
        },
    }
}

proof fn outside_through(c: DocClause, r: Map<nat, Term>, n: nat, i: int, x: nat)
    requires
        renames(r, n),
        clause_below(c, n),
        x < n,
    ensures
        outside(rename_clause(c, r), i, r[x]->Var_0) <==> outside(c, i, x),
{
    let y = r[x]->Var_0;
    let d = rename_clause(c, r);
    head_vars_through(c, r, n, x);
    assert forall|j: int| 0 <= j < c.body.len() implies (item_vars(#[trigger] d.body[j]).contains(y)
        <==> item_vars(c.body[j]).contains(x)) by {
        item_vars_through(c.body[j], r, n, x);
    }
    if outside(c, i, x) && !vars(c.head).contains(x) {
        let j = choose|j: int|
            0 <= j < c.body.len() && j != i && #[trigger] item_vars(c.body[j]).contains(x);
        assert(item_vars(d.body[j]).contains(y));
    }
    if outside(d, i, y) && !vars(d.head).contains(y) {
        let j = choose|j: int|
            0 <= j < d.body.len() && j != i && #[trigger] item_vars(d.body[j]).contains(y);
        assert(item_vars(c.body[j]).contains(x));
    }
}

proof fn head_vars_through(c: DocClause, r: Map<nat, Term>, n: nat, x: nat)
    requires
        renames(r, n),
        clause_below(c, n),
        x < n,
    ensures
        vars(apply(c.head, r)).contains(r[x]->Var_0) <==> vars(c.head).contains(x),
{
    let y = r[x]->Var_0;
    assert(r.contains_key(x));
    occurs_through(c.head, r, n, y);
    crate::mc_safe::vars_occurs(c.head, x);
    crate::mc_safe::vars_occurs(apply(c.head, r), y);
    if occurs(y, apply(c.head, r)) {
        let z = choose|z: nat| #[trigger] occurs(z, c.head) && r[z] == Term::Var(y);
        assert(r.contains_key(z));
        assert(r[z] == r[x]);
    }
}

// --- safety (contract kcm D2) ---
// b2 holds the new name of every variable of b below n.
pub open spec fn named_in(r: Map<nat, Term>, n: nat, b: Set<nat>, b2: Set<nat>) -> bool {
    forall|x: nat| x < n && #[trigger] b.contains(x) ==> b2.contains(r[x]->Var_0)
}

// Renamed terms carry new names of the terms' own variables alone.
proof fn all_through(ts: Seq<Term>, r: Map<nat, Term>, n: nat, y: nat) -> (x: nat)
    requires
        renames(r, n),
        forall|z: nat| #[trigger] vars_all(ts).contains(z) ==> z < n,
        vars_all(apply_all(ts, r)).contains(y),
    ensures
        x < n,
        vars_all(ts).contains(x),
        r[x] == Term::Var(y),
{
    apply_all_index(ts, r);
    let us = apply_all(ts, r);
    crate::mc_safe::vars_all_any(us, y);
    let q = choose|q: int| 0 <= q < us.len() && #[trigger] occurs(y, us[q]);
    assert forall|z: nat| #[trigger] occurs(z, ts[q]) implies z < n by {
        crate::mc_safe::vars_all_any(ts, z);
        assert(vars_all(ts).contains(z));
    }
    occurs_through(ts[q], r, n, y);
    let x = choose|x: nat| #[trigger] occurs(x, ts[q]) && r[x] == Term::Var(y);
    crate::mc_safe::vars_all_any(ts, x);
    x
}

// ts within b → their new names within b2; and what ts add to b is added to b2.
proof fn all_named(ts: Seq<Term>, r: Map<nat, Term>, n: nat, b: Set<nat>, b2: Set<nat>)
    requires
        renames(r, n),
        forall|z: nat| #[trigger] vars_all(ts).contains(z) ==> z < n,
        named_in(r, n, b, b2),
    ensures
        vars_all(ts).subset_of(b) ==> vars_all(apply_all(ts, r)).subset_of(b2),
        named_in(r, n, b.union(vars_all(ts)), b2.union(vars_all(apply_all(ts, r)))),
{
    if vars_all(ts).subset_of(b) {
        assert forall|y: nat| #[trigger] vars_all(apply_all(ts, r)).contains(y) implies b2.contains(
            y,
        ) by {
            let x = all_through(ts, r, n, y);
            assert(b.contains(x));
        }
    }
    let it = BodyItem::Naf(ts);
    assert(rename_item(it, r) == BodyItem::Naf(apply_all(ts, r)));
    assert forall|x: nat| x < n && #[trigger] b.union(vars_all(ts)).contains(x) implies b2.union(
        vars_all(apply_all(ts, r)),
    ).contains(r[x]->Var_0) by {
        if !b.contains(x) {
            assert(item_vars(it) == vars_all(ts));
            item_vars_through(it, r, n, x);
        }
    }
}

// One literal: its inputs stay bound, its bindings follow.
proof fn lit_through(l: Term, r: Map<nat, Term>, n: nat, b: Set<nat>, b2: Set<nat>)
    requires
        renames(r, n),
        forall|z: nat| #[trigger] vars(l).contains(z) ==> z < n,
        named_in(r, n, b, b2),
        lit_safe(l, b),
    ensures
        lit_safe(apply(l, r), b2),
        named_in(r, n, b.union(binds(l)), b2.union(binds(apply(l, r)))),
{
    let one = seq![l];
    assert(apply_all(one, r) =~= seq![apply(l, r)]) by {
        apply_all_index(one, r);
    }
    assert forall|t: Term, z: nat| #[trigger]
        vars_all(seq![t]).contains(z) == vars(t).contains(z) by {
        crate::mc_safe::vars_all_any(seq![t], z);
        crate::mc_safe::vars_occurs(t, z);
        assert(seq![t][0] == t);
    }
    assert(vars_all(one) =~= vars(l));
    assert(vars_all(seq![apply(l, r)]) =~= vars(apply(l, r)));
    if !builtin(l) {
        match l {
            Term::Comp(_, _) => {
                crate::mc_subst::builtin_apply_iff(l, r);
            },
            Term::Var(k) => {
                assert(occurs(k, l));
                crate::mc_safe::vars_occurs(l, k);
                assert(r.contains_key(k));
            },
            _ => {},
        }
        all_named(one, r, n, b, b2);
    } else {
        let args = l->Comp_1;
        crate::mc_subst::builtin_apply_iff(l, r);
        apply_all_index(args, r);
        let (i, o) = (builtin_inputs(l), builtin_outputs(l));
        apply_all_index(i, r);
        apply_all_index(o, r);
        assert(builtin_inputs(apply(l, r)) =~= apply_all(i, r));
        assert(builtin_outputs(apply(l, r)) =~= apply_all(o, r));
        assert forall|z: nat| #[trigger] vars_all(i).contains(z) implies z < n by {
            crate::mc_safe::vars_all_any(i, z);
            crate::mc_safe::vars_all_any(args, z);
            let q = choose|q: int| 0 <= q < i.len() && #[trigger] occurs(z, i[q]);
            assert(occurs(z, args[q]));
            crate::mc_safe::vars_comp(l, z);
        }
        assert forall|z: nat| #[trigger] vars_all(o).contains(z) implies z < n by {
            crate::mc_safe::vars_all_any(o, z);
            crate::mc_safe::vars_all_any(args, z);
            let q = choose|q: int| 0 <= q < o.len() && #[trigger] occurs(z, o[q]);
            assert(occurs(z, args[q + 4]));
            crate::mc_safe::vars_comp(l, z);
        }
        all_named(i, r, n, b, b2);
        all_named(o, r, n, b, b2);
    }
}

proof fn conj_through(gs: Seq<Term>, r: Map<nat, Term>, n: nat, b: Set<nat>, b2: Set<nat>)
    requires
        renames(r, n),
        forall|z: nat| #[trigger] vars_all(gs).contains(z) ==> z < n,
        named_in(r, n, b, b2),
        conj_safe(gs, b),
    ensures
        conj_safe(apply_all(gs, r), b2),
    decreases gs.len(),
{
    apply_all_index(gs, r);
    if gs.len() > 0 {
        let rest = gs.drop_first();
        assert forall|z: nat| #[trigger] vars(gs[0]).contains(z) implies z < n by {
            crate::mc_safe::vars_occurs(gs[0], z);
            crate::mc_safe::vars_all_any(gs, z);
            assert(vars_all(gs).contains(z));
        }
        assert forall|z: nat| #[trigger] vars_all(rest).contains(z) implies z < n by {
            assert(rest =~= gs.subrange(1, gs.len() as int));
            crate::mc_safe::vars_all_sub(gs, 1, gs.len() as int, z);
        }
        lit_through(gs[0], r, n, b, b2);
        conj_through(rest, r, n, b.union(binds(gs[0])), b2.union(binds(apply(gs[0], r))));
        apply_all_index(rest, r);
        assert(apply_all(gs, r).drop_first() =~= apply_all(rest, r));
    }
}

proof fn items_through(c: DocClause, r: Map<nat, Term>, n: nat, j: nat, b: Set<nat>, b2: Set<nat>)
    requires
        renames(r, n),
        clause_below(c, n),
        named_in(r, n, b, b2),
        items_safe(c, j, b),
    ensures
        items_safe(rename_clause(c, r), j, b2),
    decreases c.body.len() - j,
{
    let d = rename_clause(c, r);
    if j < c.body.len() {
        let it = c.body[j as int];
        assert(d.body[j as int] == rename_item(it, r));
        assert forall|z: nat| #[trigger] item_vars(it).contains(z) implies z < n by {}
        match it {
            BodyItem::Pos(l) => {
                assert forall|z: nat| #[trigger] vars(l).contains(z) implies z < n by {
                    assert(item_vars(it).contains(z));
                }
                lit_through(l, r, n, b, b2);
                items_through(c, r, n, j + 1, b.union(binds(l)), b2.union(binds(apply(l, r))));
            },
            BodyItem::Naf(gs) => {
                assert forall|z: nat| #[trigger] vars_all(gs).contains(z) implies z < n by {
                    assert(item_vars(it).contains(z));
                }
                assert forall|y: nat| #[trigger]
                    vars_all(apply_all(gs, r)).contains(y) && outside(
                        d,
                        j as int,
                        y,
                    ) implies b2.contains(y) by {
                    let x = all_through(gs, r, n, y);
                    outside_through(c, r, n, j as int, x);
                    assert(b.contains(x));
                }
                conj_through(gs, r, n, b, b2);
                items_through(c, r, n, j + 1, b, b2);
            },
        }
    }
}

proof fn binders_through(items: Seq<BodyItem>, r: Map<nat, Term>, n: nat, x: nat)
    requires
        renames(r, n),
        x < n,
        forall|j: int, z: nat|
            0 <= j < items.len() && #[trigger] item_vars(items[j]).contains(z) ==> z < n,
        binders(items).contains(x),
    ensures
        binders(items.map_values(|it: BodyItem| rename_item(it, r))).contains(r[x]->Var_0),
    decreases items.len(),
{
    let ren = items.map_values(|it: BodyItem| rename_item(it, r));
    let rest = items.drop_first();
    assert(ren.drop_first() =~= rest.map_values(|it: BodyItem| rename_item(it, r)));
    assert(ren[0] == rename_item(items[0], r));
    if item_binds(items[0]).contains(x) {
        let l = items[0]->Pos_0;
        assert forall|z: nat| #[trigger] vars(l).contains(z) implies z < n by {
            assert(item_vars(items[0]).contains(z));
        }
        binds_through(l, r, n, x);
    } else {
        assert forall|j: int, z: nat|
            0 <= j < rest.len() && #[trigger] item_vars(rest[j]).contains(z) implies z < n by {
            assert(rest[j] == items[j + 1]);
        }
        binders_through(rest, r, n, x);
    }
}

proof fn binds_through(l: Term, r: Map<nat, Term>, n: nat, x: nat)
    requires
        renames(r, n),
        x < n,
        forall|z: nat| #[trigger] vars(l).contains(z) ==> z < n,
        binds(l).contains(x),
    ensures
        binds(apply(l, r)).contains(r[x]->Var_0),
{
    let none = Set::<nat>::empty();
    if builtin(l) {
        let args = l->Comp_1;
        let o = builtin_outputs(l);
        crate::mc_subst::builtin_apply_iff(l, r);
        apply_all_index(args, r);
        apply_all_index(o, r);
        assert(builtin_outputs(apply(l, r)) =~= apply_all(o, r));
        assert forall|z: nat| #[trigger] vars_all(o).contains(z) implies z < n by {
            crate::mc_safe::vars_all_any(o, z);
            crate::mc_safe::vars_all_any(args, z);
            let q = choose|q: int| 0 <= q < o.len() && #[trigger] occurs(z, o[q]);
            assert(occurs(z, args[q + 4]));
            crate::mc_safe::vars_comp(l, z);
        }
        assert(named_in(r, n, none, none));
        all_named(o, r, n, none, none);
        assert(none.union(vars_all(o)).contains(x));
    } else {
        assert(named_in(r, n, none, none));
        lit_through(l, r, n, none, none);
        assert(none.union(binds(l)).contains(x));
    }
}

// Safety survives the renaming.
pub proof fn safe_through(c: DocClause, r: Map<nat, Term>, n: nat)
    requires
        renames(r, n),
        clause_below(c, n),
        safe_clause(c),
    ensures
        safe_clause(rename_clause(c, r)),
{
    let d = rename_clause(c, r);
    let none = Set::<nat>::empty();
    assert(named_in(r, n, none, none));
    items_through(c, r, n, 0, none, none);
    assert forall|y: nat| #[trigger] vars(d.head).contains(y) implies binders(d.body).contains(
        y,
    ) by {
        crate::mc_safe::vars_occurs(d.head, y);
        occurs_through(c.head, r, n, y);
        let x = choose|x: nat| #[trigger] occurs(x, c.head) && r[x] == Term::Var(y);
        crate::mc_safe::vars_occurs(c.head, x);
        assert(binders(c.body).contains(x));
        binders_through(c.body, r, n, x);
    }
}

pub proof fn nonlocal_through(c: DocClause, r: Map<nat, Term>, n: nat, x: nat)
    requires
        renames(r, n),
        clause_below(c, n),
        x < n,
    ensures
        nonlocal(rename_clause(c, r), r[x]->Var_0) <==> nonlocal(c, x),
{
    let y = r[x]->Var_0;
    let d = rename_clause(c, r);
    head_vars_through(c, r, n, x);
    assert forall|j: int| 0 <= j < c.body.len() implies (item_vars(#[trigger] d.body[j]).contains(y)
        <==> item_vars(c.body[j]).contains(x)) && (outside(d, j, y) <==> outside(c, j, x)) && (
    d.body[j] is Pos <==> c.body[j] is Pos) by {
        item_vars_through(c.body[j], r, n, x);
        outside_through(c, r, n, j, x);
    }
    if nonlocal(c, x) && !vars(c.head).contains(x) {
        let j = choose|j: int|
            0 <= j < c.body.len() && #[trigger] item_vars(c.body[j]).contains(x) && (
            c.body[j] is Pos || outside(c, j, x));
        assert(item_vars(d.body[j]).contains(y));
    }
    if nonlocal(d, y) && !vars(d.head).contains(y) {
        let j = choose|j: int|
            0 <= j < d.body.len() && #[trigger] item_vars(d.body[j]).contains(y) && (
            d.body[j] is Pos || outside(d, j, y));
        assert(item_vars(c.body[j]).contains(x));
    }
}

// Every variable of the renamed clause names one of the clause's.
proof fn renamed_vars(c: DocClause, r: Map<nat, Term>, n: nat, y: nat)
    requires
        renames(r, n),
        clause_below(c, n),
        nonlocal(rename_clause(c, r), y),
    ensures
        exists|x: nat| x < n && #[trigger] r[x] == Term::Var(y),
{
    let d = rename_clause(c, r);
    if vars(d.head).contains(y) {
        crate::mc_safe::vars_occurs(d.head, y);
        occurs_through(c.head, r, n, y);
        let x = choose|x: nat| #[trigger] occurs(x, c.head) && r[x] == Term::Var(y);
        assert(x < n);
    } else {
        let j = choose|j: int| 0 <= j < d.body.len() && #[trigger] item_vars(d.body[j]).contains(y);
        assert(d.body[j] == rename_item(c.body[j], r));
        match c.body[j] {
            BodyItem::Pos(l) => {
                assert forall|z: nat| #[trigger] occurs(z, l) implies z < n by {
                    crate::mc_safe::vars_occurs(l, z);
                    assert(item_vars(c.body[j]).contains(z));
                }
                crate::mc_safe::vars_occurs(apply(l, r), y);
                occurs_through(l, r, n, y);
                let x = choose|x: nat| #[trigger] occurs(x, l) && r[x] == Term::Var(y);
                assert(x < n);
            },
            BodyItem::Naf(gs) => {
                apply_all_index(gs, r);
                let hs = apply_all(gs, r);
                crate::mc_safe::vars_all_any(hs, y);
                let q = choose|q: int| 0 <= q < hs.len() && #[trigger] occurs(y, hs[q]);
                assert forall|z: nat| #[trigger] occurs(z, gs[q]) implies z < n by {
                    crate::mc_safe::vars_all_any(gs, z);
                    assert(item_vars(c.body[j]).contains(z));
                }
                occurs_through(gs[q], r, n, y);
                let x = choose|x: nat| #[trigger] occurs(x, gs[q]) && r[x] == Term::Var(y);
                assert(x < n);
            },
        }
    }
}

// a (over the clause) and b (over the renamed one) say the same.
pub open spec fn matched(
    c: DocClause,
    r: Map<nat, Term>,
    n: nat,
    a: Map<nat, Term>,
    b: Map<nat, Term>,
) -> bool {
    &&& valuation(c, a)
    &&& valuation(rename_clause(c, r), b)
    &&& forall|x: nat| #[trigger]
        a.contains_key(x) ==> x < n && b.contains_key(r[x]->Var_0) && a[x] == b[r[x]->Var_0]
}

pub proof fn push_matched(c: DocClause, r: Map<nat, Term>, n: nat, a: Map<nat, Term>)
    requires
        renames(r, n),
        clause_below(c, n),
        valuation(c, a),
    ensures
        matched(c, r, n, a, push(r, n, a)),
{
    let b = push(r, n, a);
    let d = rename_clause(c, r);
    assert forall|x: nat| #[trigger] a.contains_key(x) implies x < n && b.contains_key(r[x]->Var_0)
        && a[x] == b[r[x]->Var_0] by {
        nonlocal_below(c, n, x);
        push_at(r, n, a, x);
    }
    assert forall|y: nat|
        #![trigger b.contains_key(y)]
        #![trigger nonlocal(d, y)]
        b.contains_key(y) <==> nonlocal(d, y) by {
        if b.contains_key(y) {
            let x = push_from(r, n, n, a, y);
            nonlocal_through(c, r, n, x);
        }
        if nonlocal(d, y) {
            renamed_vars(c, r, n, y);
            let x = choose|x: nat| x < n && #[trigger] r[x] == Term::Var(y);
            nonlocal_through(c, r, n, x);
            push_at(r, n, a, x);
        }
    }
    assert forall|y: nat| #[trigger] b.contains_key(y) implies ground_wf(b[y]) by {
        let x = push_from(r, n, n, a, y);
        assert(ground_wf(a[x]));
    }
}

proof fn nonlocal_below(c: DocClause, n: nat, x: nat)
    requires
        clause_below(c, n),
        nonlocal(c, x),
    ensures
        x < n,
{
    if vars(c.head).contains(x) {
        crate::mc_safe::vars_occurs(c.head, x);
    } else {
        let j = choose|j: int| 0 <= j < c.body.len() && #[trigger] item_vars(c.body[j]).contains(x);
    }
}

pub proof fn pull_matched(c: DocClause, r: Map<nat, Term>, n: nat, b: Map<nat, Term>)
    requires
        renames(r, n),
        clause_below(c, n),
        valuation(rename_clause(c, r), b),
    ensures
        matched(c, r, n, pull(r, n, b), b),
{
    let a = pull(r, n, b);
    assert forall|x: nat|
        #![trigger a.contains_key(x)]
        #![trigger nonlocal(c, x)]
        a.contains_key(x) <==> nonlocal(c, x) by {
        pull_at(r, n, b, x);
        if x < n {
            nonlocal_through(c, r, n, x);
        }
        if nonlocal(c, x) {
            nonlocal_below(c, n, x);
        }
    }
    assert forall|x: nat| #[trigger] a.contains_key(x) implies ground_wf(a[x]) by {
        pull_at(r, n, b, x);
        assert(b.contains_key(r[x]->Var_0));
    }
    assert forall|x: nat| #[trigger] a.contains_key(x) implies x < n && b.contains_key(r[x]->Var_0)
        && a[x] == b[r[x]->Var_0] by {
        pull_at(r, n, b, x);
    }
}

// A literal whose variables are all bound reads alike.
pub proof fn literal_through(
    c: DocClause,
    r: Map<nat, Term>,
    n: nat,
    a: Map<nat, Term>,
    b: Map<nat, Term>,
    t: Term,
)
    requires
        renames(r, n),
        matched(c, r, n, a, b),
        forall|x: nat| #[trigger] occurs(x, t) ==> nonlocal(c, x),
    ensures
        apply(apply(t, r), b) == apply(t, a),
{
    assert forall|x: nat| #[trigger] occurs(x, t) implies x < n && a.contains_key(x)
        && b.contains_key(r[x]->Var_0) && a[x] == b[r[x]->Var_0] by {
        assert(nonlocal(c, x));
        assert(a.contains_key(x));
    }
    apply_through(t, r, n, a, b);
}

// Witnesses of a negation agree through r where the goals are ground.
proof fn witness_through(
    c: DocClause,
    r: Map<nat, Term>,
    n: nat,
    a: Map<nat, Term>,
    b: Map<nat, Term>,
    j: int,
    w: Map<nat, Term>,
    v: Map<nat, Term>,
    m: ISet<Term>,
)
    requires
        renames(r, n),
        clause_below(c, n),
        matched(c, r, n, a, b),
        0 <= j < c.body.len(),
        c.body[j] is Naf,
        conj_holds(m, witness(c.body[j]->Naf_0, a, w)) || conj_holds(
            m,
            witness(apply_all(c.body[j]->Naf_0, r), b, v),
        ),
        forall|x: nat|
            x < n && !a.contains_key(x) ==> ((#[trigger] w.contains_key(x)) == v.contains_key(
                r[x]->Var_0,
            ) && (w.contains_key(x) ==> w[x] == v[r[x]->Var_0])),
    ensures
        witness(apply_all(c.body[j]->Naf_0, r), b, v) == witness(c.body[j]->Naf_0, a, w),
{
    let gs = c.body[j]->Naf_0;
    let hs = apply_all(gs, r);
    apply_all_index(gs, r);
    let (p, q) = (witness(gs, a, w), witness(hs, b, v));
    apply_all_index(gs, a);
    apply_all_index(apply_all(gs, a), w);
    apply_all_index(hs, b);
    apply_all_index(apply_all(hs, b), v);
    let ua = w.union_prefer_right(a);
    let ub = v.union_prefer_right(b);
    let d = rename_clause(c, r);
    assert(d.body[j] == BodyItem::Naf(hs));
    assert forall|k: int| 0 <= k < gs.len() implies q[k] == p[k] by {
        apply_compose(gs[k], a, w);
        apply_compose(hs[k], b, v);
        assert(p[k] == apply(gs[k], ua));
        assert(q[k] == apply(hs[k], ub));
        assert forall|x: nat| #[trigger] occurs(x, gs[k]) implies x < n && (ua.contains_key(x)
            <==> ub.contains_key(r[x]->Var_0)) && (ua.contains_key(x) ==> ua[x]
            == ub[r[x]->Var_0]) by {
            crate::mc_safe::vars_all_any(gs, x);
            assert(item_vars(c.body[j]).contains(x));
            nonlocal_through(c, r, n, x);
            assert(a.contains_key(x) <==> nonlocal(c, x));
            assert(b.contains_key(r[x]->Var_0) <==> nonlocal(d, r[x]->Var_0));
        }
        if conj_holds(m, p) {
            crate::mc_patient::ground_all_at(p, k);
            assert forall|x: nat| #[trigger] occurs(x, gs[k]) implies x < n && ua.contains_key(x)
                && ub.contains_key(r[x]->Var_0) && ua[x] == ub[r[x]->Var_0] by {
                ground_apply_binds(gs[k], ua, x);
            }
        } else {
            crate::mc_patient::ground_all_at(q, k);
            assert forall|x: nat| #[trigger] occurs(x, gs[k]) implies x < n && ua.contains_key(x)
                && ub.contains_key(r[x]->Var_0) && ua[x] == ub[r[x]->Var_0] by {
                assert forall|z: nat| #[trigger] occurs(z, gs[k]) implies z < n by {}
                occurs_through(gs[k], r, n, r[x]->Var_0);
                assert(r.contains_key(x));
                assert(occurs(r[x]->Var_0, hs[k]));
                ground_apply_binds(hs[k], ub, r[x]->Var_0);
            }
        }
        apply_through(gs[k], r, n, ua, ub);
    }
    assert(q =~= p);
}

proof fn push_agrees(r: Map<nat, Term>, n: nat, a: Map<nat, Term>, w: Map<nat, Term>)
    requires
        renames(r, n),
    ensures
        forall|x: nat|
            x < n && !a.contains_key(x) ==> ((#[trigger] w.contains_key(x)) == push(
                r,
                n,
                w,
            ).contains_key(r[x]->Var_0) && (w.contains_key(x) ==> w[x] == push(
                r,
                n,
                w,
            )[r[x]->Var_0])),
{
    assert forall|x: nat| x < n && !a.contains_key(x) implies ((#[trigger] w.contains_key(x))
        == push(r, n, w).contains_key(r[x]->Var_0) && (w.contains_key(x) ==> w[x] == push(
        r,
        n,
        w,
    )[r[x]->Var_0])) by {
        push_at(r, n, w, x);
    }
}

proof fn holds_through(
    c: DocClause,
    r: Map<nat, Term>,
    n: nat,
    a: Map<nat, Term>,
    b: Map<nat, Term>,
    s: Settled,
    j: int,
    k: nat,
)
    requires
        renames(r, n),
        clause_below(c, n),
        matched(c, r, n, a, b),
        0 <= j < c.body.len(),
        holds_below(s, rename_item(c.body[j], r), b, k),
    ensures
        holds_below(s, c.body[j], a, k),
{
    match c.body[j] {
        BodyItem::Pos(l) => {
            pos_nonlocal(c, j);
            literal_through(c, r, n, a, b, l);
        },
        BodyItem::Naf(gs) => {
            let hs = apply_all(gs, r);
            assert forall|w: Map<nat, Term>| #[trigger]
                conj_holds(envelope(s), witness(gs, a, w)) implies exists|q: int|
                0 <= q < witness(gs, a, w).len() && !builtin(#[trigger] witness(gs, a, w)[q])
                    && s.f.contains(witness(gs, a, w)[q]) && (s.r)(witness(gs, a, w)[q]) < k by {
                push_agrees(r, n, a, w);
                witness_through(c, r, n, a, b, j, w, push(r, n, w), envelope(s));
                let v = push(r, n, w);
                assert(c.body[j]->Naf_0 == gs);
                assert(witness(hs, b, v) == witness(gs, a, w));
                assert(rename_item(c.body[j], r) == BodyItem::Naf(hs));
                let it = BodyItem::Naf(hs);
                assert(it->Naf_0 == hs);
                assert(holds_below(s, it, b, k));
                assert(conj_holds(envelope(s), witness(hs, b, v)));
                let q = choose|q: int|
                    0 <= q < witness(hs, b, v).len() && !builtin(#[trigger] witness(hs, b, v)[q])
                        && s.f.contains(witness(hs, b, v)[q]) && (s.r)(witness(hs, b, v)[q]) < k;
                assert(!builtin(witness(gs, a, w)[q]));
            }
        },
    }
}

proof fn pos_nonlocal(c: DocClause, j: int)
    requires
        0 <= j < c.body.len(),
        c.body[j] is Pos,
    ensures
        forall|x: nat| #[trigger] occurs(x, c.body[j]->Pos_0) ==> nonlocal(c, x),
{
    assert forall|x: nat| #[trigger] occurs(x, c.body[j]->Pos_0) implies nonlocal(c, x) by {
        crate::mc_safe::vars_occurs(c.body[j]->Pos_0, x);
        assert(item_vars(c.body[j]).contains(x));
    }
}

proof fn refutes_through(
    c: DocClause,
    r: Map<nat, Term>,
    n: nat,
    a: Map<nat, Term>,
    b: Map<nat, Term>,
    s: Settled,
    j: int,
    k: nat,
)
    requires
        renames(r, n),
        clause_below(c, n),
        matched(c, r, n, a, b),
        0 <= j < c.body.len(),
        refutes(s, rename_item(c.body[j], r), b, k),
    ensures
        refutes(s, c.body[j], a, k),
{
    match c.body[j] {
        BodyItem::Pos(l) => {
            pos_nonlocal(c, j);
            literal_through(c, r, n, a, b, l);
        },
        BodyItem::Naf(gs) => {
            let hs = apply_all(gs, r);
            let v = choose|v: Map<nat, Term>| #[trigger]
                conj_holds(s.t, witness(hs, b, v)) && forall|q: int|
                    0 <= q < witness(hs, b, v).len() && !builtin(#[trigger] witness(hs, b, v)[q])
                        ==> (s.r)(witness(hs, b, v)[q]) < k;
            let w = pull(r, n, v);
            assert forall|x: nat| x < n && !a.contains_key(x) implies ((#[trigger] w.contains_key(
                x,
            )) == v.contains_key(r[x]->Var_0) && (w.contains_key(x) ==> w[x]
                == v[r[x]->Var_0])) by {
                pull_at(r, n, v, x);
            }
            witness_through(c, r, n, a, b, j, w, v, s.t);
            assert(conj_holds(s.t, witness(gs, a, w)));
        },
    }
}

pub open spec fn renamed(p: Program, q: Program, rs: Seq<Map<nat, Term>>, ns: Seq<nat>) -> bool {
    &&& q.clauses.len() == p.clauses.len()
    &&& rs.len() == p.clauses.len()
    &&& ns.len() == p.clauses.len()
    &&& forall|ci: int|
        0 <= ci < p.clauses.len() ==> {
            &&& renames(#[trigger] rs[ci], ns[ci])
            &&& clause_below(p.clauses[ci], ns[ci])
            &&& q.clauses[ci] == rename_clause(p.clauses[ci], rs[ci])
        }
}

pub proof fn settles_renamed(
    p: Program,
    q: Program,
    rs: Seq<Map<nat, Term>>,
    ns: Seq<nat>,
    s: Settled,
)
    requires
        renamed(p, q, rs, ns),
        settles(q, s),
    ensures
        settles(p, s),
{
    assert forall|t: Term| #[trigger] s.t.contains(t) implies exists|ci: int, th: Map<nat, Term>|
        founded(p, s, t, ci, th) by {
        let (ci, b) = choose|ci: int, b: Map<nat, Term>| founded(q, s, t, ci, b);
        assert(renames(rs[ci], ns[ci]));
        let c = p.clauses[ci];
        let a = pull(rs[ci], ns[ci], b);
        pull_matched(c, rs[ci], ns[ci], b);
        head_through(c, rs[ci], ns[ci], a, b);
        assert forall|j: int| 0 <= j < c.body.len() implies #[trigger] holds_below(
            s,
            c.body[j],
            a,
            (s.r)(t),
        ) by {
            assert(holds_below(s, q.clauses[ci].body[j], b, (s.r)(t)));
            holds_through(c, rs[ci], ns[ci], a, b, s, j, (s.r)(t));
        }
        assert(founded(p, s, t, ci, a));
    }
    assert forall|ci: int, a: Map<nat, Term>| #[trigger]
        live(p, envelope(s), ci, a) implies s.t.contains(head_at(p, ci, a)) || (s.f.contains(
        head_at(p, ci, a),
    ) && dead(p, s, ci, a)) by {
        assert(renames(rs[ci], ns[ci]));
        let c = p.clauses[ci];
        let r = rs[ci];
        let b = push(r, ns[ci], a);
        push_matched(c, r, ns[ci], a);
        head_through(c, r, ns[ci], a, b);
        assert(live(q, envelope(s), ci, b)) by {
            assert forall|j: int|
                0 <= j < q.clauses[ci].body.len()
                    && q.clauses[ci].body[j] is Pos implies #[trigger] item_holds(
                envelope(s),
                envelope(s),
                q.clauses[ci].body[j],
                b,
            ) by {
                assert(c.body[j] is Pos);
                assert(item_holds(envelope(s), envelope(s), c.body[j], a));
                pos_nonlocal(c, j);
                literal_through(c, r, ns[ci], a, b, c.body[j]->Pos_0);
            }
        }
        if !s.t.contains(head_at(p, ci, a)) {
            assert(dead(q, s, ci, b));
            let j = choose|j: int|
                0 <= j < q.clauses[ci].body.len() && #[trigger] refutes(
                    s,
                    q.clauses[ci].body[j],
                    b,
                    (s.r)(head_at(q, ci, b)),
                );
            refutes_through(c, r, ns[ci], a, b, s, j, (s.r)(head_at(p, ci, a)));
        }
    }
}

proof fn head_through(c: DocClause, r: Map<nat, Term>, n: nat, a: Map<nat, Term>, b: Map<nat, Term>)
    requires
        renames(r, n),
        matched(c, r, n, a, b),
    ensures
        apply(rename_clause(c, r).head, b) == apply(c.head, a),
{
    assert forall|x: nat| #[trigger] occurs(x, c.head) implies nonlocal(c, x) by {
        crate::mc_safe::vars_occurs(c.head, x);
    }
    literal_through(c, r, n, a, b, c.head);
}

} // verus!
