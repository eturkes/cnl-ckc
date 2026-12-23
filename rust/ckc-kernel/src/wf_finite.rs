#[cfg(verus_keep_ghost)]
use crate::mc_safe::{binders_any, occurs_all_any, vars_all_any, vars_occurs};
#[cfg(verus_keep_ghost)]
use crate::mc_subst::{apply_all_index, apply_of_ground, builtin_apply_iff, ground_all_from};
#[cfg(verus_keep_ghost)]
use crate::wf_abs::*;
#[cfg(verus_keep_ghost)]
use crate::wf_order::lemma_conj_mono;
#[cfg(verus_keep_ghost)]
use ckc_spec::arith::{arith_result, is_arith, product_name, quotient_name};
#[cfg(verus_keep_ghost)]
use ckc_spec::engine::{list_term, occurs};
use ckc_spec::model::*;
use ckc_spec::term::Term;
#[cfg(verus_keep_ghost)]
use ckc_spec::term::ground;
use ckc_spec::v1text::{BodyItem, DocClause};
#[cfg(verus_keep_ghost)]
use ckc_spec::wfm::*;
use vstd::prelude::*;

verus! {

// The gate's second promise (contract wfc D7): the knowledge base + any admitted patient has a
// finite envelope. o = one rank per identity value (its Deps one level deep), rising from each value
// a clause binds to the identity its head builds from it; k = one rank per image, never falling from
// a counted read to a counted head, rising where the clause computes. Every argument then lies in a
// level of a universe built from the program's own terms.
pub ghost struct Grow {
    pub o: spec_fn(Term) -> nat,
    pub k: spec_fn(Term) -> nat,
    pub cap: nat,  // bounds both ranks + every body length
}

// The rank of a value: the symbolic patient + `actual` have none.
pub open spec fn dep(w: Grow, b: Term) -> nat {
    if identity_shape(b) {
        (w.o)(b)
    } else {
        0
    }
}

pub open spec fn depth(n: ISet<Term>, w: Grow, t: Term) -> nat {
    dep(w, value(n, t))
}

pub open spec fn count(n: ISet<Term>, w: Grow, a: Term) -> nat {
    (w.k)(image(n, a))
}

// Where the identity t of a pair's head names the clause's variable v (its Deps hold 2v + 1, the bare
// form; the body binds 2v, the value), v's value ranks below the identity.
pub open spec fn dep_below(w: Grow, t: Term, v: nat, m: Map<nat, Term>) -> bool {
    occurs((2 * v + 1) as nat, t) ==> dep(w, apply(Term::Var((2 * v) as nat), m)) < (w.o)(
        apply(t, m),
    )
}

pub open spec fn builds(w: Grow, h: Term, m: Map<nat, Term>) -> bool {
    forall|a: int, v: nat|
        0 <= a < h->Comp_1.len() && identity_shape(h->Comp_1[a]) ==> #[trigger] dep_below(
            w,
            h->Comp_1[a],
            v,
            m,
        )
}

pub open spec fn clause_builds(e: ISet<Term>, w: Grow, c: DocClause) -> bool {
    forall|m: Map<nat, Term>| #[trigger]
        reads_in(e, pair_clause(c).body, m) ==> builds(w, pair_clause(c).head, m)
}

