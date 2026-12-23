use crate::k2_engine::{EBodyItem, EClause};
#[cfg(verus_keep_ghost)]
use crate::k2_engine::{
    body_item_valid, body_item_view, clause_valid, clause_view, root_terms, roots_valid,
};
use crate::k2_term::*;
use crate::mc_g1::name_is;
#[cfg(verus_keep_ghost)]
use crate::mc_safe::occurs_all_any;
#[cfg(verus_keep_ghost)]
use crate::mc_subst::*;
#[cfg(verus_keep_ghost)]
use crate::wf_abs::*;
#[cfg(verus_keep_ghost)]
use crate::wf_check::{at_entry, settled_of, terms_at};
#[cfg(verus_keep_ghost)]
use crate::wf_compile::clause_at;
use crate::wf_eval::EState;
use crate::wf_finite::Grow;
#[cfg(verus_keep_ghost)]
use crate::wf_finite::{
    arith_item, builds, clause_builds, clause_climbs, climbs, computes, counts, dep, dep_below,
};
#[cfg(verus_keep_ghost)]
use crate::wf_gate::{covering, gate_run, held, read_level};
use crate::wf_inst::EInst;
#[cfg(verus_keep_ghost)]
use crate::wf_inst::ground_longer;
use crate::wf_join::EJoin;
#[cfg(verus_keep_ghost)]
use crate::wf_join::{at_ok, facts_distinct, facts_ok};
use crate::wf_level::EArc;
use crate::wf_pair::built_in;
#[cfg(verus_keep_ghost)]
use crate::wf_plan::{body_of, is_lit};
#[cfg(verus_keep_ghost)]
use crate::wf_rename::*;
#[cfg(verus_keep_ghost)]
use crate::wf_rules::term_of;
use crate::wf_rules::{EPat, ERule};
#[cfg(verus_keep_ghost)]
use crate::wf_run::{inst_closed, world_parts};
use crate::wf_sorts::{ESorts, sorts_of};
use crate::wf_terms::*;
use crate::wf_verdict::entry_of;
#[cfg(verus_keep_ghost)]
use ckc_spec::engine::occurs;
#[cfg(verus_keep_ghost)]
use ckc_spec::model::{apply, builtin, safe_clause};
use ckc_spec::term::Term;
#[cfg(verus_keep_ghost)]
use ckc_spec::term::ground;
use ckc_spec::v1text::DocClause;
#[cfg(verus_keep_ghost)]
use ckc_spec::v1text::{BodyItem, ascii};
use vstd::prelude::*;

