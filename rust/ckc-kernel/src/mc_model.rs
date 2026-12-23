use crate::k2_term::{ENode, ETermArena};
use ckc_spec::term::Term;
use vstd::prelude::*;

verus! {

pub proof fn iset_of_seq(s: Seq<Term>, t: Term)
    ensures
        s.to_iset().contains(t) == s.contains(t),
{
    s.to_set_ensures();
}

// apply(apply(t, th), s) = apply(t, th ⊕ s), th's values ground (th wins).
pub proof fn apply_compose(t: Term, th: Map<nat, Term>, s: Map<nat, Term>)
    requires
        forall|k: nat| #[trigger] th.contains_key(k) ==> ckc_spec::term::ground(th[k]),
    ensures
        ckc_spec::model::apply(ckc_spec::model::apply(t, th), s) == ckc_spec::model::apply(
            t,
            s.union_prefer_right(th),
        ),
    decreases t,
{
    match t {
        Term::Var(k) => {
            if th.contains_key(k) {
                crate::mc_subst::apply_of_ground(th[k], s);
            }
        },
        Term::Comp(f, args) => {
            let u = s.union_prefer_right(th);
            crate::mc_subst::apply_all_index(args, th);
            crate::mc_subst::apply_all_index(ckc_spec::model::apply_all(args, th), s);
            crate::mc_subst::apply_all_index(args, u);
            assert forall|q: int| 0 <= q < args.len() implies ckc_spec::model::apply(
                ckc_spec::model::apply_all(args, th)[q],
                s,
            ) == ckc_spec::model::apply_all(args, u)[q] by {
                apply_compose(args[q], th, s);
            }
            assert(ckc_spec::model::apply_all(ckc_spec::model::apply_all(args, th), s)
                =~= ckc_spec::model::apply_all(args, u));
        },
        _ => {},
    }
}

// One goal holds in M under t3: a ground, well-formed instance that holds.
pub open spec fn goal_ok(m: ISet<Term>, g: Term, t3: Map<nat, Term>) -> bool {
    &&& ckc_spec::term::ground(ckc_spec::model::apply(g, t3))
    &&& ckc_spec::term::wf_term(ckc_spec::model::apply(g, t3))
    &&& ckc_spec::model::holds(m, ckc_spec::model::apply(g, t3))
}

// The goals of gs from index k hold in M under t3.
pub open spec fn goals_sat(m: ISet<Term>, gs: Seq<Term>, k: int, t3: Map<nat, Term>) -> bool {
    forall|q: int| k <= q < gs.len() ==> #[trigger] goal_ok(m, gs[q], t3)
}

pub proof fn wf_terms_from(ts: Seq<Term>)
    requires
        forall|q: int| 0 <= q < ts.len() ==> #[trigger] ckc_spec::term::wf_term(ts[q]),
    ensures
        ckc_spec::term::wf_terms(ts),
    decreases ts.len(),
{
    if ts.len() > 0 {
        let rest = ts.drop_first();
        assert forall|q: int| 0 <= q < rest.len() implies #[trigger] ckc_spec::term::wf_term(
            rest[q],
        ) by {
            assert(rest[q] == ts[q + 1]);
        }
        wf_terms_from(rest);
        assert(ckc_spec::term::wf_term(ts[0]));
    }
}

pub proof fn wf_terms_at(ts: Seq<Term>, q: int)
    requires
        ckc_spec::term::wf_terms(ts),
        0 <= q < ts.len(),
    ensures
        ckc_spec::term::wf_term(ts[q]),
    decreases ts.len(),
{
    if q > 0 {
        assert(ts.drop_first()[q - 1] == ts[q]);
        wf_terms_at(ts.drop_first(), q - 1);
    }
}

// conj_holds over apply_all(gs, t3) = goals_sat from 0.
pub proof fn conj_is_goals(m: ISet<Term>, gs: Seq<Term>, t3: Map<nat, Term>)
    ensures
        ckc_spec::model::conj_holds(m, ckc_spec::model::apply_all(gs, t3)) == goals_sat(
            m,
            gs,
            0,
            t3,
        ),
{
    let w = ckc_spec::model::apply_all(gs, t3);
    crate::mc_subst::apply_all_index(gs, t3);
    if ckc_spec::model::conj_holds(m, w) {
        assert forall|q: int| 0 <= q < gs.len() implies #[trigger] goal_ok(m, gs[q], t3) by {
            assert(w[q] == ckc_spec::model::apply(gs[q], t3));
            crate::mc_patient::ground_all_at(w, q);
            wf_terms_at(w, q);
            assert(ckc_spec::model::holds(m, w[q]));
        }
    }
    if goals_sat(m, gs, 0, t3) {
        assert forall|q: int| 0 <= q < w.len() implies #[trigger] ckc_spec::term::ground(w[q]) by {
            assert(w[q] == ckc_spec::model::apply(gs[q], t3));
            assert(goal_ok(m, gs[q], t3));
        }
        crate::mc_subst::ground_all_from(w);
        assert forall|q: int| 0 <= q < w.len() implies #[trigger] ckc_spec::term::wf_term(w[q]) by {
            assert(w[q] == ckc_spec::model::apply(gs[q], t3));
            assert(goal_ok(m, gs[q], t3));
        }
        wf_terms_from(w);
        assert forall|q: int| 0 <= q < w.len() implies #[trigger] ckc_spec::model::holds(
            m,
            w[q],
        ) by {
            assert(w[q] == ckc_spec::model::apply(gs[q], t3));
            assert(goal_ok(m, gs[q], t3));
        }
    }
}

// Instances over well-formed values stay well-formed.
pub proof fn apply_wf(t: Term, th: Map<nat, Term>)
    requires
        ckc_spec::term::wf_term(t),
        forall|k: nat| #[trigger] th.contains_key(k) ==> ckc_spec::term::wf_term(th[k]),
    ensures
        ckc_spec::term::wf_term(ckc_spec::model::apply(t, th)),
    decreases t,
{
    if let Term::Comp(f, args) = t {
        crate::mc_subst::apply_all_index(args, th);
        assert forall|q: int| 0 <= q < args.len() implies #[trigger] ckc_spec::term::wf_term(
            ckc_spec::model::apply_all(args, th)[q],
        ) by {
            wf_terms_at(args, q);
            apply_wf(args[q], th);
        }
        wf_terms_from(ckc_spec::model::apply_all(args, th));
    }
}

// A substitution's values are arena terms, hence well-formed.
pub proof fn sub_vals_wf(arena: &ETermArena, sub: Seq<Option<usize>>, th: Map<nat, Term>)
    requires
        crate::k2_term::arena_ok(arena),
        crate::mc_subst::sub_ok(arena.nodes@, sub, th),
    ensures
        forall|k: nat| #[trigger] th.contains_key(k) ==> ckc_spec::term::wf_term(th[k]),
{
    assert forall|k: nat| #[trigger] th.contains_key(k) implies ckc_spec::term::wf_term(th[k]) by {
        assert(crate::k2_term::node_ok(arena.nodes@, sub[k as int]->Some_0 as int));
    }
}

} // verus!