// l holds a variable at a number-like position.
pub open spec fn counts(l: Term) -> bool {
    match l {
        Term::Comp(f, a) => exists|i: int|
            0 <= i < a.len() && is_num(letter(f, a.len(), i)) && (#[trigger] a[i]) is Var,
        _ => false,
    }
}

pub open spec fn arith_item(it: BodyItem) -> bool {
    match it {
        BodyItem::Pos(Term::Comp(f, a)) => is_arith(f, a.len()),
        _ => false,
    }
}

pub open spec fn computes(c: DocClause) -> bool {
    exists|j: int| 0 <= j < c.body.len() && #[trigger] arith_item(c.body[j])
}

// A counted read ranks at most as high as the counted head, below it where the clause computes.
pub open spec fn climbs(w: Grow, c: DocClause, m: Map<nat, Term>) -> bool {
    let h = (w.k)(apply(pair_lit(c.head), m));
    counts(c.head) ==> {
        &&& computes(c) ==> h >= 1
        &&& forall|j: int|
            0 <= j < c.body.len() && (#[trigger] c.body[j]) is Pos && !builtin(c.body[j]->Pos_0)
                && counts(c.body[j]->Pos_0) ==> {
                &&& (w.k)(apply(pair_lit(c.body[j]->Pos_0), m)) <= h
                &&& computes(c) ==> (w.k)(apply(pair_lit(c.body[j]->Pos_0), m)) < h
            }
    }
}

pub open spec fn clause_climbs(e: ISet<Term>, w: Grow, c: DocClause) -> bool {
    forall|m: Map<nat, Term>| #[trigger] reads_in(e, pair_clause(c).body, m) ==> climbs(w, c, m)
}

// --- shapes: a variable stays number-like or a reference; arguments are variables, constants or,
// in a head, identities over references ---
pub open spec fn arg_fine(s: u8, t: Term, head: bool, num: spec_fn(nat) -> bool) -> bool {
    match t {
        Term::Var(x) => if is_num(s) {
            num(x)
        } else {
            is_ref(s) && !num(x)
        },
        _ => ground(t) || (head && is_ref(s) && identity_shape(t) && forall|x: nat| #[trigger]
            occurs(x, t) ==> !num(x)),
    }
}

pub open spec fn lit_fine(l: Term, head: bool, num: spec_fn(nat) -> bool) -> bool {
    match l {
        Term::Comp(f, a) => forall|i: int|
            0 <= i < a.len() ==> arg_fine(
                if builtin(l) {
                    78u8
                } else {
                    letter(f, a.len(), i)
                },
                #[trigger] a[i],
                head,
                num,
            ),
        _ => false,
    }
}

pub open spec fn fine(c: DocClause, num: spec_fn(nat) -> bool) -> bool {
    &&& !builtin(c.head)
    &&& lit_fine(c.head, true, num)
    &&& forall|j: int|
        0 <= j < c.body.len() && (#[trigger] c.body[j]) is Pos ==> lit_fine(
            c.body[j]->Pos_0,
            false,
            num,
        )
}

pub open spec fn clause_finite(e: ISet<Term>, w: Grow, c: DocClause) -> bool {
    &&& c.body.len() <= w.cap
    &&& safe_clause(c)
    &&& exists|num: spec_fn(nat) -> bool| #[trigger] fine(c, num)
    &&& clause_builds(e, w, c)
    &&& clause_climbs(e, w, c)
}

pub open spec fn kb_finite(p: Program, e: ISet<Term>, w: Grow) -> bool {
    &&& forall|t: Term| #[trigger] (w.o)(t) <= w.cap
    &&& forall|t: Term| #[trigger] (w.k)(t) <= w.cap
    &&& forall|ci: int| #[trigger] knowledge(p, ci) ==> clause_finite(e, w, p.clauses[ci])
}

// --- the universe ---
pub open spec fn vector_ok<A>(s: Seq<A>, values: Set<A>, n: nat) -> bool {
    s.len() == n && forall|j: int| 0 <= j < s.len() ==> values.contains(s[j])
}

pub open spec fn vectors<A>(values: Set<A>, n: nat) -> Set<Seq<A>>
    decreases n,
{
    if n == 0 {
        Set::empty().insert(Seq::empty())
    } else {
        values.map(
            |last: A| vectors(values, (n - 1) as nat).map(|prefix: Seq<A>| prefix.push(last)),
        ).flatten()
    }
}

proof fn vector_membership<A>(values: Set<A>, n: nat, s: Seq<A>)
    ensures
        vectors(values, n).contains(s) == vector_ok(s, values, n),
    decreases n,
{
    broadcast use {Set::lemma_map_contains, Set::lemma_flatten_contains};

    if n == 0 {
        if s.len() == 0 {
            assert(s =~= Seq::<A>::empty());
        }
    } else {
        let smaller = vectors(values, (n - 1) as nat);
        let family = values.map(|last: A| smaller.map(|prefix: Seq<A>| prefix.push(last)));
        if vector_ok(s, values, n) {
            let prefix = s.drop_last();
            let last = s[s.len() - 1];
            vector_membership(values, (n - 1) as nat, prefix);
            assert(prefix.push(last) =~= s);
            let image = smaller.map(|prefix: Seq<A>| prefix.push(last));
            assert(image.contains(s));
            assert(family.contains(image));
        }
        if vectors(values, n).contains(s) {
            let image = choose|image: Set<Seq<A>>| family.contains(image) && image.contains(s);
            let last = choose|last: A|
                values.contains(last) && image == smaller.map(|prefix: Seq<A>| prefix.push(last));
            let prefix = choose|prefix: Seq<A>| smaller.contains(prefix) && s == prefix.push(last);
            vector_membership(values, (n - 1) as nat, prefix);
            assert(vector_ok(s, values, n));
        }
    }
}

pub open spec fn lit_args(l: Term) -> Set<Term> {
    match l {
        Term::Comp(_, a) => a.to_set(),
        _ => Set::empty(),
    }
}

pub open spec fn items_args(items: Seq<BodyItem>) -> Set<Term>
    decreases items.len(),
{
    if items.len() == 0 {
        Set::empty()
    } else {
        items_args(items.drop_last()).union(
            match items.last() {
                BodyItem::Pos(l) => lit_args(l),
                BodyItem::Naf(_) => Set::empty(),
            },
        )
    }
}

pub open spec fn clauses_args(cs: Seq<DocClause>) -> Set<Term>
    decreases cs.len(),
{
    if cs.len() == 0 {
        Set::empty()
    } else {
        clauses_args(cs.drop_last()).union(lit_args(cs.last().head)).union(
            items_args(cs.last().body),
        )
    }
}

pub open spec fn out(name: Seq<u8>, q: Seq<Term>, second: bool) -> Term {
    match arith_result(Term::Comp(name, q + seq![Term::Nil, Term::Nil])) {
        Option::Some((s, n)) => if second {
            n
        } else {
            s
        },
        Option::None => Term::Nil,
    }
}

pub open spec fn outs(v: Set<Term>) -> Set<Term> {
    let qs = vectors(v, 4);
    qs.map(|q: Seq<Term>| out(product_name(), q, false)).union(
        qs.map(|q: Seq<Term>| out(product_name(), q, true)),
    ).union(qs.map(|q: Seq<Term>| out(quotient_name(), q, false))).union(
        qs.map(|q: Seq<Term>| out(quotient_name(), q, true)),
    )
}

pub open spec fn chain(v: Set<Term>, k: nat) -> Set<Term>
    decreases k,
{
    if k == 0 {
        v
    } else {
        chain(v, (k - 1) as nat).union(outs(chain(v, (k - 1) as nat)))
    }
}

pub open spec fn spine_len(d: Term) -> nat
    decreases d,
{
    match d {
        Term::Comp(_, a) => if a.len() == 2 {
            1 + spine_len(a[1])
        } else {
            0
        },
        _ => 0,
    }
}

pub open spec fn dep_len(t: Term) -> nat {
    if identity_shape(t) {
        spine_len(t->Comp_1[4])
    } else {
        0
    }
}

pub open spec fn built(t: Term, v: Set<Term>) -> Set<Term> {
    vectors(v, dep_len(t)).map(|q: Seq<Term>| with_deps(t, list_term(q)))
}

pub open spec fn idents(args: Set<Term>, v: Set<Term>) -> Set<Term> {
    args.map(|t: Term| built(t, v)).flatten()
}

pub open spec fn level(args: Set<Term>, cap: nat, k: nat) -> Set<Term>
    decreases k,
{
    if k == 0 {
        args
    } else {
        chain(level(args, cap, (k - 1) as nat), cap).union(
            idents(args, level(args, cap, (k - 1) as nat)),
        )
    }
}

pub open spec fn cell(p: Program, w: Grow, a: Term, i: int) -> bool {
    let n = kb_namespaces(p);
    let args = clauses_args(p.clauses);
    let t = a->Comp_1[i];
    let s = letter(a->Comp_0, a->Comp_1.len(), i);
    if is_ref(s) {
        level(args, w.cap, depth(n, w, t)).contains(t)
    } else if is_num(s) {
        level(args, w.cap, count(n, w, a)).contains(t)
    } else {
        args.contains(t)
    }
}

pub open spec fn cells(p: Program, w: Grow, a: Term) -> bool {
    a is Comp && forall|i: int| 0 <= i < a->Comp_1.len() ==> #[trigger] cell(p, w, a, i)
}

pub open spec fn shaped(h: Term, v: Set<Term>) -> Set<Term> {
    vectors(v, h->Comp_1.len()).map(|q: Seq<Term>| Term::Comp(h->Comp_0, q))
}

pub open spec fn facts(p: Program, e: ISet<Term>, w: Grow) -> Set<Term> {
    let v = level(clauses_args(p.clauses), w.cap, w.cap);
    p.clauses.map_values(|c: DocClause| c.head).to_set().map(
        |h: Term| shaped(h, v),
    ).flatten().filter(|a: Term| envelope(p, e).contains(a) && cells(p, w, a))
}

// --- set facts ---
proof fn union_has(a: Set<Term>, b: Set<Term>, t: Term)
    ensures
        a.union(b).contains(t) == (a.contains(t) || b.contains(t)),
{
    broadcast use vstd::set::group_set_lemmas;

}

proof fn lit_arg_in(l: Term, i: int)
    requires
        l is Comp,
        0 <= i < l->Comp_1.len(),
    ensures
        lit_args(l).contains(l->Comp_1[i]),
{
    l->Comp_1.to_set_ensures();
}

proof fn item_arg_in(items: Seq<BodyItem>, j: int, i: int)
    requires
        0 <= j < items.len(),
        items[j] is Pos,
        items[j]->Pos_0 is Comp,
        0 <= i < items[j]->Pos_0->Comp_1.len(),
    ensures
        items_args(items).contains(items[j]->Pos_0->Comp_1[i]),
    decreases items.len(),
{
    let t = items[j]->Pos_0->Comp_1[i];
    let rest = items_args(items.drop_last());
    let last = match items.last() {
        BodyItem::Pos(l) => lit_args(l),
        BodyItem::Naf(_) => Set::empty(),
    };
    union_has(rest, last, t);
    if j == items.len() - 1 {
        lit_arg_in(items[j]->Pos_0, i);
    } else {
        assert(items.drop_last()[j] == items[j]);
        item_arg_in(items.drop_last(), j, i);
    }
}

proof fn clause_args_in(cs: Seq<DocClause>, ci: int, t: Term)
    requires
        0 <= ci < cs.len(),
        lit_args(cs[ci].head).contains(t) || items_args(cs[ci].body).contains(t),
    ensures
        clauses_args(cs).contains(t),
    decreases cs.len(),
{
    let rest = clauses_args(cs.drop_last());
    union_has(rest, lit_args(cs.last().head), t);
    union_has(rest.union(lit_args(cs.last().head)), items_args(cs.last().body), t);
    if ci < cs.len() - 1 {
        assert(cs.drop_last()[ci] == cs[ci]);
        clause_args_in(cs.drop_last(), ci, t);
    }
}

proof fn chain_mono(v: Set<Term>, a: nat, b: nat)
    requires
        a <= b,
    ensures
        chain(v, a).subset_of(chain(v, b)),
    decreases b,
{
    if a < b {
        chain_mono(v, a, (b - 1) as nat);
        let c = chain(v, (b - 1) as nat);
        assert forall|t: Term| #[trigger] chain(v, a).contains(t) implies chain(v, b).contains(
            t,
        ) by {
            union_has(c, outs(c), t);
        }
    }
}

proof fn level_mono(args: Set<Term>, cap: nat, a: nat, b: nat)
    requires
        a <= b,
    ensures
        level(args, cap, a).subset_of(level(args, cap, b)),
    decreases b,
{
    if a < b {
        level_mono(args, cap, a, (b - 1) as nat);
        let v = level(args, cap, (b - 1) as nat);
        chain_mono(v, 0, cap);
        assert forall|t: Term| #[trigger] level(args, cap, a).contains(t) implies level(
            args,
            cap,
            b,
        ).contains(t) by {
            assert(chain(v, 0).contains(t));
            union_has(chain(v, cap), idents(args, v), t);
        }
    }
}