verus! {

// The two growth graphs of the static gate (contract wfc D7): identities built from identities,
// numbers computed from numbers.
// --- the identities ---
// The identity values, each entered once: at[node] = 1 + its entry.
pub struct EIds {
    pub ids: Vec<usize>,
    pub at: Vec<usize>,
}

impl EIds {
    pub open spec fn ok(&self, nodes: Seq<ENode>) -> bool {
        &&& facts_ok(nodes, self.ids@)
        &&& at_ok(self.ids@, self.at@)
        &&& self.at@.len() == nodes.len()
    }

    pub fn new(s: &ETerms) -> (x: EIds)
        ensures
            x.ok(s.arena.nodes@),
    {
        let n = s.arena.nodes.len();
        let mut at: Vec<usize> = Vec::with_capacity(n);
        while at.len() < n
            invariant
                at@.len() <= n,
                forall|i: int| 0 <= i < at@.len() ==> #[trigger] at@[i] == 0,
            decreases n - at@.len(),
        {
            at.push(0);
        }
        EIds { ids: Vec::new(), at }
    }

    pub fn entry(&self, node: usize) -> (r: Option<usize>)
        requires
            at_ok(self.ids@, self.at@),
        ensures
            r matches Some(f) ==> f < self.ids@.len() && self.ids@[f as int] == node,
    {
        if node < self.at.len() && self.at[node] > 0 {
            Some(self.at[node] - 1)
        } else {
            None
        }
    }

    // The entry of a node, new or old.
    fn enter(&mut self, s: &ETerms, node: usize) -> (r: Option<usize>)
        requires
            old(self).ok(s.arena.nodes@),
            terms_ok(s),
        ensures
            final(self).ok(s.arena.nodes@),
    {
        if node >= self.at.len() {
            return None;
        }
        if self.at[node] > 0 {
            return Some(self.at[node] - 1);
        }
        proof {
            terms_arena(s);
        }
        if self.ids.len() == usize::MAX || !crate::k2_walk::ground_root(&s.arena, node) {
            return None;
        }
        let f = self.ids.len();
        let ghost (i0, a0) = (self.ids@, self.at@);
        self.ids.push(node);
        self.at.set(node, f + 1);
        proof {
            assert(s.arena@[node as int] == term_of(s.arena.nodes@, node));
            assert forall|x: int| 0 <= x < i0.len() implies i0[x] != node by {
                assert(a0[i0[x] as int] == x + 1);
            }
            assert forall|x: int| 0 <= x < self.ids@.len() implies (#[trigger] self.ids@[x])
                < s.arena.nodes@.len() && ground(term_of(s.arena.nodes@, self.ids@[x])) by {
                if x < i0.len() {
                    assert(self.ids@[x] == i0[x]);
                }
            }
            assert forall|x: int, y: int|
                0 <= x < self.ids@.len() && 0 <= y < self.ids@.len() && #[trigger] self.ids@[x]
                    == #[trigger] self.ids@[y] implies x == y by {
                if x < i0.len() && y < i0.len() {
                    assert(i0[x] == i0[y]);
                }
            }
            assert(at_ok(self.ids@, self.at@)) by {
                assert forall|i: int|
                    0 <= i < self.at@.len() && #[trigger] self.at@[i] > 0 implies self.at@[i]
                    <= self.ids@.len() && self.ids@[self.at@[i] - 1] == i by {
                    if i != node {
                        assert(self.at@[i] == a0[i]);
                        assert(self.ids@[a0[i] - 1] == i0[a0[i] - 1]);
                    }
                }
                assert forall|x: int| 0 <= x < self.ids@.len() implies (#[trigger] self.ids@[x])
                    < self.at@.len() && self.at@[self.ids@[x] as int] == x + 1 by {
                    if x < i0.len() {
                        assert(self.ids@[x] == i0[x]);
                        assert(a0[i0[x] as int] == x + 1);
                    }
                }
            }
        }
        Some(f)
    }
}

// Whether a node is an identity.
fn is_identity(s: &ETerms, v: usize) -> (r: bool)
    requires
        terms_ok(s),
        v < s.arena.nodes@.len(),
    ensures
        r == identity_shape(term_of(s.arena.nodes@, v)),
{
    proof {
        terms_arena(s);
    }
    identity_root(&s.arena, v)
}

fn identity_root(arena: &ETermArena, v: usize) -> (r: bool)
    requires
        root_ok(arena, v),
    ensures
        r == identity_shape(arena.nodes@[v as int].term@),
{
    proof {
        reveal(node_ok);
        assert(node_ok(arena.nodes@, v as int));
        reveal_strlit("$guideline_id");
        reveal_byteslit(b"$guideline_id");
        assert(b"$guideline_id"@ =~= ascii("$guideline_id"@));
    }
    match &arena.nodes[v].kind {
        ENodeKind::Comp { name, child_roots, .. } => child_roots.len() == 5 && name_is(
            name,
            b"$guideline_id",
            Ghost("$guideline_id"@),
        ),
        _ => false,
    }
}

// Argument i of a compound node.
fn arg_node(s: &ETerms, node: usize, i: usize) -> (r: Option<usize>)
    requires
        terms_ok(s),
        node < s.arena.nodes@.len(),
    ensures
        r matches Some(u) ==> {
            &&& u < s.arena.nodes@.len()
            &&& term_of(s.arena.nodes@, node) is Comp
            &&& i < term_of(s.arena.nodes@, node)->Comp_1.len()
            &&& term_of(s.arena.nodes@, node)->Comp_1[i as int] == term_of(s.arena.nodes@, u)
        },
{
    proof {
        terms_arena(s);
        reveal(node_ok);
        assert(node_ok(s.arena.nodes@, node as int));
    }
    match &s.arena.nodes[node].kind {
        ENodeKind::Comp { child_roots, .. } => {
            if i < child_roots.len() {
                let ghost args = term_of(s.arena.nodes@, node)->Comp_1;
                assert(args =~= child_terms(s.arena.nodes@, child_roots@));
                assert(args[i as int] == term_of(s.arena.nodes@, child_roots@[i as int]));
                Some(child_roots[i])
            } else {
                None
            }
        },
        _ => None,
    }
}

// Argument `arg` of a pair's head = an identity whose Deps name a variable v (as 2v + 1); argument
// `at` of the pair's body item `read` binds its value (2v).
pub struct EMake {
    pub arg: usize,
    pub read: usize,
    pub at: usize,
}

pub open spec fn make_names(d: DocClause, k: EMake, a: int, v: nat) -> bool {
    &&& k.arg == a
    &&& k.read < d.body.len()
    &&& d.body[k.read as int] is Pos
    &&& d.body[k.read as int]->Pos_0 is Comp
    &&& k.at < d.body[k.read as int]->Pos_0->Comp_1.len()
    &&& d.body[k.read as int]->Pos_0->Comp_1[k.at as int] == Term::Var((2 * v) as nat)
}

pub open spec fn made(d: DocClause, makes: Seq<EMake>, a: int, t: Term, v: nat) -> bool {
    occurs((2 * v + 1) as nat, t) ==> exists|z: int|
        0 <= z < makes.len() && make_names(d, #[trigger] makes[z], a, v)
}

pub open spec fn makes_ok(d: DocClause, makes: Seq<EMake>) -> bool {
    &&& d.head is Comp
    &&& forall|a: int, v: nat|
        0 <= a < d.head->Comp_1.len() && identity_shape(d.head->Comp_1[a]) ==> #[trigger] made(
            d,
            makes,
            a,
            d.head->Comp_1[a],
            v,
        )
}

proof fn made_more(d: DocClause, a: Seq<EMake>, b: Seq<EMake>)
    requires
        a.is_prefix_of(b),
    ensures
        forall|q: int, t: Term, v: nat| #[trigger] made(d, a, q, t, v) ==> made(d, b, q, t, v),
{
    assert forall|q: int, t: Term, v: nat| #[trigger] made(d, a, q, t, v) implies made(
        d,
        b,
        q,
        t,
        v,
    ) by {
        if occurs((2 * v + 1) as nat, t) {
            let z = choose|z: int| 0 <= z < a.len() && make_names(d, #[trigger] a[z], q, v);
            assert(b[z] == a[z]);
        }
    }
}

// The first positive goal that holds a variable, + the argument that is it.
fn binder_of(arena: &ETermArena, pair: &EClause, key: usize) -> (r: Option<(usize, usize)>)
    requires
        arena_ok(arena),
        clause_valid(arena.nodes@, pair),
    ensures
        r matches Some((q, at)) ==> {
            let d = clause_view(arena.nodes@, pair);
            &&& q < d.body.len()
            &&& d.body[q as int] is Pos
            &&& d.body[q as int]->Pos_0 is Comp
            &&& at < d.body[q as int]->Pos_0->Comp_1.len()
            &&& d.body[q as int]->Pos_0->Comp_1[at as int] == Term::Var(key as nat)
        },
{
    let ghost nodes = arena.nodes@;
    let mut q = 0usize;
    while q < pair.body.len()
        invariant
            arena_ok(arena),
            nodes == arena.nodes@,
            clause_valid(nodes, pair),
        decreases pair.body@.len() - q,
    {
        assert(body_item_valid(nodes, &pair.body@[q as int]));
        if let EBodyItem::Pos { root } = &pair.body[q] {
            proof {
                reveal(node_ok);
                assert(node_ok(nodes, *root as int));
                assert(clause_view(nodes, pair).body[q as int] == body_item_view(
                    nodes,
                    &pair.body@[q as int],
                ));
            }
            if let ENodeKind::Comp { child_roots, .. } = &arena.nodes[*root].kind {
                let ghost args = nodes[*root as int].term@->Comp_1;
                assert(args =~= child_terms(nodes, child_roots@));
                let mut at = 0usize;
                while at < child_roots.len()
                    invariant
                        arena_ok(arena),
                        nodes == arena.nodes@,
                        clause_valid(nodes, pair),
                        child_roots_valid(nodes, child_roots@),
                        args == child_terms(nodes, child_roots@),
                        q < pair.body@.len(),
                        nodes[*root as int].term@ is Comp,
                        nodes[*root as int].term@->Comp_1 == args,
                        clause_view(nodes, pair).body[q as int] == BodyItem::Pos(
                            nodes[*root as int].term@,
                        ),
                    decreases child_roots@.len() - at,
                {
                    let kid = child_roots[at];
                    proof {
                        assert(node_ok(nodes, kid as int));
                        assert(args[at as int] == nodes[kid as int].term@);
                    }
                    if let ENodeKind::Var { key: k, .. } = &arena.nodes[kid].kind {
                        if *k == key {
                            return Some((q, at));
                        }
                    }
                    at += 1;
                }
            }
        }
        q += 1;
    }
    None
}

// Its make entered, or still ahead in the rest of the Deps list.
spec fn owed(d: DocClause, makes: Seq<EMake>, a: int, t: Term, rest: Term, v: nat) -> bool {
    made(d, makes, a, t, v) || occurs((2 * v + 1) as nat, rest)
}

// The makes of one identity: its Deps list walked, the rest ground.
fn makes_in(
    arena: &ETermArena,
    pair: &EClause,
    a: usize,
    root: usize,
    makes: &mut Vec<EMake>,
) -> (ok: bool)
    requires
        arena_ok(arena),
        clause_valid(arena.nodes@, pair),
        root < arena.nodes@.len(),
        identity_shape(arena.nodes@[root as int].term@),
    ensures
        old(makes)@.is_prefix_of(final(makes)@),
        ok ==> forall|v: nat| #[trigger]
            made(
                clause_view(arena.nodes@, pair),
                final(makes)@,
                a as int,
                arena.nodes@[root as int].term@,
                v,
            ),
{
    let ghost nodes = arena.nodes@;
    let ghost d = clause_view(nodes, pair);
    let ghost t = nodes[root as int].term@;
    let ghost m0 = makes@;
    proof {
        crate::wf_join::prefix_refl(m0);
        reveal(node_ok);
        assert(node_ok(nodes, root as int));
    }
    let kids = match &arena.nodes[root].kind {
        ENodeKind::Comp { child_roots, .. } => child_roots,
        _ => {
            return false;
        },
    };
    let ghost args = child_terms(nodes, kids@);
    assert(t->Comp_1 =~= args);
    let mut z = 0usize;
    while z < 4
        invariant
            arena_ok(arena),
            nodes == arena.nodes@,
            child_roots_valid(nodes, kids@),
            kids@.len() == 5,
            args == child_terms(nodes, kids@),
            z <= 4,
            forall|y: int| 0 <= y < z ==> ground(#[trigger] args[y]),
        decreases 4 - z,
    {
        if !crate::k2_walk::ground_root(arena, kids[z]) {
            return false;
        }
        assert(args[z as int] == nodes[kids@[z as int] as int].term@);
        z += 1;
    }
    let mut left = kids[4];
    assert(args[4] == nodes[left as int].term@);
    proof {
        assert forall|v: nat| #[trigger]
            owed(d, makes@, a as int, t, nodes[left as int].term@, v) by {
            let y = (2 * v + 1) as nat;
            if occurs(y, t) {
                occurs_all_any(y, args);
                let k = choose|k: int| 0 <= k < args.len() && #[trigger] occurs(y, args[k]);
                if k < 4 {
                    ground_free(args[k], y);
                }
            }
        }
    }
    let mut more = true;
    while more
        invariant
            arena_ok(arena),
            nodes == arena.nodes@,
            clause_valid(nodes, pair),
            d == clause_view(nodes, pair),
            t == nodes[root as int].term@,
            left < nodes.len(),
            m0 == old(makes)@,
            m0.is_prefix_of(makes@),
            forall|v: nat| #[trigger] owed(d, makes@, a as int, t, nodes[left as int].term@, v),
            !more ==> nodes[left as int].term@ == Term::Nil,
        decreases left, more as int,
    {
        let ghost rest = nodes[left as int].term@;
        proof {
            reveal(node_ok);
            assert(node_ok(nodes, left as int));
        }
        match &arena.nodes[left].kind {
            ENodeKind::Nil => {
                more = false;
            },
            ENodeKind::Comp { child_roots, .. } => {
                if child_roots.len() != 2 {
                    return false;
                }
                let (x, next) = (child_roots[0], child_roots[1]);
                let ghost cells = child_terms(nodes, child_roots@);
                let ghost m1 = makes@;
                proof {
                    assert(rest->Comp_1 =~= cells);
                    assert(cells[0] == nodes[x as int].term@);
                    assert(cells[1] == nodes[next as int].term@);
                    assert(node_ok(nodes, x as int));
                }
                if let ENodeKind::Var { key, .. } = &arena.nodes[x].kind {
                    let key = *key;
                    if key > 2 * (key / 2) {
                        match binder_of(arena, pair, key - 1) {
                            Some((read, at)) => {
                                makes.push(EMake { arg: a, read, at });
                            },
                            None => {
                                return false;
                            },
                        }
                    }
                } else if !crate::k2_walk::ground_root(arena, x) {
                    return false;
                }
                proof {
                    let m2 = makes@;
                    assert(m1.is_prefix_of(m2));
                    crate::wf_join::prefix_trans(m0, m1, m2);
                    made_more(d, m1, m2);
                    assert forall|v: nat| #[trigger]
                        owed(d, m2, a as int, t, nodes[next as int].term@, v) by {
                        let y = (2 * v + 1) as nat;
                        assert(owed(d, m1, a as int, t, rest, v));
                        if !made(d, m1, a as int, t, v) {
                            occurs_all_any(y, cells);
                            let k = choose|k: int|
                                0 <= k < cells.len() && #[trigger] occurs(y, cells[k]);
                            if k == 0 {
                                if let Term::Var(key) = cells[0] {
                                    assert(key == y);
                                    assert(make_names(d, m2[m1.len() as int], a as int, v));
                                } else {
                                    ground_free(cells[0], y);
                                }
                            }
                        }
                    }
                }
                left = next;
            },
            _ => {
                return false;
            },
        }
    }
    proof {
        assert forall|v: nat| #[trigger] made(d, makes@, a as int, t, v) by {
            assert(owed(d, makes@, a as int, t, nodes[left as int].term@, v));
        }
    }
    true
}

// The identities the head of a pair builds.
fn makes_of(arena: &ETermArena, pair: &EClause) -> (r: Option<Vec<EMake>>)
    requires
        arena_ok(arena),
        clause_valid(arena.nodes@, pair),
    ensures
        r matches Some(v) ==> makes_ok(clause_view(arena.nodes@, pair), v@),
{
    let ghost nodes = arena.nodes@;
    let ghost d = clause_view(nodes, pair);
    proof {
        reveal(node_ok);
        assert(node_ok(nodes, pair.head as int));
    }
    let mut makes: Vec<EMake> = Vec::new();
    match &arena.nodes[pair.head].kind {
        ENodeKind::Comp { child_roots, .. } => {
            let ghost args = child_terms(nodes, child_roots@);
            assert(d.head->Comp_1 =~= args);
            let mut a = 0usize;
            while a < child_roots.len()
                invariant
                    arena_ok(arena),
                    nodes == arena.nodes@,
                    clause_valid(nodes, pair),
                    d == clause_view(nodes, pair),
                    child_roots_valid(nodes, child_roots@),
                    args == child_terms(nodes, child_roots@),
                    a <= child_roots@.len(),
                    forall|b: int, v: nat|
                        0 <= b < a && identity_shape(args[b]) ==> #[trigger] made(
                            d,
                            makes@,
                            b,
                            args[b],
                            v,
                        ),
                decreases child_roots@.len() - a,
            {
                let root = child_roots[a];
                let ghost m1 = makes@;
                proof {
                    crate::wf_join::prefix_refl(m1);
                    assert(args[a as int] == nodes[root as int].term@);
                }
                if identity_root(arena, root) {
                    if !makes_in(arena, pair, a, root, &mut makes) {
                        return None;
                    }
                }
                proof {
                    made_more(d, m1, makes@);
                    assert forall|b: int, v: nat|
                        0 <= b <= a && identity_shape(args[b]) implies #[trigger] made(
                        d,
                        makes@,
                        b,
                        args[b],
                        v,
                    ) by {
                        if b < a {
                            assert(made(d, m1, b, args[b], v));
                        }
                    }
                }
                a += 1;
            }
            Some(makes)
        },
        _ => None,
    }
}

