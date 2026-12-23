use crate::k2_engine::{EBodyItem, EClause};
#[cfg(verus_keep_ghost)]
use crate::k2_engine::{
    body_item_valid, body_item_view, clause_valid, clause_view, root_terms, roots_valid,
};
use crate::k2_term::*;
use crate::mc_g1::name_is;
#[cfg(verus_keep_ghost)]
use crate::mc_patient::{clause_names, namespaces_unfold, subterms_all_any};
use crate::wf_compile::EStop;
use crate::wf_terms::*;
#[cfg(verus_keep_ghost)]
use ckc_spec::model::*;
use ckc_spec::term::Term;
use ckc_spec::v1text::BodyItem;
#[cfg(verus_keep_ghost)]
use ckc_spec::v1text::indicator;
use ckc_spec::wfm::EResource;
use vstd::prelude::*;

verus! {

// The knowledge base's namespaces (contract wfc D1, G3) as one flag per store node: a patient fact
// names none of them in any subterm, decided by one walk over its own nodes.
pub open spec fn flagged(nodes: Seq<ENode>, flag: Seq<bool>, n: Term) -> bool {
    exists|i: int|
        0 <= i < flag.len() && i < nodes.len() && #[trigger] flag[i] && nodes[i].term@ == n
}

// The flags only grow.
pub open spec fn flags_grow(a: Seq<ENode>, f: Seq<bool>, b: Seq<ENode>, g: Seq<bool>) -> bool {
    &&& a.is_prefix_of(b)
    &&& g.len() <= b.len()
    &&& f.len() <= g.len()
    &&& forall|i: int| 0 <= i < f.len() && #[trigger] f[i] ==> g[i]
}

pub proof fn flags_keep(a: Seq<ENode>, f: Seq<bool>, b: Seq<ENode>, g: Seq<bool>, n: Term)
    requires
        flags_grow(a, f, b, g),
        f.len() <= a.len(),
        flagged(a, f, n),
    ensures
        flagged(b, g, n),
{
    let i = choose|i: int| 0 <= i < f.len() && i < a.len() && #[trigger] f[i] && a[i].term@ == n;
    assert(g[i]);
    assert(b[i] == a[i]);
}

pub proof fn flags_trans(
    a: Seq<ENode>,
    f: Seq<bool>,
    b: Seq<ENode>,
    g: Seq<bool>,
    c: Seq<ENode>,
    h: Seq<bool>,
)
    requires
        flags_grow(a, f, b, g),
        flags_grow(b, g, c, h),
    ensures
        flags_grow(a, f, c, h),
{
    crate::wf_join::prefix_trans(a, b, c);
    assert forall|i: int| 0 <= i < f.len() && #[trigger] f[i] implies h[i] by {
        assert(g[i]);
    }
}

// More nodes, the same flags.
pub proof fn flags_wait(a: Seq<ENode>, f: Seq<bool>, b: Seq<ENode>)
    requires
        a.is_prefix_of(b),
        f.len() <= a.len(),
    ensures
        flags_grow(a, f, b, f),
{
}

fn flag_atom(s: &mut ETerms, flag: &mut Vec<bool>, name: &Vec<u8>) -> (r: Result<(), EStop>)
    requires
        terms_ok(old(s)),
        old(flag)@.len() <= old(s).arena.nodes@.len(),
    ensures
        grown(old(s), final(s)),
        flags_grow(old(s).arena.nodes@, old(flag)@, final(s).arena.nodes@, final(flag)@),
        r is Ok ==> flagged(final(s).arena.nodes@, final(flag)@, Term::Atom(name@)),
{
    let ghost (a, f0) = (s.arena.nodes@, flag@);
    let i = match s.atom(name) {
        Ok(i) => i,
        Err(e) => {
            proof {
                flags_wait(a, f0, s.arena.nodes@);
            }
            return Err(EStop::Bound(e));
        },
    };
    while flag.len() <= i
        invariant
            i < s.arena.nodes@.len(),
            f0.len() <= flag@.len() <= s.arena.nodes@.len(),
            forall|q: int| 0 <= q < f0.len() ==> flag@[q] == #[trigger] f0[q],
        decreases i + 1 - flag@.len(),
    {
        flag.push(false);
    }
    flag.set(i, true);
    proof {
        assert(flag@[i as int]);
    }
    Ok(())
}

