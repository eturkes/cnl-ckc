use crate::k2_engine::EBodyItem;
#[cfg(verus_keep_ghost)]
use crate::k2_engine::{
    body_item_valid, body_item_view, body_items_valid, body_items_view, root_terms, roots_valid,
};
use crate::k2_term::*;
#[cfg(verus_keep_ghost)]
use crate::mc_safe::{binders_any, set_of, vars_all_any, vars_occurs};
use crate::mc_safe::{pos_step, term_flags, union_flags};
use crate::wf_compile::EGroup;
#[cfg(verus_keep_ghost)]
use crate::wf_compile::{body_below, clause_at, group_ok};
#[cfg(verus_keep_ghost)]
use crate::wf_eval::{binds_from, goal_terms, goals_below, goals_in, goals_ok};
#[cfg(verus_keep_ghost)]
use crate::wf_join::{prefix_push, prefix_refl, prefix_trans};
use crate::wf_rules::*;
use crate::wf_skew::ESkew;
use crate::wf_terms::*;
#[cfg(verus_keep_ghost)]
use ckc_spec::engine::occurs;
#[cfg(verus_keep_ghost)]
use ckc_spec::model::*;
use ckc_spec::term::Term;
#[cfg(verus_keep_ghost)]
use ckc_spec::term::ground;
use ckc_spec::v1text::{BodyItem, DocClause};
use vstd::prelude::*;