// --- the numbers ---
// What a clause can grow: numbers, once its head carries a number variable (`computes` = its body
// computes one; `reads` = the positions in its pair's body of the reads that carry one), + identities.
pub struct EGrown {
    pub computes: bool,
    pub reads: Vec<usize>,
    pub makes: Vec<EMake>,
}

pub open spec fn read_counted(c: DocClause, reads: Seq<usize>, l: Term) -> bool {
    exists|z: int|
        0 <= z < reads.len() && (#[trigger] reads[z]) < pair_body(c.body).len() && pair_body(
            c.body,
        )[reads[z] as int] == BodyItem::Pos(pair_lit(l))
}

pub open spec fn count_ok(c: DocClause, x: &EGrown) -> bool {
    &&& computes(c) ==> x.computes
    &&& forall|j: int|
        0 <= j < c.body.len() && (#[trigger] c.body[j]) is Pos && !builtin(c.body[j]->Pos_0)
            && counts(c.body[j]->Pos_0) ==> read_counted(c, x.reads@, c.body[j]->Pos_0)
}

pub open spec fn grown_ok(c: DocClause, x: &EGrown) -> bool {
    &&& counts(c.head) ==> count_ok(c, x)
    &&& makes_ok(pair_clause(c), x.makes@)
}

pub fn lit_counts(t: &ESorts, arena: &ETermArena, root: usize) -> (r: bool)
    requires
        t.ok(),
        root_ok(arena, root),
    ensures
        r == counts(arena.nodes@[root as int].term@),
{
    proof {
        reveal(node_ok);
        assert(node_ok(arena.nodes@, root as int));
    }
    match &arena.nodes[root].kind {
        ENodeKind::Comp { name, child_roots, .. } => {
            let ghost l = arena.nodes@[root as int].term@;
            let ghost args = child_terms(arena.nodes@, child_roots@);
            assert(l == Term::Comp(name@, args));
            let i = t.slot(name, child_roots.len());
            let sorts = sorts_of(i);
            let mut k = 0usize;
            while k < child_roots.len()
                invariant
                    arena_ok(arena),
                    child_roots_valid(arena.nodes@, child_roots@),
                    args == child_terms(arena.nodes@, child_roots@),
                    l == arena.nodes@[root as int].term@,
                    l == Term::Comp(name@, args),
                    sorts@ == letters(i as int),
                    i == slot_from(name@, args.len(), 0),
                    k <= child_roots@.len(),
                    forall|q: int|
                        0 <= q < k ==> !(is_num(letter(name@, args.len(), q)) && (
                        #[trigger] args[q]) is Var),
                decreases child_roots@.len() - k,
            {
                let num = k < sorts.len() && sorts[k] == 78;
                assert(num == is_num(letter(name@, args.len(), k as int)));
                if num {
                    let kid = child_roots[k];
                    assert(args[k as int] == arena.nodes@[kid as int].term@);
                    assert(node_ok(arena.nodes@, kid as int));
                    if let ENodeKind::Var { .. } = &arena.nodes[kid].kind {
                        assert(is_num(letter(name@, args.len(), k as int))
                            && args[k as int] is Var);
                        return true;
                    }
                }
                k += 1;
            }
            false
        },
        _ => false,
    }
}

fn arith_root(arena: &ETermArena, root: usize) -> (r: bool)
    requires
        root_ok(arena, root),
    ensures
        r == arith_item(BodyItem::Pos(arena.nodes@[root as int].term@)),
{
    proof {
        reveal(node_ok);
        assert(node_ok(arena.nodes@, root as int));
    }
    match &arena.nodes[root].kind {
        ENodeKind::Comp { name, child_roots, .. } => crate::compare_impl::is_arith_exec(
            name,
            child_roots.len(),
        ),
        _ => false,
    }
}

// Whether a negation keeps a goal in the pair.
pub fn some_plain(arena: &ETermArena, roots: &Vec<usize>) -> (r: bool)
    requires
        arena_ok(arena),
        roots_valid(arena.nodes@, roots@),
    ensures
        r == (pair_goals(root_terms(arena.nodes@, roots@)).len() > 0),
{
    let ghost gs = root_terms(arena.nodes@, roots@);
    let mut k = 0usize;
    while k < roots.len()
        invariant
            arena_ok(arena),
            roots_valid(arena.nodes@, roots@),
            gs == root_terms(arena.nodes@, roots@),
            k <= roots@.len(),
            pair_goals(gs.take(k as int)).len() == 0,
        decreases roots@.len() - k,
    {
        proof {
            assert(gs[k as int] == arena.nodes@[roots@[k as int] as int].term@);
            assert(gs.take(k + 1).drop_last() =~= gs.take(k as int));
            assert(gs.take(k + 1).last() == gs[k as int]);
        }
        if !built_in(arena, roots[k]) {
            proof {
                goals_stay(gs, k + 1);
            }
            return true;
        }
        k += 1;
    }
    assert(gs.take(k as int) =~= gs);
    false
}

proof fn goals_stay(gs: Seq<Term>, k: int)
    requires
        0 <= k <= gs.len(),
    ensures
        pair_goals(gs.take(k)).len() <= pair_goals(gs).len(),
    decreases gs.len() - k,
{
    if k < gs.len() {
        assert(gs.take(k + 1).drop_last() =~= gs.take(k));
        goals_stay(gs, k + 1);
    } else {
        assert(gs.take(k) =~= gs);
    }
}

pub proof fn pair_prefix(items: Seq<BodyItem>, j: int)
    requires
        0 <= j <= items.len(),
    ensures
        pair_body(items.take(j)).is_prefix_of(pair_body(items)),
    decreases items.len() - j,
{
    if j < items.len() {
        let (a, b) = (pair_body(items.take(j)), pair_body(items.take(j + 1)));
        assert(items.take(j + 1).drop_last() =~= items.take(j));
        assert(b == a + pair_item(items[j]));
        assert(b.take(a.len() as int) =~= a);
        pair_prefix(items, j + 1);
        crate::wf_join::prefix_trans(a, b, pair_body(items));
    } else {
        assert(items.take(j) =~= items);
        crate::wf_join::prefix_refl(pair_body(items));
    }
}

fn count_of(t: &ESorts, arena: &ETermArena, clause: &EClause, makes: Vec<EMake>) -> (x: EGrown)
    requires
        t.ok(),
        arena_ok(arena),
        clause_valid(arena.nodes@, clause),
    ensures
        x.makes@ == makes@,
        counts(clause_view(arena.nodes@, clause).head) ==> count_ok(
            clause_view(arena.nodes@, clause),
            &x,
        ),
{
    if !lit_counts(t, arena, clause.head) {
        return EGrown { computes: false, reads: Vec::new(), makes };
    }
    let ghost c = clause_view(arena.nodes@, clause);
    let ghost all = pair_body(c.body);
    let mut computing = false;
    let mut reads: Vec<usize> = Vec::new();
    let mut at = 0usize;
    let mut j = 0usize;
    proof {
        assert(pair_body(c.body.take(0)).len() == 0);
    }
    while j < clause.body.len()
        invariant
            t.ok(),
            arena_ok(arena),
            clause_valid(arena.nodes@, clause),
            c == clause_view(arena.nodes@, clause),
            all == pair_body(c.body),
            j <= clause.body@.len(),
            at == pair_body(c.body.take(j as int)).len(),
            at <= j,
            forall|q: int| 0 <= q < j && #[trigger] arith_item(c.body[q]) ==> computing,
            forall|q: int|
                0 <= q < j && (#[trigger] c.body[q]) is Pos && !builtin(c.body[q]->Pos_0) && counts(
                    c.body[q]->Pos_0,
                ) ==> read_counted(c, reads@, c.body[q]->Pos_0),
        decreases clause.body@.len() - j,
    {
        let ghost (a0, r0) = (at as int, reads@);
        proof {
            assert(body_item_valid(arena.nodes@, &clause.body@[j as int]));
            assert(c.body[j as int] == body_item_view(arena.nodes@, &clause.body@[j as int]));
            assert(c.body.take(j + 1).drop_last() =~= c.body.take(j as int));
            assert(c.body.take(j + 1).last() == c.body[j as int]);
            pair_prefix(c.body, j + 1);
        }
        match &clause.body[j] {
            EBodyItem::Pos { root } => {
                let ghost l = arena.nodes@[*root as int].term@;
                if built_in(arena, *root) {
                    if arith_root(arena, *root) {
                        computing = true;
                    }
                } else {
                    if lit_counts(t, arena, *root) {
                        reads.push(at);
                    }
                    proof {
                        let b = pair_body(c.body.take(j + 1));
                        assert(b[a0] == BodyItem::Pos(pair_lit(l)));
                        assert(all[a0] == b[a0]);
                        if counts(l) {
                            assert(reads@[r0.len() as int] == a0);
                            assert(read_counted(c, reads@, l));
                        }
                    }
                    at += 1;
                }
            },
            EBodyItem::Naf { roots } => {
                if some_plain(arena, roots) {
                    at += 1;
                }
            },
        }
        proof {
            assert forall|q: int|
                0 <= q <= j && (#[trigger] c.body[q]) is Pos && !builtin(c.body[q]->Pos_0)
                    && counts(c.body[q]->Pos_0) implies read_counted(
                c,
                reads@,
                c.body[q]->Pos_0,
            ) by {
                if q < j {
                    let l = c.body[q]->Pos_0;
                    let z = choose|z: int|
                        0 <= z < r0.len() && (#[trigger] r0[z]) < pair_body(c.body).len()
                            && pair_body(c.body)[r0[z] as int] == BodyItem::Pos(pair_lit(l));
                    assert(reads@[z] == r0[z]);
                }
            }
        }
        j += 1;
    }
    EGrown { computes: computing, reads, makes }
}

pub fn grown_of(t: &ESorts, arena: &ETermArena, clause: &EClause, pair: &EClause) -> (r: Option<
    EGrown,
>)
    requires
        t.ok(),
        arena_ok(arena),
        clause_valid(arena.nodes@, clause),
        clause_valid(arena.nodes@, pair),
        clause_view(arena.nodes@, pair) == pair_clause(clause_view(arena.nodes@, clause)),
    ensures
        r matches Some(x) ==> grown_ok(clause_view(arena.nodes@, clause), &x),
{
    match makes_of(arena, pair) {
        Some(makes) => Some(count_of(t, arena, clause, makes)),
        None => None,
    }
}

// Argument `arg` of the fact h, an identity, ranks above argument `at` of the fact a.
pub open spec fn value_below(w: Grow, a: Term, at: int, h: Term, arg: int) -> bool {
    &&& a is Comp
    &&& h is Comp
    &&& at < a->Comp_1.len()
    &&& arg < h->Comp_1.len()
    &&& dep(w, a->Comp_1[at]) < (w.o)(h->Comp_1[arg])
}

pub open spec fn make_falls(w: Grow, c: DocClause, k: EMake, m: Map<nat, Term>) -> bool {
    &&& k.read < c.body.len()
    &&& c.body[k.read as int] is Pos
    &&& value_below(
        w,
        apply(c.body[k.read as int]->Pos_0, m),
        k.at as int,
        apply(c.head, m),
        k.arg as int,
    )
}

// What a clause owes over e: its head stands over each read it counts, strictly once it computes,
// + each identity its head builds over every value it is built from.
pub open spec fn grows_at(e: ISet<Term>, w: Grow, c: DocClause, x: &EGrown) -> bool {
    forall|m: Map<nat, Term>| #[trigger]
        reads_in(e, c.body, m) ==> {
            &&& x.computes ==> (w.k)(apply(c.head, m)) >= 1
            &&& forall|z: int| 0 <= z < x.reads@.len() ==> read_climbs(w.k, c, x, z, m)
            &&& forall|z: int|
                0 <= z < x.makes@.len() ==> make_falls(w, c, #[trigger] x.makes@[z], m)
        }
}

pub open spec fn read_climbs(
    k: spec_fn(Term) -> nat,
    c: DocClause,
    x: &EGrown,
    z: int,
    m: Map<nat, Term>,
) -> bool {
    let q = x.reads@[z] as int;
    &&& q < c.body.len()
    &&& c.body[q] is Pos
    &&& k(apply(c.body[q]->Pos_0, m)) <= k(apply(c.head, m))
    &&& x.computes ==> k(apply(c.body[q]->Pos_0, m)) < k(apply(c.head, m))
}

pub proof fn grows_renamed(
    e: ISet<Term>,
    w: Grow,
    c: DocClause,
    x: &EGrown,
    s: Map<nat, Term>,
    n: nat,
)
    requires
        all_ground(e),
        renames(s, n),
        clause_below(c, n),
        safe_clause(c),
        grows_at(e, w, rename_clause(c, s), x),
    ensures
        grows_at(e, w, c, x),
{
    let d = rename_clause(c, s);
    let k = w.k;
    assert forall|m: Map<nat, Term>| #[trigger] reads_in(e, c.body, m) implies {
        &&& x.computes ==> k(apply(c.head, m)) >= 1
        &&& forall|z: int| 0 <= z < x.reads@.len() ==> read_climbs(k, c, x, z, m)
        &&& forall|z: int| 0 <= z < x.makes@.len() ==> make_falls(w, c, #[trigger] x.makes@[z], m)
    } by {
        let b = push(s, n, m);
        carried(e, c, s, n, m);
        assert(reads_in(e, d.body, b));
        assert forall|z: int| 0 <= z < x.reads@.len() implies read_climbs(k, c, x, z, m) by {
            assert(read_climbs(k, d, x, z, b));
            let q = x.reads@[z] as int;
            assert(d.body[q] is Pos);
            assert(c.body[q] is Pos);
        }
        assert forall|z: int| 0 <= z < x.makes@.len() implies make_falls(
            w,
            c,
            #[trigger] x.makes@[z],
            m,
        ) by {
            assert(make_falls(w, d, x.makes@[z], b));
            let q = x.makes@[z].read as int;
            assert(d.body[q] is Pos);
            assert(c.body[q] is Pos);
        }
    }
}

// The pair's debts are the clause's.
pub proof fn grows_done(e: ISet<Term>, w: Grow, c: DocClause, x: &EGrown)
    requires
        grown_ok(c, x),
        grows_at(e, w, pair_clause(c), x),
    ensures
        clause_climbs(e, w, c),
        clause_builds(e, w, c),
{
    let d = pair_clause(c);
    assert forall|m: Map<nat, Term>| #[trigger] reads_in(e, d.body, m) implies climbs(w, c, m) by {
        let h = (w.k)(apply(pair_lit(c.head), m));
        if counts(c.head) {
            assert forall|j: int|
                0 <= j < c.body.len() && (#[trigger] c.body[j]) is Pos && !builtin(c.body[j]->Pos_0)
                    && counts(c.body[j]->Pos_0) implies (w.k)(apply(pair_lit(c.body[j]->Pos_0), m))
                <= h && (computes(c) ==> (w.k)(apply(pair_lit(c.body[j]->Pos_0), m)) < h) by {
                let l = c.body[j]->Pos_0;
                assert(read_counted(c, x.reads@, l));
                let z = choose|z: int|
                    0 <= z < x.reads@.len() && (#[trigger] x.reads@[z]) < pair_body(c.body).len()
                        && pair_body(c.body)[x.reads@[z] as int] == BodyItem::Pos(pair_lit(l));
                assert(read_climbs(w.k, d, x, z, m));
            }
        }
    }
    assert forall|m: Map<nat, Term>| #[trigger] reads_in(e, d.body, m) implies builds(
        w,
        d.head,
        m,
    ) by {
        let hs = d.head->Comp_1;
        assert forall|a: int, v: nat|
            0 <= a < hs.len() && identity_shape(hs[a]) implies #[trigger] dep_below(
            w,
            hs[a],
            v,
            m,
        ) by {
            assert(made(d, x.makes@, a, hs[a], v));
            if occurs((2 * v + 1) as nat, hs[a]) {
                let z = choose|z: int|
                    0 <= z < x.makes@.len() && make_names(d, #[trigger] x.makes@[z], a, v);
                let k = x.makes@[z];
                assert(make_falls(w, d, k, m));
                let l = d.body[k.read as int]->Pos_0;
                apply_all_index(l->Comp_1, m);
                apply_all_index(hs, m);
                assert(apply(l, m)->Comp_1[k.at as int] == apply(l->Comp_1[k.at as int], m));
                assert(apply(d.head, m)->Comp_1[a] == apply(hs[a], m));
            }
        }
    }
}

// --- one run ---
pub open spec fn read_over(r: ERule, inst: EInst, ks: &EState, x: &EGrown, z: int, f: int) -> bool {
    x.reads@[z] < r.body@.len() && exists|p: int|
        0 <= p < r.pos@.len() && p < inst.from@.len() && is_lit(
            r.body@[x.reads@[z] as int],
            (#[trigger] r.pos@[p]).root,
        ) && ks.level(inst.from@[p] as int) <= ks.level(f) && (x.computes ==> ks.level(
            inst.from@[p] as int,
        ) < ks.level(f))
}

pub open spec fn head_counted(
    facts: Seq<usize>,
    r: ERule,
    inst: EInst,
    ks: &EState,
    x: &EGrown,
    h: int,
) -> bool {
    forall|f: int|
        0 <= f < facts.len() && #[trigger] facts[f] == inst.heads@[h] ==> {
            &&& x.computes ==> ks.level(f) >= 1
            &&& forall|z: int|
                0 <= z < x.reads@.len() ==> #[trigger] read_over(r, inst, ks, x, z, f)
        }
}

// The make k of head h, read off the instance.
pub open spec fn make_over(
    nodes: Seq<ENode>,
    facts: Seq<usize>,
    r: ERule,
    inst: EInst,
    w: Grow,
    k: EMake,
    h: int,
) -> bool {
    k.read < r.body@.len() && exists|p: int|
        0 <= p < r.pos@.len() && p < inst.from@.len() && is_lit(
            r.body@[k.read as int],
            (#[trigger] r.pos@[p]).root,
        ) && value_below(
            w,
            term_of(nodes, facts[inst.from@[p] as int]),
            k.at as int,
            term_of(nodes, inst.heads@[h]),
            k.arg as int,
        )
}

pub open spec fn inst_grown(
    nodes: Seq<ENode>,
    rules: Seq<ERule>,
    facts: Seq<usize>,
    inst: EInst,
    ks: &EState,
    w: Grow,
    grown: Seq<EGrown>,
    h: int,
) -> bool {
    let r = rules[inst.rule as int];
    let c = r.clauses@[h] as int;
    &&& c < grown.len()
    &&& head_counted(facts, r, inst, ks, &grown[c], h)
    &&& forall|z: int|
        0 <= z < grown[c].makes@.len() ==> make_over(
            nodes,
            facts,
            r,
            inst,
            w,
            #[trigger] grown[c].makes@[z],
            h,
        )
}

pub open spec fn insts_grown(
    nodes: Seq<ENode>,
    rules: Seq<ERule>,
    facts: Seq<usize>,
    insts: Seq<EInst>,
    ks: &EState,
    w: Grow,
    grown: Seq<EGrown>,
) -> bool {
    forall|i: int, h: int|
        0 <= i < insts.len() && 0 <= h < insts[i].heads@.len() ==> #[trigger] inst_grown(
            nodes,
            rules,
            facts,
            insts[i],
            ks,
            w,
            grown,
            h,
        )
}

// The join position that runs a body item's literal.
fn pos_of(r: &ERule, q: usize) -> (p: Option<usize>)
    ensures
        p matches Some(p) ==> p < r.pos@.len() && q < r.body@.len() && is_lit(
            r.body@[q as int],
            r.pos@[p as int].root,
        ),
{
    if q >= r.body.len() {
        return None;
    }
    let root = match &r.body[q] {
        EBodyItem::Pos { root } => *root,
        _ => {
            return None;
        },
    };
    let mut p = 0usize;
    while p < r.pos.len()
        invariant
            q < r.body@.len(),
            is_lit(r.body@[q as int], root),
        decreases r.pos@.len() - p,
    {
        if r.pos[p].root == root {
            return Some(p);
        }
        p += 1;
    }
    None
}

fn head_counts(j: &EJoin, r: &ERule, inst: &EInst, ks: &EState, x: &EGrown, h: usize) -> (ok: bool)
    requires
        at_ok(j.facts@, j.at@),
        facts_distinct(j.facts@),
        ks.covers(j.facts@.len() as int),
        h < inst.heads@.len(),
    ensures
        ok ==> head_counted(j.facts@, *r, *inst, ks, x, h as int),
{
    if !x.computes && x.reads.len() == 0 {
        return true;
    }
    let f = match entry_of(j, inst.heads[h]) {
        Some(f) => f,
        None => {
            return false;
        },
    };
    let top = ks.rank(f);
    if x.computes && top == 0 {
        return false;
    }
    let mut z = 0usize;
    while z < x.reads.len()
        invariant
            ks.covers(j.facts@.len() as int),
            top == ks.level(f as int),
            z <= x.reads@.len(),
            forall|y: int| 0 <= y < z ==> #[trigger] read_over(*r, *inst, ks, x, y, f as int),
        decreases x.reads@.len() - z,
    {
        let p = match pos_of(r, x.reads[z]) {
            Some(p) => p,
            None => {
                return false;
            },
        };
        if p >= inst.from.len() || inst.from[p] >= j.facts.len() {
            return false;
        }
        let v = ks.rank(inst.from[p]);
        if v > top || x.computes && v == top {
            return false;
        }
        assert(is_lit(r.body@[x.reads@[z as int] as int], r.pos@[p as int].root));
        assert(read_over(*r, *inst, ks, x, z as int, f as int));
        z += 1;
    }
    assert forall|e: int|
        0 <= e < j.facts@.len() && #[trigger] j.facts@[e] == inst.heads@[h as int] implies e
        == f by {
        assert(j.facts@[e] == j.facts@[f as int]);
    }
    true
}

// The two sides of a make in one instance: the node its head's identity is, the node of the value.
fn sides_of(s: &ETerms, j: &EJoin, r: &ERule, inst: &EInst, k: &EMake, h: usize) -> (o: Option<
    (usize, usize),
>)
    requires
        terms_ok(s),
        facts_ok(s.arena.nodes@, j.facts@),
        h < inst.heads@.len(),
    ensures
        o matches Some((v, u)) ==> {
            let nodes = s.arena.nodes@;
            let hd = term_of(nodes, inst.heads@[h as int]);
            &&& v < nodes.len()
            &&& u < nodes.len()
            &&& hd is Comp
            &&& k.arg < hd->Comp_1.len()
            &&& hd->Comp_1[k.arg as int] == term_of(nodes, v)
            &&& k.read < r.body@.len()
            &&& exists|p: int|
                0 <= p < r.pos@.len() && p < inst.from@.len() && is_lit(
                    r.body@[k.read as int],
                    (#[trigger] r.pos@[p]).root,
                ) && {
                    let a = term_of(nodes, j.facts@[inst.from@[p] as int]);
                    a is Comp && k.at < a->Comp_1.len() && a->Comp_1[k.at as int] == term_of(
                        nodes,
                        u,
                    )
                }
        },
{
    let p = match pos_of(r, k.read) {
        Some(p) => p,
        None => {
            return None;
        },
    };
    if p >= inst.from.len() || inst.from[p] >= j.facts.len() || inst.heads[h]
        >= s.arena.nodes.len() {
        return None;
    }
    let a = j.facts[inst.from[p]];
    match (arg_node(s, inst.heads[h], k.arg), arg_node(s, a, k.at)) {
        (Some(v), Some(u)) => {
            assert(is_lit(r.body@[k.read as int], r.pos@[p as int].root));
            Some((v, u))
        },
        _ => None,
    }
}

fn makes_stand(
    s: &ETerms,
    j: &EJoin,
    r: &ERule,
    inst: &EInst,
    ids: &EIds,
    os: &EState,
    x: &EGrown,
    h: usize,
    Ghost(w): Ghost<Grow>,
) -> (ok: bool)
    requires
        terms_ok(s),
        facts_ok(s.arena.nodes@, j.facts@),
        ids.ok(s.arena.nodes@),
        os.covers(ids.ids@.len() as int),
        w.o == settled_of(s.arena.nodes@, ids.ids@, os).r,
        h < inst.heads@.len(),
    ensures
        ok ==> forall|z: int|
            0 <= z < x.makes@.len() ==> make_over(
                s.arena.nodes@,
                j.facts@,
                *r,
                *inst,
                w,
                #[trigger] x.makes@[z],
                h as int,
            ),
{
    let ghost nodes = s.arena.nodes@;
    let mut z = 0usize;
    while z < x.makes.len()
        invariant
            terms_ok(s),
            nodes == s.arena.nodes@,
            facts_ok(nodes, j.facts@),
            ids.ok(nodes),
            os.covers(ids.ids@.len() as int),
            w.o == settled_of(nodes, ids.ids@, os).r,
            h < inst.heads@.len(),
            z <= x.makes@.len(),
            forall|y: int|
                0 <= y < z ==> make_over(
                    nodes,
                    j.facts@,
                    *r,
                    *inst,
                    w,
                    #[trigger] x.makes@[y],
                    h as int,
                ),
        decreases x.makes@.len() - z,
    {
        let k = &x.makes[z];
        let (v, u) = match sides_of(s, j, r, inst, k, h) {
            Some(x) => x,
            None => {
                return false;
            },
        };
        let top = match ids.entry(v) {
            Some(f) => {
                proof {
                    at_entry(s, ids.ids@, os, f as int);
                }
                os.rank(f)
            },
            None => {
                return false;
            },
        };
        let low = if is_identity(s, u) {
            match ids.entry(u) {
                Some(f) => {
                    proof {
                        at_entry(s, ids.ids@, os, f as int);
                    }
                    os.rank(f)
                },
                None => {
                    return false;
                },
            }
        } else {
            0
        };
        if low >= top {
            return false;
        }
        proof {
            let hd = term_of(nodes, inst.heads@[h as int]);
            assert((w.o)(hd->Comp_1[k.arg as int]) == top);
            assert(dep(w, term_of(nodes, u)) == low);
            assert(make_over(nodes, j.facts@, *r, *inst, w, x.makes@[z as int], h as int));
        }
        z += 1;
    }
    true
}

pub fn grown_hold(
    s: &ETerms,
    j: &EJoin,
    rules: &Vec<ERule>,
    insts: &Vec<EInst>,
    ks: &EState,
    ids: &EIds,
    os: &EState,
    grown: &Vec<EGrown>,
    Ghost(w): Ghost<Grow>,
) -> (ok: bool)
    requires
        terms_ok(s),
        facts_ok(s.arena.nodes@, j.facts@),
        at_ok(j.facts@, j.at@),
        facts_distinct(j.facts@),
        ks.covers(j.facts@.len() as int),
        ids.ok(s.arena.nodes@),
        os.covers(ids.ids@.len() as int),
        w.o == settled_of(s.arena.nodes@, ids.ids@, os).r,
    ensures
        ok ==> insts_grown(s.arena.nodes@, rules@, j.facts@, insts@, ks, w, grown@),
{
    let ghost nodes = s.arena.nodes@;
    let mut i = 0usize;
    while i < insts.len()
        invariant
            terms_ok(s),
            nodes == s.arena.nodes@,
            facts_ok(nodes, j.facts@),
            at_ok(j.facts@, j.at@),
            facts_distinct(j.facts@),
            ks.covers(j.facts@.len() as int),
            ids.ok(nodes),
            os.covers(ids.ids@.len() as int),
            w.o == settled_of(nodes, ids.ids@, os).r,
            i <= insts@.len(),
            insts_grown(nodes, rules@, j.facts@, insts@.take(i as int), ks, w, grown@),
        decreases insts@.len() - i,
    {
        let inst = &insts[i];
        if inst.rule >= rules.len() {
            return false;
        }
        let r = &rules[inst.rule];
        let mut h = 0usize;
        while h < inst.heads.len()
            invariant
                terms_ok(s),
                nodes == s.arena.nodes@,
                facts_ok(nodes, j.facts@),
                at_ok(j.facts@, j.at@),
                facts_distinct(j.facts@),
                ks.covers(j.facts@.len() as int),
                ids.ok(nodes),
                os.covers(ids.ids@.len() as int),
                w.o == settled_of(nodes, ids.ids@, os).r,
                inst.rule < rules@.len(),
                *r == rules@[inst.rule as int],
                h <= inst.heads@.len(),
                forall|x: int|
                    0 <= x < h ==> #[trigger] inst_grown(
                        nodes,
                        rules@,
                        j.facts@,
                        *inst,
                        ks,
                        w,
                        grown@,
                        x,
                    ),
            decreases inst.heads@.len() - h,
        {
            if h >= r.clauses.len() || r.clauses[h] >= grown.len() {
                return false;
            }
            let x = &grown[r.clauses[h]];
            if !head_counts(j, r, inst, ks, x, h) || !makes_stand(
                s,
                j,
                r,
                inst,
                ids,
                os,
                x,
                h,
                Ghost(w),
            ) {
                return false;
            }
            assert(inst_grown(nodes, rules@, j.facts@, *inst, ks, w, grown@, h as int));
            h += 1;
        }
        proof {
            let a = insts@.take(i + 1);
            assert forall|y: int, x: int|
                0 <= y < a.len() && 0 <= x < a[y].heads@.len() implies #[trigger] inst_grown(
                nodes,
                rules@,
                j.facts@,
                a[y],
                ks,
                w,
                grown@,
                x,
            ) by {
                if y < i {
                    let b = insts@.take(i as int);
                    assert(b[y] == a[y]);
                    assert(inst_grown(nodes, rules@, j.facts@, b[y], ks, w, grown@, x));
                } else {
                    assert(a[y] == *inst);
                }
            }
        }
        i += 1;
    }
    assert(insts@.take(i as int) =~= insts@);
    true
}

pub proof fn rule_grown(
    s: &ETerms,
    pats: Seq<EPat>,
    rules: Seq<ERule>,
    j: &EJoin,
    insts: Seq<EInst>,
    ks: &EState,
    b: Seq<ENode>,
    w: Grow,
    grown: Seq<EGrown>,
    g: int,
    h: int,
)
    requires
        gate_run(s, pats, rules, j, insts),
        s.arena.nodes@.is_prefix_of(b),
        insts_grown(b, rules, j.facts@, insts, ks, w, grown),
        w.k == settled_of(s.arena.nodes@, j.facts@, ks).r,
        0 <= g < rules.len(),
        0 <= h < rules[g].heads@.len(),
        rules[g].clauses@[h] < grown.len(),
    ensures
        grows_at(
            held(terms_at(s.arena.nodes@, j.facts@)),
            w,
            clause_at(s.arena.nodes@, rules[g].body@, rules[g].heads@[h]),
            &grown[rules[g].clauses@[h] as int],
        ),
{
    let nodes = s.arena.nodes@;
    let facts = j.facts@;
    let rule = rules[g];
    let e = held(terms_at(nodes, facts));
    let k = w.k;
    let c = clause_at(nodes, rule.body@, rule.heads@[h]);
    let x = &grown[rule.clauses@[h] as int];
    world_parts(s, pats, rules, j, insts);
    assert(c.body == body_of(nodes, rule));
    assert forall|m: Map<nat, Term>| #[trigger] reads_in(e, c.body, m) implies {
        &&& x.computes ==> k(apply(c.head, m)) >= 1
        &&& forall|z: int| 0 <= z < x.reads@.len() ==> read_climbs(k, c, x, z, m)
        &&& forall|z: int| 0 <= z < x.makes@.len() ==> make_falls(w, c, #[trigger] x.makes@[z], m)
    } by {
        let i = covering(s, pats, rules, j, insts, g, m);
        let y = insts[i];
        let node = y.heads@[h];
        assert(inst_closed(facts, y));
        let f = choose|f: int| 0 <= f < facts.len() && facts[f] == node;
        assert(term_of(nodes, node) == apply(c.head, y.th@));
        read_level(s, facts, ks, c.head, y.th@, m, f);
        ground_longer(c.head, y.th@, m);
        assert(inst_grown(b, rules, facts, insts[i], ks, w, grown, h));
        assert(b[node as int] == nodes[node as int]);
        assert(head_counted(facts, rule, y, ks, x, h));
        assert(facts[f] == y.heads@[h]);
        assert forall|z: int| 0 <= z < x.reads@.len() implies read_climbs(k, c, x, z, m) by {
            assert(read_over(rule, y, ks, x, z, f));
            let q = x.reads@[z] as int;
            let p = choose|p: int|
                0 <= p < rule.pos@.len() && p < y.from@.len() && is_lit(
                    rule.body@[q],
                    (#[trigger] rule.pos@[p]).root,
                ) && ks.level(y.from@[p] as int) <= ks.level(f) && (x.computes ==> ks.level(
                    y.from@[p] as int,
                ) < ks.level(f));
            assert(c.body[q] == body_item_view(nodes, &rule.body@[q]));
            assert(y.from@[p] < facts.len());
            read_level(
                s,
                facts,
                ks,
                term_of(nodes, rule.pos@[p].root),
                y.th@,
                m,
                y.from@[p] as int,
            );
        }
        assert forall|z: int| 0 <= z < x.makes@.len() implies make_falls(
            w,
            c,
            #[trigger] x.makes@[z],
            m,
        ) by {
            let v = x.makes@[z];
            assert(make_over(b, facts, rule, y, w, v, h));
            let q = v.read as int;
            let p = choose|p: int|
                0 <= p < rule.pos@.len() && p < y.from@.len() && is_lit(
                    rule.body@[q],
                    (#[trigger] rule.pos@[p]).root,
                ) && value_below(
                    w,
                    term_of(b, facts[y.from@[p] as int]),
                    v.at as int,
                    term_of(b, y.heads@[h]),
                    v.arg as int,
                );
            assert(c.body[q] == body_item_view(nodes, &rule.body@[q]));
            assert(y.from@[p] < facts.len());
            let l = term_of(nodes, rule.pos@[p].root);
            let a = facts[y.from@[p] as int];
            assert(b[a as int] == nodes[a as int]);
            assert(term_of(nodes, a) == apply(l, y.th@));
            assert(ground(apply(l, y.th@)));
            ground_longer(l, y.th@, m);
        }
    }
}

// Where an arc comes from: head `head` of instance `inst`, by its counted read at body position
// `read` (usize::MAX = the sink) or by its make `read`.
pub struct ESite {
    pub inst: usize,
    pub head: usize,
    pub read: usize,
}

fn seen(arcs: &Vec<EArc>, start: usize, from: usize, to: usize) -> bool {
    let mut k = start;
    while k < arcs.len()
        decreases arcs@.len() - k,
    {
        if arcs[k].from == from && arcs[k].to == to {
            return true;
        }
        k += 1;
    }
    false
}

// The arcs of the identity graph: each identity value a head builds → each identity value it is
// built from, once per instance. `tag` = the arc's site.
pub fn identity_arcs(
    s: &ETerms,
    j: &EJoin,
    rules: &Vec<ERule>,
    insts: &Vec<EInst>,
    grown: &Vec<EGrown>,
) -> (r: Option<(EIds, Vec<EArc>, Vec<ESite>)>)
    requires
        terms_ok(s),
        facts_ok(s.arena.nodes@, j.facts@),
    ensures
        r matches Some((ids, _, _)) ==> ids.ok(s.arena.nodes@),
{
    let mut ids = EIds::new(s);
    let mut arcs: Vec<EArc> = Vec::new();
    let mut sites: Vec<ESite> = Vec::new();
    let mut i = 0usize;
    while i < insts.len()
        invariant
            terms_ok(s),
            facts_ok(s.arena.nodes@, j.facts@),
            ids.ok(s.arena.nodes@),
            i <= insts@.len(),
        decreases insts@.len() - i,
    {
        let inst = &insts[i];
        if inst.rule >= rules.len() {
            return None;
        }
        let r = &rules[inst.rule];
        let start = arcs.len();
        let mut h = 0usize;
        while h < inst.heads.len()
            invariant
                terms_ok(s),
                facts_ok(s.arena.nodes@, j.facts@),
                ids.ok(s.arena.nodes@),
                h <= inst.heads@.len(),
            decreases inst.heads@.len() - h,
        {
            if h >= r.clauses.len() || r.clauses[h] >= grown.len() {
                return None;
            }
            let makes = &grown[r.clauses[h]].makes;
            let mut z = 0usize;
            while z < makes.len()
                invariant
                    terms_ok(s),
                    facts_ok(s.arena.nodes@, j.facts@),
                    ids.ok(s.arena.nodes@),
                    h < inst.heads@.len(),
                decreases makes@.len() - z,
            {
                let (v, u) = match sides_of(s, j, r, inst, &makes[z], h) {
                    Some(x) => x,
                    None => {
                        return None;
                    },
                };
                let from = match ids.enter(s, v) {
                    Some(f) => f,
                    None => {
                        return None;
                    },
                };
                if is_identity(s, u) {
                    let to = match ids.enter(s, u) {
                        Some(f) => f,
                        None => {
                            return None;
                        },
                    };
                    if !seen(&arcs, start, from, to) {
                        arcs.push(EArc { from, to, strict: true, tag: sites.len() });
                        sites.push(ESite { inst: i, head: h, read: z });
                    }
                }
                z += 1;
            }
            h += 1;
        }
        i += 1;
    }
    Some((ids, arcs, sites))
}

// The arcs of the number graph over the facts + a sink that stands below every computed head.
// `tag` = the arc's site.
pub fn number_arcs(j: &EJoin, rules: &Vec<ERule>, insts: &Vec<EInst>, grown: &Vec<EGrown>) -> (r:
    Option<(Vec<EArc>, Vec<ESite>)>)
    requires
        at_ok(j.facts@, j.at@),
{
    let sink = j.facts.len();
    let mut arcs: Vec<EArc> = Vec::new();
    let mut sites: Vec<ESite> = Vec::new();
    let mut i = 0usize;
    while i < insts.len()
        invariant
            at_ok(j.facts@, j.at@),
            i <= insts@.len(),
        decreases insts@.len() - i,
    {
        let inst = &insts[i];
        if inst.rule >= rules.len() {
            return None;
        }
        let r = &rules[inst.rule];
        let mut h = 0usize;
        while h < inst.heads.len() && h < r.clauses.len()
            invariant
                at_ok(j.facts@, j.at@),
                h <= inst.heads@.len(),
            decreases inst.heads@.len() - h,
        {
            let c = r.clauses[h];
            if c >= grown.len() {
                return None;
            }
            let x = &grown[c];
            if x.computes || x.reads.len() > 0 {
                let from = match entry_of(j, inst.heads[h]) {
                    Some(f) => f,
                    None => {
                        return None;
                    },
                };
                if x.computes {
                    arcs.push(EArc { from, to: sink, strict: true, tag: sites.len() });
                    sites.push(ESite { inst: i, head: h, read: usize::MAX });
                }
                let mut z = 0usize;
                while z < x.reads.len()
                    decreases x.reads@.len() - z,
                {
                    let q = x.reads[z];
                    if let Some(p) = pos_of(r, q) {
                        if p < inst.from.len() {
                            let to = inst.from[p];
                            arcs.push(EArc { from, to, strict: x.computes, tag: sites.len() });
                            sites.push(ESite { inst: i, head: h, read: q });
                        }
                    }
                    z += 1;
                }
            }
            h += 1;
        }
        i += 1;
    }
    Some((arcs, sites))
}

} // verus!