// Flags every namespace a term of a document names.
fn add_names(s: &mut ETerms, flag: &mut Vec<bool>, arena: &ETermArena, root: usize) -> (r: Result<
    (),
    EStop,
>)
    requires
        terms_ok(old(s)),
        old(flag)@.len() <= old(s).arena.nodes@.len(),
        root_ok(arena, root),
    ensures
        grown(old(s), final(s)),
        flags_grow(old(s).arena.nodes@, old(flag)@, final(s).arena.nodes@, final(flag)@),
        r is Ok ==> forall|n: Term| #[trigger]
            namespaces(arena@[root as int]).contains(n) ==> flagged(
                final(s).arena.nodes@,
                final(flag)@,
                n,
            ),
    decreases root,
{
    let ghost (a, f0) = (s.arena.nodes@, flag@);
    let ghost t = arena@[root as int];
    proof {
        grown_refl(s);
        flags_wait(a, f0, a);
        reveal(node_ok);
        assert(node_ok(arena.nodes@, root as int));
        reveal_strlit("$guideline_id");
        reveal_byteslit(b"$guideline_id");
        assert(b"$guideline_id"@ =~= ckc_spec::v1text::ascii("$guideline_id"@));
        reveal(ckc_spec::v1text::ascii);
    }
    match &arena.nodes[root].kind {
        ENodeKind::Comp { name, child_roots, .. } => {
            let at = if child_roots.len() == 5 && name_is(
                name,
                b"$guideline_id",
                Ghost("$guideline_id"@),
            ) {
                Some(1usize)
            } else if child_roots.len() == 4 && crate::mc_g1::indicator_named(name, 1) {
                Some(0usize)
            } else {
                None
            };
            if let Some(k) = at {
                let c = child_roots[k];
                proof {
                    assert(node_ok(arena.nodes@, c as int));
                }
                match &arena.nodes[c].kind {
                    ENodeKind::Atom { name } => {
                        if let Err(e) = flag_atom(s, flag, name) {
                            return Err(e);
                        }
                    },
                    _ => {
                        return Err(EStop::Unsettled);
                    },
                }
            }
            proof {
                assert(namespace_of(t) matches Some(n) ==> flagged(s.arena.nodes@, flag@, n));
            }
            let mut j = 0usize;
            while j < child_roots.len()
                invariant
                    a == old(s).arena.nodes@,
                    f0 == old(flag)@,
                    f0.len() <= a.len(),
                    terms_ok(s),
                    a.is_prefix_of(s.arena.nodes@),
                    flags_grow(a, f0, s.arena.nodes@, flag@),
                    flag@.len() <= s.arena.nodes@.len(),
                    arena_ok(arena),
                    root < arena.nodes@.len(),
                    t == arena@[root as int],
                    t is Comp,
                    t->Comp_1 == child_terms(arena.nodes@, child_roots@),
                    child_roots_before(child_roots@, root as int),
                    j <= child_roots@.len(),
                    namespace_of(t) matches Some(n) ==> flagged(s.arena.nodes@, flag@, n),
                    forall|q: int, n: Term|
                        0 <= q < j && #[trigger] namespaces(t->Comp_1[q]).contains(n) ==> flagged(
                            s.arena.nodes@,
                            flag@,
                            n,
                        ),
                decreases child_roots@.len() - j,
            {
                let c = child_roots[j];
                let ghost (b, f1, s1) = (s.arena.nodes@, flag@, *s);
                assert(t->Comp_1[j as int] == arena@[c as int]);
                let r = add_names(s, flag, arena, c);
                proof {
                    flags_trans(a, f0, b, f1, s.arena.nodes@, flag@);
                    grown_trans(old(s), &s1, s);
                    if namespace_of(t) is Some {
                        flags_keep(b, f1, s.arena.nodes@, flag@, namespace_of(t)->Some_0);
                    }
                }
                if let Err(e) = r {
                    return Err(e);
                }
                proof {
                    assert forall|q: int, n: Term|
                        0 <= q < j + 1 && #[trigger] namespaces(t->Comp_1[q]).contains(
                            n,
                        ) implies flagged(s.arena.nodes@, flag@, n) by {
                        if q < j {
                            flags_keep(b, f1, s.arena.nodes@, flag@, n);
                        }
                    }
                }
                j += 1;
            }
        },
        _ => {},
    }
    proof {
        assert forall|n: Term| #[trigger] namespaces(t).contains(n) implies flagged(
            s.arena.nodes@,
            flag@,
            n,
        ) by {
            namespaces_unfold(t, n);
        }
    }
    Ok(())
}

