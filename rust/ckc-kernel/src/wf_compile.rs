use crate::k2_engine::{EBodyItem, EClause};
#[cfg(verus_keep_ghost)]
use crate::k2_engine::{
    body_item_valid, body_item_view, body_items_valid, body_items_view, clause_valid, clause_view,
    root_terms, roots_valid,
};
use crate::k2_term::*;
#[cfg(verus_keep_ghost)]
use crate::mc_safe::{set_of, vars_below};
#[cfg(verus_keep_ghost)]
use crate::mc_subst::apply_all_index;
use crate::wf_chains::Chains;
#[cfg(verus_keep_ghost)]
use crate::wf_eval::{goal_terms, goals_in, goals_ok, passing};
#[cfg(verus_keep_ghost)]
use crate::wf_join::{prefix_push, prefix_refl, prefix_trans};
#[cfg(verus_keep_ghost)]
use crate::wf_rename::*;
use crate::wf_rules::*;
use crate::wf_terms::*;
#[cfg(verus_keep_ghost)]
use ckc_spec::engine::occurs;
#[cfg(verus_keep_ghost)]
use ckc_spec::model::*;
use ckc_spec::term::Term;
#[cfg(verus_keep_ghost)]
use ckc_spec::term::ground;
use ckc_spec::v1text::{BodyItem, DocClause};
use ckc_spec::wfm::EResource;
use vstd::prelude::*;

verus! {

// A clause of a document → its rule: variables renumbered by first occurrence in the body, terms
// brought into the store; clauses with one body end up as one rule's heads (contract wfc D5).
// --- renumbering ---
// Numbers the unseen variables below a node, left to right; a guess that `is_perm` checks.
fn number_term(
    arena: &ETermArena,
    root: usize,
    seen: &mut Vec<Option<usize>>,
    next: &mut usize,
    fuel: usize,
)
    requires
        root_ok(arena, root),
    ensures
        final(seen)@.len() == old(seen)@.len(),
    decreases fuel,
{
    if fuel == 0 {
        return;
    }
    proof {
        assert(node_ok(arena.nodes@, root as int));
    }
    match &arena.nodes[root].kind {
        ENodeKind::Var { key, .. } => {
            let k = *key;
            if k < seen.len() && seen[k].is_none() && *next < seen.len() {
                seen.set(k, Some(*next));
                *next += 1;
            }
        },
        ENodeKind::Comp { child_roots, .. } => {
            let mut q = 0usize;
            while q < child_roots.len()
                invariant
                    root_ok(arena, root),
                    child_roots_valid(arena.nodes@, child_roots@),
                    q <= child_roots@.len(),
                    fuel > 0,
                    seen@.len() == old(seen)@.len(),
                decreases child_roots@.len() - q,
            {
                number_term(arena, child_roots[q], seen, next, fuel - 1);
                q += 1;
            }
        },
        _ => {},
    }
}

pub open spec fn is_perm(r: Seq<usize>, n: nat) -> bool {
    &&& r.len() == n
    &&& forall|x: int| 0 <= x < n ==> #[trigger] r[x] < n
    &&& forall|x: int, y: int|
        0 <= x < n && 0 <= y < n && #[trigger] r[x] == #[trigger] r[y] ==> x == y
}

fn perm_exec(r: &Vec<Option<usize>>, n: usize) -> (out: Option<Vec<usize>>)
    ensures
        out matches Some(v) ==> is_perm(v@, n as nat),
{
    if r.len() != n {
        return None;
    }
    let mut used = crate::mc_safe::none_flags(n);
    let mut v: Vec<usize> = Vec::with_capacity(n);
    while v.len() < n
        invariant
            r@.len() == n,
            used@.len() == n,
            v@.len() <= n,
            forall|x: int| 0 <= x < v@.len() ==> #[trigger] v@[x] < n && used@[v@[x] as int],
            forall|x: int, y: int|
                0 <= x < v@.len() && 0 <= y < v@.len() && #[trigger] v@[x] == #[trigger] v@[y] ==> x
                    == y,
        decreases n - v@.len(),
    {
        match r[v.len()] {
            Some(y) if y < n && !used[y] => {
                used.set(y, true);
                v.push(y);
            },
            _ => return None,
        }
    }
    Some(v)
}

pub fn identity(n: usize) -> (v: Vec<usize>)
    ensures
        is_perm(v@, n as nat),
        forall|x: int| 0 <= x < n ==> v@[x] == x,
{
    let mut v: Vec<usize> = Vec::with_capacity(n);
    while v.len() < n
        invariant
            v@.len() <= n,
            forall|x: int| 0 <= x < v@.len() ==> #[trigger] v@[x] == x,
        decreases n - v@.len(),
    {
        let x = v.len();
        v.push(x);
    }
    v
}

pub fn no_names(n: usize) -> (v: Vec<Option<usize>>)
    ensures
        v@.len() == n,
        forall|x: int| 0 <= x < n ==> v@[x] is None,
{
    let mut v: Vec<Option<usize>> = Vec::with_capacity(n);
    while v.len() < n
        invariant
            v@.len() <= n,
            forall|x: int| 0 <= x < v@.len() ==> v@[x] is None,
        decreases n - v@.len(),
    {
        v.push(None);
    }
    v
}

// The new number of each variable below n: first occurrence in the body, then in the head.
fn numbering(arena: &ETermArena, clause: &EClause, n: usize) -> (r: Vec<usize>)
    requires
        arena_ok(arena),
        clause_valid(arena.nodes@, clause),
    ensures
        is_perm(r@, n as nat),
{
    let mut seen = no_names(n);
    let mut next = 0usize;
    let mut j = 0usize;
    while j < clause.body.len()
        invariant
            arena_ok(arena),
            clause_valid(arena.nodes@, clause),
            seen@.len() == n,
        decreases clause.body@.len() - j,
    {
        proof {
            assert(body_item_valid(arena.nodes@, &clause.body@[j as int]));
        }
        match &clause.body[j] {
            EBodyItem::Pos { root } => number_term(arena, *root, &mut seen, &mut next, MAX_HEIGHT),
            EBodyItem::Naf { roots } => {
                let mut k = 0usize;
                while k < roots.len()
                    invariant
                        arena_ok(arena),
                        roots_valid(arena.nodes@, roots@),
                        seen@.len() == n,
                    decreases roots@.len() - k,
                {
                    number_term(arena, roots[k], &mut seen, &mut next, MAX_HEIGHT);
                    k += 1;
                }
            },
        }
        j += 1;
    }
    number_term(arena, clause.head, &mut seen, &mut next, MAX_HEIGHT);
    let mut x = 0usize;
    while x < n
        invariant
            seen@.len() == n,
        decreases n - x,
    {
        if seen[x].is_none() && next < n {
            seen.set(x, Some(next));
            next += 1;
        }
        x += 1;
    }
    match perm_exec(&seen, n) {
        Some(v) => v,
        None => identity(n),
    }
}

pub open spec fn names(r: Seq<usize>) -> Map<nat, Term> {
    Map::new(upto(r.len()), |x: nat| Term::Var(r[x as int] as nat))
}

pub proof fn names_rename(r: Seq<usize>, n: nat)
    requires
        is_perm(r, n),
    ensures
        renames(names(r), n),
{
    let m = names(r);
    assert forall|x: nat| #[trigger] m.contains_key(x) <==> x < n by {
        upto_has(n, x);
    }
    assert forall|x: nat, y: nat|
        #![trigger m[x], m[y]]
        m.contains_key(x) && m.contains_key(y) && m[x] == m[y] implies x == y by {
        assert(r[x as int] == r[y as int]);
    }
}

