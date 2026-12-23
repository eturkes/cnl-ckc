use crate::k2_engine::EBodyItem;
#[cfg(verus_keep_ghost)]
use crate::k2_engine::{body_item_valid, body_item_view, body_items_view, root_terms};
use crate::k2_term::*;
#[cfg(verus_keep_ghost)]
use crate::mc_model::{apply_compose, conj_is_goals, goal_ok, goals_sat};
#[cfg(verus_keep_ghost)]
use crate::mc_safe::{vars_all_any, vars_occurs};
#[cfg(verus_keep_ghost)]
use crate::mc_subst::*;
#[cfg(verus_keep_ghost)]
use crate::wf_compile::group_ok;
use crate::wf_eval::*;
use crate::wf_inst::*;
use crate::wf_join::*;
#[cfg(verus_keep_ghost)]
use crate::wf_plan::*;
use crate::wf_rules::*;
use crate::wf_run::*;
#[cfg(verus_keep_ghost)]
use crate::wf_settled::*;
use crate::wf_terms::*;
#[cfg(verus_keep_ghost)]
use ckc_spec::engine::occurs;
#[cfg(verus_keep_ghost)]
use ckc_spec::model::*;
use ckc_spec::term::Term;
#[cfg(verus_keep_ghost)]
use ckc_spec::term::ground;
use ckc_spec::v1text::{BodyItem, DocClause};
use ckc_spec::wfm::*;
use vstd::prelude::*;

