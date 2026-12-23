use crate::k2_engine::EBodyItem;
use crate::k2_term::{ENode, ENodeKind, ETermArena};
use ckc_spec::term::Term;
use ckc_spec::v1text::DocClause;
use vstd::prelude::*;

verus! {

// kb_namespaces's per-clause disjunction.
pub open spec fn clause_names(c: DocClause, n: Term) -> bool {
    ckc_spec::model::namespaces(c.head).contains(n) || exists|j: int, k: int|
        0 <= j < c.body.len() && 0 <= k < ckc_spec::model::item_terms(c.body[j]).len()
            && #[trigger] ckc_spec::model::namespaces(
            ckc_spec::model::item_terms(c.body[j])[k],
        ).contains(n)
}

pub proof fn subterms_all_any(ts: Seq<Term>, s: Term)
    ensures
        ckc_spec::model::subterms_all(ts).contains(s) == exists|q: int|
            0 <= q < ts.len() && #[trigger] ckc_spec::model::subterms(ts[q]).contains(s),
    decreases ts.len(),
{
    if ts.len() > 0 {
        let rest = ts.drop_first();
        subterms_all_any(rest, s);
        if ckc_spec::model::subterms_all(ts).contains(s) {
            if !ckc_spec::model::subterms(ts[0]).contains(s) {
                let q = choose|q: int|
                    0 <= q < rest.len() && #[trigger] ckc_spec::model::subterms(rest[q]).contains(
                        s,
                    );
                assert(rest[q] == ts[q + 1]);
            }
        } else {
            assert forall|q: int| 0 <= q < ts.len() implies !#[trigger] ckc_spec::model::subterms(
                ts[q],
            ).contains(s) by {
                if q > 0 {
                    assert(rest[q - 1] == ts[q]);
                }
            }
        }
    }
}

pub proof fn ground_all_at(ts: Seq<Term>, q: int)
    requires
        ckc_spec::term::ground_all(ts),
        0 <= q < ts.len(),
    ensures
        ckc_spec::term::ground(ts[q]),
    decreases ts.len(),
{
    if q > 0 {
        assert(ts.drop_first()[q - 1] == ts[q]);
        ground_all_at(ts.drop_first(), q - 1);
    }
}

// The namespaces of t = its own + its arguments'.
pub proof fn namespaces_unfold(t: Term, n: Term)
    ensures
        ckc_spec::model::namespaces(t).contains(n) == (ckc_spec::model::namespace_of(t) == Some(n)
            || (t is Comp && exists|q: int|
            0 <= q < t->Comp_1.len() && #[trigger] ckc_spec::model::namespaces(
                t->Comp_1[q],
            ).contains(n))),
{
    match t {
        Term::Comp(f, args) => {
            assert(ckc_spec::model::subterms(t) == set![t].union(
                ckc_spec::model::subterms_all(args),
            ));
            if ckc_spec::model::namespaces(t).contains(n) {
                let s = choose|s: Term| #[trigger]
                    ckc_spec::model::subterms(t).contains(s) && ckc_spec::model::namespace_of(s)
                        == Some(n);
                if s != t {
                    subterms_all_any(args, s);
                    let q = choose|q: int|
                        0 <= q < args.len() && #[trigger] ckc_spec::model::subterms(
                            args[q],
                        ).contains(s);
                    assert(ckc_spec::model::namespaces(args[q]).contains(n));
                }
            }
            if ckc_spec::model::namespace_of(t) == Some(n) {
                assert(ckc_spec::model::subterms(t).contains(t));
            }
            if exists|q: int|
                0 <= q < args.len() && #[trigger] ckc_spec::model::namespaces(args[q]).contains(n) {
                let q = choose|q: int|
                    0 <= q < args.len() && #[trigger] ckc_spec::model::namespaces(args[q]).contains(
                        n,
                    );
                let s = choose|s: Term| #[trigger]
                    ckc_spec::model::subterms(args[q]).contains(s) && ckc_spec::model::namespace_of(
                        s,
                    ) == Some(n);
                subterms_all_any(args, s);
                assert(ckc_spec::model::subterms(t).contains(s));
            }
        },
        _ => {
            assert(ckc_spec::model::subterms(t) == set![t]);
            if ckc_spec::model::namespaces(t).contains(n) {
                let s = choose|s: Term| #[trigger]
                    ckc_spec::model::subterms(t).contains(s) && ckc_spec::model::namespace_of(s)
                        == Some(n);
                assert(s == t);
            }
        },
    }
}

} // verus!