// The nodes of the new names.
pub fn name_nodes(s: &mut ETerms, r: &Vec<usize>) -> (out: Result<Vec<Option<usize>>, EResource>)
    requires
        terms_ok(old(s)),
    ensures
        grown(old(s), final(s)),
        out matches Ok(v) ==> v@.len() == r@.len() && map_ok(final(s).arena.nodes@, v@, names(r@)),
{
    let ghost a = s.arena.nodes@;
    let ghost m = names(r@);
    proof {
        grown_refl(s);
    }
    let mut v: Vec<Option<usize>> = Vec::with_capacity(r.len());
    while v.len() < r.len()
        invariant
            terms_ok(s),
            a == old(s).arena.nodes@,
            a.is_prefix_of(s.arena.nodes@),
            m == names(r@),
            v@.len() <= r@.len(),
            forall|x: int|
                0 <= x < v@.len() ==> (#[trigger] v@[x]) is Some && holds_at(
                    s,
                    v@[x]->Some_0,
                    Term::Var(r@[x] as nat),
                ),
        decreases r@.len() - v@.len(),
    {
        let ghost (before, v0) = (*s, v@);
        let i = match s.var(r[v.len()]) {
            Ok(i) => i,
            Err(e) => {
                proof {
                    prefix_trans(a, before.arena.nodes@, s.arena.nodes@);
                }
                return Err(e);
            },
        };
        v.push(Some(i));
        proof {
            prefix_trans(a, before.arena.nodes@, s.arena.nodes@);
            assert forall|x: int| 0 <= x < v@.len() implies (#[trigger] v@[x]) is Some && holds_at(
                s,
                v@[x]->Some_0,
                Term::Var(r@[x] as nat),
            ) by {
                if x < v0.len() {
                    assert(v@[x] == v0[x]);
                    let k = v0[x]->Some_0;
                    assert(s.arena.nodes@[k as int] == before.arena.nodes@[k as int]);
                }
            }
        }
    }
    proof {
        assert forall|k: nat| #[trigger] m.contains_key(k) <==> k < r@.len() by {
            upto_has(r@.len(), k);
        }
        assert forall|k: nat| #[trigger] m.contains_key(k) implies {
            &&& v@[k as int]->Some_0 < s.arena.nodes@.len()
            &&& s.arena.nodes@[v@[k as int]->Some_0 as int].term@ == m[k]
        } by {
            assert(v@[k as int] is Some);
        }
        assert forall|k: nat| #[trigger]
            m.contains_key(k) <==> (k < v@.len() && v@[k as int] is Some) by {}
    }
    Ok(v)
}