verus! {

// The settled check (contract wfc D4): a status + a rank per fact, proposed by the finder, read once
// against every live instance → `settles`, so the true facts are the well-founded model.
// --- the proposal as a settled envelope ---
pub open spec fn terms_at(nodes: Seq<ENode>, facts: Seq<usize>) -> Seq<Term> {
    Seq::new(facts.len(), |f: int| term_of(nodes, facts[f]))
}

pub open spec fn entry_at(ts: Seq<Term>, t: Term) -> int {
    choose|f: int| 0 <= f < ts.len() && #[trigger] ts[f] == t
}

pub open spec fn failing(ts: Seq<Term>, st: &EState) -> ISet<Term> {
    ISet::new(|t: Term| exists|f: int| 0 <= f < ts.len() && #[trigger] ts[f] == t && !st.holds(f))
}

pub open spec fn settled_by(t: ISet<Term>, ts: Seq<Term>, st: &EState) -> Settled {
    Settled { t, f: failing(ts, st), r: |a: Term| st.level(entry_at(ts, a)) as nat }
}

pub open spec fn settled_of(nodes: Seq<ENode>, facts: Seq<usize>, st: &EState) -> Settled {
    settled_by(passing(nodes, facts, st, EPass::True), terms_at(nodes, facts), st)
}

// What the settled envelope says of fact f.
pub proof fn at_entry(s: &ETerms, facts: Seq<usize>, st: &EState, f: int)
    requires
        terms_ok(s),
        facts_ok(s.arena.nodes@, facts),
        0 <= f < facts.len(),
    ensures
        ({
            let z = settled_of(s.arena.nodes@, facts, st);
            let t = term_of(s.arena.nodes@, facts[f]);
            &&& z.t.contains(t) <==> st.holds(f)
            &&& z.f.contains(t) <==> !st.holds(f)
            &&& (z.r)(t) == st.level(f)
            &&& envelope(z).contains(t)
        }),
{
    let nodes = s.arena.nodes@;
    let ts = terms_at(nodes, facts);
    let t = term_of(nodes, facts[f]);
    assert(ts[f] == t);
    assert forall|e: int| 0 <= e < facts.len() && #[trigger] ts[e] == t implies e == f by {
        assert(term_of(nodes, facts[e]) == t);
        same_node(s, facts[e] as int, facts[f] as int);
    }
    assert(ts[entry_at(ts, t)] == t);
    assert(term_of(nodes, facts[f]) == t && (st.holds(f) ==> passes(st, EPass::True, f)));
    if passing(nodes, facts, st, EPass::True).contains(t) {
        let e = choose|e: int|
            0 <= e < facts.len() && term_of(nodes, #[trigger] facts[e]) == t && passes(
                st,
                EPass::True,
                e,
            );
        assert(ts[e] == t);
    }
}

// Every fact of the envelope has an entry.
pub proof fn entry_in(s: &ETerms, facts: Seq<usize>, st: &EState, t: Term) -> (f: int)
    requires
        envelope(settled_of(s.arena.nodes@, facts, st)).contains(t),
    ensures
        0 <= f < facts.len(),
        term_of(s.arena.nodes@, facts[f]) == t,
{
    let nodes = s.arena.nodes@;
    let ts = terms_at(nodes, facts);
    if failing(ts, st).contains(t) {
        let f = choose|f: int| 0 <= f < ts.len() && #[trigger] ts[f] == t && !st.holds(f);
        assert(term_of(nodes, facts[f]) == t);
    }
    choose|f: int| 0 <= f < facts.len() && term_of(nodes, #[trigger] facts[f]) == t
}

pub proof fn settled_grow(a: &ETerms, b: &ETerms, facts: Seq<usize>, st: &EState)
    requires
        a.arena.nodes@.is_prefix_of(b.arena.nodes@),
        facts_ok(a.arena.nodes@, facts),
    ensures
        settled_of(b.arena.nodes@, facts, st) == settled_of(a.arena.nodes@, facts, st),
{
    let (x, y) = (a.arena.nodes@, b.arena.nodes@);
    passing_grow(x, y, facts, st, EPass::True);
    assert forall|f: int| 0 <= f < facts.len() implies terms_at(y, facts)[f] == terms_at(
        x,
        facts,
    )[f] by {
        assert(facts[f] < x.len());
    }
    assert(terms_at(y, facts) =~= terms_at(x, facts));
}

// --- one negation ---
// Whether the k-th negation of the rule has a witness among the facts that pass.
pub fn finds(
    s: &mut ETerms,
    pats: &Vec<EPat>,
    rules: &Vec<ERule>,
    j: &EJoin,
    st: &EState,
    i: &EInst,
    k: usize,
    pass: EPass,
    fuel: &mut usize,
) -> (r: Result<bool, EResource>)
    requires
        terms_ok(old(s)),
        rules_ok(old(s).arena.nodes@, pats@, rules@),
        solver_ok(old(s).arena.nodes@, pats@, j, st),
        inst_ok(old(s).arena.nodes@, rules@, j.facts@, *i),
        k < rules@[i.rule as int].nafs@.len(),
    ensures
        grown(old(s), final(s)),
        r matches Ok(b) ==> b == exists|t3: Map<nat, Term>| #[trigger]
            extends(t3, i.th@) && goals_sat(
                passing(old(s).arena.nodes@, j.facts@, st, pass),
                goal_terms(old(s).arena.nodes@, rules@[i.rule as int].nafs@[k as int].goals@),
                0,
                t3,
            ),
{
    let ghost nodes = s.arena.nodes@;
    let r = &rules[i.rule];
    let n = &r.nafs[k];
    let ghost gs = goal_terms(nodes, n.goals@);
    let ghost m = passing(nodes, j.facts@, st, pass);
    proof {
        assert(rule_ok(nodes, pats@, *r));
        assert(naf_ok(nodes, pats@, r.body@, *n));
        assert(gs.skip(0) =~= gs);
        naf_below(nodes, pats@, *r, *n);
    }
    let mut out: Vec<ESol> = Vec::new();
    match solve(s, pats, j, &n.goals, 0, &i.sub, Ghost(i.th@), st, pass, true, fuel, &mut out) {
        Err(e) => {
            return Err(e);
        },
        Ok(_) => {},
    }
    proof {
        if out@.len() > 0 {
            let e = out@[0];
            assert(sol_ok(s.arena.nodes@, e, i.sub@.len(), i.th@, m, gs, 0));
            assert(extends(e.th@, i.th@));
        } else {
            assert forall|t3: Map<nat, Term>| #[trigger] extends(t3, i.th@) implies !goals_sat(
                m,
                gs,
                0,
                t3,
            ) by {
                if goals_sat(m, gs, 0, t3) {
                    assert(caught(out@, 0, t3));
                }
            }
        }
    }
    Ok(out.len() > 0)
}

// The goals of a negation read variables of its rule alone.
pub proof fn naf_below(nodes: Seq<ENode>, pats: Seq<EPat>, r: ERule, n: ENaf)
    requires
        rule_ok(nodes, pats, r),
        naf_ok(nodes, pats, r.body@, n),
    ensures
        goals_in(nodes, n.goals@),
        goals_below(nodes, n.goals@, r.nv as nat),
        body_items_view(nodes, r.body@)[n.at as int] == BodyItem::Naf(goal_terms(nodes, n.goals@)),
{
    let g = group_of(r);
    assert(group_ok(nodes, g));
    let roots = r.body@[n.at as int]->Naf_roots;
    assert(body_item_valid(nodes, &g.body@[n.at as int]));
    assert forall|q: int| 0 <= q < n.goals@.len() implies (#[trigger] n.goals@[q]).lit.root
        < nodes.len() by {
        assert(goal_roots(n.goals@)[q] == roots@[q]);
    }
    let ts = goal_terms(nodes, n.goals@);
    assert(ts =~= root_terms(nodes, roots@)) by {
        assert forall|q: int| 0 <= q < ts.len() implies ts[q] == root_terms(nodes, roots@)[q] by {
            assert(goal_roots(n.goals@)[q] == roots@[q]);
        }
    }
    assert(body_items_view(nodes, r.body@)[n.at as int] == body_item_view(
        nodes,
        &r.body@[n.at as int],
    ));
    assert forall|q: int, x: nat| 0 <= q < n.goals@.len() && #[trigger] occurs(x, ts[q]) implies x
        < r.nv by {
        vars_all_any(ts, x);
        assert(item_vars(body_item_view(nodes, &g.body@[n.at as int])).contains(x));
    }
}

// A witness over a valuation = one valuation of the goals that extends it.
proof fn witness_is(gs: Seq<Term>, th: Map<nat, Term>, w: Map<nat, Term>)
    requires
        forall|k: nat| #[trigger] th.contains_key(k) ==> ground(th[k]),
    ensures
        witness(gs, th, w) == apply_all(gs, w.union_prefer_right(th)),
        extends(w.union_prefer_right(th), th),
        extends(w, th) ==> w.union_prefer_right(th) == w,
{
    let u = w.union_prefer_right(th);
    apply_all_index(gs, th);
    apply_all_index(apply_all(gs, th), w);
    apply_all_index(gs, u);
    assert forall|q: int| 0 <= q < gs.len() implies witness(gs, th, w)[q] == apply_all(
        gs,
        u,
    )[q] by {
        apply_compose(gs[q], th, w);
    }
    assert(witness(gs, th, w) =~= apply_all(gs, u));
    if extends(w, th) {
        assert forall|k: nat| #[trigger]
            u.contains_key(k) == w.contains_key(k) && (w.contains_key(k) ==> u[k] == w[k]) by {
            if th.contains_key(k) {
                assert(w.contains_key(k));
            }
        }
        assert(u =~= w);
    }
}

proof fn no_witness_holds(
    s: &ETerms,
    facts: Seq<usize>,
    st: &EState,
    gs: Seq<Term>,
    th: Map<nat, Term>,
    n: usize,
)
    requires
        terms_ok(s),
        facts_ok(s.arena.nodes@, facts),
        forall|k: nat| #[trigger] th.contains_key(k) ==> ground(th[k]),
        forall|t3: Map<nat, Term>| #[trigger]
            extends(t3, th) ==> !goals_sat(
                passing(s.arena.nodes@, facts, st, EPass::NotFalseBelow(n)),
                gs,
                0,
                t3,
            ),
    ensures
        holds_below(settled_of(s.arena.nodes@, facts, st), BodyItem::Naf(gs), th, n as nat),
{
    let nodes = s.arena.nodes@;
    let z = settled_of(nodes, facts, st);
    let m = passing(nodes, facts, st, EPass::NotFalseBelow(n));
    assert forall|w: Map<nat, Term>| #[trigger]
        conj_holds(envelope(z), witness(gs, th, w)) implies exists|k: int|
        0 <= k < witness(gs, th, w).len() && !builtin(#[trigger] witness(gs, th, w)[k])
            && z.f.contains(witness(gs, th, w)[k]) && (z.r)(witness(gs, th, w)[k]) < n by {
        let u = w.union_prefer_right(th);
        witness_is(gs, th, w);
        conj_is_goals(envelope(z), gs, u);
        apply_all_index(gs, u);
        let ws = witness(gs, th, w);
        if forall|k: int|
            0 <= k < ws.len() && !builtin(#[trigger] ws[k]) ==> !(z.f.contains(ws[k]) && (z.r)(
                ws[k],
            ) < n) {
            assert forall|q: int| 0 <= q < gs.len() implies #[trigger] goal_ok(m, gs[q], u) by {
                assert(goal_ok(envelope(z), gs[q], u));
                assert(ws[q] == apply(gs[q], u));
                if !builtin(ws[q]) {
                    let f = entry_in(s, facts, st, ws[q]);
                    at_entry(s, facts, st, f);
                    assert(passes(st, EPass::NotFalseBelow(n), f));
                    assert(term_of(nodes, facts[f]) == ws[q]);
                    assert(m.contains(ws[q]));
                }
            }
            assert(goals_sat(m, gs, 0, u));
            assert(false);
        }
    }
}

proof fn witness_refutes(
    s: &ETerms,
    facts: Seq<usize>,
    st: &EState,
    gs: Seq<Term>,
    th: Map<nat, Term>,
    n: usize,
    t3: Map<nat, Term>,
)
    requires
        terms_ok(s),
        facts_ok(s.arena.nodes@, facts),
        forall|k: nat| #[trigger] th.contains_key(k) ==> ground(th[k]),
        extends(t3, th),
        goals_sat(passing(s.arena.nodes@, facts, st, EPass::TrueBelow(n)), gs, 0, t3),
    ensures
        refutes(settled_of(s.arena.nodes@, facts, st), BodyItem::Naf(gs), th, n as nat),
{
    let nodes = s.arena.nodes@;
    let z = settled_of(nodes, facts, st);
    let m = passing(nodes, facts, st, EPass::TrueBelow(n));
    witness_is(gs, th, t3);
    apply_all_index(gs, t3);
    let ws = witness(gs, th, t3);
    assert forall|q: int| 0 <= q < gs.len() implies #[trigger] goal_ok(z.t, gs[q], t3) && (!builtin(
        ws[q],
    ) ==> (z.r)(ws[q]) < n) by {
        assert(goal_ok(m, gs[q], t3));
        assert(ws[q] == apply(gs[q], t3));
        if !builtin(ws[q]) {
            let f = choose|f: int|
                0 <= f < facts.len() && term_of(nodes, #[trigger] facts[f]) == ws[q] && passes(
                    st,
                    EPass::TrueBelow(n),
                    f,
                );
            at_entry(s, facts, st, f);
        }
    }
    conj_is_goals(z.t, gs, t3);
    let it = BodyItem::Naf(gs);
    assert(it->Naf_0 == gs);
    assert(conj_holds(z.t, witness(gs, th, t3)));
    assert forall|k: int| 0 <= k < ws.len() && !builtin(#[trigger] ws[k]) implies (z.r)(ws[k])
        < n by {
        assert(goal_ok(z.t, gs[k], t3));
    }
}

