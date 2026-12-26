#[cfg(verus_keep_ghost)]
use crate::mc_model::apply_compose;
#[cfg(verus_keep_ghost)]
use crate::mc_patient::{ground_all_at, subterms_all_any};
#[cfg(verus_keep_ghost)]
use crate::mc_safe::{binders_any, occurs_all_any, vars_all_any, vars_occurs};
#[cfg(verus_keep_ghost)]
use crate::mc_subst::{
    apply_all_index, apply_of_ground, builtin_apply_iff, extends, ground_all_from,
    ground_apply_binds,
};
#[cfg(verus_keep_ghost)]
use crate::wf_rename::{
    apply_through, clause_below, push, push_at, push_from, rename_clause, renames,
};
#[cfg(verus_keep_ghost)]
use ckc_spec::engine::occurs;
use ckc_spec::model::*;
use ckc_spec::term::Term;
#[cfg(verus_keep_ghost)]
use ckc_spec::term::ground;
use ckc_spec::v1text::{BodyItem, DocClause};
#[cfg(verus_keep_ghost)]
use ckc_spec::v1text::{ascii, cons_name, indicator, indicator_count};
#[cfg(verus_keep_ghost)]
use ckc_spec::wfm::*;
use vstd::prelude::*;

verus! {

// The static gate's abstraction (contract wfc D7). One function reads every ground literal: a
// reference argument becomes two, its value (`actual`, a knowledge identity with its Deps one level
// deep, else the symbolic patient []) + its bare form (the identity without Deps, else []); a
// number vanishes; the rest stays. Clauses are read the same way, so an instance of a knowledge
// clause maps onto an instance of its pair: what the gate establishes over the pairs alone holds
// for every composition of the knowledge base with admitted patient facts.
// --- the argument sorts of the schema (contract wfc D6), by letter: C 67 context, I 73 individual,
// V 86 vocabulary atom, S 83 integer, N 78 number-like, R 82 a record kept whole ---
pub open spec fn letters(i: int) -> Seq<u8> {
    if i == 2 || i == 7 || i == 17 {
        seq![67u8, 73u8, 86u8, 86u8]
    } else if i == 3 {
        seq![67u8, 73u8, 86u8, 78u8, 78u8]
    } else if i == 4 {
        seq![67u8, 73u8, 86u8]
    } else if i == 5 {
        seq![67u8, 73u8, 83u8, 73u8]
    } else if i == 6 || i == 12 {
        seq![67u8, 73u8, 86u8, 73u8]
    } else if i == 8 {
        seq![67u8, 67u8, 86u8]
    } else if i == 9 {
        seq![67u8, 73u8, 86u8, 73u8, 78u8, 73u8]
    } else if i == 10 {
        seq![67u8, 73u8, 73u8, 78u8]
    } else if i == 11 {
        seq![67u8, 73u8, 73u8, 73u8, 78u8]
    } else if i == 13 {
        seq![67u8, 73u8, 73u8, 78u8, 73u8, 73u8, 78u8]
    } else if i == 14 {
        seq![67u8, 73u8, 73u8]
    } else if i == 15 {
        seq![67u8, 73u8, 86u8, 86u8, 73u8]
    } else if i == 16 {
        seq![67u8, 73u8, 73u8, 73u8]
    } else if i == 18 {
        seq![67u8, 73u8, 78u8]
    } else if i == 19 {
        seq![86u8]
    } else if i == 21 {
        seq![78u8]
    } else if i == 22 {
        seq![86u8, 83u8, 86u8]
    } else if i == 23 {
        seq![67u8, 78u8]
    } else {
        seq![82u8]
    }
}

// The first schema indicator of this name + arity from i on; 24 = none.
pub open spec fn slot_from(f: Seq<u8>, len: nat, i: int) -> int
    decreases 24 - i,
{
    if i < 0 || i >= 24 {
        24
    } else if indicator(i) == (f, len) {
        i
    } else {
        slot_from(f, len, i + 1)
    }
}

pub open spec fn letter(f: Seq<u8>, len: nat, k: int) -> u8 {
    let s = letters(slot_from(f, len, 0));
    if 0 <= k < s.len() {
        s[k]
    } else {
        82u8
    }
}

pub open spec fn is_ref(s: u8) -> bool {
    s == 67 || s == 73
}

pub open spec fn is_num(s: u8) -> bool {
    s == 78
}

// --- the abstraction of a ground literal; n = the knowledge base's namespaces ---
pub open spec fn actual() -> Term {
    Term::Atom(ascii("actual"@))
}

pub open spec fn identity_shape(t: Term) -> bool {
    match t {
        Term::Comp(f, a) => f == id_name() && a.len() == 5,
        _ => false,
    }
}

pub open spec fn origin(n: ISet<Term>, t: Term) -> bool {
    identity_shape(t) && n.contains(t->Comp_1[1])
}

pub open spec fn with_deps(t: Term, d: Term) -> Term {
    match t {
        Term::Comp(f, a) => Term::Comp(f, a.update(4, d)),
        _ => t,
    }
}

pub open spec fn bare(n: ISet<Term>, t: Term) -> Term {
    if origin(n, t) {
        with_deps(t, Term::Nil)
    } else {
        Term::Nil
    }
}

pub open spec fn deps_bare(n: ISet<Term>, d: Term) -> Term
    decreases d,
{
    match d {
        Term::Comp(f, a) => if f == cons_name() && a.len() == 2 {
            Term::Comp(f, seq![bare(n, a[0]), deps_bare(n, a[1])])
        } else {
            d
        },
        _ => d,
    }
}

pub open spec fn value(n: ISet<Term>, t: Term) -> Term {
    if t == actual() {
        t
    } else if origin(n, t) {
        with_deps(t, deps_bare(n, t->Comp_1[4]))
    } else {
        Term::Nil
    }
}

pub open spec fn arg_image(n: ISet<Term>, s: u8, t: Term, first: bool) -> Term {
    if is_ref(s) {
        if first {
            value(n, t)
        } else {
            bare(n, t)
        }
    } else if is_num(s) || !first {
        Term::Nil
    } else {
        t
    }
}

pub open spec fn image(n: ISet<Term>, l: Term) -> Term {
    match l {
        Term::Comp(f, a) => Term::Comp(
            f,
            Seq::new(
                (2 * a.len()) as nat,
                |i: int| arg_image(n, letter(f, a.len(), i / 2), a[i / 2], i % 2 == 0),
            ),
        ),
        _ => l,
    }
}

// --- the same reading of a clause ---
pub open spec fn deps_pair(d: Term) -> Term
    decreases d,
{
    match d {
        Term::Comp(f, a) => if a.len() == 2 {
            Term::Comp(
                f,
                seq![
                    match a[0] {
                        Term::Var(x) => Term::Var((2 * x + 1) as nat),
                        _ => Term::Nil,
                    },
                    deps_pair(a[1]),
                ],
            )
        } else {
            d
        },
        _ => d,
    }
}

pub open spec fn arg_pair(s: u8, t: Term, first: bool) -> Term {
    if is_ref(s) {
        if t is Var {
            if first {
                Term::Var((2 * t->Var_0) as nat)
            } else {
                Term::Var((2 * t->Var_0 + 1) as nat)
            }
        } else if identity_shape(t) {
            with_deps(
                t,
                if first {
                    deps_pair(t->Comp_1[4])
                } else {
                    Term::Nil
                },
            )
        } else if first && t == actual() {
            t
        } else {
            Term::Nil
        }
    } else if is_num(s) || !first {
        Term::Nil
    } else {
        t
    }
}

pub open spec fn pair_lit(l: Term) -> Term {
    match l {
        Term::Comp(f, a) => Term::Comp(
            f,
            Seq::new(
                (2 * a.len()) as nat,
                |i: int| arg_pair(letter(f, a.len(), i / 2), a[i / 2], i % 2 == 0),
            ),
        ),
        _ => l,
    }
}

// Built-ins vanish: they count as true.
pub open spec fn pair_goals(gs: Seq<Term>) -> Seq<Term>
    decreases gs.len(),
{
    if gs.len() == 0 {
        Seq::empty()
    } else if builtin(gs.last()) {
        pair_goals(gs.drop_last())
    } else {
        pair_goals(gs.drop_last()).push(pair_lit(gs.last()))
    }
}

pub open spec fn pair_item(it: BodyItem) -> Seq<BodyItem> {
    match it {
        BodyItem::Pos(l) => if builtin(l) {
            Seq::empty()
        } else {
            seq![BodyItem::Pos(pair_lit(l))]
        },
        BodyItem::Naf(gs) => if pair_goals(gs).len() == 0 {
            Seq::empty()
        } else {
            seq![BodyItem::Naf(pair_goals(gs))]
        },
    }
}

pub open spec fn pair_body(items: Seq<BodyItem>) -> Seq<BodyItem>
    decreases items.len(),
{
    if items.len() == 0 {
        Seq::empty()
    } else {
        pair_body(items.drop_last()) + pair_item(items.last())
    }
}

pub open spec fn pair_clause(c: DocClause) -> DocClause {
    DocClause { head: pair_lit(c.head), body: pair_body(c.body) }
}

// --- what the gate establishes of a pair, over every map ---
pub open spec fn goals_in(e: ISet<Term>, gs: Seq<Term>, w: Map<nat, Term>) -> bool {
    forall|k: int| 0 <= k < gs.len() ==> e.contains(apply(#[trigger] gs[k], w))
}

pub open spec fn reads_in(e: ISet<Term>, body: Seq<BodyItem>, m: Map<nat, Term>) -> bool {
    forall|j: int|
        0 <= j < body.len() && (#[trigger] body[j]) is Pos ==> e.contains(apply(body[j]->Pos_0, m))
}

// A read never ranks above the head; every fact of a negation's witness ranks strictly below it.
pub open spec fn below(
    e: ISet<Term>,
    r: spec_fn(Term) -> nat,
    it: BodyItem,
    m: Map<nat, Term>,
    n: nat,
) -> bool {
    match it {
        BodyItem::Pos(l) => r(apply(l, m)) <= n,
        BodyItem::Naf(gs) => forall|w: Map<nat, Term>, k: int|
            #![trigger goals_in(e, gs, w), gs[k]]
            extends(w, m) && goals_in(e, gs, w) && 0 <= k < gs.len() ==> r(apply(gs[k], w)) < n,
    }
}

pub open spec fn passes(
    e: ISet<Term>,
    r: spec_fn(Term) -> nat,
    c: DocClause,
    m: Map<nat, Term>,
) -> bool {
    &&& e.contains(apply(c.head, m))
    &&& forall|j: int|
        0 <= j < c.body.len() ==> below(e, r, #[trigger] c.body[j], m, r(apply(c.head, m)))
}

pub open spec fn clause_gated(e: ISet<Term>, r: spec_fn(Term) -> nat, c: DocClause) -> bool {
    forall|m: Map<nat, Term>| #[trigger] reads_in(e, c.body, m) ==> passes(e, r, c, m)
}

// The symbolic patient: every instance of a read goal that some patient fact can have as its image
// (no knowledge identity, `actual` as a context alone) lies in e.
pub open spec fn patient_slot(s: u8, t: Term, first: bool) -> bool {
    if is_ref(s) {
        t == Term::Nil || (first && s == 67 && t == actual())
    } else if is_num(s) || !first {
        t == Term::Nil
    } else {
        true
    }
}

pub open spec fn patient_lit(t: Term) -> bool {
    match t {
        Term::Comp(f, b) => {
            &&& ground(t)
            &&& b.len() % 2 == 0
            &&& forall|i: int|
                0 <= i < b.len() ==> patient_slot(
                    letter(f, b.len() / 2, i / 2),
                    #[trigger] b[i],
                    i % 2 == 0,
                )
        },
        _ => false,
    }
}

pub open spec fn goal_seeded(e: ISet<Term>, l: Term) -> bool {
    forall|m: Map<nat, Term>| patient_lit(#[trigger] apply(l, m)) ==> e.contains(apply(l, m))
}

pub open spec fn item_seeded(e: ISet<Term>, it: BodyItem) -> bool {
    match it {
        BodyItem::Pos(l) => goal_seeded(e, l),
        BodyItem::Naf(gs) => forall|k: int| 0 <= k < gs.len() ==> goal_seeded(e, #[trigger] gs[k]),
    }
}

pub open spec fn clause_seeded(e: ISet<Term>, c: DocClause) -> bool {
    forall|j: int| 0 <= j < c.body.len() ==> item_seeded(e, #[trigger] c.body[j])
}

// --- the shape the reading needs of a knowledge clause ---
pub open spec fn spine(d: Term) -> bool
    decreases d,
{
    match d {
        Term::Nil => true,
        Term::Comp(f, a) => f == cons_name() && a.len() == 2 && a[0] is Var && spine(a[1]),
        _ => false,
    }
}

pub open spec fn arg_sorted(s: u8, t: Term) -> bool {
    if is_ref(s) {
        identity_shape(t) ==> {
            &&& ground(t->Comp_1[0])
            &&& ground(t->Comp_1[1])
            &&& ground(t->Comp_1[2])
            &&& ground(t->Comp_1[3])
            &&& spine(t->Comp_1[4])
        }
    } else {
        is_num(s) || ground(t)
    }
}

pub open spec fn lit_sorted(l: Term) -> bool {
    match l {
        Term::Comp(f, a) => forall|i: int|
            0 <= i < a.len() ==> arg_sorted(letter(f, a.len(), i), #[trigger] a[i]),
        _ => false,
    }
}

pub open spec fn item_sorted(it: BodyItem) -> bool {
    forall|k: int|
        0 <= k < item_terms(it).len() && !builtin(#[trigger] item_terms(it)[k]) ==> lit_sorted(
            item_terms(it)[k],
        )
}

pub open spec fn sorted(c: DocClause) -> bool {
    &&& lit_sorted(c.head)
    &&& forall|j: int| 0 <= j < c.body.len() ==> item_sorted(#[trigger] c.body[j])
}

// --- the table's individuals are the specification's ---
proof fn slot_found(f: Seq<u8>, len: nat, i: int, q: int)
    requires
        0 <= i <= q < 24,
        indicator(q) == (f, len),
    ensures
        i <= slot_from(f, len, i) < 24,
        indicator(slot_from(f, len, i)) == (f, len),
    decreases q - i,
{
    if indicator(i) != (f, len) {
        slot_found(f, len, i + 1, q);
    }
}

proof fn individual_letter(i: int, k: int)
    requires
        0 <= k < letters(i).len(),
        letters(i)[k] == 73,
    ensures
        individual_positions(i).contains(k),
{
    let s = individual_positions(i);
    if s.len() > 0 && s[0] == k {
    } else if s.len() > 1 && s[1] == k {
    } else if s.len() > 2 && s[2] == k {
    } else if s.len() > 3 && s[3] == k {
    } else {
        assert(false);
    }
}

// --- the reading commutes with valuations ---
// 2x ↦ the value of x, 2x + 1 ↦ its bare form.
pub open spec fn pmap(n: ISet<Term>, th: Map<nat, Term>) -> Map<nat, Term> {
    Map::new(
        th.dom().map(|x: nat| (2 * x) as nat).union(th.dom().map(|x: nat| (2 * x + 1) as nat)),
        |y: nat|
            if y % 2 == 0 {
                value(n, th[(y / 2) as nat])
            } else {
                bare(n, th[(y / 2) as nat])
            },
    )
}

pub proof fn pmap_at(n: ISet<Term>, th: Map<nat, Term>, x: nat)
    ensures
        pmap(n, th).contains_key((2 * x) as nat) == th.contains_key(x),
        pmap(n, th).contains_key((2 * x + 1) as nat) == th.contains_key(x),
        th.contains_key(x) ==> pmap(n, th)[(2 * x) as nat] == value(n, th[x]) && pmap(n, th)[(2 * x
            + 1) as nat] == bare(n, th[x]),
{
    broadcast use {vstd::set::group_set_lemmas, Set::lemma_map_contains};

    let (a, b) = (th.dom().map(|x: nat| (2 * x) as nat), th.dom().map(|x: nat| (2 * x + 1) as nat));
    let (u, v) = ((2 * x) as nat, (2 * x + 1) as nat);
    assert(a.contains(u) == th.contains_key(x)) by {
        if a.contains(u) {
            let z = choose|z: nat| #[trigger] th.dom().contains(z) && u == (2 * z) as nat;
            assert(z == x);
        }
        if th.contains_key(x) {
            assert(th.dom().contains(x));
        }
    }
    assert(b.contains(v) == th.contains_key(x)) by {
        if b.contains(v) {
            let z = choose|z: nat| #[trigger] th.dom().contains(z) && v == (2 * z + 1) as nat;
            assert(z == x);
        }
        if th.contains_key(x) {
            assert(th.dom().contains(x));
        }
    }
    assert(!b.contains(u)) by {
        if b.contains(u) {
            let z = choose|z: nat| #[trigger] th.dom().contains(z) && u == (2 * z + 1) as nat;
            assert(false);
        }
    }
    assert(!a.contains(v)) by {
        if a.contains(v) {
            let z = choose|z: nat| #[trigger] th.dom().contains(z) && v == (2 * z) as nat;
            assert(false);
        }
    }
    assert(u % 2 == 0 && u / 2 == x && v % 2 == 1 && v / 2 == x);
}

proof fn pmap_extends(n: ISet<Term>, big: Map<nat, Term>, th: Map<nat, Term>)
    requires
        extends(big, th),
    ensures
        extends(pmap(n, big), pmap(n, th)),
{
    assert forall|y: nat| #[trigger] pmap(n, th).contains_key(y) implies pmap(n, big).contains_key(
        y,
    ) && pmap(n, big)[y] == pmap(n, th)[y] by {
        let x = (y / 2) as nat;
        pmap_at(n, th, x);
        pmap_at(n, big, x);
        assert(y == (2 * x) as nat || y == (2 * x + 1) as nat);
        assert(th.contains_key(x));
    }
}

proof fn spine_commutes(n: ISet<Term>, d: Term, th: Map<nat, Term>)
    requires
        spine(d),
        forall|x: nat| #[trigger] occurs(x, d) ==> th.contains_key(x),
    ensures
        deps_bare(n, apply(d, th)) == apply(deps_pair(d), pmap(n, th)),
    decreases d,
{
    if let Term::Comp(f, a) = d {
        let pm = pmap(n, th);
        let x = a[0]->Var_0;
        assert(a[0] == Term::Var(x));
        assert(occurs(x, a[0]));
        occurs_all_any(x, a);
        assert(occurs(x, d));
        assert forall|y: nat| #[trigger] occurs(y, a[1]) implies th.contains_key(y) by {
            occurs_all_any(y, a);
            assert(occurs(y, d));
        }
        spine_commutes(n, a[1], th);
        pmap_at(n, th, x);
        apply_all_index(a, th);
        let u = apply_all(a, th);
        assert(u[0] == th[x] && u[1] == apply(a[1], th));
        let q = seq![Term::Var((2 * x + 1) as nat), deps_pair(a[1])];
        assert(deps_pair(d)->Comp_1 =~= q);
        assert(deps_pair(d) == Term::Comp(f, q));
        apply_all_index(q, pm);
        let v = apply_all(q, pm);
        assert(v[0] == apply(q[0], pm) && v[1] == apply(q[1], pm));
        assert(v =~= seq![bare(n, u[0]), deps_bare(n, u[1])]);
    }
}

// The argument of a knowledge literal under a valuation that binds its variables.
pub open spec fn arg_fits(n: ISet<Term>, t: Term, th: Map<nat, Term>) -> bool {
    &&& identity_shape(t) ==> n.contains(t->Comp_1[1])
    &&& forall|x: nat| #[trigger] occurs(x, t) ==> th.contains_key(x)
}

proof fn arg_commutes(n: ISet<Term>, s: u8, t: Term, th: Map<nat, Term>, first: bool)
    requires
        arg_sorted(s, t),
        arg_fits(n, t, th),
    ensures
        arg_image(n, s, apply(t, th), first) == apply(arg_pair(s, t, first), pmap(n, th)),
{
    let pm = pmap(n, th);
    if is_ref(s) {
        match t {
            Term::Var(x) => {
                assert(occurs(x, t));
                pmap_at(n, th, x);
            },
            Term::Comp(f, a) => {
                apply_all_index(a, th);
                let u = apply_all(a, th);
                if identity_shape(t) {
                    assert forall|i: int| 0 <= i < 4 implies u[i] == a[i] by {
                        assert(ground(a[i]));
                        assert(u[i] == apply(a[i], th));
                        apply_of_ground(a[i], th);
                    }
                    assert(u[4] == apply(a[4], th));
                    assert forall|y: nat| #[trigger] occurs(y, a[4]) implies th.contains_key(y) by {
                        occurs_all_any(y, a);
                        assert(occurs(y, t));
                    }
                    spine_commutes(n, a[4], th);
                    let d = if first {
                        deps_pair(a[4])
                    } else {
                        Term::Nil
                    };
                    let q = a.update(4, d);
                    apply_all_index(q, pm);
                    let v = apply_all(q, pm);
                    assert forall|i: int| 0 <= i < 4 implies v[i] == a[i] by {
                        assert(q[i] == a[i]);
                        assert(ground(a[i]));
                        assert(v[i] == apply(q[i], pm));
                        apply_of_ground(a[i], pm);
                    }
                    assert(q[4] == d);
                    assert(v[4] == apply(q[4], pm));
                    assert(origin(n, apply(t, th)));
                    if first {
                        assert(v =~= u.update(4, deps_bare(n, u[4])));
                    } else {
                        assert(v =~= u.update(4, Term::Nil));
                    }
                }
            },
            _ => {},
        }
    } else if !is_num(s) && first {
        apply_of_ground(t, th);
        apply_of_ground(t, pm);
    }
}

proof fn lit_commutes(n: ISet<Term>, l: Term, th: Map<nat, Term>)
    requires
        lit_sorted(l),
        forall|i: int| 0 <= i < l->Comp_1.len() ==> arg_fits(n, #[trigger] l->Comp_1[i], th),
    ensures
        image(n, apply(l, th)) == apply(pair_lit(l), pmap(n, th)),
{
    let pm = pmap(n, th);
    let (f, a) = (l->Comp_0, l->Comp_1);
    apply_all_index(a, th);
    let u = apply_all(a, th);
    let len = (2 * a.len()) as nat;
    let q = Seq::new(len, |i: int| arg_pair(letter(f, a.len(), i / 2), a[i / 2], i % 2 == 0));
    assert(pair_lit(l) == Term::Comp(f, q));
    apply_all_index(q, pm);
    let v = apply_all(q, pm);
    let b = Seq::new(
        (2 * u.len()) as nat,
        |i: int| arg_image(n, letter(f, u.len(), i / 2), u[i / 2], i % 2 == 0),
    );
    assert(image(n, apply(l, th)) == Term::Comp(f, b));
    assert forall|i: int| 0 <= i < len implies b[i] == v[i] by {
        let k = i / 2;
        assert(0 <= k < a.len());
        assert(u[k] == apply(a[k], th));
        assert(arg_fits(n, a[k], th));
        assert(v[i] == apply(q[i], pm));
        arg_commutes(n, letter(f, a.len(), k), a[k], th, i % 2 == 0);
    }
    assert(b =~= v);
}

// --- pairs, item by item ---
proof fn pair_goals_from(gs: Seq<Term>, q: int) -> (k: int)
    requires
        0 <= q < pair_goals(gs).len(),
    ensures
        0 <= k < gs.len(),
        !builtin(gs[k]),
        pair_goals(gs)[q] == pair_lit(gs[k]),
    decreases gs.len(),
{
    let rest = gs.drop_last();
    if !builtin(gs.last()) && q == pair_goals(gs).len() - 1 {
        gs.len() - 1
    } else {
        let k = pair_goals_from(rest, q);
        assert(rest[k] == gs[k]);
        k
    }
}

proof fn pair_goals_to(gs: Seq<Term>, k: int) -> (q: int)
    requires
        0 <= k < gs.len(),
        !builtin(gs[k]),
    ensures
        0 <= q < pair_goals(gs).len(),
        pair_goals(gs)[q] == pair_lit(gs[k]),
    decreases gs.len(),
{
    let rest = gs.drop_last();
    if k == gs.len() - 1 {
        pair_goals(gs).len() - 1
    } else {
        assert(rest[k] == gs[k]);
        pair_goals_to(rest, k)
    }
}

proof fn pair_body_from(items: Seq<BodyItem>, q: int) -> (j: int)
    requires
        0 <= q < pair_body(items).len(),
    ensures
        0 <= j < items.len(),
        pair_item(items[j]) == seq![pair_body(items)[q]],
    decreases items.len(),
{
    let rest = items.drop_last();
    if q < pair_body(rest).len() {
        let j = pair_body_from(rest, q);
        assert(rest[j] == items[j]);
        assert(pair_body(items)[q] == pair_body(rest)[q]);
        j
    } else {
        let one = pair_item(items.last());
        assert(one.len() == 1);
        assert(pair_body(items)[q] == one[0]);
        assert(one =~= seq![pair_body(items)[q]]);
        items.len() - 1
    }
}

proof fn pair_body_to(items: Seq<BodyItem>, j: int) -> (q: int)
    requires
        0 <= j < items.len(),
        pair_item(items[j]).len() > 0,
    ensures
        0 <= q < pair_body(items).len(),
        pair_body(items)[q] == pair_item(items[j])[0],
    decreases items.len(),
{
    let rest = items.drop_last();
    if j == items.len() - 1 {
        assert(pair_body(items)[pair_body(rest).len() as int] == pair_item(items[j])[0]);
        pair_body(rest).len() as int
    } else {
        assert(rest[j] == items[j]);
        let q = pair_body_to(rest, j);
        assert(pair_body(items)[q] == pair_body(rest)[q]);
        q
    }
}

// --- a composition ---
pub open spec fn patients_ok(p: Program) -> bool {
    &&& p.doc.len() == p.clauses.len()
    &&& forall|ci: int|
        0 <= ci < p.clauses.len() && p.doc[ci] >= p.patient ==> schema_literal(
            (#[trigger] p.clauses[ci]).head,
        ) && patient_ok(p, ci)
}

pub open spec fn kb_gated(p: Program, e: ISet<Term>, r: spec_fn(Term) -> nat) -> bool {
    forall|ci: int| #[trigger]
        knowledge(p, ci) ==> {
            &&& sorted(p.clauses[ci])
            &&& clause_gated(e, r, pair_clause(p.clauses[ci]))
            &&& clause_seeded(e, pair_clause(p.clauses[ci]))
        }
}

pub open spec fn patient_fact(p: Program, a: Term) -> bool {
    exists|ci: int|
        0 <= ci < p.clauses.len() && p.doc[ci] >= p.patient && a == (#[trigger] p.clauses[ci]).head
}

pub open spec fn envelope(p: Program, e: ISet<Term>) -> ISet<Term> {
    ISet::new(|a: Term| e.contains(image(kb_namespaces(p), a)) || patient_fact(p, a))
}

pub open spec fn pulled(p: Program, r: spec_fn(Term) -> nat) -> spec_fn(Term) -> nat {
    |a: Term| r(image(kb_namespaces(p), a))
}

// An identity among a literal's arguments names its Doc.
proof fn identity_named(l: Term, i: int)
    requires
        l is Comp,
        0 <= i < l->Comp_1.len(),
        identity_shape(l->Comp_1[i]),
    ensures
        namespaces(l).contains(l->Comp_1[i]->Comp_1[1]),
{
    let t = l->Comp_1[i];
    assert(subterms(t).contains(t));
    subterms_all_any(l->Comp_1, t);
    assert(subterms(l).contains(t));
    assert(namespace_of(t) == Option::Some(t->Comp_1[1]));
}

// A literal of a knowledge clause under a valuation that binds its variables.
proof fn goal_commutes(p: Program, l: Term, th: Map<nat, Term>)
    requires
        lit_sorted(l),
        forall|m: Term| #[trigger] namespaces(l).contains(m) ==> kb_namespaces(p).contains(m),
        forall|x: nat| #[trigger] occurs(x, l) ==> th.contains_key(x),
    ensures
        image(kb_namespaces(p), apply(l, th)) == apply(pair_lit(l), pmap(kb_namespaces(p), th)),
{
    let n = kb_namespaces(p);
    assert forall|i: int| 0 <= i < l->Comp_1.len() implies arg_fits(
        n,
        #[trigger] l->Comp_1[i],
        th,
    ) by {
        let t = l->Comp_1[i];
        if identity_shape(t) {
            identity_named(l, i);
            assert(namespaces(l).contains(t->Comp_1[1]));
        }
        assert forall|x: nat| #[trigger] occurs(x, t) implies th.contains_key(x) by {
            occurs_all_any(x, l->Comp_1);
            assert(occurs(x, l));
        }
    }
    lit_commutes(n, l, th);
}

proof fn head_named(p: Program, ci: int)
    requires
        knowledge(p, ci),
    ensures
        forall|m: Term| #[trigger]
            namespaces(p.clauses[ci].head).contains(m) ==> kb_namespaces(p).contains(m),
{
}

proof fn goal_named(p: Program, ci: int, j: int, k: int)
    requires
        knowledge(p, ci),
        0 <= j < p.clauses[ci].body.len(),
        0 <= k < item_terms(p.clauses[ci].body[j]).len(),
    ensures
        forall|m: Term| #[trigger]
            namespaces(item_terms(p.clauses[ci].body[j])[k]).contains(m) ==> kb_namespaces(
                p,
            ).contains(m),
{
}

// What the symbolic patient stands for.
proof fn patient_image(p: Program, a: Term)
    requires
        patients_ok(p),
        patient_fact(p, a),
    ensures
        patient_lit(image(kb_namespaces(p), a)),
{
    let n = kb_namespaces(p);
    let ci = choose|ci: int|
        0 <= ci < p.clauses.len() && p.doc[ci] >= p.patient && a == (#[trigger] p.clauses[ci]).head;
    assert(patient_ok(p, ci));
    let (f, args) = (a->Comp_0, a->Comp_1);
    let q0 = choose|i: int|
        0 <= i < indicator_count() && #[trigger] indicator(i) == (f, args.len());
    slot_found(f, args.len(), 0, q0);
    let q = slot_from(f, args.len(), 0);
    let b = image(n, a)->Comp_1;
    assert(b.len() == 2 * args.len());
    assert(b.len() / 2 == args.len());
    assert forall|i: int| 0 <= i < b.len() implies patient_slot(
        letter(f, b.len() / 2, i / 2),
        #[trigger] b[i],
        i % 2 == 0,
    ) && ground(b[i]) by {
        let k = i / 2;
        let t = args[k];
        let s = letter(f, args.len(), k);
        assert(b[i] == arg_image(n, s, t, i % 2 == 0));
        ground_all_at(args, k);
        if origin(n, t) {
            let d = t->Comp_1;
            assert(subterms(d[1]).contains(d[1]));
            subterms_all_any(d, d[1]);
            assert(subterms(t).contains(d[1]));
            subterms_all_any(args, d[1]);
            assert(subterms(a).contains(d[1]));
            assert(false);
        }
        if s == 73 {
            individual_letter(q, k);
            assert(indicator(q) == (f, args.len()));
            assert(individual_positions(q).contains(k));
            assert(t != actual());
        }
    }
    ground_all_from(b);
}

// A read goal of the composition's envelope, seen through the pair.
proof fn read_pair(p: Program, e: ISet<Term>, l: Term, th: Map<nat, Term>)
    requires
        patients_ok(p),
        goal_seeded(e, pair_lit(l)),
        lit_sorted(l),
        forall|m: Term| #[trigger] namespaces(l).contains(m) ==> kb_namespaces(p).contains(m),
        ground(apply(l, th)),
        envelope(p, e).contains(apply(l, th)),
    ensures
        e.contains(apply(pair_lit(l), pmap(kb_namespaces(p), th))),
        image(kb_namespaces(p), apply(l, th)) == apply(pair_lit(l), pmap(kb_namespaces(p), th)),
{
    assert forall|x: nat| #[trigger] occurs(x, l) implies th.contains_key(x) by {
        ground_apply_binds(l, th, x);
    }
    goal_commutes(p, l, th);
    if patient_fact(p, apply(l, th)) {
        patient_image(p, apply(l, th));
    }
}

pub open spec fn gate_ok(p: Program, e: ISet<Term>, r: spec_fn(Term) -> nat) -> bool {
    patients_ok(p) && kb_gated(p, e, r)
}

// A live instance of a knowledge clause reads its pair's instance.
pub proof fn live_pair(
    p: Program,
    e: ISet<Term>,
    r: spec_fn(Term) -> nat,
    ci: int,
    th: Map<nat, Term>,
)
    requires
        gate_ok(p, e, r),
        knowledge(p, ci),
        live(p, envelope(p, e), ci, th),
    ensures
        reads_in(e, pair_clause(p.clauses[ci]).body, pmap(kb_namespaces(p), th)),
        passes(e, r, pair_clause(p.clauses[ci]), pmap(kb_namespaces(p), th)),
        image(kb_namespaces(p), head_at(p, ci, th)) == apply(
            pair_lit(p.clauses[ci].head),
            pmap(kb_namespaces(p), th),
        ),
{
    let n = kb_namespaces(p);
    let c = p.clauses[ci];
    let pc = pair_clause(c);
    let m = pmap(n, th);
    let v = envelope(p, e);
    assert forall|q: int|
        0 <= q < pc.body.len() && (#[trigger] pc.body[q]) is Pos implies e.contains(
        apply(pc.body[q]->Pos_0, m),
    ) by {
        let j = pair_body_from(c.body, q);
        assert(pair_item(c.body[j])[0] == pc.body[q]);
        let l = c.body[j]->Pos_0;
        assert(c.body[j] is Pos && !builtin(l));
        assert(item_sorted(c.body[j]));
        assert(item_terms(c.body[j])[0] == l);
        assert(item_holds(v, v, c.body[j], th));
        builtin_apply_iff(l, th);
        goal_named(p, ci, j, 0);
        assert(item_seeded(e, pc.body[q]));
        assert forall|x: nat| #[trigger] occurs(x, l) implies th.contains_key(x) && ground(
            th[x],
        ) by {
            vars_occurs(l, x);
            assert(item_vars(c.body[j]).contains(x));
            assert(nonlocal(c, x));
        }
        crate::mc_subst::apply_ground(l, th);
        read_pair(p, e, l, th);
    }
    assert(clause_gated(e, r, pc));
    head_named(p, ci);
    assert forall|x: nat| #[trigger] occurs(x, c.head) implies th.contains_key(x) by {
        vars_occurs(c.head, x);
        assert(nonlocal(c, x));
    }
    goal_commutes(p, c.head, th);
}

// The image of a positive read of a live instance.
pub proof fn positive_image(
    p: Program,
    e: ISet<Term>,
    r: spec_fn(Term) -> nat,
    ci: int,
    th: Map<nat, Term>,
    j: int,
)
    requires
        gate_ok(p, e, r),
        knowledge(p, ci),
        live(p, envelope(p, e), ci, th),
        0 <= j < p.clauses[ci].body.len(),
        p.clauses[ci].body[j] is Pos,
        !builtin(p.clauses[ci].body[j]->Pos_0),
    ensures
        image(kb_namespaces(p), apply(p.clauses[ci].body[j]->Pos_0, th)) == apply(
            pair_lit(p.clauses[ci].body[j]->Pos_0),
            pmap(kb_namespaces(p), th),
        ),
{
    let c = p.clauses[ci];
    let l = c.body[j]->Pos_0;
    assert(sorted(c));
    assert(item_sorted(c.body[j]));
    assert(item_terms(c.body[j])[0] == l);
    goal_named(p, ci, j, 0);
    assert forall|x: nat| #[trigger] occurs(x, l) implies th.contains_key(x) by {
        vars_occurs(l, x);
        assert(item_vars(c.body[j]).contains(x));
        assert(nonlocal(c, x));
    }
    goal_commutes(p, l, th);
}

// An identity of a knowledge clause's head = a knowledge identity.
pub proof fn identity_origin(p: Program, ci: int, i: int)
    requires
        knowledge(p, ci),
        lit_sorted(p.clauses[ci].head),
        0 <= i < p.clauses[ci].head->Comp_1.len(),
        identity_shape(p.clauses[ci].head->Comp_1[i]),
    ensures
        kb_namespaces(p).contains(p.clauses[ci].head->Comp_1[i]->Comp_1[1]),
{
    identity_named(p.clauses[ci].head, i);
    head_named(p, ci);
}

// A ground term holds no variable.
pub proof fn ground_free(t: Term, x: nat)
    requires
        ground(t),
    ensures
        !occurs(x, t),
    decreases t,
{
    if let Term::Comp(_, a) = t {
        occurs_all_any(x, a);
        if occurs(x, t) {
            let i = choose|i: int| 0 <= i < a.len() && #[trigger] occurs(x, a[i]);
            ground_all_at(a, i);
            ground_free(a[i], x);
        }
    }
}

proof fn naf_ordered(
    p: Program,
    e: ISet<Term>,
    r: spec_fn(Term) -> nat,
    ci: int,
    th: Map<nat, Term>,
    j: int,
)
    requires
        gate_ok(p, e, r),
        knowledge(p, ci),
        live(p, envelope(p, e), ci, th),
        0 <= j < p.clauses[ci].body.len(),
        p.clauses[ci].body[j] is Naf,
    ensures
        item_ordered(
            envelope(p, e),
            pulled(p, r),
            p.clauses[ci].body[j],
            th,
            pulled(p, r)(head_at(p, ci, th)),
        ),
{
    let n = kb_namespaces(p);
    let v = envelope(p, e);
    let c = p.clauses[ci];
    let pc = pair_clause(c);
    let m = pmap(n, th);
    let gs = c.body[j]->Naf_0;
    let ps = pair_goals(gs);
    let top = r(apply(pc.head, m));
    live_pair(p, e, r, ci, th);
    assert forall|w: Map<nat, Term>| #[trigger] conj_holds(v, witness(gs, th, w)) implies forall|
        k: int,
    |
        0 <= k < witness(gs, th, w).len() && !builtin(#[trigger] witness(gs, th, w)[k]) ==> pulled(
            p,
            r,
        )(witness(gs, th, w)[k]) < top by {
        let ws = witness(gs, th, w);
        let t = w.union_prefer_right(th);
        let mw = pmap(n, t);
        apply_all_index(gs, th);
        apply_all_index(apply_all(gs, th), w);
        assert(extends(t, th));
        pmap_extends(n, t, th);
        assert forall|k: int| 0 <= k < gs.len() implies #[trigger] ws[k] == apply(gs[k], t)
            && ground(ws[k]) by {
            assert(apply_all(gs, th)[k] == apply(gs[k], th));
            apply_compose(gs[k], th, w);
            ground_all_at(ws, k);
        }
        // Each schema goal of the witness: its image is the pair's instance under mw, inside e.
        assert forall|k: int| 0 <= k < gs.len() && !builtin(#[trigger] gs[k]) implies e.contains(
            apply(pair_lit(gs[k]), mw),
        ) && image(n, ws[k]) == apply(pair_lit(gs[k]), mw) by {
            let q = pair_goals_to(gs, k);
            assert(pair_item(c.body[j]).len() == 1);
            let i = pair_body_to(c.body, j);
            assert(pc.body[i] == BodyItem::Naf(ps));
            assert(item_seeded(e, pc.body[i]));
            assert(goal_seeded(e, ps[q]));
            assert(item_sorted(c.body[j]));
            assert(item_terms(c.body[j])[k] == gs[k]);
            assert(lit_sorted(gs[k]));
            goal_named(p, ci, j, k);
            builtin_apply_iff(gs[k], t);
            assert(ws[k] == apply(gs[k], t));
            assert(holds(v, ws[k]));
            read_pair(p, e, gs[k], t);
        }
        assert forall|k: int| 0 <= k < ws.len() && !builtin(#[trigger] ws[k]) implies pulled(p, r)(
            ws[k],
        ) < top by {
            assert(ws[k] == apply(gs[k], t));
            if builtin(gs[k]) {
                builtin_apply_iff(gs[k], t);
            }
            let q = pair_goals_to(gs, k);
            assert(pair_item(c.body[j]).len() == 1);
            let i = pair_body_to(c.body, j);
            assert(pc.body[i] == BodyItem::Naf(ps));
            assert(goals_in(e, ps, mw)) by {
                assert forall|z: int| 0 <= z < ps.len() implies e.contains(
                    apply(#[trigger] ps[z], mw),
                ) by {
                    let y = pair_goals_from(gs, z);
                    assert(!builtin(gs[y]));
                }
            }
            assert(below(e, r, pc.body[i], m, top));
            assert(r(apply(ps[q], mw)) < top);
        }
    }
}

// The order half: the gate's conditions over the pairs order every composition.
pub proof fn gate_ordered(p: Program, e: ISet<Term>, r: spec_fn(Term) -> nat)
    requires
        gate_ok(p, e, r),
    ensures
        env_closed(p, envelope(p, e)),
        ordered(p, envelope(p, e), pulled(p, r)),
{
    let n = kb_namespaces(p);
    let v = envelope(p, e);
    let u = pulled(p, r);
    assert forall|ci: int, th: Map<nat, Term>| #[trigger] live(p, v, ci, th) implies v.contains(
        head_at(p, ci, th),
    ) by {
        if p.doc[ci] >= p.patient {
            assert(patient_ok(p, ci));
            apply_of_ground(p.clauses[ci].head, th);
            assert(patient_fact(p, head_at(p, ci, th)));
        } else {
            assert(knowledge(p, ci));
            live_pair(p, e, r, ci, th);
        }
    }
    assert forall|ci: int, th: Map<nat, Term>, j: int|
        #![trigger live(p, v, ci, th), p.clauses[ci].body[j]]
        live(p, v, ci, th) && 0 <= j < p.clauses[ci].body.len() implies item_ordered(
        v,
        u,
        p.clauses[ci].body[j],
        th,
        u(head_at(p, ci, th)),
    ) by {
        let c = p.clauses[ci];
        if p.doc[ci] >= p.patient {
            assert(patient_ok(p, ci));
        } else {
            assert(knowledge(p, ci));
            live_pair(p, e, r, ci, th);
            if c.body[j] is Naf {
                naf_ordered(p, e, r, ci, th, j);
            } else {
                let l = c.body[j]->Pos_0;
                let pc = pair_clause(c);
                assert(item_sorted(c.body[j]) || builtin(l));
                if !builtin(apply(l, th)) {
                    if l is Comp {
                        builtin_apply_iff(l, th);
                    }
                    assert(item_terms(c.body[j])[0] == l);
                    assert(!builtin(l));
                    assert(pair_item(c.body[j])[0] == BodyItem::Pos(pair_lit(l)));
                    let i = pair_body_to(c.body, j);
                    assert(below(e, r, pc.body[i], pmap(n, th), r(apply(pc.head, pmap(n, th)))));
                    goal_named(p, ci, j, 0);
                    assert forall|x: nat| #[trigger] occurs(x, l) implies th.contains_key(x) by {
                        vars_occurs(l, x);
                        assert(item_vars(c.body[j]).contains(x));
                        assert(nonlocal(c, x));
                    }
                    goal_commutes(p, l, th);
                }
            }
        }
    }
}

// --- the compiler's renaming ---
pub open spec fn all_ground(e: ISet<Term>) -> bool {
    forall|a: Term| #[trigger] e.contains(a) ==> ground(a)
}

// A ground instance reads the same through the renamed literal.
proof fn renamed_ground(l: Term, r: Map<nat, Term>, n: nat, m: Map<nat, Term>)
    requires
        renames(r, n),
        forall|x: nat| #[trigger] occurs(x, l) ==> x < n,
        ground(apply(l, m)),
    ensures
        apply(apply(l, r), push(r, n, m)) == apply(l, m),
{
    let b = push(r, n, m);
    assert forall|x: nat| #[trigger] occurs(x, l) implies {
        &&& x < n
        &&& m.contains_key(x)
        &&& b.contains_key(r[x]->Var_0)
        &&& m[x] == b[r[x]->Var_0]
    } by {
        ground_apply_binds(l, m, x);
        push_at(r, n, m, x);
    }
    apply_through(l, r, n, m, b);
}

proof fn push_extends(r: Map<nat, Term>, n: nat, w: Map<nat, Term>, m: Map<nat, Term>)
    requires
        renames(r, n),
        extends(w, m),
    ensures
        extends(push(r, n, w), push(r, n, m)),
{
    assert forall|y: nat| #[trigger] push(r, n, m).contains_key(y) implies push(
        r,
        n,
        w,
    ).contains_key(y) && push(r, n, w)[y] == push(r, n, m)[y] by {
        let x = push_from(r, n, n, m, y);
        assert(m.contains_key(x));
        push_at(r, n, w, x);
    }
}

proof fn body_below_at(c: DocClause, n: nat, j: int, k: int)
    requires
        clause_below(c, n),
        0 <= j < c.body.len(),
        0 <= k < item_terms(c.body[j]).len(),
    ensures
        forall|x: nat| #[trigger] occurs(x, item_terms(c.body[j])[k]) ==> x < n,
{
    let l = item_terms(c.body[j])[k];
    assert forall|x: nat| #[trigger] occurs(x, l) implies x < n by {
        vars_occurs(l, x);
        match c.body[j] {
            BodyItem::Pos(_) => {},
            BodyItem::Naf(gs) => {
                vars_all_any(gs, x);
            },
        }
        assert(item_vars(c.body[j]).contains(x));
    }
}

// A valuation of the clause over e, carried to its renaming.
pub proof fn carried(e: ISet<Term>, c: DocClause, s: Map<nat, Term>, n: nat, m: Map<nat, Term>)
    requires
        all_ground(e),
        renames(s, n),
        clause_below(c, n),
        safe_clause(c),
        reads_in(e, c.body, m),
    ensures
        reads_in(e, rename_clause(c, s).body, push(s, n, m)),
        apply(rename_clause(c, s).head, push(s, n, m)) == apply(c.head, m),
        forall|j: int|
            0 <= j < c.body.len() && (#[trigger] c.body[j]) is Pos ==> apply(
                rename_clause(c, s).body[j]->Pos_0,
                push(s, n, m),
            ) == apply(c.body[j]->Pos_0, m),
{
    let d = rename_clause(c, s);
    let b = push(s, n, m);
    assert forall|j: int| 0 <= j < c.body.len() && (#[trigger] c.body[j]) is Pos implies apply(
        d.body[j]->Pos_0,
        b,
    ) == apply(c.body[j]->Pos_0, m) by {
        let l = c.body[j]->Pos_0;
        assert(e.contains(apply(l, m)));
        assert(item_terms(c.body[j])[0] == l);
        body_below_at(c, n, j, 0);
        renamed_ground(l, s, n, m);
    }
    assert(reads_in(e, d.body, b)) by {
        assert forall|j: int|
            0 <= j < d.body.len() && (#[trigger] d.body[j]) is Pos implies e.contains(
            apply(d.body[j]->Pos_0, b),
        ) by {
            assert(c.body[j] is Pos);
            assert(e.contains(apply(c.body[j]->Pos_0, m)));
        }
    }
    assert forall|x: nat| #[trigger] occurs(x, c.head) implies {
        &&& x < n
        &&& m.contains_key(x)
        &&& b.contains_key(s[x]->Var_0)
        &&& m[x] == b[s[x]->Var_0]
    } by {
        vars_occurs(c.head, x);
        binders_any(c.body, x);
        let j = choose|j: int|
            0 <= j < c.body.len() && #[trigger] item_binds(c.body[j]).contains(x);
        let l = c.body[j]->Pos_0;
        assert(e.contains(apply(l, m)));
        assert(occurs(x, l)) by {
            if builtin(l) {
                let o = builtin_outputs(l);
                vars_all_any(o, x);
                let q = choose|q: int| 0 <= q < o.len() && #[trigger] occurs(x, o[q]);
                assert(o[q] == l->Comp_1[4 + q]);
                occurs_all_any(x, l->Comp_1);
            } else {
                vars_occurs(l, x);
            }
        }
        ground_apply_binds(l, m, x);
        push_at(s, n, m, x);
    }
    apply_through(c.head, s, n, m, b);
}

// What holds of the renamed clause's instances holds of the clause's.
pub proof fn gated_renamed(
    e: ISet<Term>,
    r: spec_fn(Term) -> nat,
    c: DocClause,
    s: Map<nat, Term>,
    n: nat,
)
    requires
        all_ground(e),
        renames(s, n),
        clause_below(c, n),
        safe_clause(c),
        clause_gated(e, r, rename_clause(c, s)),
    ensures
        clause_gated(e, r, c),
{
    let d = rename_clause(c, s);
    assert forall|m: Map<nat, Term>| #[trigger] reads_in(e, c.body, m) implies passes(
        e,
        r,
        c,
        m,
    ) by {
        let b = push(s, n, m);
        carried(e, c, s, n, m);
        assert(passes(e, r, d, b));
        let top = r(apply(c.head, m));
        assert forall|j: int| 0 <= j < c.body.len() implies below(
            e,
            r,
            #[trigger] c.body[j],
            m,
            top,
        ) by {
            assert(below(e, r, d.body[j], b, top));
            match c.body[j] {
                BodyItem::Pos(l) => {
                    assert(e.contains(apply(l, m)));
                    assert(item_terms(c.body[j])[0] == l);
                    body_below_at(c, n, j, 0);
                    renamed_ground(l, s, n, m);
                },
                BodyItem::Naf(gs) => {
                    let hs = apply_all(gs, s);
                    apply_all_index(gs, s);
                    assert(d.body[j] == BodyItem::Naf(hs));
                    assert forall|w: Map<nat, Term>, k: int|
                        #![trigger goals_in(e, gs, w), gs[k]]
                        extends(w, m) && goals_in(e, gs, w) && 0 <= k < gs.len() implies r(
                        apply(gs[k], w),
                    ) < top by {
                        let bw = push(s, n, w);
                        push_extends(s, n, w, m);
                        assert forall|z: int| 0 <= z < hs.len() implies apply(#[trigger] hs[z], bw)
                            == apply(gs[z], w) && e.contains(apply(hs[z], bw)) by {
                            assert(e.contains(apply(gs[z], w)));
                            assert(item_terms(c.body[j])[z] == gs[z]);
                            body_below_at(c, n, j, z);
                            renamed_ground(gs[z], s, n, w);
                            assert(hs[z] == apply(gs[z], s));
                        }
                        assert(goals_in(e, hs, bw));
                        assert(apply(hs[k], bw) == apply(gs[k], w));
                        assert(r(apply(hs[k], bw)) < top);
                    }
                },
            }
        }
    }
}

proof fn seeded_goal_renamed(e: ISet<Term>, l: Term, s: Map<nat, Term>, n: nat)
    requires
        renames(s, n),
        forall|x: nat| #[trigger] occurs(x, l) ==> x < n,
        goal_seeded(e, apply(l, s)),
    ensures
        goal_seeded(e, l),
{
    assert forall|m: Map<nat, Term>| patient_lit(#[trigger] apply(l, m)) implies e.contains(
        apply(l, m),
    ) by {
        renamed_ground(l, s, n, m);
        assert(apply(apply(l, s), push(s, n, m)) == apply(l, m));
    }
}

proof fn negation_seeded(e: ISet<Term>, gs: Seq<Term>, k: int)
    requires
        item_seeded(e, BodyItem::Naf(gs)),
        0 <= k < gs.len(),
    ensures
        goal_seeded(e, gs[k]),
{
    let it = BodyItem::Naf(gs);
    assert(it->Naf_0 =~= gs);
    assert(goal_seeded(e, it->Naf_0[k]));
}

pub proof fn seeded_renamed(e: ISet<Term>, c: DocClause, s: Map<nat, Term>, n: nat)
    requires
        renames(s, n),
        clause_below(c, n),
        clause_seeded(e, rename_clause(c, s)),
    ensures
        clause_seeded(e, c),
{
    let d = rename_clause(c, s);
    assert forall|j: int| 0 <= j < c.body.len() implies item_seeded(e, #[trigger] c.body[j]) by {
        assert(item_seeded(e, d.body[j]));
        match c.body[j] {
            BodyItem::Pos(l) => {
                assert(item_terms(c.body[j])[0] == l);
                body_below_at(c, n, j, 0);
                seeded_goal_renamed(e, l, s, n);
            },
            BodyItem::Naf(gs) => {
                let hs = apply_all(gs, s);
                apply_all_index(gs, s);
                assert(d.body[j] == BodyItem::Naf(hs));
                assert(item_seeded(e, BodyItem::Naf(hs)));
                assert(hs.len() == gs.len());
                assert forall|k: int| 0 <= k < gs.len() implies goal_seeded(
                    e,
                    #[trigger] gs[k],
                ) by {
                    assert(hs[k] == apply(gs[k], s));
                    negation_seeded(e, hs, k);
                    assert(item_terms(c.body[j])[k] == gs[k]);
                    body_below_at(c, n, j, k);
                    seeded_goal_renamed(e, gs[k], s, n);
                }
            },
        }
    }
}

} // verus!