// --- the renamed clause in the store ---
// Items read alike at every later size of the store.
pub proof fn items_grow(a: Seq<ENode>, b: Seq<ENode>, items: Seq<EBodyItem>)
    requires
        a.is_prefix_of(b),
        body_items_valid(a, items),
    ensures
        body_items_valid(b, items),
        body_items_view(b, items) == body_items_view(a, items),
{
    assert forall|i: int| 0 <= i < items.len() implies #[trigger] body_item_valid(b, &items[i])
        && body_item_view(b, &items[i]) == body_item_view(a, &items[i]) by {
        assert(body_item_valid(a, &items[i]));
        item_grow(a, b, &items[i]);
    }
    assert forall|i: int| 0 <= i < items.len() implies #[trigger] body_items_view(b, items)[i]
        == body_items_view(a, items)[i] by {
        assert(body_item_valid(a, &items[i]));
        item_grow(a, b, &items[i]);
    }
    assert(body_items_view(b, items) =~= body_items_view(a, items));
}

pub proof fn item_grow(a: Seq<ENode>, b: Seq<ENode>, it: &EBodyItem)
    requires
        a.is_prefix_of(b),
        body_item_valid(a, it),
    ensures
        body_item_valid(b, it),
        body_item_view(b, it) == body_item_view(a, it),
{
    match it {
        EBodyItem::Pos { root } => {
            assert(b[*root as int] == a[*root as int]);
        },
        EBodyItem::Naf { roots } => {
            assert forall|i: int| 0 <= i < roots@.len() implies roots@[i] < b.len()
                && b[roots@[i] as int] == a[roots@[i] as int] by {
                assert(roots@[i] < a.len());
            }
            assert(root_terms(b, roots@) =~= root_terms(a, roots@));
        },
    }
}