proof fn out_in(v: Set<Term>, l: Term, second: bool)
    requires
        l is Comp,
        is_arith(l->Comp_0, l->Comp_1.len()),
        ckc_spec::arith::arith_holds(l),
        forall|i: int| 0 <= i < 4 ==> v.contains(#[trigger] l->Comp_1[i]),
    ensures
        outs(v).contains(
            l->Comp_1[if second {
                5int
            } else {
                4int
            }],
        ),
{
    broadcast use Set::lemma_map_contains;

    let a = l->Comp_1;
    let f = l->Comp_0;
    let q = a.take(4);
    let bare = Term::Comp(f, q + seq![Term::Nil, Term::Nil]);
    assert((q + seq![Term::Nil, Term::Nil]).len() == 6);
    assert(forall|i: int| 0 <= i < 4 ==> (q + seq![Term::Nil, Term::Nil])[i] == a[i]);
    assert(arith_result(bare) == arith_result(l));
    let t = if second {
        a[5]
    } else {
        a[4]
    };
    assert(out(f, q, second) == t);
    assert(vector_ok(q, v, 4)) by {
        assert forall|i: int| 0 <= i < q.len() implies v.contains(q[i]) by {
            assert(q[i] == a[i]);
        }
    }
    vector_membership(v, 4, q);
    let qs = vectors(v, 4);
    let s1 = qs.map(|q: Seq<Term>| out(product_name(), q, false));
    let s2 = qs.map(|q: Seq<Term>| out(product_name(), q, true));
    let s3 = qs.map(|q: Seq<Term>| out(quotient_name(), q, false));
    let s4 = qs.map(|q: Seq<Term>| out(quotient_name(), q, true));
    union_has(s1, s2, t);
    union_has(s1.union(s2), s3, t);
    union_has(s1.union(s2).union(s3), s4, t);
    if f == product_name() {
        if second {
            assert(s2.contains(t));
        } else {
            assert(s1.contains(t));
        }
    } else {
        if second {
            assert(s4.contains(t));
        } else {
            assert(s3.contains(t));
        }
    }
}

// --- identities ---
pub open spec fn spine_vals(d: Term, th: Map<nat, Term>) -> Seq<Term>
    decreases d,
{
    match d {
        Term::Comp(_, a) => if a.len() == 2 {
            seq![apply(a[0], th)] + spine_vals(a[1], th)
        } else {
            Seq::empty()
        },
        _ => Seq::empty(),
    }
}

proof fn spine_applied(d: Term, th: Map<nat, Term>)
    requires
        spine(d),
        forall|x: nat| #[trigger] occurs(x, d) ==> th.contains_key(x),
    ensures
        apply(d, th) == list_term(spine_vals(d, th)),
        spine_vals(d, th).len() == spine_len(d),
        forall|i: int|
            0 <= i < spine_vals(d, th).len() ==> exists|x: nat|
                occurs(x, d) && #[trigger] spine_vals(d, th)[i] == th[x],
    decreases d,
{
    if let Term::Comp(f, a) = d {
        let x0 = a[0]->Var_0;
        assert(a[0] == Term::Var(x0));
        assert(occurs(x0, a[0]));
        occurs_all_any(x0, a);
        assert(occurs(x0, d));
        assert forall|x: nat| #[trigger] occurs(x, a[1]) implies occurs(x, d) by {
            occurs_all_any(x, a);
        }
        spine_applied(a[1], th);
        let rest = spine_vals(a[1], th);
        let v = spine_vals(d, th);
        apply_all_index(a, th);
        assert(v.drop_first() =~= rest);
        assert(v[0] == th[x0]);
        assert(apply_all(a, th) =~= seq![v[0], list_term(v.drop_first())]);
        assert forall|i: int| 0 <= i < v.len() implies exists|x: nat|
            occurs(x, d) && #[trigger] v[i] == th[x] by {
            if i == 0 {
                assert(occurs(x0, d) && v[0] == th[x0]);
            } else {
                assert(v[i] == rest[i - 1]);
                let x = choose|x: nat| occurs(x, a[1]) && #[trigger] rest[i - 1] == th[x];
                assert(occurs(x, d) && v[i] == th[x]);
            }
        }
    }
}

