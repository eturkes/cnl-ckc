#[cfg(verus_keep_ghost)]
use crate::wf_order::*;
use ckc_spec::model::*;
use ckc_spec::term::Term;
use ckc_spec::v1text::BodyItem;
use ckc_spec::wfm::*;
use vstd::prelude::*;

verus! {

// A settled envelope decides the well-founded model of the exact composition, with no premise on
// the program (no stratification, no typed analysis): t = the atoms claimed true, f = the other
// atoms any derivation can reach once negations are dropped, r = one rank over both.
pub ghost struct Settled {
    pub t: ISet<Term>,
    pub f: ISet<Term>,
    pub r: spec_fn(Term) -> nat,
}

pub open spec fn envelope(s: Settled) -> ISet<Term> {
    s.t.union(s.f)
}

// The item holds, on facts settled below n alone: a positive literal is true; every witness the
// envelope gives a negation holds an atom already settled false.
pub open spec fn holds_below(s: Settled, it: BodyItem, th: Map<nat, Term>, n: nat) -> bool {
    match it {
        BodyItem::Pos(l) => {
            let a = apply(l, th);
            holds(s.t, a) && (!builtin(a) ==> (s.r)(a) < n)
        },
        BodyItem::Naf(gs) => forall|w: Map<nat, Term>| #[trigger]
            conj_holds(envelope(s), witness(gs, th, w)) ==> exists|k: int|
                0 <= k < witness(gs, th, w).len() && !builtin(#[trigger] witness(gs, th, w)[k])
                    && s.f.contains(witness(gs, th, w)[k]) && (s.r)(witness(gs, th, w)[k]) < n,
    }
}

// The item refutes a body whose head is settled false at n: a positive literal settled false no
// later than the head (an unfounded set may share one rank), or a negation with a witness of
// true atoms all settled earlier.
pub open spec fn refutes(s: Settled, it: BodyItem, th: Map<nat, Term>, n: nat) -> bool {
    match it {
        BodyItem::Pos(l) => {
            let a = apply(l, th);
            !builtin(a) && s.f.contains(a) && (s.r)(a) <= n
        },
        BodyItem::Naf(gs) => exists|w: Map<nat, Term>| #[trigger]
            conj_holds(s.t, witness(gs, th, w)) && forall|k: int|
                0 <= k < witness(gs, th, w).len() && !builtin(#[trigger] witness(gs, th, w)[k])
                    ==> (s.r)(witness(gs, th, w)[k]) < n,
    }
}

pub open spec fn founded(p: Program, s: Settled, a: Term, ci: int, th: Map<nat, Term>) -> bool {
    &&& instance_of(p, ci, th)
    &&& head_at(p, ci, th) == a
    &&& forall|j: int|
        0 <= j < p.clauses[ci].body.len() ==> #[trigger] holds_below(
            s,
            p.clauses[ci].body[j],
            th,
            (s.r)(a),
        )
}

pub open spec fn dead(p: Program, s: Settled, ci: int, th: Map<nat, Term>) -> bool {
    exists|j: int|
        0 <= j < p.clauses[ci].body.len() && #[trigger] refutes(
            s,
            p.clauses[ci].body[j],
            th,
            (s.r)(head_at(p, ci, th)),
        )
}

pub open spec fn settles(p: Program, s: Settled) -> bool {
    &&& forall|a: Term| #[trigger] s.t.contains(a) ==> !s.f.contains(a)
    &&& forall|a: Term| #[trigger]
        s.t.contains(a) ==> exists|ci: int, th: Map<nat, Term>| founded(p, s, a, ci, th)
    &&& forall|ci: int, th: Map<nat, Term>| #[trigger]
        live(p, envelope(s), ci, th) ==> s.t.contains(head_at(p, ci, th)) || (s.f.contains(
            head_at(p, ci, th),
        ) && dead(p, s, ci, th))
}

spec fn settled_to(p: Program, s: Settled, n: int) -> bool {
    &&& forall|a: Term| #[trigger] s.t.contains(a) && (s.r)(a) <= n ==> lower(p).contains(a)
    &&& forall|a: Term| #[trigger] s.f.contains(a) && (s.r)(a) <= n ==> !upper(p).contains(a)
}

proof fn closed_envelope(p: Program, s: Settled)
    requires
        settles(p, s),
    ensures
        env_closed(p, envelope(s)),
        upper(p).subset_of(envelope(s)),
        lower(p).subset_of(upper(p)),
{
    let e = envelope(s);
    assert forall|ci: int, th: Map<nat, Term>| #[trigger] live(p, e, ci, th) implies e.contains(
        head_at(p, ci, th),
    ) by {}
    within(p, e, lower(p));
    lower_fixed(p);
}

