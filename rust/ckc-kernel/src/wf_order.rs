use ckc_spec::model::*;
use ckc_spec::term::Term;
use ckc_spec::v1text::BodyItem;
use ckc_spec::wfm::*;
use vstd::prelude::*;

verus! {

// The alternating fixpoint's own facts (contract wfc), and the static gate's theorem: a finite or
// infinite set e closed under every live instance + one rank per fact, never above the head for a
// positive read, strictly below it for each fact a negation reads through a witness inside e ⇒ a
// two-valued well-founded model.
pub(crate) proof fn lemma_conj_mono(m1: ISet<Term>, m2: ISet<Term>, w: Seq<Term>)
    requires
        m1.subset_of(m2),
        conj_holds(m1, w),
    ensures
        conj_holds(m2, w),
{
    assert forall|k: int| 0 <= k < w.len() implies #[trigger] holds(m2, w[k]) by {
        assert(holds(m1, w[k]));
    }
}

// A larger M defeats more negations ⇒ fewer immediate consequences ⇒ more closed sets.
pub(crate) proof fn lemma_closed_antimono(p: Program, m1: ISet<Term>, m2: ISet<Term>, x: ISet<Term>)
    requires
        m1.subset_of(m2),
        closed(p, m1, x),
    ensures
        closed(p, m2, x),
{
    assert forall|h: Term| #[trigger] immediate(p, m2, x).contains(h) implies x.contains(h) by {
        let (ci, th) = choose|ci: int, th: Map<nat, Term>| #[trigger]
            instance_of(p, ci, th) && body_holds(m2, x, p.clauses[ci], th) && h == apply(
                p.clauses[ci].head,
                th,
            );
        let cls = p.clauses[ci];
        assert forall|j: int| 0 <= j < cls.body.len() implies #[trigger] item_holds(
            m1,
            x,
            cls.body[j],
            th,
        ) by {
            assert(item_holds(m2, x, cls.body[j], th));
            if let BodyItem::Naf(gs) = cls.body[j] {
                if !naf_holds(m1, gs, th) {
                    let s = choose|s: Map<nat, Term>| #[trigger]
                        conj_holds(m1, apply_all(apply_all(gs, th), s));
                    lemma_conj_mono(m1, m2, apply_all(apply_all(gs, th), s));
                }
            }
        }
        assert(instance_of(p, ci, th) && body_holds(m1, x, p.clauses[ci], th) && h == apply(
            p.clauses[ci].head,
            th,
        ));
        assert(immediate(p, m1, x).contains(h));
    }
}

// Γ(M) = lfp(T_M) is antimonotone in M.
pub(crate) proof fn lemma_lfp_antimono(p: Program, m1: ISet<Term>, m2: ISet<Term>)
    requires
        m1.subset_of(m2),
    ensures
        lfp(p, m2).subset_of(lfp(p, m1)),
{
    assert forall|a: Term| #[trigger] lfp(p, m2).contains(a) implies lfp(p, m1).contains(a) by {
        assert forall|x: ISet<Term>| closed(p, m1, x) implies #[trigger] x.contains(a) by {
            lemma_closed_antimono(p, m1, m2, x);
        }
    }
}

pub(crate) proof fn immediate_mono(p: Program, m: ISet<Term>, x: ISet<Term>, y: ISet<Term>)
    requires
        x.subset_of(y),
    ensures
        immediate(p, m, x).subset_of(immediate(p, m, y)),
{
    assert forall|h: Term| #[trigger] immediate(p, m, x).contains(h) implies immediate(
        p,
        m,
        y,
    ).contains(h) by {
        let (ci, th) = choose|ci: int, th: Map<nat, Term>| #[trigger]
            instance_of(p, ci, th) && body_holds(m, x, p.clauses[ci], th) && h == apply(
                p.clauses[ci].head,
                th,
            );
        let c = p.clauses[ci];
        assert forall|j: int| 0 <= j < c.body.len() implies #[trigger] item_holds(
            m,
            y,
            c.body[j],
            th,
        ) by {
            assert(item_holds(m, x, c.body[j], th));
        }
        assert(instance_of(p, ci, th) && body_holds(m, y, p.clauses[ci], th));
    }
}

pub(crate) proof fn lfp_fixed(p: Program, m: ISet<Term>)
    ensures
        closed(p, m, lfp(p, m)),
        lfp(p, m).subset_of(immediate(p, m, lfp(p, m))),
{
    let l = lfp(p, m);
    assert forall|h: Term| #[trigger] immediate(p, m, l).contains(h) implies l.contains(h) by {
        assert forall|x: ISet<Term>| closed(p, m, x) implies #[trigger] x.contains(h) by {
            assert(l.subset_of(x));
            immediate_mono(p, m, l, x);
        }
    }
    let y = immediate(p, m, l);
    immediate_mono(p, m, y, l);
    assert(closed(p, m, y));
    assert forall|a: Term| #[trigger] l.contains(a) implies y.contains(a) by {}
}

proof fn double_mono(p: Program, x: ISet<Term>, y: ISet<Term>)
    requires
        x.subset_of(y),
    ensures
        lfp(p, lfp(p, x)).subset_of(lfp(p, lfp(p, y))),
{
    lemma_lfp_antimono(p, x, y);
    lemma_lfp_antimono(p, lfp(p, y), lfp(p, x));
}