fn add_all_names(
    s: &mut ETerms,
    flag: &mut Vec<bool>,
    arena: &ETermArena,
    roots: &Vec<usize>,
) -> (r: Result<(), EStop>)
    requires
        terms_ok(old(s)),
        old(flag)@.len() <= old(s).arena.nodes@.len(),
        arena_ok(arena),
        roots_valid(arena.nodes@, roots@),
    ensures
        grown(old(s), final(s)),
        flags_grow(old(s).arena.nodes@, old(flag)@, final(s).arena.nodes@, final(flag)@),
        r is Ok ==> forall|k: int, n: Term|
            0 <= k < roots@.len() && #[trigger] namespaces(
                root_terms(arena.nodes@, roots@)[k],
            ).contains(n) ==> flagged(final(s).arena.nodes@, final(flag)@, n),
{
    let ghost (a, f0) = (s.arena.nodes@, flag@);
    let ghost ts = root_terms(arena.nodes@, roots@);
    proof {
        grown_refl(s);
        flags_wait(a, f0, a);
    }
    let mut j = 0usize;
    while j < roots.len()
        invariant
            a == old(s).arena.nodes@,
            f0 == old(flag)@,
            f0.len() <= a.len(),
            terms_ok(s),
            a.is_prefix_of(s.arena.nodes@),
            flags_grow(a, f0, s.arena.nodes@, flag@),
            arena_ok(arena),
            roots_valid(arena.nodes@, roots@),
            ts == root_terms(arena.nodes@, roots@),
            j <= roots@.len(),
            forall|q: int, n: Term|
                0 <= q < j && #[trigger] namespaces(ts[q]).contains(n) ==> flagged(
                    s.arena.nodes@,
                    flag@,
                    n,
                ),
        decreases roots@.len() - j,
    {
        let ghost (b, f1, s1) = (s.arena.nodes@, flag@, *s);
        let c = roots[j];
        assert(ts[j as int] == arena@[c as int]);
        let r = add_names(s, flag, arena, c);
        proof {
            flags_trans(a, f0, b, f1, s.arena.nodes@, flag@);
            grown_trans(old(s), &s1, s);
        }
        if let Err(e) = r {
            return Err(e);
        }
        proof {
            assert forall|q: int, n: Term|
                0 <= q < j + 1 && #[trigger] namespaces(ts[q]).contains(n) implies flagged(
                s.arena.nodes@,
                flag@,
                n,
            ) by {
                if q < j {
                    flags_keep(b, f1, s.arena.nodes@, flag@, n);
                }
            }
        }
        j += 1;
    }
    Ok(())
}