// --- one instance ---
// The whole body holds on facts settled below n.
pub open spec fn body_below_n(z: Settled, body: Seq<BodyItem>, th: Map<nat, Term>, n: nat) -> bool {
    forall|q: int| 0 <= q < body.len() ==> #[trigger] holds_below(z, body[q], th, n)
}

pub open spec fn refuted_at(z: Settled, body: Seq<BodyItem>, th: Map<nat, Term>, n: nat) -> bool {
    exists|q: int| 0 <= q < body.len() && #[trigger] refutes(z, body[q], th, n)
}

proof fn sub_ground(nodes: Seq<ENode>, sub: Seq<Option<usize>>, th: Map<nat, Term>)
    requires
        sub_ok(nodes, sub, th),
    ensures
        forall|k: nat| #[trigger] th.contains_key(k) ==> ground(th[k]),
{
}

// Every positive reads a true fact below n.
fn reads_true(st: &EState, i: &EInst, n: usize, Ghost(len): Ghost<int>) -> (r: bool)
    requires
        forall|p: int| 0 <= p < i.from@.len() ==> #[trigger] i.from@[p] < len,
        st.covers(len),
    ensures
        r ==> forall|p: int|
            0 <= p < i.from@.len() ==> st.holds(#[trigger] i.from@[p] as int) && st.level(
                i.from@[p] as int,
            ) < n,
{
    let mut p = 0usize;
    while p < i.from.len()
        invariant
            p <= i.from@.len(),
            forall|q: int| 0 <= q < i.from@.len() ==> #[trigger] i.from@[q] < len,
            st.covers(len),
            forall|q: int|
                0 <= q < p ==> st.holds(#[trigger] i.from@[q] as int) && st.level(i.from@[q] as int)
                    < n,
        decreases i.from@.len() - p,
    {
        let f = i.from[p];
        if !(st.is(f) && st.rank(f) < n) {
            return false;
        }
        p += 1;
    }
    true
}

// Whether the instance founds a head at rank n (contract wfc D4).
pub fn supports(
    s: &mut ETerms,
    pats: &Vec<EPat>,
    rules: &Vec<ERule>,
    j: &EJoin,
    st: &EState,
    i: &EInst,
    n: usize,
    fuel: &mut usize,
) -> (r: Result<bool, EResource>)
    requires
        terms_ok(old(s)),
        rules_ok(old(s).arena.nodes@, pats@, rules@),
        solver_ok(old(s).arena.nodes@, pats@, j, st),
        inst_ok(old(s).arena.nodes@, rules@, j.facts@, *i),
    ensures
        grown(old(s), final(s)),
        r matches Ok(true) ==> body_below_n(
            settled_of(old(s).arena.nodes@, j.facts@, st),
            body_of(old(s).arena.nodes@, rules@[i.rule as int]),
            i.th@,
            n as nat,
        ),
{
    let ghost s0 = *s;
    let ghost nodes = s.arena.nodes@;
    let ghost z = settled_of(nodes, j.facts@, st);
    let r = &rules[i.rule];
    proof {
        grown_refl(s);
        assert(rule_ok(nodes, pats@, *r));
        sub_ground(nodes, i.sub@, i.th@);
    }
    if !reads_true(st, i, n, Ghost(j.facts@.len() as int)) {
        return Ok(false);
    }
    let mut k = 0usize;
    while k < r.nafs.len()
        invariant
            s0 == *old(s),
            grown(&s0, s),
            terms_ok(s),
            terms_ok(&s0),
            nodes == s0.arena.nodes@,
            z == settled_of(nodes, j.facts@, st),
            *r == rules@[i.rule as int],
            i.rule < rules@.len(),
            rules_ok(nodes, pats@, rules@),
            rule_ok(nodes, pats@, *r),
            solver_ok(nodes, pats@, j, st),
            inst_ok(nodes, rules@, j.facts@, *i),
            forall|x: nat| #[trigger] i.th@.contains_key(x) ==> ground(i.th@[x]),
            k <= r.nafs@.len(),
            forall|q: int|
                0 <= q < k ==> holds_below(
                    z,
                    BodyItem::Naf(goal_terms(nodes, (#[trigger] r.nafs@[q]).goals@)),
                    i.th@,
                    n as nat,
                ),
        decreases r.nafs@.len() - k,
    {
        let ghost s1 = *s;
        proof {
            solver_grow(&s0, s, pats@, rules@, j, st, *i);
        }
        let found = finds(s, pats, rules, j, st, i, k, EPass::NotFalseBelow(n), fuel);
        proof {
            grown_trans(&s0, &s1, s);
        }
        match found {
            Err(e) => {
                return Err(e);
            },
            Ok(true) => {
                return Ok(false);
            },
            Ok(false) => {},
        }
        proof {
            let gs = goal_terms(nodes, r.nafs@[k as int].goals@);
            naf_terms(&s0, s1.arena.nodes@, pats@, *r, k as int);
            passing_grow(nodes, s1.arena.nodes@, j.facts@, st, EPass::NotFalseBelow(n));
            no_witness_holds(&s0, j.facts@, st, gs, i.th@, n);
        }
        k += 1;
    }
    proof {
        let body = body_of(nodes, *r);
        assert forall|q: int| 0 <= q < body.len() implies #[trigger] holds_below(
            z,
            body[q],
            i.th@,
            n as nat,
        ) by {
            assert(placed(nodes, *r, q));
            assert(body[q] == body_item_view(nodes, &r.body@[q]));
            match r.body@[q] {
                EBodyItem::Pos { root } => {
                    assert(body_item_valid(nodes, &group_of(*r).body@[q]));
                    pos_holds(&s0, pats@, rules@, j.facts@, st, *i, root, n);
                },
                _ => {
                    let k = choose|k: int|
                        0 <= k < r.nafs@.len() && (#[trigger] r.nafs@[k]).at == q;
                    assert(naf_ok(nodes, pats@, r.body@, r.nafs@[k]));
                    naf_below(nodes, pats@, *r, r.nafs@[k]);
                },
            }
        }
    }
    Ok(true)
}

// The solver's premises at a later size of the store.
pub proof fn solver_grow(
    a: &ETerms,
    b: &ETerms,
    pats: Seq<EPat>,
    rules: Seq<ERule>,
    j: &EJoin,
    st: &EState,
    i: EInst,
)
    requires
        terms_ok(a),
        grown(a, b),
        rules_ok(a.arena.nodes@, pats, rules),
        solver_ok(a.arena.nodes@, pats, j, st),
        inst_ok(a.arena.nodes@, rules, j.facts@, i),
    ensures
        rules_ok(b.arena.nodes@, pats, rules),
        solver_ok(b.arena.nodes@, pats, j, st),
        inst_ok(b.arena.nodes@, rules, j.facts@, i),
{
    let nodes = b.arena.nodes@;
    rules_grow(a, nodes, pats, rules);
    index_grow(a, nodes, pats, j.facts@, j.facts@.len() as int, &j.ix);
    prefix_refl(j.facts@);
    inst_grow(a, nodes, pats, rules, j.facts@, j.facts@, i);
}

proof fn naf_terms(s: &ETerms, b: Seq<ENode>, pats: Seq<EPat>, r: ERule, k: int)
    requires
        terms_ok(s),
        s.arena.nodes@.is_prefix_of(b),
        rule_ok(s.arena.nodes@, pats, r),
        0 <= k < r.nafs@.len(),
    ensures
        goal_terms(b, r.nafs@[k].goals@) == goal_terms(s.arena.nodes@, r.nafs@[k].goals@),
{
    let n = r.nafs@[k];
    assert(naf_ok(s.arena.nodes@, pats, r.body@, n));
    naf_below(s.arena.nodes@, pats, r, n);
    terms_same(s.arena.nodes@, b, n.goals@);
}

// A positive item of the body holds below n once the instance's facts are true below n.
proof fn pos_holds(
    s: &ETerms,
    pats: Seq<EPat>,
    rules: Seq<ERule>,
    facts: Seq<usize>,
    st: &EState,
    i: EInst,
    root: usize,
    n: usize,
)
    requires
        terms_ok(s),
        rules_ok(s.arena.nodes@, pats, rules),
        facts_ok(s.arena.nodes@, facts),
        inst_ok(s.arena.nodes@, rules, facts, i),
        root < s.arena.nodes@.len(),
        if builtin(term_of(s.arena.nodes@, root)) {
            rules[i.rule as int].tests@.contains(root)
        } else {
            runs(rules[i.rule as int].pos@, root)
        },
        forall|p: int|
            0 <= p < i.from@.len() ==> st.holds(#[trigger] i.from@[p] as int) && st.level(
                i.from@[p] as int,
            ) < n,
    ensures
        holds_below(
            settled_of(s.arena.nodes@, facts, st),
            BodyItem::Pos(term_of(s.arena.nodes@, root)),
            i.th@,
            n as nat,
        ),
{
    let nodes = s.arena.nodes@;
    let r = rules[i.rule as int];
    let t = term_of(nodes, root);
    assert(rule_ok(nodes, pats, r));
    if builtin(t) {
        let q = choose|q: int| 0 <= q < r.tests@.len() && r.tests@[q] == root;
        let ts = root_terms(nodes, r.tests@);
        assert(ts[q] == t);
        assert(goal_ok(ISet::<Term>::empty(), ts[q], i.th@));
        builtin_apply_iff(t, i.th@);
    } else {
        let p = choose|p: int| 0 <= p < r.pos@.len() && (#[trigger] r.pos@[p]).root == root;
        let f = i.from@[p] as int;
        assert(f < facts.len());
        assert(apply(t, i.th@) == term_of(nodes, facts[f]));
        at_entry(s, facts, st, f);
        pos_comp(nodes, pats, r, p);
        builtin_apply_iff(t, i.th@);
    }
}

pub proof fn pos_comp(nodes: Seq<ENode>, pats: Seq<EPat>, r: ERule, p: int)
    requires
        rule_ok(nodes, pats, r),
        0 <= p < r.pos@.len(),
    ensures
        term_of(nodes, r.pos@[p].root) is Comp,
        !builtin(term_of(nodes, r.pos@[p].root)),
{
    assert(pos_ok(nodes, pats, r.nv, r.pos@));
    assert(pat_ok(
        nodes,
        pats[r.pos@[p].pat as int],
        r.pos@[p].root,
        |x: nat| bound_by(nodes, r.pos@, p, x),
    ));
}

// The first positive that reads a false fact settled no later than n.
fn reads_false(st: &EState, i: &EInst, n: usize, Ghost(len): Ghost<int>) -> (r: Option<usize>)
    requires
        forall|p: int| 0 <= p < i.from@.len() ==> #[trigger] i.from@[p] < len,
        st.covers(len),
    ensures
        r matches Some(p) ==> p < i.from@.len() && !st.holds(i.from@[p as int] as int) && st.level(
            i.from@[p as int] as int,
        ) <= n,
{
    let mut p = 0usize;
    while p < i.from.len()
        invariant
            p <= i.from@.len(),
            forall|q: int| 0 <= q < i.from@.len() ==> #[trigger] i.from@[q] < len,
            st.covers(len),
        decreases i.from@.len() - p,
    {
        let f = i.from[p];
        if !st.is(f) && st.rank(f) <= n {
            return Some(p);
        }
        p += 1;
    }
    None
}

// Whether a body item refutes the instance for a head settled false at n.
pub fn refuted(
    s: &mut ETerms,
    pats: &Vec<EPat>,
    rules: &Vec<ERule>,
    j: &EJoin,
    st: &EState,
    i: &EInst,
    n: usize,
    fuel: &mut usize,
) -> (r: Result<bool, EResource>)
    requires
        terms_ok(old(s)),
        rules_ok(old(s).arena.nodes@, pats@, rules@),
        solver_ok(old(s).arena.nodes@, pats@, j, st),
        inst_ok(old(s).arena.nodes@, rules@, j.facts@, *i),
    ensures
        grown(old(s), final(s)),
        r matches Ok(true) ==> refuted_at(
            settled_of(old(s).arena.nodes@, j.facts@, st),
            body_of(old(s).arena.nodes@, rules@[i.rule as int]),
            i.th@,
            n as nat,
        ),
{
    let ghost s0 = *s;
    let ghost nodes = s.arena.nodes@;
    let ghost z = settled_of(nodes, j.facts@, st);
    let r = &rules[i.rule];
    let ghost body = body_of(nodes, *r);
    proof {
        grown_refl(s);
        assert(rule_ok(nodes, pats@, *r));
        sub_ground(nodes, i.sub@, i.th@);
    }
    if let Some(p) = reads_false(st, i, n, Ghost(j.facts@.len() as int)) {
        proof {
            let l = r.pos@[p as int].root;
            assert(stands(r.body@, l));
            let q = choose|q: int| 0 <= q < r.body@.len() && #[trigger] is_lit(r.body@[q], l);
            assert(body[q] == body_item_view(nodes, &r.body@[q]));
            pos_comp(nodes, pats@, *r, p as int);
            builtin_apply_iff(term_of(nodes, l), i.th@);
            let f = i.from@[p as int] as int;
            assert(apply(term_of(nodes, l), i.th@) == term_of(nodes, j.facts@[f]));
            at_entry(s, j.facts@, st, f);
            assert(refutes(z, body[q], i.th@, n as nat));
        }
        return Ok(true);
    }
    let mut k = 0usize;
    while k < r.nafs.len()
        invariant
            s0 == *old(s),
            grown(&s0, s),
            terms_ok(s),
            terms_ok(&s0),
            nodes == s0.arena.nodes@,
            z == settled_of(nodes, j.facts@, st),
            *r == rules@[i.rule as int],
            body == body_of(nodes, *r),
            i.rule < rules@.len(),
            rules_ok(nodes, pats@, rules@),
            rule_ok(nodes, pats@, *r),
            solver_ok(nodes, pats@, j, st),
            inst_ok(nodes, rules@, j.facts@, *i),
            forall|x: nat| #[trigger] i.th@.contains_key(x) ==> ground(i.th@[x]),
            k <= r.nafs@.len(),
        decreases r.nafs@.len() - k,
    {
        let ghost s1 = *s;
        proof {
            solver_grow(&s0, s, pats@, rules@, j, st, *i);
        }
        let found = finds(s, pats, rules, j, st, i, k, EPass::TrueBelow(n), fuel);
        proof {
            grown_trans(&s0, &s1, s);
        }
        match found {
            Err(e) => {
                return Err(e);
            },
            Ok(true) => {
                proof {
                    let nf = r.nafs@[k as int];
                    let gs = goal_terms(nodes, nf.goals@);
                    naf_terms(&s0, s1.arena.nodes@, pats@, *r, k as int);
                    passing_grow(nodes, s1.arena.nodes@, j.facts@, st, EPass::TrueBelow(n));
                    let m = passing(nodes, j.facts@, st, EPass::TrueBelow(n));
                    let t3 = choose|t3: Map<nat, Term>| #[trigger]
                        extends(t3, i.th@) && goals_sat(m, gs, 0, t3);
                    witness_refutes(&s0, j.facts@, st, gs, i.th@, n, t3);
                    assert(naf_ok(nodes, pats@, r.body@, nf));
                    naf_below(nodes, pats@, *r, nf);
                    assert(refutes(z, body[nf.at as int], i.th@, n as nat));
                }
                return Ok(true);
            },
            Ok(false) => {},
        }
        k += 1;
    }
    Ok(false)
}

} // verus!