pub(crate) proof fn lower_fixed(p: Program)
    ensures
        lower(p) == lfp(p, upper(p)),
        lower(p).subset_of(upper(p)),
{
    let l = lower(p);
    let g = lfp(p, lfp(p, l));
    assert forall|a: Term| #[trigger] g.contains(a) implies l.contains(a) by {
        assert forall|x: ISet<Term>| lfp(p, lfp(p, x)).subset_of(x) implies #[trigger] x.contains(
            a,
        ) by {
            assert(l.subset_of(x));
            double_mono(p, l, x);
        }
    }
    double_mono(p, g, l);
    assert forall|a: Term| #[trigger] l.contains(a) implies g.contains(a) by {}
    assert(l =~= g);
    let u = upper(p);
    assert(lfp(p, lfp(p, u)) == u);
    assert forall|a: Term| #[trigger] l.contains(a) implies u.contains(a) by {}
}

pub(crate) proof fn within(p: Program, e: ISet<Term>, m: ISet<Term>)
    requires
        env_closed(p, e),
    ensures
        lfp(p, m).subset_of(e),
{
    assert forall|h: Term| #[trigger] immediate(p, m, e).contains(h) implies e.contains(h) by {
        let (ci, th) = choose|ci: int, th: Map<nat, Term>| #[trigger]
            instance_of(p, ci, th) && body_holds(m, e, p.clauses[ci], th) && h == apply(
                p.clauses[ci].head,
                th,
            );
        live_from(p, e, m, e, ci, th);
        assert(e.contains(head_at(p, ci, th)));
    }
    assert(closed(p, m, e));
    assert forall|a: Term| #[trigger] lfp(p, m).contains(a) implies e.contains(a) by {}
}

pub(crate) proof fn live_from(
    p: Program,
    e: ISet<Term>,
    m: ISet<Term>,
    x: ISet<Term>,
    ci: int,
    th: Map<nat, Term>,
)
    requires
        instance_of(p, ci, th),
        body_holds(m, x, p.clauses[ci], th),
        x.subset_of(e),
    ensures
        live(p, e, ci, th),
{
    let c = p.clauses[ci];
    assert forall|j: int| 0 <= j < c.body.len() && c.body[j] is Pos implies #[trigger] item_holds(
        e,
        e,
        c.body[j],
        th,
    ) by {
        assert(item_holds(m, x, c.body[j], th));
    }
}

spec fn agreed(p: Program, r: spec_fn(Term) -> nat, n: int) -> bool {
    forall|a: Term| #[trigger] upper(p).contains(a) && r(a) <= n ==> lower(p).contains(a)
}

proof fn agree_step(p: Program, e: ISet<Term>, r: spec_fn(Term) -> nat, n: int)
    requires
        env_closed(p, e),
        ordered(p, e, r),
        agreed(p, r, n - 1),
    ensures
        agreed(p, r, n),
{
    let (l, u) = (lower(p), upper(p));
    lower_fixed(p);
    lfp_fixed(p, l);
    lfp_fixed(p, u);
    within(p, e, l);
    let x = ISet::new(|a: Term| u.contains(a) && (r(a) <= n ==> l.contains(a)));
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
        if r(h) <= n {
            live_from(p, e, l, x, ci, th);
            assert(head_at(p, ci, th) == h);
            assert forall|j: int| 0 <= j < c.body.len() implies #[trigger] item_holds(
                u,
                l,
                c.body[j],
                th,
            ) by {
                assert(item_holds(l, x, c.body[j], th));
                assert(item_ordered(e, r, c.body[j], th, r(h)));
                match c.body[j] {
                    BodyItem::Pos(q) => {},
                    BodyItem::Naf(gs) => {
                        if !naf_holds(u, gs, th) {
                            let w = choose|w: Map<nat, Term>| #[trigger]
                                conj_holds(u, apply_all(apply_all(gs, th), w));
                            let v = witness(gs, th, w);
                            lemma_conj_mono(u, e, v);
                            assert forall|k: int| 0 <= k < v.len() implies #[trigger] holds(
                                l,
                                v[k],
                            ) by {
                                assert(holds(u, v[k]));
                                if !builtin(v[k]) {
                                    assert(r(v[k]) < r(h));
                                }
                            }
                            assert(conj_holds(l, apply_all(apply_all(gs, th), w)));
                        }
                    },
                }
            }
            assert(instance_of(p, ci, th) && body_holds(u, l, p.clauses[ci], th));
            assert(immediate(p, u, l).contains(h));
        }
    }
    assert(closed(p, l, x));
    assert forall|a: Term| #[trigger] u.contains(a) && r(a) <= n implies l.contains(a) by {
        assert(x.contains(a));
    }
}

proof fn agree(p: Program, e: ISet<Term>, r: spec_fn(Term) -> nat, n: int)
    requires
        env_closed(p, e),
        ordered(p, e, r),
        n >= -1,
    ensures
        agreed(p, r, n),
    decreases n + 1,
{
    if n >= 0 {
        agree(p, e, r, n - 1);
        agree_step(p, e, r, n);
    }
}

pub proof fn ordered_two_valued(p: Program, e: ISet<Term>, r: spec_fn(Term) -> nat)
    requires
        env_closed(p, e),
        ordered(p, e, r),
    ensures
        two_valued(p),
{
    let (l, u) = (lower(p), upper(p));
    lower_fixed(p);
    assert forall|a: Term| #[trigger] u.contains(a) implies l.contains(a) by {
        agree(p, e, r, r(a) as int);
    }
    assert(l =~= u);
}

pub proof fn stratified_two_valued(p: Program)
    requires
        locally_stratified(p),
    ensures
        two_valued(p),
{
    let (e, r) = choose|e: Set<Term>, r: spec_fn(Term) -> nat|
        #![trigger ordered(p, e.to_iset(), r)]
        env_closed(p, e.to_iset()) && ordered(p, e.to_iset(), r);
    ordered_two_valued(p, e.to_iset(), r);
}

} // verus!