// Flags every namespace a knowledge clause names.
pub fn clause_flags(
    s: &mut ETerms,
    flag: &mut Vec<bool>,
    arena: &ETermArena,
    clause: &EClause,
) -> (r: Result<(), EStop>)
    requires
        terms_ok(old(s)),
        old(flag)@.len() <= old(s).arena.nodes@.len(),
        arena_ok(arena),
        clause_valid(arena.nodes@, clause),
    ensures
        grown(old(s), final(s)),
        flags_grow(old(s).arena.nodes@, old(flag)@, final(s).arena.nodes@, final(flag)@),
        r is Ok ==> forall|n: Term| #[trigger]
            clause_names(clause_view(arena.nodes@, clause), n) ==> flagged(
                final(s).arena.nodes@,
                final(flag)@,
                n,
            ),
{
    let ghost (a, f0) = (s.arena.nodes@, flag@);
    let ghost c = clause_view(arena.nodes@, clause);
    let mut roots: Vec<usize> = Vec::new();
    roots.push(clause.head);
    let r = add_all_names(s, flag, arena, &roots);
    if let Err(e) = r {
        return Err(e);
    }
    proof {
        assert forall|n: Term| #[trigger] namespaces(c.head).contains(n) implies flagged(
            s.arena.nodes@,
            flag@,
            n,
        ) by {
            assert(root_terms(arena.nodes@, roots@)[0] == c.head);
        }
    }
    let mut j = 0usize;
    while j < clause.body.len()
        invariant
            a == old(s).arena.nodes@,
            f0 == old(flag)@,
            f0.len() <= a.len(),
            terms_ok(s),
            a.is_prefix_of(s.arena.nodes@),
            flags_grow(a, f0, s.arena.nodes@, flag@),
            arena_ok(arena),
            clause_valid(arena.nodes@, clause),
            c == clause_view(arena.nodes@, clause),
            j <= clause.body@.len(),
            forall|n: Term| #[trigger]
                namespaces(c.head).contains(n) ==> flagged(s.arena.nodes@, flag@, n),
            forall|q: int, k: int, n: Term|
                0 <= q < j && 0 <= k < item_terms(c.body[q]).len() && #[trigger] namespaces(
                    item_terms(c.body[q])[k],
                ).contains(n) ==> flagged(s.arena.nodes@, flag@, n),
        decreases clause.body@.len() - j,
    {
        let ghost (b, f1, s1) = (s.arena.nodes@, flag@, *s);
        assert(body_item_valid(arena.nodes@, &clause.body@[j as int]));
        let ghost it = c.body[j as int];
        assert(it == body_item_view(arena.nodes@, &clause.body@[j as int]));
        let mut one: Vec<usize> = Vec::new();
        let r = match &clause.body[j] {
            EBodyItem::Pos { root } => {
                one.push(*root);
                assert(item_terms(it) =~= root_terms(arena.nodes@, one@));
                add_all_names(s, flag, arena, &one)
            },
            EBodyItem::Naf { roots } => {
                assert(item_terms(it) == root_terms(arena.nodes@, roots@));
                add_all_names(s, flag, arena, roots)
            },
        };
        proof {
            flags_trans(a, f0, b, f1, s.arena.nodes@, flag@);
            grown_trans(old(s), &s1, s);
        }
        if let Err(e) = r {
            return Err(e);
        }
        proof {
            assert forall|n: Term| #[trigger] namespaces(c.head).contains(n) implies flagged(
                s.arena.nodes@,
                flag@,
                n,
            ) by {
                flags_keep(b, f1, s.arena.nodes@, flag@, n);
            }
            assert forall|q: int, k: int, n: Term|
                0 <= q < j + 1 && 0 <= k < item_terms(c.body[q]).len() && #[trigger] namespaces(
                    item_terms(c.body[q])[k],
                ).contains(n) implies flagged(s.arena.nodes@, flag@, n) by {
                if q < j {
                    flags_keep(b, f1, s.arena.nodes@, flag@, n);
                }
            }
        }
        j += 1;
    }
    Ok(())
}

// No subterm of the node's term is flagged.
pub fn clear(s: &ETerms, root: usize, flag: &Vec<bool>) -> (r: bool)
    requires
        terms_ok(s),
        root < s.arena.nodes@.len(),
    ensures
        r ==> forall|x: Term| #[trigger]
            subterms(term_at(s, root)).contains(x) ==> !flagged(s.arena.nodes@, flag@, x),
    decreases root,
{
    let ghost nodes = s.arena.nodes@;
    let ghost t = term_at(s, root);
    if root < flag.len() && flag[root] {
        return false;
    }
    proof {
        terms_arena(s);
        reveal(node_ok);
        assert(node_ok(nodes, root as int));
        if flagged(nodes, flag@, t) {
            let i = choose|i: int|
                0 <= i < flag@.len() && i < nodes.len() && #[trigger] flag@[i] && nodes[i].term@
                    == t;
            same_node(s, i, root as int);
        }
    }
    match &s.arena.nodes[root].kind {
        ENodeKind::Comp { child_roots, .. } => {
            let mut j = 0usize;
            while j < child_roots.len()
                invariant
                    terms_ok(s),
                    nodes == s.arena.nodes@,
                    t is Comp,
                    t->Comp_1 == child_terms(nodes, child_roots@),
                    child_roots_before(child_roots@, root as int),
                    root < nodes.len(),
                    j <= child_roots@.len(),
                    forall|q: int, x: Term|
                        0 <= q < j && #[trigger] subterms(t->Comp_1[q]).contains(x) ==> !flagged(
                            nodes,
                            flag@,
                            x,
                        ),
                decreases child_roots@.len() - j,
            {
                let c = child_roots[j];
                assert(t->Comp_1[j as int] == term_at(s, c));
                if !clear(s, c, flag) {
                    return false;
                }
                j += 1;
            }
            proof {
                assert forall|x: Term| #[trigger] subterms(t).contains(x) implies !flagged(
                    nodes,
                    flag@,
                    x,
                ) by {
                    if x != t {
                        subterms_all_any(t->Comp_1, x);
                    }
                }
            }
        },
        _ => {},
    }
    true
}

pub open spec fn term_at(s: &ETerms, i: usize) -> Term {
    s.arena.nodes@[i as int].term@
}

} // verus!