verus! {

// Group → rule: the join order + the index patterns of a body (contract wfc D5). The order is a
// guess that costs time alone; what the rule runs is the body, item for item.
pub open spec fn lit_terms(nodes: Seq<ENode>, pos: Seq<ELit>) -> Seq<Term> {
    Seq::new(pos.len(), |p: int| term_of(nodes, pos[p].root))
}

// The variables of the schema positives.
pub open spec fn pos_vars(nodes: Seq<ENode>, pos: Seq<ELit>) -> Set<nat> {
    vars_all(lit_terms(nodes, pos))
}

pub open spec fn is_lit(it: EBodyItem, root: usize) -> bool {
    it matches EBodyItem::Pos { root: r } && r == root
}

pub open spec fn stands(body: Seq<EBodyItem>, root: usize) -> bool {
    exists|j: int| 0 <= j < body.len() && #[trigger] is_lit(body[j], root)
}

pub open spec fn runs(pos: Seq<ELit>, root: usize) -> bool {
    exists|p: int| 0 <= p < pos.len() && (#[trigger] pos[p]).root == root
}

pub open spec fn body_of(nodes: Seq<ENode>, r: ERule) -> Seq<BodyItem> {
    body_items_view(nodes, r.body@)
}

// Item j is a schema positive.
pub open spec fn cand(nodes: Seq<ENode>, body: Seq<EBodyItem>, j: int) -> bool {
    body[j] matches EBodyItem::Pos { root } && !builtin(term_of(nodes, root))
}

// Body item j runs in the rule.
pub open spec fn placed(nodes: Seq<ENode>, r: ERule, j: int) -> bool {
    match r.body@[j] {
        EBodyItem::Pos { root } => if builtin(term_of(nodes, root)) {
            r.tests@.contains(root)
        } else {
            runs(r.pos@, root)
        },
        EBodyItem::Naf { .. } => exists|k: int|
            0 <= k < r.nafs@.len() && (#[trigger] r.nafs@[k]).at == j,
    }
}

pub open spec fn goal_roots(goals: Seq<EGoal>) -> Seq<usize> {
    goals.map_values(|g: EGoal| g.lit.root)
}

pub open spec fn naf_ok(nodes: Seq<ENode>, pats: Seq<EPat>, body: Seq<EBodyItem>, n: ENaf) -> bool {
    let bs = binders(body_items_view(nodes, body));
    &&& n.at < body.len()
    &&& body[n.at as int] matches EBodyItem::Naf { roots } && goal_roots(n.goals@) == roots@
    &&& goals_ok(nodes, pats, n.goals@, 0, bs)
    &&& conj_safe(goal_terms(nodes, n.goals@), bs)
    &&& n.run matches Some(g) ==> runs_as(nodes, pats, n.goals@, g@, bs)
}

pub open spec fn covers(a: Seq<usize>, b: Seq<usize>) -> bool {
    forall|q: int| 0 <= q < a.len() ==> b.contains(#[trigger] a[q])
}

// The goals in another order, each still after what binds it.
pub open spec fn runs_as(
    nodes: Seq<ENode>,
    pats: Seq<EPat>,
    goals: Seq<EGoal>,
    run: Seq<EGoal>,
    bs: Set<nat>,
) -> bool {
    &&& goals_ok(nodes, pats, run, 0, bs)
    &&& conj_safe(goal_terms(nodes, run), bs)
    &&& covers(goal_roots(run), goal_roots(goals))
    &&& covers(goal_roots(goals), goal_roots(run))
}

pub open spec fn group_of(r: ERule) -> EGroup {
    EGroup { nv: r.nv, body: r.body, heads: r.heads, clauses: r.clauses }
}

pub open spec fn rule_ok(nodes: Seq<ENode>, pats: Seq<EPat>, r: ERule) -> bool {
    &&& group_ok(nodes, group_of(r))
    &&& forall|j: int| 0 <= j < r.body@.len() ==> #[trigger] placed(nodes, r, j)
    &&& forall|p: int|
        0 <= p < r.pos@.len() ==> stands(r.body@, (#[trigger] r.pos@[p]).root) && !builtin(
            term_of(nodes, r.pos@[p].root),
        )
    &&& forall|t: int|
        0 <= t < r.tests@.len() ==> stands(r.body@, #[trigger] r.tests@[t]) && builtin(
            term_of(nodes, r.tests@[t]),
        )
    &&& forall|k: int|
        0 <= k < r.nafs@.len() ==> naf_ok(nodes, pats, r.body@, #[trigger] r.nafs@[k])
    &&& pos_ok(nodes, pats, r.nv, r.pos@)
    &&& conj_safe(root_terms(nodes, r.tests@), pos_vars(nodes, r.pos@))
}

pub open spec fn rules_ok(nodes: Seq<ENode>, pats: Seq<EPat>, rules: Seq<ERule>) -> bool {
    &&& pats_ok(pats)
    &&& forall|g: int| 0 <= g < rules.len() ==> rule_ok(nodes, pats, #[trigger] rules[g])
}

// --- lemmas ---
pub proof fn pos_vars_has(nodes: Seq<ENode>, pos: Seq<ELit>, x: nat)
    ensures
        pos_vars(nodes, pos).contains(x) <==> bound_by(nodes, pos, pos.len() as int, x),
{
    let ts = lit_terms(nodes, pos);
    vars_all_any(ts, x);
    if pos_vars(nodes, pos).contains(x) {
        let k = choose|k: int| 0 <= k < ts.len() && #[trigger] occurs(x, ts[k]);
        assert(occurs(x, term_of(nodes, pos[k].root)));
    }
    if bound_by(nodes, pos, pos.len() as int, x) {
        let q = choose|q: int|
            0 <= q < pos.len() && #[trigger] occurs(x, term_of(nodes, pos[q].root));
        assert(occurs(x, ts[q]));
    }
}

pub proof fn binds_from_has(gs: Seq<Term>, k: int, b: Set<nat>, x: nat)
    requires
        0 <= k <= gs.len(),
    ensures
        binds_from(gs, k, b).contains(x) <==> b.contains(x) || exists|q: int|
            k <= q < gs.len() && #[trigger] binds(gs[q]).contains(x),
    decreases gs.len() - k,
{
    if k < gs.len() {
        binds_from_has(gs, k + 1, b.union(binds(gs[k])), x);
        if binds(gs[k]).contains(x) {
            assert(binds(gs[k]).contains(x));
        }
    }
}

// The positive item runs, as a join or as a test.
pub open spec fn dealt(
    nodes: Seq<ENode>,
    it: EBodyItem,
    pos: Seq<ELit>,
    tests: Seq<usize>,
) -> bool {
    match it {
        EBodyItem::Pos { root } => if builtin(term_of(nodes, root)) {
            tests.contains(root)
        } else {
            runs(pos, root)
        },
        _ => true,
    }
}

// What a body binds = what its positives name + what its built-ins write.
pub proof fn binders_are(nodes: Seq<ENode>, body: Seq<EBodyItem>, pos: Seq<ELit>, tests: Seq<usize>)
    requires
        forall|j: int| 0 <= j < body.len() ==> dealt(nodes, #[trigger] body[j], pos, tests),
        forall|p: int|
            0 <= p < pos.len() ==> stands(body, (#[trigger] pos[p]).root) && !builtin(
                term_of(nodes, pos[p].root),
            ),
        forall|t: int|
            0 <= t < tests.len() ==> stands(body, #[trigger] tests[t]) && builtin(
                term_of(nodes, tests[t]),
            ),
    ensures
        binders(body_items_view(nodes, body)) == binds_from(
            root_terms(nodes, tests),
            0,
            pos_vars(nodes, pos),
        ),
{
    let items = body_items_view(nodes, body);
    let ts = root_terms(nodes, tests);
    let b = pos_vars(nodes, pos);
    assert forall|x: nat|
        binders(items).contains(x) == #[trigger] binds_from(ts, 0, b).contains(x) by {
        binders_any(items, x);
        binds_from_has(ts, 0, b, x);
        pos_vars_has(nodes, pos, x);
        if binders(items).contains(x) {
            let j = choose|q: int|
                0 <= q < items.len() && #[trigger] item_binds(items[q]).contains(x);
            assert(items[j] == body_item_view(nodes, &body[j]));
            assert(dealt(nodes, body[j], pos, tests));
            let root = body[j]->Pos_root;
            let t = term_of(nodes, root);
            if builtin(t) {
                let q = choose|q: int| 0 <= q < tests.len() && tests[q] == root;
                assert(ts[q] == t);
                assert(binds(ts[q]).contains(x));
            } else {
                vars_occurs(t, x);
                let p = choose|p: int| 0 <= p < pos.len() && (#[trigger] pos[p]).root == root;
                assert(occurs(x, term_of(nodes, pos[p].root)));
            }
        }
        if bound_by(nodes, pos, pos.len() as int, x) {
            let p = choose|q: int|
                0 <= q < pos.len() && #[trigger] occurs(x, term_of(nodes, pos[q].root));
            let j = choose|j: int| 0 <= j < body.len() && #[trigger] is_lit(body[j], pos[p].root);
            vars_occurs(term_of(nodes, pos[p].root), x);
            assert(items[j] == body_item_view(nodes, &body[j]));
            assert(item_binds(items[j]).contains(x));
        }
        if exists|q: int| 0 <= q < ts.len() && #[trigger] binds(ts[q]).contains(x) {
            let q = choose|q: int| 0 <= q < ts.len() && #[trigger] binds(ts[q]).contains(x);
            assert(stands(body, tests[q]));
            let j = choose|j: int| 0 <= j < body.len() && #[trigger] is_lit(body[j], tests[q]);
            assert(items[j] == body_item_view(nodes, &body[j]));
            assert(item_binds(items[j]).contains(x));
        }
    }
    assert(binders(items) =~= binds_from(ts, 0, b));
}

// A safe clause binds every variable a valuation covers (contract wfc D1).
proof fn item_bound(c: DocClause, j: nat, b: Set<nat>, k: int, x: nat)
    requires
        items_safe(c, j, b),
        j <= k < c.body.len(),
        item_vars(c.body[k]).contains(x),
        c.body[k] is Pos || outside(c, k, x),
        forall|y: nat| #[trigger] b.contains(y) ==> binders(c.body).contains(y),
    ensures
        binders(c.body).contains(x),
    decreases k - j,
{
    let all = binders(c.body);
    match c.body[j as int] {
        BodyItem::Pos(l) => {
            assert forall|y: nat| #[trigger] b.union(binds(l)).contains(y) implies all.contains(
                y,
            ) by {
                if binds(l).contains(y) {
                    assert(item_binds(c.body[j as int]).contains(y));
                    binders_any(c.body, y);
                }
            }
            if j == k {
                if builtin(l) {
                    builtin_split(l, x);
                }
                assert(b.union(binds(l)).contains(x));
            } else {
                item_bound(c, j + 1, b.union(binds(l)), k, x);
            }
        },
        BodyItem::Naf(gs) => {
            if j < k {
                item_bound(c, j + 1, b, k, x);
            }
        },
    }
}

// A built-in's variables are its inputs' or its outputs'.
pub proof fn builtin_split(l: Term, x: nat)
    requires
        builtin(l),
        vars(l).contains(x),
    ensures
        vars_all(builtin_inputs(l)).contains(x) || binds(l).contains(x),
{
    crate::mc_safe::vars_comp(l, x);
    let args = l->Comp_1;
    vars_all_any(args, x);
    let k = choose|k: int| 0 <= k < args.len() && #[trigger] occurs(x, args[k]);
    if ckc_spec::arith::is_arith(l->Comp_0, args.len()) {
        if k < 4 {
            let ins = args.take(4);
            assert(ins[k] == args[k]);
            vars_all_any(ins, x);
        } else {
            let outs = args.skip(4);
            assert(outs[k - 4] == args[k]);
            assert(occurs(x, outs[k - 4]));
            vars_all_any(outs, x);
        }
    }
}

pub proof fn nonlocal_binders(c: DocClause, x: nat)
    requires
        safe_clause(c),
    ensures
        nonlocal(c, x) <==> binders(c.body).contains(x),
{
    if nonlocal(c, x) && !vars(c.head).contains(x) {
        let j = choose|j: int|
            0 <= j < c.body.len() && #[trigger] item_vars(c.body[j]).contains(x) && (
            c.body[j] is Pos || outside(c, j, x));
        item_bound(c, 0, Set::empty(), j, x);
    }
    if binders(c.body).contains(x) {
        binders_any(c.body, x);
        let q = choose|q: int|
            0 <= q < c.body.len() && #[trigger] item_binds(c.body[q]).contains(x);
        let l = c.body[q]->Pos_0;
        if builtin(l) {
            crate::mc_safe::vars_comp(l, x);
            let args = l->Comp_1;
            if ckc_spec::arith::is_arith(l->Comp_0, args.len()) {
                let outs = args.skip(4);
                vars_all_any(outs, x);
                let k = choose|k: int| 0 <= k < outs.len() && #[trigger] occurs(x, outs[k]);
                assert(occurs(x, args[k + 4]));
                vars_all_any(args, x);
            } else {
                vars_all_any(Seq::<Term>::empty(), x);
            }
        }
        assert(item_vars(c.body[q]).contains(x));
    }
}

// --- the same patterns, more patterns ---
proof fn goals_pats(
    nodes: Seq<ENode>,
    a: Seq<EPat>,
    b: Seq<EPat>,
    goals: Seq<EGoal>,
    k: int,
    bs: Set<nat>,
)
    requires
        a.is_prefix_of(b),
        goals_ok(nodes, a, goals, k, bs),
        0 <= k,
    ensures
        goals_ok(nodes, b, goals, k, bs),
    decreases goals.len() - k,
{
    if k < goals.len() {
        goals_pats(nodes, a, b, goals, k + 1, bs.union(binds(term_of(nodes, goals[k].lit.root))));
        if !goals[k].test {
            assert(a[goals[k].lit.pat as int] == b[goals[k].lit.pat as int]);
        }
    }
}

proof fn pos_pats(nodes: Seq<ENode>, a: Seq<EPat>, b: Seq<EPat>, nv: usize, pos: Seq<ELit>)
    requires
        a.is_prefix_of(b),
        pos_ok(nodes, a, nv, pos),
    ensures
        pos_ok(nodes, b, nv, pos),
{
    assert forall|j: int| 0 <= j < pos.len() implies {
        &&& (#[trigger] pos[j]).root < nodes.len()
        &&& pos[j].pat < b.len()
        &&& pat_ok(nodes, b[pos[j].pat as int], pos[j].root, |x: nat| bound_by(nodes, pos, j, x))
    } by {
        assert(a[pos[j].pat as int] == b[pos[j].pat as int]);
    }
}

pub proof fn rule_pats(nodes: Seq<ENode>, a: Seq<EPat>, b: Seq<EPat>, r: ERule)
    requires
        a.is_prefix_of(b),
        rule_ok(nodes, a, r),
    ensures
        rule_ok(nodes, b, r),
{
    pos_pats(nodes, a, b, r.nv, r.pos@);
    assert forall|k: int| 0 <= k < r.nafs@.len() implies naf_ok(
        nodes,
        b,
        r.body@,
        #[trigger] r.nafs@[k],
    ) by {
        assert(naf_ok(nodes, a, r.body@, r.nafs@[k]));
        naf_pats(nodes, a, b, r.body@, r.nafs@[k]);
    }
}

proof fn naf_pats(nodes: Seq<ENode>, a: Seq<EPat>, b: Seq<EPat>, body: Seq<EBodyItem>, n: ENaf)
    requires
        a.is_prefix_of(b),
        naf_ok(nodes, a, body, n),
    ensures
        naf_ok(nodes, b, body, n),
{
    let bs = binders(body_items_view(nodes, body));
    goals_pats(nodes, a, b, n.goals@, 0, bs);
    if let Some(g) = n.run {
        goals_pats(nodes, a, b, g@, 0, bs);
    }
}

// One more positive after those that bind b.
proof fn pos_push(nodes: Seq<ENode>, a: Seq<EPat>, b: Seq<EPat>, nv: usize, pos: Seq<ELit>, l: ELit)
    requires
        a.is_prefix_of(b),
        pos_ok(nodes, a, nv, pos),
        l.root < nodes.len(),
        l.pat < b.len(),
        pat_ok(nodes, b[l.pat as int], l.root, |x: nat| pos_vars(nodes, pos).contains(x)),
        forall|x: nat| #[trigger] occurs(x, term_of(nodes, l.root)) ==> x < nv,
    ensures
        pos_ok(nodes, b, nv, pos.push(l)),
        pos_vars(nodes, pos.push(l)) == pos_vars(nodes, pos).union(vars(term_of(nodes, l.root))),
{
    let ps = pos.push(l);
    pos_pats(nodes, a, b, nv, pos);
    assert forall|j: int, x: nat| 0 <= j <= pos.len() implies #[trigger] bound_by(nodes, ps, j, x)
        == bound_by(nodes, pos, j, x) by {
        if bound_by(nodes, pos, j, x) {
            let q = choose|q: int| 0 <= q < j && #[trigger] occurs(x, term_of(nodes, pos[q].root));
            assert(ps[q] == pos[q]);
            assert(occurs(x, term_of(nodes, ps[q].root)));
        }
        if bound_by(nodes, ps, j, x) {
            let q = choose|q: int| 0 <= q < j && #[trigger] occurs(x, term_of(nodes, ps[q].root));
            assert(ps[q] == pos[q]);
            assert(occurs(x, term_of(nodes, pos[q].root)));
        }
    }
    assert forall|j: int| 0 <= j < ps.len() implies {
        &&& (#[trigger] ps[j]).root < nodes.len()
        &&& ps[j].pat < b.len()
        &&& pat_ok(nodes, b[ps[j].pat as int], ps[j].root, |x: nat| bound_by(nodes, ps, j, x))
    } by {
        let p = b[ps[j].pat as int];
        let root = ps[j].root;
        if j < pos.len() {
            assert(ps[j] == pos[j]);
        }
        assert forall|m: int| 0 <= m < p.mask@.len() implies {
            &&& (#[trigger] p.mask@[m]) < p.arity
            &&& known(
                term_of(nodes, kids(nodes, root)[p.mask@[m] as int]),
                |x: nat| bound_by(nodes, ps, j, x),
            )
        } by {
            let t = term_of(nodes, kids(nodes, root)[p.mask@[m] as int]);
            if !ground(t) {
                let x = t->Var_0;
                assert(bound_by(nodes, ps, j, x) == bound_by(nodes, pos, j, x));
                if j == pos.len() {
                    pos_vars_has(nodes, pos, x);
                }
            }
        }
    }
    assert forall|j: int, x: nat|
        0 <= j < ps.len() && #[trigger] occurs(x, term_of(nodes, ps[j].root)) implies x < nv by {
        if j < pos.len() {
            assert(ps[j] == pos[j]);
        }
    }
    let (u, v) = (pos_vars(nodes, ps), pos_vars(nodes, pos).union(vars(term_of(nodes, l.root))));
    assert forall|x: nat| #[trigger] u.contains(x) == v.contains(x) by {
        pos_vars_has(nodes, ps, x);
        pos_vars_has(nodes, pos, x);
        vars_occurs(term_of(nodes, l.root), x);
        if u.contains(x) {
            let q = choose|q: int|
                0 <= q < ps.len() && #[trigger] occurs(x, term_of(nodes, ps[q].root));
            if q < pos.len() {
                assert(occurs(x, term_of(nodes, pos[q].root)));
            }
        }
        if bound_by(nodes, pos, pos.len() as int, x) {
            let q = choose|q: int|
                0 <= q < pos.len() && #[trigger] occurs(x, term_of(nodes, pos[q].root));
            assert(occurs(x, term_of(nodes, ps[q].root)));
        }
        if occurs(x, term_of(nodes, l.root)) {
            assert(occurs(x, term_of(nodes, ps[pos.len() as int].root)));
        }
    }
    assert(u =~= v);
}

// --- patterns ---
pub fn is_test(s: &ETerms, root: usize) -> (r: bool)
    requires
        terms_ok(s),
        root < s.arena.nodes@.len(),
    ensures
        r == builtin(term_of(s.arena.nodes@, root)),
{
    proof {
        terms_arena(s);
        reveal(node_ok);
        assert(node_ok(s.arena.nodes@, root as int));
    }
    match &s.arena.nodes[root].kind {
        ENodeKind::Comp { name, child_roots, .. } => crate::compare_impl::is_builtin_exec(
            name,
            child_roots.len(),
        ),
        _ => false,
    }
}

// The argument is known once the flagged variables are bound.
pub fn knows(s: &ETerms, a: usize, flags: &Vec<bool>, Ghost(b): Ghost<Set<nat>>) -> (r: bool)
    requires
        terms_ok(s),
        a < s.arena.nodes@.len(),
        set_of(flags@, b),
    ensures
        r ==> known(term_of(s.arena.nodes@, a), |x: nat| b.contains(x)),
{
    proof {
        terms_arena(s);
        reveal(node_ok);
        assert(node_ok(s.arena.nodes@, a as int));
    }
    match &s.arena.nodes[a].kind {
        ENodeKind::Var { key, .. } => *key < flags.len() && flags[*key],
        _ => crate::k2_walk::ground_root(&s.arena, a),
    }
}

fn copy_name(s: &Vec<u8>) -> (r: Vec<u8>)
    ensures
        r@ == s@,
{
    crate::k4_bytes::copy(s.as_slice())
}

pub fn find_pat(pats: &mut Vec<EPat>, name: &Vec<u8>, arity: usize, mask: Vec<usize>) -> (p: usize)
    requires
        pats_ok(old(pats)@),
        forall|m: int| 0 <= m < mask@.len() ==> #[trigger] mask@[m] < arity,
    ensures
        old(pats)@.is_prefix_of(final(pats)@),
        pats_ok(final(pats)@),
        p < final(pats)@.len(),
        final(pats)@[p as int].name@ == name@,
        final(pats)@[p as int].arity == arity,
        final(pats)@[p as int].mask@ == mask@,
{
    proof {
        prefix_refl(pats@);
    }
    let mut p = 0usize;
    while p < pats.len()
        invariant
            p <= pats@.len(),
            pats@ == old(pats)@,
            pats_ok(pats@),
        decreases pats@.len() - p,
    {
        if pats[p].arity == arity && ids_equal(&pats[p].mask, &mask) && crate::k2_engine::vec_equal(
            &pats[p].name,
            name,
        ) {
            return p;
        }
        p += 1;
    }
    let ghost before = pats@;
    let new = EPat { name: copy_name(name), arity, mask };
    pats.push(new);
    proof {
        prefix_push(before, new);
        assert forall|q: int, j: int|
            0 <= q < pats@.len() && 0 <= j
                < pats@[q].mask@.len() implies #[trigger] pats@[q].mask@[j] < pats@[q].arity by {
            if q < before.len() {
                assert(pats@[q] == before[q]);
            }
        }
    }
    p
}

// The pattern that serves the literal once the flagged variables are bound; None = no compound.
pub fn pattern(
    s: &ETerms,
    pats: &mut Vec<EPat>,
    root: usize,
    flags: &Vec<bool>,
    Ghost(b): Ghost<Set<nat>>,
) -> (r: Option<usize>)
    requires
        terms_ok(s),
        pats_ok(old(pats)@),
        root < s.arena.nodes@.len(),
        set_of(flags@, b),
    ensures
        old(pats)@.is_prefix_of(final(pats)@),
        pats_ok(final(pats)@),
        r matches Some(p) ==> p < final(pats)@.len() && pat_ok(
            s.arena.nodes@,
            final(pats)@[p as int],
            root,
            |x: nat| b.contains(x),
        ),
{
    let ghost nodes = s.arena.nodes@;
    proof {
        prefix_refl(pats@);
        terms_arena(s);
        reveal(node_ok);
        assert(node_ok(nodes, root as int));
    }
    match &s.arena.nodes[root].kind {
        ENodeKind::Comp { name, child_roots, .. } => {
            let mut mask: Vec<usize> = Vec::new();
            let mut j = 0usize;
            while j < child_roots.len()
                invariant
                    terms_ok(s),
                    nodes == s.arena.nodes@,
                    set_of(flags@, b),
                    j <= child_roots@.len(),
                    forall|k: int|
                        0 <= k < child_roots@.len() ==> #[trigger] child_roots@[k] < nodes.len(),
                    forall|m: int|
                        0 <= m < mask@.len() ==> (#[trigger] mask@[m]) < child_roots@.len()
                            && known(
                            term_of(nodes, child_roots@[mask@[m] as int]),
                            |x: nat| b.contains(x),
                        ),
                decreases child_roots@.len() - j,
            {
                if knows(s, child_roots[j], flags, Ghost(b)) {
                    mask.push(j);
                }
                j += 1;
            }
            let ghost m0 = mask@;
            let p = find_pat(pats, name, child_roots.len(), mask);
            proof {
                let pat = pats@[p as int];
                assert(kids(nodes, root) == child_roots@);
                assert forall|m: int| 0 <= m < pat.mask@.len() implies {
                    &&& (#[trigger] pat.mask@[m]) < pat.arity
                    &&& known(
                        term_of(nodes, kids(nodes, root)[pat.mask@[m] as int]),
                        |x: nat| b.contains(x),
                    )
                } by {
                    assert(m0[m] == pat.mask@[m]);
                }
            }
            Some(p)
        },
        _ => None,
    }
}

// --- the join order (a guess) ---
// Per body item: how many unit facts + how many bodies carry its constants.
#[derive(Clone, Copy)]
pub struct EWeight {
    pub facts: usize,
    pub uses: usize,
}

#[derive(Clone, Copy)]
struct EScore {
    open: bool,  // it leaves a variable to find
    apart: bool,  // it shares none with what is bound
    facts: usize,
    uses: usize,
    free: usize,
}

fn less(a: &EScore, b: &EScore) -> (r: bool) {
    if a.open != b.open {
        return !a.open;
    }
    if a.apart != b.apart {
        return !a.apart;
    }
    if a.facts != b.facts {
        return a.facts < b.facts;
    }
    if a.uses != b.uses {
        return a.uses < b.uses;
    }
    a.free < b.free
}

fn score(s: &ETerms, root: usize, w: Option<EWeight>, flags: &Vec<bool>, any: bool) -> (r: EScore)
    requires
        terms_ok(s),
        root < s.arena.nodes@.len(),
{
    let mut free = 0usize;
    let mut shared = false;
    proof {
        terms_arena(s);
        reveal(node_ok);
        assert(node_ok(s.arena.nodes@, root as int));
    }
    match &s.arena.nodes[root].kind {
        ENodeKind::Comp { child_roots, .. } => {
            let mut j = 0usize;
            while j < child_roots.len()
                invariant
                    free <= j <= child_roots@.len(),
                    forall|k: int|
                        0 <= k < child_roots@.len() ==> #[trigger] child_roots@[k]
                            < s.arena.nodes@.len(),
                decreases child_roots@.len() - j,
            {
                match &s.arena.nodes[child_roots[j]].kind {
                    ENodeKind::Var { key, .. } => {
                        if *key < flags.len() && flags[*key] {
                            shared = true;
                        } else {
                            free += 1;
                        }
                    },
                    _ => {},
                }
                j += 1;
            }
        },
        _ => {},
    }
    let (facts, uses) = match w {
        Some(w) => (w.facts, w.uses),
        None => (0, 0),
    };
    EScore { open: free > 0, apart: any && !shared, facts, uses, free }
}

// The schema positive an item holds.
fn takes(s: &ETerms, it: &EBodyItem) -> (r: Option<usize>)
    requires
        terms_ok(s),
        body_item_valid(s.arena.nodes@, it),
    ensures
        r matches Some(root) ==> root < s.arena.nodes@.len(),
{
    match it {
        EBodyItem::Pos { root } => if is_test(s, *root) {
            None
        } else {
            Some(*root)
        },
        _ => None,
    }
}

// Some variable of the literal that no flag binds is in vars.
fn meets(s: &ETerms, root: usize, flags: &Vec<bool>, vars: &Vec<bool>) -> (r: bool)
    requires
        terms_ok(s),
        root < s.arena.nodes@.len(),
{
    if let ENodeKind::Comp { child_roots, .. } = &s.arena.nodes[root].kind {
        let mut j = 0usize;
        while j < child_roots.len()
            decreases child_roots@.len() - j,
        {
            let c = child_roots[j];
            if c < s.arena.nodes.len() {
                if let ENodeKind::Var { key, .. } = &s.arena.nodes[c].kind {
                    if *key < flags.len() && !flags[*key] && *key < vars.len() && vars[*key] {
                        return true;
                    }
                }
            }
            j += 1;
        }
    }
    false
}

fn mark(s: &ETerms, root: usize, vars: &mut Vec<bool>)
    requires
        terms_ok(s),
        root < s.arena.nodes@.len(),
{
    if let ENodeKind::Comp { child_roots, .. } = &s.arena.nodes[root].kind {
        let mut j = 0usize;
        while j < child_roots.len()
            decreases child_roots@.len() - j,
        {
            let c = child_roots[j];
            if c < s.arena.nodes.len() {
                if let ENodeKind::Var { key, .. } = &s.arena.nodes[c].kind {
                    if *key < vars.len() {
                        vars.set(*key, true);
                    }
                }
            }
            j += 1;
        }
    }
}

// Under skew a part of the body that shares no open variable with the rest nearly always holds the
// symbolic patient's own match (a goal that names a knowledge identity needs its producer): no part
// prunes another, each multiplies what follows it. So the part whose narrowest entry is the widest
// goes first, while there is least to extend.
fn widest(
    s: &ETerms,
    body: &Vec<EBodyItem>,
    k: &mut ESkew,
    used: &Vec<bool>,
    flags: &Vec<bool>,
) -> (r: Vec<bool>)
    requires
        terms_ok(s),
        old(k).ok(),
        body_items_valid(s.arena.nodes@, body@),
        used@.len() == body@.len(),
    ensures
        final(k).ok(),
{
    let n = body.len();
    let mut seen = crate::mc_safe::none_flags(n);
    let mut best = crate::mc_safe::none_flags(n);
    let mut wide = 0usize;
    let mut i = 0usize;
    while i < n
        invariant
            terms_ok(s),
            k.ok(),
            body_items_valid(s.arena.nodes@, body@),
            used@.len() == n,
            seen@.len() == n,
            n == body@.len(),
        decreases n - i,
    {
        let mut part = crate::mc_safe::none_flags(n);
        let mut vars = crate::mc_safe::none_flags(flags.len());
        let mut least = usize::MAX;
        let mut more = !used[i] && !seen[i];
        let mut rounds = n;
        while more && rounds > 0
            invariant
                terms_ok(s),
                k.ok(),
                body_items_valid(s.arena.nodes@, body@),
                used@.len() == n,
                seen@.len() == n,
                part@.len() == n,
                n == body@.len(),
            decreases rounds,
        {
            more = false;
            let mut j = i;
            while j < n
                invariant
                    terms_ok(s),
                    k.ok(),
                    body_items_valid(s.arena.nodes@, body@),
                    used@.len() == n,
                    seen@.len() == n,
                    part@.len() == n,
                    n == body@.len(),
                decreases n - j,
            {
                if !used[j] && !seen[j] {
                    assert(body_item_valid(s.arena.nodes@, &body@[j as int]));
                    if let Some(root) = takes(s, &body[j]) {
                        if j == i || meets(s, root, flags, &vars) {
                            let (d, _) = k.degree(s, root, flags);
                            if d < least {
                                least = d;
                            }
                            mark(s, root, &mut vars);
                            seen.set(j, true);
                            part.set(j, true);
                            more = true;
                        }
                    }
                }
                j += 1;
            }
            rounds -= 1;
        }
        if least < usize::MAX && least > wide {
            wide = least;
            best = part;
        }
        i += 1;
    }
    best
}

// The part to join next: the one being joined while it has items left or some item costs nothing.
fn turn(s: &ETerms, body: &Vec<EBodyItem>, k: &mut ESkew, used: &Vec<bool>, flags: &Vec<bool>)
    requires
        terms_ok(s),
        old(k).ok(),
        body_items_valid(s.arena.nodes@, body@),
        used@.len() == body@.len(),
    ensures
        final(k).ok(),
{
    let mut j = 0usize;
    while j < body.len()
        invariant
            terms_ok(s),
            k.ok(),
            body_items_valid(s.arena.nodes@, body@),
            used@.len() == body@.len(),
        decreases body@.len() - j,
    {
        if !used[j] {
            assert(body_item_valid(s.arena.nodes@, &body@[j as int]));
            if let Some(root) = takes(s, &body[j]) {
                let (d, _) = k.degree(s, root, flags);
                if d == 0 || k.joins(j) {
                    return;
                }
            }
        }
        j += 1;
    }
    let part = widest(s, body, k, used, flags);
    k.join(part);
}

// The next positive to join: one that leaves nothing to find, then one that shares a bound variable,
// then the rarest constants (facts before uses), then the fewest unknowns; under skew the one of the
// part being joined that meets the fewest heads. None = none left.
pub fn pick(
    s: &ETerms,
    body: &Vec<EBodyItem>,
    w: &Vec<EWeight>,
    k: &mut ESkew,
    used: &Vec<bool>,
    flags: &Vec<bool>,
    any: bool,
) -> (r: Option<usize>)
    requires
        terms_ok(s),
        old(k).ok(),
        body_items_valid(s.arena.nodes@, body@),
        used@.len() == body@.len(),
    ensures
        final(k).ok(),
        r matches Some(j) ==> j < body@.len() && cand(s.arena.nodes@, body@, j as int),
        r is None ==> forall|j: int|
            0 <= j < body@.len() && #[trigger] cand(s.arena.nodes@, body@, j) ==> used@[j],
{
    let ghost nodes = s.arena.nodes@;
    let mut best: Option<(usize, EScore)> = None;
    let mut j = 0usize;
    while j < body.len()
        invariant
            terms_ok(s),
            k.ok(),
            nodes == s.arena.nodes@,
            body_items_valid(nodes, body@),
            used@.len() == body@.len(),
            j <= body@.len(),
            best matches Some((i, _)) ==> i < body@.len() && cand(nodes, body@, i as int),
            best is None ==> forall|q: int|
                0 <= q < j && #[trigger] cand(nodes, body@, q) ==> used@[q],
        decreases body@.len() - j,
    {
        if !used[j] {
            assert(body_item_valid(nodes, &body@[j as int]));
            match &body[j] {
                EBodyItem::Pos { root } => {
                    if !is_test(s, *root) {
                        let x = if k.on() {
                            let (facts, free) = k.degree(s, *root, flags);
                            EScore {
                                open: facts > 0 && !k.joins(j),
                                apart: false,
                                facts,
                                uses: 0,
                                free,
                            }
                        } else {
                            let weight = if j < w.len() {
                                Some(w[j])
                            } else {
                                None
                            };
                            score(s, *root, weight, flags, any)
                        };
                        let better = match &best {
                            Some((_, y)) => less(&x, y),
                            None => true,
                        };
                        assert(cand(nodes, body@, j as int));
                        if better {
                            best = Some((j, x));
                        }
                    }
                },
                _ => {},
            }
        }
        j += 1;
    }
    match best {
        Some((i, _)) => Some(i),
        None => None,
    }
}

// The schema positives in join order, each with its pattern + the variables they bind.
fn order(
    s: &ETerms,
    pats: &mut Vec<EPat>,
    body: &Vec<EBodyItem>,
    w: &Vec<EWeight>,
    k: &mut ESkew,
    nv: usize,
) -> (r: Option<(Vec<ELit>, Vec<bool>)>)
    requires
        terms_ok(s),
        old(k).ok(),
        pats_ok(old(pats)@),
        body_items_valid(s.arena.nodes@, body@),
        body_below(s.arena.nodes@, body@, nv as nat),
    ensures
        final(k).ok(),
        old(pats)@.is_prefix_of(final(pats)@),
        pats_ok(final(pats)@),
        r matches Some((pos, flags)) ==> {
            &&& pos_ok(s.arena.nodes@, final(pats)@, nv, pos@)
            &&& forall|p: int|
                0 <= p < pos@.len() ==> stands(body@, (#[trigger] pos@[p]).root) && !builtin(
                    term_of(s.arena.nodes@, pos@[p].root),
                )
            &&& forall|j: int|
                0 <= j < body@.len() && #[trigger] cand(s.arena.nodes@, body@, j) ==> runs(
                    pos@,
                    body@[j]->Pos_root,
                )
            &&& flags@.len() == nv
            &&& set_of(flags@, pos_vars(s.arena.nodes@, pos@))
        },
{
    let ghost nodes = s.arena.nodes@;
    let mut used = crate::mc_safe::none_flags(body.len());
    let mut flags = crate::mc_safe::none_flags(nv);
    let mut pos: Vec<ELit> = Vec::new();
    proof {
        prefix_refl(pats@);
        assert(pos_vars(nodes, pos@) =~= Set::<nat>::empty()) by {
            assert forall|x: nat| !#[trigger] pos_vars(nodes, pos@).contains(x) by {
                pos_vars_has(nodes, pos@, x);
            }
        }
        assert forall|j: int| 0 <= j < used@.len() implies !#[trigger] used@[j] by {
            assert(!Set::<nat>::empty().contains(j as nat));
        }
    }
    k.start(nv);
    let mut done = false;
    while !done
        invariant
            terms_ok(s),
            k.ok(),
            nodes == s.arena.nodes@,
            old(pats)@.is_prefix_of(pats@),
            pats_ok(pats@),
            body_items_valid(nodes, body@),
            body_below(nodes, body@, nv as nat),
            pos_ok(nodes, pats@, nv, pos@),
            forall|p: int|
                0 <= p < pos@.len() ==> stands(body@, (#[trigger] pos@[p]).root) && !builtin(
                    term_of(nodes, pos@[p].root),
                ),
            used@.len() == body@.len(),
            forall|j: int|
                0 <= j < body@.len() && #[trigger] cand(nodes, body@, j) && used@[j] ==> runs(
                    pos@,
                    body@[j]->Pos_root,
                ),
            done ==> forall|j: int|
                0 <= j < body@.len() && #[trigger] cand(nodes, body@, j) ==> used@[j],
            flags@.len() == nv,
            set_of(flags@, pos_vars(nodes, pos@)),
            pos@.len() <= body@.len() + 1,
        decreases
                (body@.len() + 1 - pos@.len()) + (if done {
                    0int
                } else {
                    1int
                }),
    {
        if k.on() {
            turn(s, body, k, &used, &flags);
        }
        match pick(s, body, w, k, &used, &flags, pos.len() > 0) {
            None => {
                done = true;
            },
            Some(j) => {
                if pos.len() > body.len() {
                    return None;
                }
                let ghost (p0, pats0, u0) = (pos@, pats@, used@);
                let root = match &body[j] {
                    EBodyItem::Pos { root } => *root,
                    _ => {
                        return None;
                    },
                };
                let ghost t = term_of(nodes, root);
                proof {
                    assert(body_item_valid(nodes, &body@[j as int]));
                    assert forall|x: nat| #[trigger] occurs(x, t) implies x < nv by {
                        vars_occurs(t, x);
                        assert(item_vars(body_item_view(nodes, &body@[j as int])).contains(x));
                    }
                    assert forall|x: nat| #[trigger] vars(t).contains(x) implies x < nv by {
                        vars_occurs(t, x);
                    }
                    terms_arena(s);
                }
                let pat = match pattern(s, pats, root, &flags, Ghost(pos_vars(nodes, pos@))) {
                    Some(p) => p,
                    None => {
                        proof {
                            prefix_trans(old(pats)@, pats0, pats@);
                        }
                        return None;
                    },
                };
                if k.on() {
                    k.bind(s, root, &flags);
                }
                let more = term_flags(&s.arena, root, nv);
                flags = union_flags(&flags, &more, Ghost(pos_vars(nodes, p0)), Ghost(vars(t)));
                let l = ELit { root, pat };
                pos.push(l);
                used.set(j, true);
                proof {
                    prefix_trans(old(pats)@, pats0, pats@);
                    pos_push(nodes, pats0, pats@, nv, p0, l);
                    assert(is_lit(body@[j as int], root));
                    assert forall|p: int| 0 <= p < pos@.len() implies stands(
                        body@,
                        (#[trigger] pos@[p]).root,
                    ) && !builtin(term_of(nodes, pos@[p].root)) by {
                        if p < p0.len() {
                            assert(pos@[p] == p0[p]);
                        }
                    }
                    assert forall|q: int|
                        0 <= q < body@.len() && #[trigger] cand(nodes, body@, q)
                            && used@[q] implies runs(pos@, body@[q]->Pos_root) by {
                        if q == j {
                            assert(pos@[p0.len() as int].root == root);
                        } else {
                            assert(u0[q]);
                            let p = choose|p: int|
                                0 <= p < p0.len() && (#[trigger] p0[p]).root == body@[q]->Pos_root;
                            assert(pos@[p] == p0[p]);
                        }
                    }
                }
            },
        }
    }
    Some((pos, flags))
}

// --- built-ins + negations ---
spec fn tested(nodes: Seq<ENode>, it: EBodyItem, tests: Seq<usize>) -> bool {
    it matches EBodyItem::Pos { root } ==> (builtin(term_of(nodes, root)) ==> tests.contains(root))
}

// The built-ins of the body, as written.
fn tests_of(s: &ETerms, body: &Vec<EBodyItem>) -> (r: Vec<usize>)
    requires
        terms_ok(s),
        body_items_valid(s.arena.nodes@, body@),
    ensures
        forall|t: int|
            0 <= t < r@.len() ==> stands(body@, #[trigger] r@[t]) && builtin(
                term_of(s.arena.nodes@, r@[t]),
            ),
        forall|j: int| 0 <= j < body@.len() ==> tested(s.arena.nodes@, #[trigger] body@[j], r@),
{
    let ghost nodes = s.arena.nodes@;
    let mut r: Vec<usize> = Vec::new();
    let mut j = 0usize;
    while j < body.len()
        invariant
            terms_ok(s),
            nodes == s.arena.nodes@,
            body_items_valid(nodes, body@),
            j <= body@.len(),
            forall|t: int|
                0 <= t < r@.len() ==> stands(body@, #[trigger] r@[t]) && builtin(
                    term_of(nodes, r@[t]),
                ),
            forall|q: int| 0 <= q < j ==> tested(nodes, #[trigger] body@[q], r@),
        decreases body@.len() - j,
    {
        assert(body_item_valid(nodes, &body@[j as int]));
        let ghost r0 = r@;
        match &body[j] {
            EBodyItem::Pos { root } => {
                if is_test(s, *root) {
                    r.push(*root);
                    proof {
                        assert(is_lit(body@[j as int], *root));
                        assert(r@[r0.len() as int] == *root);
                        assert forall|q: int| 0 <= q < j + 1 implies tested(
                            nodes,
                            #[trigger] body@[q],
                            r@,
                        ) by {
                            if q < j {
                                if let EBodyItem::Pos { root } = body@[q] {
                                    if r0.contains(root) {
                                        let i = choose|i: int| 0 <= i < r0.len() && r0[i] == root;
                                        assert(r@[i] == root);
                                    }
                                }
                            }
                        }
                    }
                }
            },
            _ => {},
        }
        j += 1;
    }
    r
}

// The variables bound once the tests ran from the flagged ones; None = an input unbound.
fn tests_bind(
    s: &ETerms,
    tests: &Vec<usize>,
    flags: &Vec<bool>,
    Ghost(b): Ghost<Set<nat>>,
    nv: usize,
) -> (r: Option<Vec<bool>>)
    requires
        terms_ok(s),
        roots_valid(s.arena.nodes@, tests@),
        flags@.len() == nv,
        set_of(flags@, b),
        forall|t: int, x: nat|
            0 <= t < tests@.len() && #[trigger] vars(term_of(s.arena.nodes@, tests@[t])).contains(x)
                ==> x < nv,
    ensures
        r matches Some(f) ==> {
            &&& f@.len() == nv
            &&& conj_safe(root_terms(s.arena.nodes@, tests@), b)
            &&& set_of(f@, binds_from(root_terms(s.arena.nodes@, tests@), 0, b))
        },
{
    let ghost nodes = s.arena.nodes@;
    let ghost ts = root_terms(nodes, tests@);
    let mut cur = crate::wf_plan::copy_flags(flags);
    let ghost mut cb = b;
    let mut t = 0usize;
    proof {
        assert(ts.skip(0) =~= ts);
        terms_arena(s);
    }
    while t < tests.len()
        invariant
            terms_ok(s),
            arena_ok(&s.arena),
            nodes == s.arena.nodes@,
            ts == root_terms(nodes, tests@),
            roots_valid(nodes, tests@),
            t <= tests@.len(),
            cur@.len() == nv,
            set_of(cur@, cb),
            forall|t: int, x: nat|
                0 <= t < tests@.len() && #[trigger] vars(term_of(nodes, tests@[t])).contains(x)
                    ==> x < nv,
            conj_safe(ts.skip(t as int), cb) ==> conj_safe(ts, b),
            binds_from(ts, t as int, cb) == binds_from(ts, 0, b),
        decreases tests@.len() - t,
    {
        let root = tests[t];
        assert(ts[t as int] == term_of(nodes, root));
        match pos_step(&s.arena, root, &cur, Ghost(cb), nv) {
            None => {
                return None;
            },
            Some(next) => {
                proof {
                    let rest = ts.skip(t as int);
                    assert(rest[0] == ts[t as int]);
                    assert(rest.drop_first() =~= ts.skip(t + 1));
                    cb = cb.union(binds(ts[t as int]));
                }
                cur = next;
            },
        }
        t += 1;
    }
    Some(cur)
}

pub fn copy_flags(s: &Vec<bool>) -> (r: Vec<bool>)
    ensures
        r@ == s@,
{
    let mut r: Vec<bool> = Vec::with_capacity(s.len());
    while r.len() < s.len()
        invariant
            r@.len() <= s@.len(),
            r@ == s@.take(r@.len() as int),
        decreases s@.len() - r@.len(),
    {
        let x = s[r.len()];
        let ghost r0 = r@;
        r.push(x);
        assert(r@ =~= s@.take(r0.len() as int + 1));
    }
    assert(r@ =~= s@);
    r
}

// Goals k.. of a negation, each with its pattern; false = a goal the kernel cannot run.
pub fn naf_goals(
    s: &ETerms,
    pats: &mut Vec<EPat>,
    roots: &Vec<usize>,
    k: usize,
    flags: &Vec<bool>,
    Ghost(b): Ghost<Set<nat>>,
    nv: usize,
    goals: &mut Vec<EGoal>,
) -> (ok: bool)
    requires
        terms_ok(s),
        pats_ok(old(pats)@),
        roots_valid(s.arena.nodes@, roots@),
        k <= roots@.len(),
        old(goals)@.len() == k,
        forall|q: int| 0 <= q < k ==> (#[trigger] old(goals)@[q]).lit.root == roots@[q],
        flags@.len() == nv,
        set_of(flags@, b),
        forall|q: int, x: nat|
            0 <= q < roots@.len() && #[trigger] vars(term_of(s.arena.nodes@, roots@[q])).contains(x)
                ==> x < nv,
    ensures
        old(pats)@.is_prefix_of(final(pats)@),
        pats_ok(final(pats)@),
        ok ==> {
            &&& final(goals)@.len() == roots@.len()
            &&& old(goals)@.is_prefix_of(final(goals)@)
            &&& forall|q: int|
                0 <= q < roots@.len() ==> (#[trigger] final(goals)@[q]).lit.root == roots@[q]
            &&& goals_ok(s.arena.nodes@, final(pats)@, final(goals)@, k as int, b)
            &&& conj_safe(goal_terms(s.arena.nodes@, final(goals)@).skip(k as int), b)
        },
    decreases roots@.len() - k,
{
    let ghost nodes = s.arena.nodes@;
    let ghost (g0, p0) = (goals@, pats@);
    proof {
        prefix_refl(pats@);
        prefix_refl(goals@);
        terms_arena(s);
    }
    if k == roots.len() {
        return true;
    }
    let root = roots[k];
    let ghost t = term_of(nodes, root);
    let next = match pos_step(&s.arena, root, flags, Ghost(b), nv) {
        Some(f) => f,
        None => {
            return false;
        },
    };
    let test = is_test(s, root);
    let pat = if test {
        0
    } else {
        match pattern(s, pats, root, flags, Ghost(b)) {
            Some(p) => p,
            None => {
                return false;
            },
        }
    };
    let g = EGoal { lit: ELit { root, pat }, test };
    goals.push(g);
    let ghost (g1, p1) = (goals@, pats@);
    let ok = naf_goals(s, pats, roots, k + 1, &next, Ghost(b.union(binds(t))), nv, goals);
    proof {
        prefix_trans(p0, p1, pats@);
        if ok {
            prefix_push(g0, g);
            prefix_trans(g0, g1, goals@);
            assert(goals@[k as int] == g1[k as int]);
            if !test {
                assert(pats@[pat as int] == p1[pat as int]);
            }
            let ts = goal_terms(nodes, goals@);
            assert(ts.skip(k as int)[0] == t);
            assert(ts.skip(k as int).drop_first() =~= ts.skip(k + 1));
        }
    }
    ok
}

fn within(a: &Vec<usize>, b: &Vec<usize>) -> (r: bool)
    ensures
        r ==> covers(a@, b@),
{
    let mut i = 0usize;
    while i < a.len()
        invariant
            i <= a@.len(),
            forall|q: int| 0 <= q < i ==> b@.contains(#[trigger] a@[q]),
        decreases a@.len() - i,
    {
        let mut j = 0usize;
        while j < b.len() && b[j] != a[i]
            invariant
                i < a@.len(),
                j <= b@.len(),
            decreases b@.len() - j,
        {
            j += 1;
        }
        if j == b.len() {
            return false;
        }
        assert(b@[j as int] == a@[i as int]);
        i += 1;
    }
    true
}

// A negation's goals as the static gate joins them, the rule's own variables bound: the same
// guesses as for its body. What this returns is checked, not proven.
fn naf_turn(s: &ETerms, roots: &Vec<usize>, flags: &Vec<bool>, k: &mut ESkew) -> (r: Vec<usize>)
    requires
        terms_ok(s),
        old(k).ok(),
        roots_valid(s.arena.nodes@, roots@),
    ensures
        final(k).ok(),
{
    let n = roots.len();
    let mut body: Vec<EBodyItem> = Vec::with_capacity(n);
    let mut i = 0usize;
    while i < n
        invariant
            n == roots@.len(),
            i <= n,
            body@.len() == i,
            roots_valid(s.arena.nodes@, roots@),
            body_items_valid(s.arena.nodes@, body@),
        decreases n - i,
    {
        body.push(EBodyItem::Pos { root: roots[i] });
        i += 1;
    }
    let none: Vec<EWeight> = Vec::new();
    let mut used = crate::mc_safe::none_flags(n);
    let mut bound = flags.clone();
    let mut turned: Vec<usize> = Vec::with_capacity(n);
    k.join(Vec::new());
    i = 0;
    while i < n
        invariant
            terms_ok(s),
            k.ok(),
            n == roots@.len(),
            body@.len() == n,
            used@.len() == n,
            roots_valid(s.arena.nodes@, roots@),
            body_items_valid(s.arena.nodes@, body@),
        decreases n - i,
    {
        turn(s, &body, k, &used, &bound);
        if let Some(j) = pick(s, &body, &none, k, &used, &bound, i > 0) {
            k.bind(s, roots[j], &bound);
            mark(s, roots[j], &mut bound);
            used.set(j, true);
            turned.push(roots[j]);
        }
        i += 1;
    }
    // The built-ins last.
    i = 0;
    while i < n
        invariant
            n == roots@.len(),
            used@.len() == n,
        decreases n - i,
    {
        if !used[i] {
            turned.push(roots[i]);
        }
        i += 1;
    }
    turned
}

fn naf_run(
    s: &ETerms,
    pats: &mut Vec<EPat>,
    roots: &Vec<usize>,
    flags: &Vec<bool>,
    Ghost(b): Ghost<Set<nat>>,
    nv: usize,
    k: &mut ESkew,
) -> (r: Option<Vec<EGoal>>)
    requires
        terms_ok(s),
        old(k).ok(),
        pats_ok(old(pats)@),
        roots_valid(s.arena.nodes@, roots@),
        flags@.len() == nv,
        set_of(flags@, b),
        forall|q: int, x: nat|
            0 <= q < roots@.len() && #[trigger] vars(term_of(s.arena.nodes@, roots@[q])).contains(x)
                ==> x < nv,
    ensures
        final(k).ok(),
        old(pats)@.is_prefix_of(final(pats)@),
        pats_ok(final(pats)@),
        r matches Some(g) ==> {
            &&& goals_ok(s.arena.nodes@, final(pats)@, g@, 0, b)
            &&& conj_safe(goal_terms(s.arena.nodes@, g@), b)
            &&& covers(goal_roots(g@), roots@)
            &&& covers(roots@, goal_roots(g@))
        },
{
    let ghost nodes = s.arena.nodes@;
    let turned = naf_turn(s, roots, flags, k);
    proof {
        prefix_refl(pats@);
    }
    if !within(&turned, roots) || !within(roots, &turned) {
        return None;
    }
    proof {
        assert forall|q: int| 0 <= q < turned@.len() implies turned@[q] < nodes.len() by {
            assert(roots@.contains(turned@[q]));
        }
        assert forall|q: int, x: nat|
            0 <= q < turned@.len() && #[trigger] vars(term_of(nodes, turned@[q])).contains(
                x,
            ) implies x < nv by {
            assert(roots@.contains(turned@[q]));
            let p = choose|p: int| 0 <= p < roots@.len() && roots@[p] == turned@[q];
            assert(vars(term_of(nodes, roots@[p])).contains(x));
        }
    }
    let mut goals: Vec<EGoal> = Vec::with_capacity(turned.len());
    if !naf_goals(s, pats, &turned, 0, flags, Ghost(b), nv, &mut goals) {
        return None;
    }
    proof {
        assert(goal_roots(goals@) =~= turned@);
        assert(goal_terms(nodes, goals@).skip(0) =~= goal_terms(nodes, goals@));
    }
    Some(goals)
}

// The rule of a group (contract wfc D5); None = the kernel's own defect.
pub fn plan(s: &ETerms, pats: &mut Vec<EPat>, g: EGroup, w: &Vec<EWeight>, k: &mut ESkew) -> (r:
    Option<ERule>)
    requires
        terms_ok(s),
        old(k).ok(),
        pats_ok(old(pats)@),
        group_ok(s.arena.nodes@, g),
    ensures
        final(k).ok(),
        old(pats)@.is_prefix_of(final(pats)@),
        pats_ok(final(pats)@),
        r matches Some(r) ==> rule_ok(s.arena.nodes@, final(pats)@, r) && group_of(r) == g,
{
    let ghost nodes = s.arena.nodes@;
    let nv = g.nv;
    let (pos, flags) = match order(s, pats, &g.body, w, k, nv) {
        Some(x) => x,
        None => {
            return None;
        },
    };
    let tests = tests_of(s, &g.body);
    let ghost b0 = pos_vars(nodes, pos@);
    proof {
        assert forall|t: int| 0 <= t < tests@.len() implies tests@[t] < nodes.len() by {
            assert(stands(g.body@, tests@[t]));
            let j = choose|j: int|
                0 <= j < g.body@.len() && #[trigger] is_lit(g.body@[j], tests@[t]);
            assert(body_item_valid(nodes, &g.body@[j]));
        }
        assert forall|t: int, x: nat|
            0 <= t < tests@.len() && #[trigger] vars(term_of(nodes, tests@[t])).contains(
                x,
            ) implies x < nv by {
            assert(stands(g.body@, tests@[t]));
            let j = choose|j: int|
                0 <= j < g.body@.len() && #[trigger] is_lit(g.body@[j], tests@[t]);
            assert(item_vars(body_item_view(nodes, &g.body@[j])).contains(x));
        }
    }
    let bound = match tests_bind(s, &tests, &flags, Ghost(b0), nv) {
        Some(f) => f,
        None => {
            return None;
        },
    };
    let ghost bs = binders(body_items_view(nodes, g.body@));
    proof {
        assert forall|j: int| 0 <= j < g.body@.len() implies dealt(
            nodes,
            #[trigger] g.body@[j],
            pos@,
            tests@,
        ) by {
            assert(tested(nodes, g.body@[j], tests@));
            if g.body@[j] is Pos {
                assert(cand(nodes, g.body@, j) ==> runs(pos@, g.body@[j]->Pos_root));
            }
        }
        binders_are(nodes, g.body@, pos@, tests@);
    }
    let ghost p0 = pats@;
    let mut nafs: Vec<ENaf> = Vec::new();
    let mut j = 0usize;
    proof {
        prefix_refl(pats@);
    }
    while j < g.body.len()
        invariant
            terms_ok(s),
            k.ok(),
            nodes == s.arena.nodes@,
            old(pats)@.is_prefix_of(p0),
            p0.is_prefix_of(pats@),
            pats_ok(pats@),
            group_ok(nodes, g),
            nv == g.nv,
            j <= g.body@.len(),
            bound@.len() == nv,
            bs == binders(body_items_view(nodes, g.body@)),
            set_of(bound@, bs),
            forall|k: int|
                0 <= k < nafs@.len() ==> naf_ok(nodes, pats@, g.body@, #[trigger] nafs@[k]),
            forall|q: int|
                0 <= q < j && #[trigger] g.body@[q] is Naf ==> exists|k: int|
                    0 <= k < nafs@.len() && (#[trigger] nafs@[k]).at == q,
        decreases g.body@.len() - j,
    {
        let ghost (n0, p1) = (nafs@, pats@);
        assert(body_item_valid(nodes, &g.body@[j as int]));
        match &g.body[j] {
            EBodyItem::Naf { roots } => {
                proof {
                    assert forall|q: int, x: nat|
                        0 <= q < roots@.len() && #[trigger] vars(
                            term_of(nodes, roots@[q]),
                        ).contains(x) implies x < nv by {
                        let ts = root_terms(nodes, roots@);
                        vars_all_any(ts, x);
                        vars_occurs(ts[q], x);
                        assert(item_vars(body_item_view(nodes, &g.body@[j as int])).contains(x));
                    }
                }
                let mut goals: Vec<EGoal> = Vec::new();
                if !naf_goals(s, pats, roots, 0, &bound, Ghost(bs), nv, &mut goals) {
                    proof {
                        prefix_trans(p0, p1, pats@);
                        prefix_trans(old(pats)@, p0, pats@);
                    }
                    return None;
                }
                let ghost p2 = pats@;
                let run = if k.on() {
                    naf_run(s, pats, roots, &bound, Ghost(bs), nv, k)
                } else {
                    None
                };
                let n = ENaf { at: j, goals, run };
                nafs.push(n);
                proof {
                    prefix_trans(p1, p2, pats@);
                    prefix_trans(p0, p1, pats@);
                    assert(goal_roots(n.goals@) =~= roots@);
                    assert(goal_terms(nodes, n.goals@).skip(0) =~= goal_terms(nodes, n.goals@));
                    goals_pats(nodes, p2, pats@, n.goals@, 0, bs);
                    assert(naf_ok(nodes, pats@, g.body@, n));
                    assert forall|k: int| 0 <= k < nafs@.len() implies naf_ok(
                        nodes,
                        pats@,
                        g.body@,
                        #[trigger] nafs@[k],
                    ) by {
                        if k < n0.len() {
                            assert(nafs@[k] == n0[k]);
                            assert(naf_ok(nodes, p1, g.body@, n0[k]));
                            naf_pats(nodes, p1, pats@, g.body@, n0[k]);
                        }
                    }
                    assert forall|q: int|
                        0 <= q < j + 1 && #[trigger] g.body@[q] is Naf implies exists|k: int|
                        0 <= k < nafs@.len() && (#[trigger] nafs@[k]).at == q by {
                        if q == j {
                            assert(nafs@[n0.len() as int].at == q);
                        } else {
                            let k = choose|k: int| 0 <= k < n0.len() && (#[trigger] n0[k]).at == q;
                            assert(nafs@[k].at == q);
                        }
                    }
                }
            },
            _ => {},
        }
        j += 1;
    }
    let r = ERule { nv, body: g.body, pos, tests, nafs, heads: g.heads, clauses: g.clauses };
    proof {
        prefix_trans(old(pats)@, p0, pats@);
        pos_pats(nodes, p0, pats@, nv, r.pos@);
        assert forall|j: int| 0 <= j < r.body@.len() implies #[trigger] placed(nodes, r, j) by {
            assert(dealt(nodes, g.body@[j], pos@, tests@));
            if g.body@[j] is Naf {
                let k = choose|k: int| 0 <= k < nafs@.len() && (#[trigger] nafs@[k]).at == j;
                assert(r.nafs@[k].at == j);
            }
        }
    }
    Some(r)
}

} // verus!