// A variable of a Deps list stands in the pair's list as its bare form.
proof fn pair_names(d: Term, x: nat)
    requires
        spine(d),
        occurs(x, d),
    ensures
        occurs((2 * x + 1) as nat, deps_pair(d)),
    decreases d,
{
    if let Term::Comp(f, a) = d {
        let y = (2 * x + 1) as nat;
        let b = deps_pair(d)->Comp_1;
        occurs_all_any(x, a);
        let k = choose|k: int| 0 <= k < a.len() && #[trigger] occurs(x, a[k]);
        if k == 0 {
            assert(a[0] == Term::Var(x));
            assert(b[0] == Term::Var(y));
            assert(occurs(y, b[0]));
        } else {
            pair_names(a[1], x);
            assert(b[1] == deps_pair(a[1]));
            assert(occurs(y, b[1]));
        }
        occurs_all_any(y, b);
    }
}

// The head's identity at argument i ranks above the value of each variable its Deps name.
proof fn built_below(
    p: Program,
    e: ISet<Term>,
    r: spec_fn(Term) -> nat,
    w: Grow,
    ci: int,
    th: Map<nat, Term>,
    i: int,
    x: nat,
)
    requires
        live_fin(p, e, r, w, ci, th),
        0 <= i < p.clauses[ci].head->Comp_1.len(),
        is_ref(letter(p.clauses[ci].head->Comp_0, p.clauses[ci].head->Comp_1.len(), i)),
        identity_shape(p.clauses[ci].head->Comp_1[i]),
        spine(p.clauses[ci].head->Comp_1[i]->Comp_1[4]),
        occurs(x, p.clauses[ci].head->Comp_1[i]->Comp_1[4]),
        th.contains_key(x),
    ensures
        depth(kb_namespaces(p), w, th[x]) < (w.o)(
            value(kb_namespaces(p), apply(p.clauses[ci].head->Comp_1[i], th)),
        ),
{
    let n = kb_namespaces(p);
    let c = p.clauses[ci];
    let m = pmap(n, th);
    let a = c.head->Comp_1;
    let t = a[i];
    let d = t->Comp_1[4];
    let ph = pair_lit(c.head);
    let s = letter(c.head->Comp_0, a.len(), i);
    let y = (2 * x + 1) as nat;
    live_wide(p, e, w, ci, th);
    live_pair(p, e, r, ci, th);
    assert(clause_finite(e, w, c));
    assert(pair_clause(c).head == ph);
    assert(builds(w, ph, m));
    let g = ph->Comp_1[2 * i];
    assert((2 * i) / 2 == i && (2 * i) % 2 == 0);
    assert(g == arg_pair(s, t, true));
    assert(g == with_deps(t, deps_pair(d)));
    assert(g->Comp_1[4] == deps_pair(d));
    pair_names(d, x);
    occurs_all_any(y, g->Comp_1);
    assert(occurs(y, g));
    assert(dep_below(w, ph->Comp_1[2 * i], x, m));
    pmap_at(n, th, x);
    assert(apply(Term::Var((2 * x) as nat), m) == value(n, th[x]));
    apply_all_index(ph->Comp_1, m);
    apply_all_index(a, th);
    let h = image(n, head_at(p, ci, th));
    assert(h == apply(ph, m));
    assert(h->Comp_1[2 * i] == apply(g, m));
    assert(h->Comp_1[2 * i] == value(n, apply(t, th)));
}

proof fn built_in(args: Set<Term>, v: Set<Term>, t: Term, q: Seq<Term>)
    requires
        args.contains(t),
        vector_ok(q, v, dep_len(t)),
    ensures
        idents(args, v).contains(with_deps(t, list_term(q))),
{
    broadcast use {Set::lemma_map_contains, Set::lemma_flatten_contains};

    vector_membership(v, dep_len(t), q);
    let s = built(t, v);
    assert(s.contains(with_deps(t, list_term(q))));
    assert(args.map(|t: Term| built(t, v)).contains(s));
}

// --- where a live instance's values lie ---
pub open spec fn live_fin(
    p: Program,
    e: ISet<Term>,
    r: spec_fn(Term) -> nat,
    w: Grow,
    ci: int,
    th: Map<nat, Term>,
) -> bool {
    &&& gate_ok(p, e, r)
    &&& kb_finite(p, e, w)
    &&& knowledge(p, ci)
    &&& live(p, facts(p, e, w).to_iset(), ci, th)
}

proof fn facts_has(p: Program, e: ISet<Term>, w: Grow, a: Term)
    requires
        facts(p, e, w).to_iset().contains(a),
    ensures
        envelope(p, e).contains(a),
        cells(p, w, a),
{
    broadcast use {vstd::set::group_set_lemmas, Set::lemma_flatten_contains};

}