fn import_roots(
    s: &mut ETerms,
    arena: &ETermArena,
    roots: &Vec<usize>,
    sub: &Vec<Option<usize>>,
    Ghost(r): Ghost<Map<nat, Term>>,
) -> (out: Result<Vec<usize>, EResource>)
    requires
        terms_ok(old(s)),
        arena_ok(arena),
        roots_valid(arena.nodes@, roots@),
        map_ok(old(s).arena.nodes@, sub@, r),
        forall|x: nat| #[trigger]
            vars_all(root_terms(arena.nodes@, roots@)).contains(x) ==> r.contains_key(x),
    ensures
        grown(old(s), final(s)),
        out matches Ok(v) ==> {
            &&& v@.len() == roots@.len()
            &&& roots_valid(final(s).arena.nodes@, v@)
            &&& root_terms(final(s).arena.nodes@, v@) == apply_all(
                root_terms(arena.nodes@, roots@),
                r,
            )
        },
{
    let ghost a = s.arena.nodes@;
    let ghost gs = root_terms(arena.nodes@, roots@);
    proof {
        grown_refl(s);
    }
    let mut v: Vec<usize> = Vec::with_capacity(roots.len());
    while v.len() < roots.len()
        invariant
            terms_ok(s),
            a == old(s).arena.nodes@,
            a.is_prefix_of(s.arena.nodes@),
            arena_ok(arena),
            roots_valid(arena.nodes@, roots@),
            gs == root_terms(arena.nodes@, roots@),
            map_ok(s.arena.nodes@, sub@, r),
            forall|x: nat| #[trigger] vars_all(gs).contains(x) ==> r.contains_key(x),
            v@.len() <= roots@.len(),
            forall|k: int| 0 <= k < v@.len() ==> holds_at(s, #[trigger] v@[k], apply(gs[k], r)),
        decreases roots@.len() - v@.len(),
    {
        let k = v.len();
        let ghost (before, v0) = (*s, v@);
        proof {
            assert(gs[k as int] == arena@[roots@[k as int] as int]);
            assert(vars_in(arena@[roots@[k as int] as int], r)) by {
                assert forall|x: nat| #[trigger]
                    occurs(x, arena@[roots@[k as int] as int]) implies r.contains_key(x) by {
                    crate::mc_safe::vars_all_any(gs, x);
                    assert(occurs(x, gs[k as int]));
                }
            }
        }
        let i = match s.import(arena, roots[k], sub, Ghost(r), MAX_HEIGHT) {
            Ok(i) => i,
            Err(e) => {
                proof {
                    prefix_trans(a, before.arena.nodes@, s.arena.nodes@);
                }
                return Err(e);
            },
        };
        v.push(i);
        proof {
            prefix_trans(a, before.arena.nodes@, s.arena.nodes@);
            map_grow(before.arena.nodes@, s.arena.nodes@, sub@, r);
            assert forall|q: int| 0 <= q < v@.len() implies holds_at(
                s,
                #[trigger] v@[q],
                apply(gs[q], r),
            ) by {
                if q < v0.len() {
                    assert(v@[q] == v0[q]);
                    assert(s.arena.nodes@[v0[q] as int] == before.arena.nodes@[v0[q] as int]);
                }
            }
        }
    }
    proof {
        apply_all_index(gs, r);
        assert(root_terms(s.arena.nodes@, v@) =~= apply_all(gs, r)) by {
            assert forall|q: int| 0 <= q < v@.len() implies root_terms(s.arena.nodes@, v@)[q]
                == apply_all(gs, r)[q] by {
                assert(holds_at(s, v@[q], apply(gs[q], r)));
            }
        }
        assert forall|q: int| 0 <= q < v@.len() implies v@[q] < s.arena.nodes@.len() by {
            assert(holds_at(s, v@[q], apply(gs[q], r)));
        }
    }
    Ok(v)
}

pub fn import_body(
    s: &mut ETerms,
    arena: &ETermArena,
    clause: &EClause,
    sub: &Vec<Option<usize>>,
    Ghost(r): Ghost<Map<nat, Term>>,
    Ghost(n): Ghost<nat>,
) -> (out: Result<Vec<EBodyItem>, EResource>)
    requires
        terms_ok(old(s)),
        arena_ok(arena),
        clause_valid(arena.nodes@, clause),
        map_ok(old(s).arena.nodes@, sub@, r),
        renames(r, n),
        vars_below(clause_view(arena.nodes@, clause), n),
    ensures
        grown(old(s), final(s)),
        out matches Ok(v) ==> {
            &&& body_items_valid(final(s).arena.nodes@, v@)
            &&& body_items_view(final(s).arena.nodes@, v@) == rename_clause(
                clause_view(arena.nodes@, clause),
                r,
            ).body
        },
{
    let ghost a = s.arena.nodes@;
    let ghost c = clause_view(arena.nodes@, clause);
    proof {
        grown_refl(s);
    }
    let mut v: Vec<EBodyItem> = Vec::with_capacity(clause.body.len());
    while v.len() < clause.body.len()
        invariant
            terms_ok(s),
            a == old(s).arena.nodes@,
            a.is_prefix_of(s.arena.nodes@),
            arena_ok(arena),
            clause_valid(arena.nodes@, clause),
            c == clause_view(arena.nodes@, clause),
            map_ok(s.arena.nodes@, sub@, r),
            renames(r, n),
            vars_below(c, n),
            v@.len() <= clause.body@.len(),
            body_items_valid(s.arena.nodes@, v@),
            forall|j: int|
                0 <= j < v@.len() ==> body_item_view(s.arena.nodes@, #[trigger] &v@[j])
                    == rename_item(c.body[j], r),
        decreases clause.body@.len() - v@.len(),
    {
        let j = v.len();
        let ghost (before, v0) = (*s, v@);
        proof {
            assert(body_item_valid(arena.nodes@, &clause.body@[j as int]));
            assert(c.body[j as int] == body_item_view(arena.nodes@, &clause.body@[j as int]));
            assert forall|x: nat| #[trigger]
                item_vars(c.body[j as int]).contains(x) implies r.contains_key(x) by {
                assert(x < n);
            }
        }
        let it = match &clause.body[j] {
            EBodyItem::Pos { root } => {
                proof {
                    assert(vars_in(arena@[*root as int], r)) by {
                        assert forall|x: nat| #[trigger]
                            occurs(x, arena@[*root as int]) implies r.contains_key(x) by {
                            crate::mc_safe::vars_occurs(arena@[*root as int], x);
                            assert(item_vars(c.body[j as int]).contains(x));
                        }
                    }
                }
                match s.import(arena, *root, sub, Ghost(r), MAX_HEIGHT) {
                    Ok(i) => EBodyItem::Pos { root: i },
                    Err(e) => {
                        proof {
                            prefix_trans(a, before.arena.nodes@, s.arena.nodes@);
                        }
                        return Err(e);
                    },
                }
            },
            EBodyItem::Naf { roots } => {
                proof {
                    assert forall|x: nat| #[trigger]
                        vars_all(root_terms(arena.nodes@, roots@)).contains(
                            x,
                        ) implies r.contains_key(x) by {
                        assert(item_vars(c.body[j as int]).contains(x));
                    }
                }
                match import_roots(s, arena, roots, sub, Ghost(r)) {
                    Ok(v) => EBodyItem::Naf { roots: v },
                    Err(e) => {
                        proof {
                            prefix_trans(a, before.arena.nodes@, s.arena.nodes@);
                        }
                        return Err(e);
                    },
                }
            },
        };
        v.push(it);
        proof {
            let nodes = s.arena.nodes@;
            prefix_trans(a, before.arena.nodes@, nodes);
            map_grow(before.arena.nodes@, nodes, sub@, r);
            assert(body_item_view(nodes, &it) == rename_item(c.body[j as int], r));
            assert forall|q: int| 0 <= q < v@.len() implies body_item_valid(nodes, &v@[q])
                && body_item_view(nodes, #[trigger] &v@[q]) == rename_item(c.body[q], r) by {
                if q < v0.len() {
                    assert(v@[q] == v0[q]);
                    assert(body_item_valid(before.arena.nodes@, &v0[q]));
                    item_grow(before.arena.nodes@, nodes, &v0[q]);
                    assert(body_item_view(before.arena.nodes@, &v0[q]) == rename_item(
                        c.body[q],
                        r,
                    ));
                }
            }
        }
    }
    proof {
        assert(body_items_view(s.arena.nodes@, v@) =~= rename_clause(c, r).body) by {
            assert forall|j: int| 0 <= j < v@.len() implies body_items_view(s.arena.nodes@, v@)[j]
                == rename_clause(c, r).body[j] by {
                assert(body_item_view(s.arena.nodes@, &v@[j]) == rename_item(c.body[j], r));
            }
        }
    }
    Ok(v)
}

// --- one rule per body ---
fn same_ids(a: &Vec<usize>, b: &Vec<usize>) -> (r: bool)
    ensures
        r ==> a@ == b@,
{
    crate::wf_terms::ids_equal(a, b)
}

fn same_body(a: &Vec<EBodyItem>, b: &Vec<EBodyItem>, Ghost(nodes): Ghost<Seq<ENode>>) -> (r: bool)
    ensures
        r ==> body_items_view(nodes, a@) == body_items_view(nodes, b@),
{
    if a.len() != b.len() {
        return false;
    }
    let mut j = 0usize;
    while j < a.len()
        invariant
            a@.len() == b@.len(),
            j <= a@.len(),
            forall|q: int|
                0 <= q < j ==> body_item_view(nodes, #[trigger] &a@[q]) == body_item_view(
                    nodes,
                    &b@[q],
                ),
        decreases a@.len() - j,
    {
        let same = match (&a[j], &b[j]) {
            (EBodyItem::Pos { root: x }, EBodyItem::Pos { root: y }) => *x == *y,
            (EBodyItem::Naf { roots: x }, EBodyItem::Naf { roots: y }) => same_ids(x, y),
            _ => false,
        };
        if !same {
            return false;
        }
        j += 1;
    }
    proof {
        assert(body_items_view(nodes, a@) =~= body_items_view(nodes, b@)) by {
            assert forall|q: int| 0 <= q < a@.len() implies body_items_view(nodes, a@)[q]
                == body_items_view(nodes, b@)[q] by {
                assert(body_item_view(nodes, &a@[q]) == body_item_view(nodes, &b@[q]));
            }
        }
    }
    true
}

pub fn body_key(body: &Vec<EBodyItem>) -> (k: u64) {
    let mut h = 11u64;
    let mut j = 0usize;
    while j < body.len()
        decreases body@.len() - j,
    {
        match &body[j] {
            EBodyItem::Pos { root } => {
                h = crate::wf_terms::step(crate::wf_terms::step(h, 1), *root as u64);
            },
            EBodyItem::Naf { roots } => {
                h = crate::wf_terms::hash_ids(crate::wf_terms::step(h, 2), roots);
            },
        }
        j += 1;
    }
    h
}

// --- clauses that share a body ---
pub struct EGroup {
    pub nv: usize,  // the body's variables are below nv
    pub body: Vec<EBodyItem>,
    pub heads: Vec<usize>,
    pub clauses: Vec<usize>,  // per head its clause
}

// Compiled clauses: their terms + one group per distinct body.
pub struct ECode {
    pub s: ETerms,
    pub groups: Vec<EGroup>,
    pub ix: Chains,  // groups by body
}

// Why a load or a call stops short: a bound reached | the kernel's own defect.
pub enum EStop {
    Bound(EResource),
    Unsettled,
}

pub open spec fn clause_at(nodes: Seq<ENode>, body: Seq<EBodyItem>, head: usize) -> DocClause {
    DocClause { head: term_of(nodes, head), body: body_items_view(nodes, body) }
}

pub open spec fn body_below(nodes: Seq<ENode>, body: Seq<EBodyItem>, nv: nat) -> bool {
    forall|j: int, x: nat|
        0 <= j < body.len() && #[trigger] item_vars(body_item_view(nodes, &body[j])).contains(x)
            ==> x < nv
}

pub open spec fn group_ok(nodes: Seq<ENode>, g: EGroup) -> bool {
    &&& body_items_valid(nodes, g.body@)
    &&& body_below(nodes, g.body@, g.nv as nat)
    &&& g.heads@.len() == g.clauses@.len()
    &&& forall|h: int|
        0 <= h < g.heads@.len() ==> (#[trigger] g.heads@[h]) < nodes.len() && safe_clause(
            clause_at(nodes, g.body@, g.heads@[h]),
        )
}

pub open spec fn groups_ok(nodes: Seq<ENode>, groups: Seq<EGroup>) -> bool {
    forall|g: int| 0 <= g < groups.len() ==> group_ok(nodes, #[trigger] groups[g])
}

// Clause ci of q is the group's head named by p.
pub open spec fn seat_ok(
    nodes: Seq<ENode>,
    groups: Seq<EGroup>,
    q: Seq<DocClause>,
    ci: int,
    p: (int, int),
) -> bool {
    &&& 0 <= p.0 < groups.len()
    &&& 0 <= p.1 < groups[p.0].heads@.len()
    &&& groups[p.0].clauses@[p.1] == ci
    &&& clause_at(nodes, groups[p.0].body@, groups[p.0].heads@[p.1]) == q[ci]
}

// The groups are the clauses of q: each clause has its seat, each head its clause.
pub open spec fn seated(
    nodes: Seq<ENode>,
    groups: Seq<EGroup>,
    q: Seq<DocClause>,
    at: Seq<(int, int)>,
) -> bool {
    &&& at.len() == q.len()
    &&& forall|ci: int| 0 <= ci < q.len() ==> seat_ok(nodes, groups, q, ci, #[trigger] at[ci])
    &&& forall|g: int, h: int|
        0 <= g < groups.len() && 0 <= h < groups[g].heads@.len() ==> {
            &&& (#[trigger] groups[g].clauses@[h]) < q.len()
            &&& q[groups[g].clauses@[h] as int] == clause_at(
                nodes,
                groups[g].body@,
                groups[g].heads@[h],
            )
        }
}

pub proof fn group_grow(a: Seq<ENode>, b: Seq<ENode>, g: EGroup)
    requires
        a.is_prefix_of(b),
        group_ok(a, g),
    ensures
        group_ok(b, g),
        forall|h: int|
            0 <= h < g.heads@.len() ==> clause_at(b, g.body@, #[trigger] g.heads@[h]) == clause_at(
                a,
                g.body@,
                g.heads@[h],
            ),
{
    items_grow(a, b, g.body@);
    assert forall|j: int| 0 <= j < g.body@.len() implies #[trigger] body_item_view(b, &g.body@[j])
        == body_item_view(a, &g.body@[j]) by {
        assert(body_item_valid(a, &g.body@[j]));
        item_grow(a, b, &g.body@[j]);
    }
}

pub proof fn groups_grow(
    a: Seq<ENode>,
    b: Seq<ENode>,
    groups: Seq<EGroup>,
    q: Seq<DocClause>,
    at: Seq<(int, int)>,
)
    requires
        a.is_prefix_of(b),
        groups_ok(a, groups),
        seated(a, groups, q, at),
    ensures
        groups_ok(b, groups),
        seated(b, groups, q, at),
{
    assert forall|g: int| 0 <= g < groups.len() implies group_ok(b, #[trigger] groups[g]) by {
        group_grow(a, b, groups[g]);
    }
    assert forall|ci: int| 0 <= ci < q.len() implies seat_ok(
        b,
        groups,
        q,
        ci,
        #[trigger] at[ci],
    ) by {
        let p = at[ci];
        assert(seat_ok(a, groups, q, ci, p));
        group_grow(a, b, groups[p.0]);
        assert(clause_at(b, groups[p.0].body@, groups[p.0].heads@[p.1]) == q[ci]);
    }
    assert forall|g: int, h: int| 0 <= g < groups.len() && 0 <= h < groups[g].heads@.len() implies {
        &&& (#[trigger] groups[g].clauses@[h]) < q.len()
        &&& q[groups[g].clauses@[h] as int] == clause_at(b, groups[g].body@, groups[g].heads@[h])
    } by {
        assert(group_ok(a, groups[g]));
        group_grow(a, b, groups[g]);
        assert(clause_at(b, groups[g].body@, groups[g].heads@[h]) == clause_at(
            a,
            groups[g].body@,
            groups[g].heads@[h],
        ));
    }
}

// One more clause as one more head of group k.
proof fn seated_more(
    nodes: Seq<ENode>,
    a: Seq<EGroup>,
    b: Seq<EGroup>,
    q: Seq<DocClause>,
    at: Seq<(int, int)>,
    k: int,
    head: usize,
    ci: usize,
)
    requires
        groups_ok(nodes, a),
        seated(nodes, a, q, at),
        ci == q.len(),
        0 <= k < a.len(),
        a.len() == b.len(),
        forall|g: int| 0 <= g < a.len() && g != k ==> #[trigger] b[g] == a[g],
        b[k].nv == a[k].nv,
        b[k].body == a[k].body,
        b[k].heads@ == a[k].heads@.push(head),
        b[k].clauses@ == a[k].clauses@.push(ci),
        head < nodes.len(),
        safe_clause(clause_at(nodes, a[k].body@, head)),
    ensures
        groups_ok(nodes, b),
        seated(
            nodes,
            b,
            q.push(clause_at(nodes, a[k].body@, head)),
            at.push((k, a[k].heads@.len() as int)),
        ),
{
    let q2 = q.push(clause_at(nodes, a[k].body@, head));
    let at2 = at.push((k, a[k].heads@.len() as int));
    assert(group_ok(nodes, a[k]));
    assert forall|g: int| 0 <= g < b.len() implies group_ok(nodes, #[trigger] b[g]) by {
        assert(group_ok(nodes, a[g]));
        if g == k {
            assert forall|h: int| 0 <= h < b[k].heads@.len() implies (#[trigger] b[k].heads@[h])
                < nodes.len() && safe_clause(clause_at(nodes, b[k].body@, b[k].heads@[h])) by {
                if h < a[k].heads@.len() {
                    assert(b[k].heads@[h] == a[k].heads@[h]);
                }
            }
        }
    }
    assert forall|i: int| 0 <= i < q2.len() implies seat_ok(nodes, b, q2, i, #[trigger] at2[i]) by {
        if i < q.len() {
            assert(at2[i] == at[i]);
            assert(seat_ok(nodes, a, q, i, at[i]));
        }
    }
    assert forall|g: int, h: int| 0 <= g < b.len() && 0 <= h < b[g].heads@.len() implies {
        &&& (#[trigger] b[g].clauses@[h]) < q2.len()
        &&& q2[b[g].clauses@[h] as int] == clause_at(nodes, b[g].body@, b[g].heads@[h])
    } by {
        assert(group_ok(nodes, a[g]));
        if h < a[g].heads@.len() {
            assert(b[g].clauses@[h] == a[g].clauses@[h]);
            assert(b[g].heads@[h] == a[g].heads@[h]);
        }
    }
}

// One more clause as the only head of a new group.
proof fn seated_new(
    nodes: Seq<ENode>,
    a: Seq<EGroup>,
    g1: EGroup,
    q: Seq<DocClause>,
    at: Seq<(int, int)>,
    ci: usize,
)
    requires
        groups_ok(nodes, a),
        seated(nodes, a, q, at),
        ci == q.len(),
        group_ok(nodes, g1),
        g1.heads@.len() == 1,
        g1.clauses@[0] == ci,
    ensures
        groups_ok(nodes, a.push(g1)),
        seated(
            nodes,
            a.push(g1),
            q.push(clause_at(nodes, g1.body@, g1.heads@[0])),
            at.push((a.len() as int, 0)),
        ),
{
    let b = a.push(g1);
    let q2 = q.push(clause_at(nodes, g1.body@, g1.heads@[0]));
    let at2 = at.push((a.len() as int, 0));
    assert forall|g: int| 0 <= g < b.len() implies group_ok(nodes, #[trigger] b[g]) by {
        if g < a.len() {
            assert(group_ok(nodes, a[g]));
        }
    }
    assert forall|i: int| 0 <= i < q2.len() implies seat_ok(nodes, b, q2, i, #[trigger] at2[i]) by {
        if i < q.len() {
            assert(at2[i] == at[i]);
            assert(seat_ok(nodes, a, q, i, at[i]));
        }
    }
    assert forall|g: int, h: int| 0 <= g < b.len() && 0 <= h < b[g].heads@.len() implies {
        &&& (#[trigger] b[g].clauses@[h]) < q2.len()
        &&& q2[b[g].clauses@[h] as int] == clause_at(nodes, b[g].body@, b[g].heads@[h])
    } by {
        if g < a.len() {
            assert(a[g].clauses@[h] < q.len());
        }
    }
}

// The two spellings of "every variable is below n".
pub proof fn below_same(c: DocClause, n: nat)
    requires
        vars_below(c, n),
    ensures
        clause_below(c, n),
{
    assert forall|x: nat| #[trigger] occurs(x, c.head) implies x < n by {
        crate::mc_safe::vars_occurs(c.head, x);
    }
}

impl ECode {
    pub open spec fn ok(&self) -> bool {
        &&& terms_ok(&self.s)
        &&& self.ix.ok()
        &&& self.ix.key@.len() == self.groups@.len()
        &&& groups_ok(self.s.arena.nodes@, self.groups@)
    }

    pub fn new(most: usize) -> (c: ECode)
        ensures
            c.ok(),
            seated(c.s.arena.nodes@, c.groups@, Seq::empty(), Seq::empty()),
    {
        ECode { s: ETerms::new(most), groups: Vec::new(), ix: Chains::new() }
    }

    // The group whose body is the clause's, if one is found.
    fn group_of(&self, body: &Vec<EBodyItem>, key: u64) -> (r: Option<usize>)
        requires
            self.ok(),
        ensures
            r matches Some(g) ==> g < self.groups@.len() && body_items_view(
                self.s.arena.nodes@,
                self.groups@[g as int].body@,
            ) == body_items_view(self.s.arena.nodes@, body@),
    {
        let mut x = self.ix.first(key);
        while x > 0
            invariant
                self.ok(),
                x <= self.groups@.len(),
                x > 0 ==> self.ix.key@[x - 1] == key,
            decreases x,
        {
            let g = (x - 1) as usize;
            if same_body(&self.groups[g].body, body, Ghost(self.s.arena.nodes@)) {
                return Some(g);
            }
            x = self.ix.after(key, g);
        }
        None
    }

    // Compiles clause ci of a document whose terms lie in `arena`, renamed by the returned map.
    pub fn add(
        &mut self,
        arena: &ETermArena,
        clause: &EClause,
        ci: usize,
        Ghost(q): Ghost<Seq<DocClause>>,
        Ghost(at): Ghost<Seq<(int, int)>>,
    ) -> (out: Result<(Ghost<Map<nat, Term>>, Ghost<nat>, Ghost<Seq<(int, int)>>), EStop>)
        requires
            old(self).ok(),
            seated(old(self).s.arena.nodes@, old(self).groups@, q, at),
            ci == q.len(),
            arena_ok(arena),
            clause_valid(arena.nodes@, clause),
            safe_clause(clause_view(arena.nodes@, clause)),
        ensures
            out matches Ok((r, n, at2)) ==> {
                &&& final(self).ok()
                &&& old(self).s.arena.nodes@.is_prefix_of(final(self).s.arena.nodes@)
                &&& renames(r@, n@)
                &&& clause_below(clause_view(arena.nodes@, clause), n@)
                &&& seated(
                    final(self).s.arena.nodes@,
                    final(self).groups@,
                    q.push(rename_clause(clause_view(arena.nodes@, clause), r@)),
                    at2@,
                )
            },
    {
        let ghost c = clause_view(arena.nodes@, clause);
        let ghost s0 = self.s;
        let n = match crate::mc_safe::clause_bound(arena, clause) {
            Some(n) => n,
            None => {
                return Err(EStop::Unsettled);
            },
        };
        let r = numbering(arena, clause, n);
        let ghost rm = names(r@);
        proof {
            names_rename(r@, n as nat);
            below_same(c, n as nat);
        }
        let sub = match name_nodes(&mut self.s, &r) {
            Ok(v) => v,
            Err(e) => {
                return Err(EStop::Bound(e));
            },
        };
        let ghost s1 = self.s;
        let body = match import_body(&mut self.s, arena, clause, &sub, Ghost(rm), Ghost(n as nat)) {
            Ok(v) => v,
            Err(e) => {
                return Err(EStop::Bound(e));
            },
        };
        let ghost s2 = self.s;
        proof {
            map_grow(s1.arena.nodes@, s2.arena.nodes@, sub@, rm);
            assert forall|x: nat| #[trigger]
                occurs(x, arena@[clause.head as int]) implies rm.contains_key(x) by {
                assert(x < n);
            }
        }
        let head = match self.s.import(arena, clause.head, &sub, Ghost(rm), MAX_HEIGHT) {
            Ok(i) => i,
            Err(e) => {
                return Err(EStop::Bound(e));
            },
        };
        let ghost nodes = self.s.arena.nodes@;
        let ghost c2 = rename_clause(c, rm);
        proof {
            items_grow(s2.arena.nodes@, nodes, body@);
            prefix_trans(s0.arena.nodes@, s1.arena.nodes@, s2.arena.nodes@);
            prefix_trans(s0.arena.nodes@, s2.arena.nodes@, nodes);
            groups_grow(s0.arena.nodes@, nodes, self.groups@, q, at);
            terms_arena(&self.s);
        }
        let own = EClause { head, body };
        assert(clause_view(nodes, &own) == c2);
        proof {
            safe_through(c, rm, n as nat);
        }
        let key = body_key(&own.body);
        let ghost gs = self.groups@;
        assert(clause_at(nodes, own.body@, head) == c2);
        match self.group_of(&own.body, key) {
            Some(g) => {
                self.groups[g].heads.push(head);
                self.groups[g].clauses.push(ci);
                proof {
                    assert(clause_at(nodes, gs[g as int].body@, head) == c2);
                    seated_more(nodes, gs, self.groups@, q, at, g as int, head, ci);
                }
                Ok(
                    (
                        Ghost(rm),
                        Ghost(n as nat),
                        Ghost(at.push((g as int, gs[g as int].heads@.len() as int))),
                    ),
                )
            },
            None => {
                // The renamed clause's own bound: the renaming closes the holes of a pair's numbers.
                let nv = match crate::mc_safe::clause_bound(&self.s.arena, &own) {
                    Some(n) => n,
                    None => {
                        return Err(EStop::Unsettled);
                    },
                };
                if !self.ix.push(key) {
                    return Err(EStop::Bound(EResource::Work));
                }
                let mut heads: Vec<usize> = Vec::new();
                heads.push(head);
                let mut clauses: Vec<usize> = Vec::new();
                clauses.push(ci);
                let g1 = EGroup { nv, body: own.body, heads, clauses };
                proof {
                    assert forall|j: int, x: nat|
                        0 <= j < g1.body@.len() && #[trigger] item_vars(
                            body_item_view(nodes, &g1.body@[j]),
                        ).contains(x) implies x < nv by {
                        assert(c2.body[j] == body_item_view(nodes, &g1.body@[j]));
                    }
                    assert(group_ok(nodes, g1));
                    seated_new(nodes, gs, g1, q, at, ci);
                }
                self.groups.push(g1);
                Ok((Ghost(rm), Ghost(n as nat), Ghost(at.push((gs.len() as int, 0)))))
            },
        }
    }
}

} // verus!
