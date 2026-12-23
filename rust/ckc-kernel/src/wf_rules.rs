use crate::k2_engine::EBodyItem;
#[cfg(verus_keep_ghost)]
use crate::k2_engine::{body_items_valid, body_items_view};
use crate::k2_term::*;
#[cfg(verus_keep_ghost)]
use crate::mc_subst::{apply_all_index, extends, sub_ok};
use crate::wf_terms::*;
#[cfg(verus_keep_ghost)]
use ckc_spec::engine::occurs;
#[cfg(verus_keep_ghost)]
use ckc_spec::model::{apply, apply_all};
use ckc_spec::term::Term;
#[cfg(verus_keep_ghost)]
use ckc_spec::term::ground;
use vstd::prelude::*;

verus! {

// One join per distinct body (contract wfc D5): the clauses that share a body, up to the names of
// their variables, are one rule with several heads.
pub struct ERule {
    pub nv: usize,  // variables = 0..nv
    pub body: Vec<EBodyItem>,  // as written
    pub pos: Vec<ELit>,  // the schema positives in join order
    pub tests: Vec<usize>,  // the built-ins, each after what binds its inputs
    pub nafs: Vec<ENaf>,
    pub heads: Vec<usize>,
    pub clauses: Vec<usize>,  // per head its clause
}

// A literal + the index pattern that serves it at its place.
pub struct ELit {
    pub root: usize,
    pub pat: usize,
}

pub struct ENaf {
    pub at: usize,  // its place in `body`
    pub goals: Vec<EGoal>,  // as written
    pub run: Option<Vec<EGoal>>,  // the static gate's order
}

pub struct EGoal {
    pub lit: ELit,
    pub test: bool,  // a built-in: `pat` unused
}

// The facts of one functor, keyed by the arguments at `mask`.
pub struct EPat {
    pub name: Vec<u8>,
    pub arity: usize,
    pub mask: Vec<usize>,
}

pub open spec fn term_of(nodes: Seq<ENode>, i: usize) -> Term {
    nodes[i as int].term@
}

pub open spec fn kids(nodes: Seq<ENode>, i: usize) -> Seq<usize> {
    match nodes[i as int].kind {
        ENodeKind::Comp { child_roots, .. } => child_roots@,
        _ => Seq::empty(),
    }
}

// The literal has the pattern's functor.
pub open spec fn applies(nodes: Seq<ENode>, p: EPat, i: usize) -> bool {
    term_of(nodes, i) matches Term::Comp(f, args) && f == p.name@ && args.len() == p.arity
}

// Every masked argument of the literal is known once the variables of b are bound.
pub open spec fn pat_ok(nodes: Seq<ENode>, p: EPat, root: usize, b: spec_fn(nat) -> bool) -> bool {
    &&& applies(nodes, p, root)
    &&& forall|j: int|
        0 <= j < p.mask@.len() ==> {
            &&& (#[trigger] p.mask@[j]) < p.arity
            &&& known(term_of(nodes, kids(nodes, root)[p.mask@[j] as int]), b)
        }
}

pub open spec fn known(t: Term, b: spec_fn(nat) -> bool) -> bool {
    ground(t) || (t matches Term::Var(x) && b(x))
}

pub open spec fn pats_ok(pats: Seq<EPat>) -> bool {
    forall|p: int, j: int|
        0 <= p < pats.len() && 0 <= j < pats[p].mask@.len() ==> #[trigger] pats[p].mask@[j]
            < pats[p].arity
}

// x occurs in one of the first i positives.
pub open spec fn bound_by(nodes: Seq<ENode>, pos: Seq<ELit>, i: int, x: nat) -> bool {
    exists|q: int| 0 <= q < i && #[trigger] occurs(x, term_of(nodes, pos[q].root))
}

pub open spec fn pos_ok(nodes: Seq<ENode>, pats: Seq<EPat>, nv: usize, pos: Seq<ELit>) -> bool {
    &&& forall|j: int|
        0 <= j < pos.len() ==> {
            &&& (#[trigger] pos[j]).root < nodes.len()
            &&& pos[j].pat < pats.len()
            &&& pat_ok(
                nodes,
                pats[pos[j].pat as int],
                pos[j].root,
                |x: nat| bound_by(nodes, pos, j, x),
            )
        }
    &&& forall|j: int, x: nat|
        0 <= j < pos.len() && #[trigger] occurs(x, term_of(nodes, pos[j].root)) ==> x < nv
}

pub open spec fn joins_ok(nodes: Seq<ENode>, pats: Seq<EPat>, rules: Seq<ERule>) -> bool {
    &&& pats_ok(pats)
    &&& forall|g: int|
        0 <= g < rules.len() ==> pos_ok(nodes, pats, (#[trigger] rules[g]).nv, rules[g].pos@)
}

// --- keys ---
// Opaque: its arithmetic modulo 2^64 is no fact a join needs.
#[verifier::opaque]
pub open spec fn pat_key(p: usize, ids: Seq<usize>) -> u64 {
    mix_ids(mix(7, p as u64), ids)
}

// The node a masked argument stands for: its own, or its variable's value.
pub open spec fn arg_id(nodes: Seq<ENode>, sub: Seq<Option<usize>>, a: usize) -> usize {
    match nodes[a as int].kind {
        ENodeKind::Var { key, .. } => if key < sub.len() && sub[key as int] is Some {
            sub[key as int]->Some_0
        } else {
            a
        },
        _ => a,
    }
}

pub open spec fn lit_ids(
    nodes: Seq<ENode>,
    mask: Seq<usize>,
    root: usize,
    sub: Seq<Option<usize>>,
) -> Seq<usize> {
    Seq::new(mask.len(), |j: int| arg_id(nodes, sub, kids(nodes, root)[mask[j] as int]))
}

pub open spec fn fact_ids(nodes: Seq<ENode>, mask: Seq<usize>, f: usize) -> Seq<usize> {
    Seq::new(mask.len(), |j: int| kids(nodes, f)[mask[j] as int])
}

// A compound node's children: valid, one per argument, each its argument's node.
pub proof fn kids_ok(nodes: Seq<ENode>, i: usize)
    requires
        i < nodes.len(),
        node_ok(nodes, i as int),
        term_of(nodes, i) is Comp,
    ensures
        kids(nodes, i).len() == term_of(nodes, i)->Comp_1.len(),
        forall|k: int|
            0 <= k < kids(nodes, i).len() ==> {
                &&& #[trigger] kids(nodes, i)[k] < nodes.len()
                &&& term_of(nodes, kids(nodes, i)[k]) == term_of(nodes, i)->Comp_1[k]
            },
{
    reveal(node_ok);
    let r = kids(nodes, i);
    assert forall|k: int| 0 <= k < r.len() implies {
        &&& #[trigger] r[k] < nodes.len()
        &&& term_of(nodes, r[k]) == term_of(nodes, i)->Comp_1[k]
    } by {
        assert(child_terms(nodes, r)[k] == nodes[r[k] as int].term@);
    }
}

// Under every valuation that reads fact f at the literal, the literal's key = the fact's.
pub proof fn keys_meet(
    s: &ETerms,
    p: EPat,
    b: spec_fn(nat) -> bool,
    root: usize,
    f: usize,
    sub: Seq<Option<usize>>,
    th: Map<nat, Term>,
    m: Map<nat, Term>,
)
    requires
        terms_ok(s),
        root < s.arena.nodes@.len(),
        f < s.arena.nodes@.len(),
        pat_ok(s.arena.nodes@, p, root, b),
        sub_ok(s.arena.nodes@, sub, th),
        forall|x: nat| #[trigger] b(x) ==> th.contains_key(x),
        extends(m, th),
        apply(term_of(s.arena.nodes@, root), m) == term_of(s.arena.nodes@, f),
    ensures
        applies(s.arena.nodes@, p, f),
        lit_ids(s.arena.nodes@, p.mask@, root, sub) == fact_ids(s.arena.nodes@, p.mask@, f),
{
    terms_arena(s);
    let nodes = s.arena.nodes@;
    let args = term_of(nodes, root)->Comp_1;
    kids_ok(nodes, root);
    apply_all_index(args, m);
    assert(node_ok(nodes, f as int));
    kids_ok(nodes, f);
    let (l, r) = (lit_ids(nodes, p.mask@, root, sub), fact_ids(nodes, p.mask@, f));
    assert forall|j: int| 0 <= j < l.len() implies l[j] == r[j] by {
        let k = p.mask@[j] as int;
        let a = kids(nodes, root)[k];
        let c = kids(nodes, f)[k];
        assert(term_of(nodes, c) == apply(args[k], m));
        assert(node_ok(nodes, a as int));
        if ground(args[k]) {
            crate::mc_subst::apply_of_ground(args[k], m);
            same_node(s, a as int, c as int);
        } else {
            let x = args[k]->Var_0;
            assert(b(x));
            assert(th.contains_key(x));
            same_node(s, sub[x as int]->Some_0 as int, c as int);
        }
    }
    assert(l =~= r);
}

// The key of fact f under pattern p.
pub fn fact_key(s: &ETerms, pats: &Vec<EPat>, p: usize, f: usize) -> (k: u64)
    requires
        terms_ok(s),
        p < pats@.len(),
        pats_ok(pats@),
        f < s.arena.nodes@.len(),
        applies(s.arena.nodes@, pats@[p as int], f),
    ensures
        k == pat_key(p, fact_ids(s.arena.nodes@, pats@[p as int].mask@, f)),
{
    proof {
        terms_arena(s);
        assert(node_ok(s.arena.nodes@, f as int));
        kids_ok(s.arena.nodes@, f);
    }
    let ghost ids = fact_ids(s.arena.nodes@, pats@[p as int].mask@, f);
    let mask = &pats[p].mask;
    let mut h = crate::wf_terms::step(7, p as u64);
    match &s.arena.nodes[f].kind {
        ENodeKind::Comp { child_roots, .. } => {
            let mut j = 0usize;
            while j < mask.len()
                invariant
                    j <= mask@.len(),
                    ids.len() == mask@.len(),
                    child_roots@ == kids(s.arena.nodes@, f),
                    ids == fact_ids(s.arena.nodes@, mask@, f),
                    forall|q: int|
                        0 <= q < mask@.len() ==> #[trigger] mask@[q] < child_roots@.len(),
                    h == mix_ids(mix(7, p as u64), ids.take(j as int)),
                decreases mask@.len() - j,
            {
                h = crate::wf_terms::step(h, child_roots[mask[j]] as u64);
                proof {
                    assert(ids.take(j as int + 1).drop_last() =~= ids.take(j as int));
                }
                j += 1;
            }
            proof {
                assert(ids.take(j as int) =~= ids);
            }
        },
        _ => {},
    }
    proof {
        reveal(pat_key);
    }
    h
}

// The key of a literal under a substitution.
pub fn lit_key(s: &ETerms, pats: &Vec<EPat>, p: usize, root: usize, sub: &Vec<Option<usize>>) -> (k:
    u64)
    requires
        terms_ok(s),
        p < pats@.len(),
        pats_ok(pats@),
        root < s.arena.nodes@.len(),
        applies(s.arena.nodes@, pats@[p as int], root),
    ensures
        k == pat_key(p, lit_ids(s.arena.nodes@, pats@[p as int].mask@, root, sub@)),
{
    proof {
        terms_arena(s);
        assert(node_ok(s.arena.nodes@, root as int));
        kids_ok(s.arena.nodes@, root);
    }
    let ghost ids = lit_ids(s.arena.nodes@, pats@[p as int].mask@, root, sub@);
    let mask = &pats[p].mask;
    let mut h = crate::wf_terms::step(7, p as u64);
    match &s.arena.nodes[root].kind {
        ENodeKind::Comp { child_roots, .. } => {
            let mut j = 0usize;
            while j < mask.len()
                invariant
                    j <= mask@.len(),
                    ids.len() == mask@.len(),
                    child_roots@ == kids(s.arena.nodes@, root),
                    ids == lit_ids(s.arena.nodes@, mask@, root, sub@),
                    forall|q: int|
                        0 <= q < mask@.len() ==> #[trigger] mask@[q] < child_roots@.len(),
                    forall|q: int|
                        0 <= q < child_roots@.len() ==> #[trigger] child_roots@[q]
                            < s.arena.nodes@.len(),
                    h == mix_ids(mix(7, p as u64), ids.take(j as int)),
                decreases mask@.len() - j,
            {
                let a = child_roots[mask[j]];
                let id = match &s.arena.nodes[a].kind {
                    ENodeKind::Var { key, .. } => if *key < sub.len() {
                        match sub[*key] {
                            Some(r) => r,
                            None => a,
                        }
                    } else {
                        a
                    },
                    _ => a,
                };
                h = crate::wf_terms::step(h, id as u64);
                proof {
                    assert(ids[j as int] == id);
                    assert(ids.take(j as int + 1).drop_last() =~= ids.take(j as int));
                }
                j += 1;
            }
            proof {
                assert(ids.take(j as int) =~= ids);
            }
        },
        _ => {},
    }
    proof {
        reveal(pat_key);
    }
    h
}

// The literal has the pattern's functor.
pub fn applies_exec(s: &ETerms, p: &EPat, i: usize) -> (r: bool)
    requires
        terms_ok(s),
        i < s.arena.nodes@.len(),
    ensures
        r == applies(s.arena.nodes@, *p, i),
{
    proof {
        terms_arena(s);
        assert(node_ok(s.arena.nodes@, i as int));
        reveal(node_ok);
    }
    match &s.arena.nodes[i].kind {
        ENodeKind::Comp { name, child_roots, .. } => child_roots.len() == p.arity
            && crate::k2_engine::vec_equal(name, &p.name),
        _ => false,
    }
}

// --- growth of the store ---
pub proof fn kids_grow(a: Seq<ENode>, b: Seq<ENode>, i: usize)
    requires
        a.is_prefix_of(b),
        i < a.len(),
    ensures
        kids(b, i) == kids(a, i),
        term_of(b, i) == term_of(a, i),
{
    assert(b[i as int] == a[i as int]);
}

pub proof fn joins_grow(s: &ETerms, b: Seq<ENode>, pats: Seq<EPat>, rules: Seq<ERule>)
    requires
        terms_ok(s),
        s.arena.nodes@.is_prefix_of(b),
        joins_ok(s.arena.nodes@, pats, rules),
    ensures
        joins_ok(b, pats, rules),
{
    terms_arena(s);
    let a = s.arena.nodes@;
    assert forall|g: int| 0 <= g < rules.len() implies pos_ok(
        b,
        pats,
        (#[trigger] rules[g]).nv,
        rules[g].pos@,
    ) by {
        let pos = rules[g].pos@;
        assert(pos_ok(a, pats, rules[g].nv, pos));
        assert forall|j: int| 0 <= j < pos.len() implies {
            &&& (#[trigger] pos[j]).root < b.len()
            &&& pos[j].pat < pats.len()
            &&& pat_ok(b, pats[pos[j].pat as int], pos[j].root, |x: nat| bound_by(b, pos, j, x))
        } by {
            let root = pos[j].root;
            let p = pats[pos[j].pat as int];
            kids_grow(a, b, root);
            assert(node_ok(a, root as int));
            kids_ok(a, root);
            assert forall|q: int| 0 <= q < p.mask@.len() implies {
                &&& (#[trigger] p.mask@[q]) < p.arity
                &&& known(
                    term_of(b, kids(b, root)[p.mask@[q] as int]),
                    |x: nat| bound_by(b, pos, j, x),
                )
            } by {
                let k = kids(a, root)[p.mask@[q] as int];
                kids_grow(a, b, k);
                if let Term::Var(x) = term_of(a, k) {
                    assert(bound_by(a, pos, j, x));
                    let w = choose|w: int|
                        0 <= w < j && #[trigger] occurs(x, term_of(a, pos[w].root));
                    kids_grow(a, b, pos[w].root);
                    assert(occurs(x, term_of(b, pos[w].root)));
                }
            }
        }
        assert forall|j: int, x: nat|
            0 <= j < pos.len() && #[trigger] occurs(x, term_of(b, pos[j].root)) implies x
            < rules[g].nv by {
            kids_grow(a, b, pos[j].root);
            assert(occurs(x, term_of(a, pos[j].root)));
        }
    }
}

} // verus!