proof fn live_wide(p: Program, e: ISet<Term>, w: Grow, ci: int, th: Map<nat, Term>)
    requires
        live(p, facts(p, e, w).to_iset(), ci, th),
    ensures
        live(p, envelope(p, e), ci, th),
{
    let (f, v) = (facts(p, e, w).to_iset(), envelope(p, e));
    let c = p.clauses[ci];
    assert forall|j: int| 0 <= j < c.body.len() && c.body[j] is Pos implies #[trigger] item_holds(
        v,
        v,
        c.body[j],
        th,
    ) by {
        assert(item_holds(f, f, c.body[j], th));
        let a = apply(c.body[j]->Pos_0, th);
        if !builtin(a) {
            facts_has(p, e, w, a);
        }
    }
}

// The schema goal binding x holds it at a position of its own sort.
proof fn bound_at(
    p: Program,
    e: ISet<Term>,
    r: spec_fn(Term) -> nat,
    w: Grow,
    ci: int,
    th: Map<nat, Term>,
    num: spec_fn(nat) -> bool,
    j: int,
    x: nat,
) -> (i: int)
    requires
        live_fin(p, e, r, w, ci, th),
        fine(p.clauses[ci], num),
        0 <= j < p.clauses[ci].body.len(),
        p.clauses[ci].body[j] is Pos,
        !builtin(p.clauses[ci].body[j]->Pos_0),
        occurs(x, p.clauses[ci].body[j]->Pos_0),
    ensures
        0 <= i < p.clauses[ci].body[j]->Pos_0->Comp_1.len(),
        p.clauses[ci].body[j]->Pos_0->Comp_1[i] == Term::Var(x),
        th.contains_key(x),
        is_num(
            letter(
                p.clauses[ci].body[j]->Pos_0->Comp_0,
                p.clauses[ci].body[j]->Pos_0->Comp_1.len(),
                i,
            ),
        ) == num(x),
        is_ref(
            letter(
                p.clauses[ci].body[j]->Pos_0->Comp_0,
                p.clauses[ci].body[j]->Pos_0->Comp_1.len(),
                i,
            ),
        ) == !num(x),
        cell(p, w, apply(p.clauses[ci].body[j]->Pos_0, th), i),
        apply(p.clauses[ci].body[j]->Pos_0, th)->Comp_1[i] == th[x],
        apply(p.clauses[ci].body[j]->Pos_0, th)->Comp_0 == p.clauses[ci].body[j]->Pos_0->Comp_0,
        apply(p.clauses[ci].body[j]->Pos_0, th)->Comp_1.len()
            == p.clauses[ci].body[j]->Pos_0->Comp_1.len(),
{
    let c = p.clauses[ci];
    let l = c.body[j]->Pos_0;
    assert(lit_fine(l, false, num));
    let a = l->Comp_1;
    occurs_all_any(x, a);
    let i = choose|i: int| 0 <= i < a.len() && #[trigger] occurs(x, a[i]);
    let s = letter(l->Comp_0, a.len(), i);
    assert(arg_fine(s, a[i], false, num));
    if ground(a[i]) {
        ground_free(a[i], x);
    }
    assert(a[i] == Term::Var(x));
    vars_occurs(l, x);
    assert(item_vars(c.body[j]).contains(x));
    assert(nonlocal(c, x));
    let f = facts(p, e, w).to_iset();
    assert(item_holds(f, f, c.body[j], th));
    builtin_apply_iff(l, th);
    facts_has(p, e, w, apply(l, th));
    apply_all_index(a, th);
    assert(apply(l, th)->Comp_1[i] == apply(a[i], th));
    i
}

// A built-in binds number-like variables alone, as the outputs of a computed pair.
proof fn output_at(l: Term, num: spec_fn(nat) -> bool, x: nat) -> (i: int)
    requires
        builtin(l),
        lit_fine(l, false, num),
        binds(l).contains(x),
    ensures
        i == 4 || i == 5,
        is_arith(l->Comp_0, l->Comp_1.len()),
        l->Comp_1[i] == Term::Var(x),
        num(x),
{
    let a = l->Comp_1;
    let o = builtin_outputs(l);
    vars_all_any(o, x);
    let k = choose|k: int| 0 <= k < o.len() && #[trigger] occurs(x, o[k]);
    assert(o == a.skip(4));
    assert(o[k] == a[4 + k]);
    assert(arg_fine(78u8, a[4 + k], false, num));
    if ground(a[4 + k]) {
        ground_free(a[4 + k], x);
    }
    4 + k
}

// A reference variable's value lies in the level of its own depth.
proof fn ref_value(
    p: Program,
    e: ISet<Term>,
    r: spec_fn(Term) -> nat,
    w: Grow,
    ci: int,
    th: Map<nat, Term>,
    num: spec_fn(nat) -> bool,
    x: nat,
)
    requires
        live_fin(p, e, r, w, ci, th),
        fine(p.clauses[ci], num),
        !num(x),
        occurs(x, p.clauses[ci].head),
    ensures
        th.contains_key(x),
        level(clauses_args(p.clauses), w.cap, depth(kb_namespaces(p), w, th[x])).contains(th[x]),
{
    let c = p.clauses[ci];
    assert(clause_finite(e, w, c));
    vars_occurs(c.head, x);
    binders_any(c.body, x);
    let j = choose|j: int| 0 <= j < c.body.len() && #[trigger] item_binds(c.body[j]).contains(x);
    let l = c.body[j]->Pos_0;
    assert(lit_fine(l, false, num));
    if builtin(l) {
        let i = output_at(l, num, x);
    } else {
        vars_occurs(l, x);
        let i = bound_at(p, e, r, w, ci, th, num, j, x);
    }
}

// The variables bound by the first j items.
pub open spec fn bound_by(c: DocClause, j: nat) -> Set<nat>
    decreases j,
{
    if j == 0 {
        Set::empty()
    } else {
        bound_by(c, (j - 1) as nat).union(item_binds(c.body[j - 1]))
    }
}

proof fn safe_upto(c: DocClause, j: nat)
    requires
        safe_clause(c),
        j <= c.body.len(),
    ensures
        items_safe(c, j, bound_by(c, j)),
    decreases j,
{
    broadcast use vstd::set::group_set_lemmas;

    if j > 0 {
        let b = bound_by(c, (j - 1) as nat);
        safe_upto(c, (j - 1) as nat);
        match c.body[j - 1] {
            BodyItem::Pos(l) => {},
            BodyItem::Naf(gs) => {
                assert(b.union(Set::<nat>::empty()) =~= b);
            },
        }
    }
}