proof fn true_step(p: Program, s: Settled, n: int, a: Term)
    requires
        settles(p, s),
        settled_to(p, s, n - 1),
        s.t.contains(a),
        (s.r)(a) == n,
    ensures
        lower(p).contains(a),
{
    closed_envelope(p, s);
    lower_fixed(p);
    lfp_fixed(p, upper(p));
    let (ci, th) = choose|ci: int, th: Map<nat, Term>| founded(p, s, a, ci, th);
    let c = p.clauses[ci];
    let (l, u) = (lower(p), upper(p));
    assert forall|j: int| 0 <= j < c.body.len() implies #[trigger] item_holds(
        u,
        l,
        c.body[j],
        th,
    ) by {
        assert(holds_below(s, c.body[j], th, (s.r)(a)));
        match c.body[j] {
            BodyItem::Pos(x) => {},
            BodyItem::Naf(gs) => {
                if !naf_holds(u, gs, th) {
                    let w = choose|w: Map<nat, Term>| #[trigger]
                        conj_holds(u, apply_all(apply_all(gs, th), w));
                    lemma_conj_mono(u, envelope(s), witness(gs, th, w));
                    let k = choose|k: int|
                        0 <= k < witness(gs, th, w).len() && !builtin(
                            #[trigger] witness(gs, th, w)[k],
                        ) && s.f.contains(witness(gs, th, w)[k]) && (s.r)(witness(gs, th, w)[k]) < (
                        s.r)(a);
                    assert(holds(u, witness(gs, th, w)[k]));
                }
            },
        }
    }
    assert(instance_of(p, ci, th) && body_holds(u, l, p.clauses[ci], th));
    assert(immediate(p, u, l).contains(a));
}

proof fn false_step(p: Program, s: Settled, n: int)
    requires
        settles(p, s),
        settled_to(p, s, n - 1),
    ensures
        forall|a: Term| #[trigger] s.f.contains(a) && (s.r)(a) <= n ==> !upper(p).contains(a),
{
    closed_envelope(p, s);
    let (l, u) = (lower(p), upper(p));
    lfp_fixed(p, l);
    let x = ISet::new(|a: Term| u.contains(a) && !(s.f.contains(a) && (s.r)(a) <= n));
    assert(x.subset_of(u));
    immediate_mono(p, l, x, u);
    assert forall|h: Term| #[trigger] immediate(p, l, x).contains(h) implies x.contains(h) by {
        assert(u.contains(h));
        let (ci, th) = choose|ci: int, th: Map<nat, Term>| #[trigger]
            instance_of(p, ci, th) && body_holds(l, x, p.clauses[ci], th) && h == apply(
                p.clauses[ci].head,
                th,
            );
        let c = p.clauses[ci];
        live_from(p, envelope(s), l, x, ci, th);
        if s.f.contains(h) && (s.r)(h) <= n {
            assert(h == head_at(p, ci, th));
            assert(!s.t.contains(h));
            assert(dead(p, s, ci, th));
            let j = choose|j: int|
                0 <= j < c.body.len() && #[trigger] refutes(s, c.body[j], th, (s.r)(h));
            assert(item_holds(l, x, c.body[j], th));
            match c.body[j] {
                BodyItem::Pos(q) => {},
                BodyItem::Naf(gs) => {
                    let w = choose|w: Map<nat, Term>| #[trigger]
                        conj_holds(s.t, witness(gs, th, w)) && forall|k: int|
                            0 <= k < witness(gs, th, w).len() && !builtin(
                                #[trigger] witness(gs, th, w)[k],
                            ) ==> (s.r)(witness(gs, th, w)[k]) < (s.r)(h);
                    let v = witness(gs, th, w);
                    assert forall|k: int| 0 <= k < v.len() implies #[trigger] holds(l, v[k]) by {
                        assert(holds(s.t, v[k]));
                    }
                    assert(conj_holds(l, apply_all(apply_all(gs, th), w)));
                },
            }
        }
    }
    assert(closed(p, l, x));
    assert forall|a: Term| #[trigger] s.f.contains(a) && (s.r)(a) <= n implies !u.contains(a) by {
        if u.contains(a) {
            assert(x.contains(a));
        }
    }
}

proof fn settle(p: Program, s: Settled, n: int)
    requires
        settles(p, s),
        n >= -1,
    ensures
        settled_to(p, s, n),
    decreases n + 1,
{
    if n >= 0 {
        settle(p, s, n - 1);
        assert forall|a: Term| #[trigger] s.t.contains(a) && (s.r)(a) <= n implies lower(
            p,
        ).contains(a) by {
            if (s.r)(a) == n {
                true_step(p, s, n, a);
            }
        }
        false_step(p, s, n);
    }
}

pub proof fn settled_wfm(p: Program, s: Settled)
    requires
        settles(p, s),
    ensures
        two_valued(p),
        lower(p) == s.t,
{
    closed_envelope(p, s);
    let (l, u) = (lower(p), upper(p));
    assert forall|a: Term| #[trigger] s.t.contains(a) implies l.contains(a) by {
        settle(p, s, (s.r)(a) as int);
    }
    assert forall|a: Term| #[trigger] u.contains(a) implies s.t.contains(a) by {
        if s.f.contains(a) {
            settle(p, s, (s.r)(a) as int);
        }
    }
    assert(l =~= s.t);
    assert(u =~= s.t);
}

} // verus!