proof fn bound_all(c: DocClause, j: nat, q: int, x: nat)
    requires
        0 <= q < j <= c.body.len(),
        item_binds(c.body[q]).contains(x),
    ensures
        bound_by(c, j).contains(x),
    decreases j,
{
    broadcast use vstd::set::group_set_lemmas;

    if q < j - 1 {
        bound_all(c, (j - 1) as nat, q, x);
    }
}

proof fn arith_only(l: Term)
    requires
        l is Comp,
        is_arith(l->Comp_0, l->Comp_1.len()),
        ckc_spec::compare::holds(l),
    ensures
        ckc_spec::arith::arith_holds(l),
{
    reveal_strlit("guideline_product");
    reveal_strlit("guideline_quotient");
    reveal_strlit("guideline_satisfies");
    assert(ckc_spec::compare::satisfies_name().len() == 19);
    assert(product_name().len() == 17);
    assert(quotient_name().len() == 18);
}

// The image of a positive read, + where the pair's instance puts it.
proof fn read_image(
    p: Program,
    e: ISet<Term>,
    r: spec_fn(Term) -> nat,
    w: Grow,
    ci: int,
    th: Map<nat, Term>,
    j: int,
)
    requires
        live_fin(p, e, r, w, ci, th),
        0 <= j < p.clauses[ci].body.len(),
        p.clauses[ci].body[j] is Pos,
        !builtin(p.clauses[ci].body[j]->Pos_0),
    ensures
        climbs(w, p.clauses[ci], pmap(kb_namespaces(p), th)),
        count(kb_namespaces(p), w, apply(p.clauses[ci].body[j]->Pos_0, th)) == (w.k)(
            apply(pair_lit(p.clauses[ci].body[j]->Pos_0), pmap(kb_namespaces(p), th)),
        ),
        count(kb_namespaces(p), w, head_at(p, ci, th)) == (w.k)(
            apply(pair_lit(p.clauses[ci].head), pmap(kb_namespaces(p), th)),
        ),
{
    live_wide(p, e, w, ci, th);
    live_pair(p, e, r, ci, th);
    positive_image(p, e, r, ci, th, j);
    assert(clause_finite(e, w, p.clauses[ci]));
}

// Every number-like variable the first j items bind lies j arithmetic steps above the counted
// goals' level.
proof fn chained(
    p: Program,
    e: ISet<Term>,
    r: spec_fn(Term) -> nat,
    w: Grow,
    ci: int,
    th: Map<nat, Term>,
    num: spec_fn(nat) -> bool,
    k: nat,
    j: nat,
    x: nat,
)
    requires
        live_fin(p, e, r, w, ci, th),
        fine(p.clauses[ci], num),
        j <= p.clauses[ci].body.len(),
        counts(p.clauses[ci].head),
        computes(p.clauses[ci]),
        k + 1 == count(kb_namespaces(p), w, head_at(p, ci, th)),
        num(x),
        bound_by(p.clauses[ci], j).contains(x),
    ensures
        th.contains_key(x),
        chain(level(clauses_args(p.clauses), w.cap, k), j).contains(th[x]),
    decreases j,
{
    broadcast use vstd::set::group_set_lemmas;

    if j > 0 {
        let c = p.clauses[ci];
        let args = clauses_args(p.clauses);
        let v = level(args, w.cap, k);
        let i0 = (j - 1) as nat;
        let prev = chain(v, i0);
        assert(clause_finite(e, w, c));
        if bound_by(c, i0).contains(x) {
            chained(p, e, r, w, ci, th, num, k, i0, x);
        } else {
            let l = c.body[j - 1]->Pos_0;
            assert(c.body[j - 1] is Pos);
            assert(binds(l).contains(x));
            assert(lit_fine(l, false, num));
            let f = facts(p, e, w).to_iset();
            assert(item_holds(f, f, c.body[j - 1], th));
            if builtin(l) {
                let i = output_at(l, num, x);
                let a = l->Comp_1;
                let u = apply(l, th);
                apply_all_index(a, th);
                builtin_apply_iff(l, th);
                assert(holds(f, u));
                arith_only(u);
                safe_upto(c, i0);
                assert(lit_safe(l, bound_by(c, i0)));
                assert forall|q: int| 0 <= q < 4 implies prev.contains(#[trigger] u->Comp_1[q]) by {
                    assert(u->Comp_1[q] == apply(a[q], th));
                    assert(arg_fine(78u8, a[q], false, num));
                    if let Term::Var(y) = a[q] {
                        let ins = builtin_inputs(l);
                        assert(ins == a.take(4));
                        assert(ins[q] == a[q]);
                        assert(occurs(y, ins[q]));
                        vars_all_any(ins, y);
                        assert(vars_all(ins).contains(y));
                        chained(p, e, r, w, ci, th, num, k, i0, y);
                    } else {
                        apply_of_ground(a[q], th);
                        item_arg_in(c.body, j - 1, q);
                        clause_args_in(p.clauses, ci, a[q]);
                        level_mono(args, w.cap, 0, k);
                        chain_mono(v, 0, i0);
                    }
                }
                out_in(prev, u, i == 5);
                assert(u->Comp_1[i] == apply(a[i], th));
                assert(occurs(x, a[i]));
                occurs_all_any(x, a);
                vars_occurs(l, x);
                assert(item_vars(c.body[j - 1]).contains(x));
                assert(nonlocal(c, x));
                assert(th.contains_key(x));
            } else {
                vars_occurs(l, x);
                let i = bound_at(p, e, r, w, ci, th, num, j - 1, x);
                read_image(p, e, r, w, ci, th, j - 1);
                assert(l->Comp_1[i] is Var);
                assert(counts(l));
                let h = count(kb_namespaces(p), w, apply(l, th));
                assert(h <= k);
                level_mono(args, w.cap, h, k);
                chain_mono(v, 0, i0);
            }
        }
        union_has(prev, outs(prev), th[x]);
    }
}

// A counted head's number lies in the level of its own count.
proof fn num_value(
    p: Program,
    e: ISet<Term>,
    r: spec_fn(Term) -> nat,
    w: Grow,
    ci: int,
    th: Map<nat, Term>,
    num: spec_fn(nat) -> bool,
    x: nat,
)
    requires
        live_fin(p, e, r, w, ci, th),
        fine(p.clauses[ci], num),
        num(x),
        counts(p.clauses[ci].head),
        occurs(x, p.clauses[ci].head),
    ensures
        th.contains_key(x),
        level(
            clauses_args(p.clauses),
            w.cap,
            count(kb_namespaces(p), w, head_at(p, ci, th)),
        ).contains(th[x]),
{
    let c = p.clauses[ci];
    let n = kb_namespaces(p);
    let args = clauses_args(p.clauses);
    live_wide(p, e, w, ci, th);
    live_pair(p, e, r, ci, th);
    assert(clause_finite(e, w, c));
    assert(climbs(w, c, pmap(n, th)));
    vars_occurs(c.head, x);
    binders_any(c.body, x);
    let j = choose|j: int| 0 <= j < c.body.len() && #[trigger] item_binds(c.body[j]).contains(x);
    let h = count(n, w, head_at(p, ci, th));
    let l = c.body[j]->Pos_0;
    assert(lit_fine(l, false, num));
    if computes(c) {
        assert(h >= 1);
        let k = (h - 1) as nat;
        let m = c.body.len();
        let v = level(args, w.cap, k);
        bound_all(c, m, j, x);
        chained(p, e, r, w, ci, th, num, k, m, x);
        chain_mono(v, m, w.cap);
        union_has(chain(v, w.cap), idents(args, v), th[x]);
    } else {
        if builtin(l) {
            let i = output_at(l, num, x);
            assert(arith_item(c.body[j]));
        }
        vars_occurs(l, x);
        let i = bound_at(p, e, r, w, ci, th, num, j, x);
        read_image(p, e, r, w, ci, th, j);
        assert(l->Comp_1[i] is Var);
        assert(counts(l));
        level_mono(args, w.cap, count(n, w, apply(l, th)), h);
    }
}

// An identity a head builds: its Deps lie one level down.
proof fn built_cell(
    p: Program,
    e: ISet<Term>,
    r: spec_fn(Term) -> nat,
    w: Grow,
    ci: int,
    th: Map<nat, Term>,
    num: spec_fn(nat) -> bool,
    i: int,
)
    requires
        live_fin(p, e, r, w, ci, th),
        fine(p.clauses[ci], num),
        0 <= i < p.clauses[ci].head->Comp_1.len(),
        identity_shape(p.clauses[ci].head->Comp_1[i]),
        !ground(p.clauses[ci].head->Comp_1[i]),
    ensures
        cell(p, w, head_at(p, ci, th), i),
{
    let n = kb_namespaces(p);
    let c = p.clauses[ci];
    let (f, a) = (c.head->Comp_0, c.head->Comp_1);
    let args = clauses_args(p.clauses);
    let t = a[i];
    let u = apply(t, th);
    let s = letter(f, a.len(), i);
    let hd = head_at(p, ci, th);
    live_wide(p, e, w, ci, th);
    live_pair(p, e, r, ci, th);
    apply_all_index(a, th);
    assert(hd->Comp_1[i] == u);
    assert(sorted(c));
    assert(arg_sorted(s, t));
    assert(arg_fine(s, t, true, num));
    assert(is_ref(s));
    lit_arg_in(c.head, i);
    clause_args_in(p.clauses, ci, t);
    let b = t->Comp_1;
    let d = b[4];
    assert forall|x: nat| #[trigger] occurs(x, d) implies {
        &&& occurs(x, t)
        &&& occurs(x, c.head)
        &&& th.contains_key(x)
    } by {
        occurs_all_any(x, b);
        assert(occurs(x, t));
        occurs_all_any(x, a);
        assert(occurs(x, c.head));
        vars_occurs(c.head, x);
        assert(nonlocal(c, x));
    }
    spine_applied(d, th);
    let q = spine_vals(d, th);
    apply_all_index(b, th);
    let ub = apply_all(b, th);
    assert(u == Term::Comp(t->Comp_0, ub));
    assert forall|z: int| 0 <= z < 4 implies ub[z] == b[z] by {
        assert(ground(b[z]));
        apply_of_ground(b[z], th);
    }
    assert(ub[4] == list_term(q));
    assert(u == with_deps(t, list_term(q))) by {
        assert(ub =~= b.update(4, list_term(q)));
    }
    if q.len() == 0 {
        assert(q =~= Seq::empty());
        assert(spine_len(d) == 0);
        assert(d == Term::Nil);
        ground_all_from(b);
        assert(ground(t));
    } else {
        identity_origin(p, ci, i);
        assert(origin(n, u));
        let o = depth(n, w, u);
        assert(identity_shape(value(n, u)));
        assert(o == (w.o)(value(n, u)));
        assert forall|z: int| 0 <= z < q.len() implies depth(n, w, #[trigger] q[z]) < o by {
            let x = choose|x: nat| occurs(x, d) && #[trigger] q[z] == th[x];
            built_below(p, e, r, w, ci, th, i, x);
        }
        assert(depth(n, w, q[0]) < o);
        let k = (o - 1) as nat;
        let v = level(args, w.cap, k);
        assert forall|z: int| 0 <= z < q.len() implies v.contains(#[trigger] q[z]) by {
            let x = choose|x: nat| occurs(x, d) && #[trigger] q[z] == th[x];
            assert(occurs(x, t));
            assert(!num(x));
            ref_value(p, e, r, w, ci, th, num, x);
            assert(depth(n, w, q[z]) < o);
            level_mono(args, w.cap, depth(n, w, th[x]), k);
        }
        assert(vector_ok(q, v, dep_len(t)));
        built_in(args, v, t, q);
        union_has(chain(v, w.cap), idents(args, v), u);
    }
}

// Every argument a live instance gives its head lies in its level.
proof fn head_cell(
    p: Program,
    e: ISet<Term>,
    r: spec_fn(Term) -> nat,
    w: Grow,
    ci: int,
    th: Map<nat, Term>,
    i: int,
)
    requires
        live_fin(p, e, r, w, ci, th),
        0 <= i < p.clauses[ci].head->Comp_1.len(),
    ensures
        cell(p, w, head_at(p, ci, th), i),
{
    let n = kb_namespaces(p);
    let c = p.clauses[ci];
    assert(clause_finite(e, w, c));
    let num = choose|num: spec_fn(nat) -> bool| #[trigger] fine(c, num);
    let (f, a) = (c.head->Comp_0, c.head->Comp_1);
    let args = clauses_args(p.clauses);
    let t = a[i];
    let u = apply(t, th);
    let s = letter(f, a.len(), i);
    apply_all_index(a, th);
    assert(head_at(p, ci, th)->Comp_1[i] == u);
    assert(arg_fine(s, t, true, num));
    lit_arg_in(c.head, i);
    clause_args_in(p.clauses, ci, t);
    level_mono(args, w.cap, 0, depth(n, w, u));
    level_mono(args, w.cap, 0, count(n, w, head_at(p, ci, th)));
    if ground(t) {
        apply_of_ground(t, th);
    } else if let Term::Var(x) = t {
        assert(occurs(x, a[i]));
        occurs_all_any(x, a);
        assert(occurs(x, c.head));
        if is_num(s) {
            assert(counts(c.head));
            num_value(p, e, r, w, ci, th, num, x);
        } else {
            ref_value(p, e, r, w, ci, th, num, x);
        }
    } else {
        built_cell(p, e, r, w, ci, th, num, i);
    }
}

proof fn facts_take(p: Program, e: ISet<Term>, w: Grow, ci: int, a: Term)
    requires
        0 <= ci < p.clauses.len(),
        p.clauses[ci].head is Comp,
        a is Comp,
        a->Comp_0 == p.clauses[ci].head->Comp_0,
        a->Comp_1.len() == p.clauses[ci].head->Comp_1.len(),
        kb_finite(p, e, w),
        envelope(p, e).contains(a),
        cells(p, w, a),
    ensures
        facts(p, e, w).to_iset().contains(a),
{
    broadcast use {
        vstd::set::group_set_lemmas,
        Set::lemma_map_contains,
        Set::lemma_flatten_contains,
    };

    let n = kb_namespaces(p);
    let args = clauses_args(p.clauses);
    let v = level(args, w.cap, w.cap);
    let h = p.clauses[ci].head;
    let q = a->Comp_1;
    assert forall|i: int| 0 <= i < q.len() implies v.contains(q[i]) by {
        assert(cell(p, w, a, i));
        level_mono(args, w.cap, 0, w.cap);
        assert(depth(n, w, q[i]) <= w.cap);
        level_mono(args, w.cap, depth(n, w, q[i]), w.cap);
        assert(count(n, w, a) <= w.cap);
        level_mono(args, w.cap, count(n, w, a), w.cap);
    }
    vector_membership(v, h->Comp_1.len(), q);
    assert(shaped(h, v).contains(a));
    let hs = p.clauses.map_values(|c: DocClause| c.head);
    hs.to_set_ensures();
    assert(hs[ci] == h);
    assert(hs.to_set().contains(h));
    assert(hs.to_set().map(|h: Term| shaped(h, v)).contains(shaped(h, v)));
}

proof fn facts_closed(
    p: Program,
    e: ISet<Term>,
    r: spec_fn(Term) -> nat,
    w: Grow,
    ci: int,
    th: Map<nat, Term>,
)
    requires
        gate_ok(p, e, r),
        kb_finite(p, e, w),
        live(p, facts(p, e, w).to_iset(), ci, th),
    ensures
        facts(p, e, w).to_iset().contains(head_at(p, ci, th)),
{
    let n = kb_namespaces(p);
    let c = p.clauses[ci];
    let a = head_at(p, ci, th);
    if p.doc[ci] >= p.patient {
        assert(schema_literal(c.head) && patient_ok(p, ci));
        apply_of_ground(c.head, th);
        assert(patient_fact(p, a));
        let args = clauses_args(p.clauses);
        assert forall|i: int| 0 <= i < a->Comp_1.len() implies #[trigger] cell(p, w, a, i) by {
            lit_arg_in(c.head, i);
            clause_args_in(p.clauses, ci, a->Comp_1[i]);
            level_mono(args, w.cap, 0, depth(n, w, a->Comp_1[i]));
            level_mono(args, w.cap, 0, count(n, w, a));
        }
    } else {
        assert(knowledge(p, ci));
        assert(sorted(c));
        apply_all_index(c.head->Comp_1, th);
        live_wide(p, e, w, ci, th);
        live_pair(p, e, r, ci, th);
        assert forall|i: int| 0 <= i < a->Comp_1.len() implies #[trigger] cell(p, w, a, i) by {
            head_cell(p, e, r, w, ci, th, i);
        }
    }
    facts_take(p, e, w, ci, a);
}

// The gate's promise: its conditions read the pairs of the knowledge clauses alone; every admitted
// patient keeps the composition locally stratified.
pub proof fn gate_stratified(p: Program, e: ISet<Term>, r: spec_fn(Term) -> nat, w: Grow)
    requires
        gate_ok(p, e, r),
        kb_finite(p, e, w),
    ensures
        locally_stratified(p),
{
    let f = facts(p, e, w);
    let g = f.to_iset();
    let v = envelope(p, e);
    let u = pulled(p, r);
    gate_ordered(p, e, r);
    assert forall|ci: int, th: Map<nat, Term>| #[trigger] live(p, g, ci, th) implies g.contains(
        head_at(p, ci, th),
    ) by {
        facts_closed(p, e, r, w, ci, th);
    }
    assert forall|ci: int, th: Map<nat, Term>, j: int|
        #![trigger live(p, g, ci, th), p.clauses[ci].body[j]]
        live(p, g, ci, th) && 0 <= j < p.clauses[ci].body.len() implies item_ordered(
        g,
        u,
        p.clauses[ci].body[j],
        th,
        u(head_at(p, ci, th)),
    ) by {
        live_wide(p, e, w, ci, th);
        assert(item_ordered(v, u, p.clauses[ci].body[j], th, u(head_at(p, ci, th))));
        if let BodyItem::Naf(gs) = p.clauses[ci].body[j] {
            assert(g.subset_of(v)) by {
                assert forall|a: Term| #[trigger] g.contains(a) implies v.contains(a) by {
                    facts_has(p, e, w, a);
                }
            }
            assert forall|s: Map<nat, Term>| #[trigger]
                conj_holds(g, witness(gs, th, s)) implies forall|k: int|
                0 <= k < witness(gs, th, s).len() && !builtin(#[trigger] witness(gs, th, s)[k])
                    ==> u(witness(gs, th, s)[k]) < u(head_at(p, ci, th)) by {
                lemma_conj_mono(g, v, witness(gs, th, s));
            }
        }
    }
    assert(ordered(p, f.to_iset(), u));
}

} // verus!
