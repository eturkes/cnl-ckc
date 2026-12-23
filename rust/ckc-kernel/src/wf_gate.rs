#[cfg(verus_keep_ghost)]
use crate::k2_engine::{EBodyItem, body_item_view, body_items_view};
use crate::k2_term::*;
#[cfg(verus_keep_ghost)]
use crate::mc_model::{goal_ok, goals_sat};
#[cfg(verus_keep_ghost)]
use crate::mc_subst::*;
#[cfg(verus_keep_ghost)]
use crate::wf_abs::{below, clause_gated, goals_in as all_in, passes as ranked, reads_in};
#[cfg(verus_keep_ghost)]
use crate::wf_check::{at_entry, naf_below, settled_of, terms_at};
use crate::wf_compile::EStop;
#[cfg(verus_keep_ghost)]
use crate::wf_compile::clause_at;
use crate::wf_eval::*;
use crate::wf_inst::*;
use crate::wf_join::*;
#[cfg(verus_keep_ghost)]
use crate::wf_plan::*;
use crate::wf_rules::*;
use crate::wf_run::*;
use crate::wf_terms::*;
use crate::wf_verdict::{MAX_WORK, entry_of};
#[cfg(verus_keep_ghost)]
use ckc_spec::engine::occurs;
#[cfg(verus_keep_ghost)]
use ckc_spec::model::{apply, binders, builtin, conj_safe};
use ckc_spec::term::Term;
use ckc_spec::v1text::BodyItem;
use vstd::prelude::*;

verus! {

// The static gate's check (contract wfc D7): one level per abstract fact, read once against every
// live instance → `clause_gated` for each rule's clauses.
pub open spec fn held(ts: Seq<Term>) -> ISet<Term> {
    ISet::new(|t: Term| ts.contains(t))
}

// --- what each negation reads ---
// Goal `goal` of negation `naf` of the instance's rule reads `fact` in some witness.
pub struct EWit {
    pub inst: usize,
    pub fact: usize,
    pub naf: usize,
    pub goal: usize,
}

pub open spec fn wits_in(wits: Seq<EWit>, facts: int, insts: int) -> bool {
    forall|z: int| 0 <= z < wits.len() ==> (#[trigger] wits[z]).fact < facts && wits[z].inst < insts
}

pub open spec fn wit_at(ts: Seq<Term>, wits: Seq<EWit>, i: int, t: Term) -> bool {
    exists|z: int|
        0 <= z < wits.len() && (#[trigger] wits[z]).inst == i && wits[z].fact < ts.len()
            && ts[wits[z].fact as int] == t
}

// Every fact that a witness of the negation gs reads under th is listed.
pub open spec fn goals_listed(
    ts: Seq<Term>,
    wits: Seq<EWit>,
    i: int,
    gs: Seq<Term>,
    th: Map<nat, Term>,
) -> bool {
    forall|w: Map<nat, Term>, q: int|
        #![trigger all_in(held(ts), gs, w), gs[q]]
        extends(w, th) && all_in(held(ts), gs, w) && 0 <= q < gs.len() ==> wit_at(
            ts,
            wits,
            i,
            apply(gs[q], w),
        )
}

pub open spec fn inst_listed(
    nodes: Seq<ENode>,
    rules: Seq<ERule>,
    ts: Seq<Term>,
    wits: Seq<EWit>,
    i: int,
    inst: EInst,
) -> bool {
    forall|k: int|
        0 <= k < rules[inst.rule as int].nafs@.len() ==> goals_listed(
            ts,
            wits,
            i,
            goal_terms(nodes, (#[trigger] rules[inst.rule as int].nafs@[k]).goals@),
            inst.th@,
        )
}

proof fn wit_waits(ts: Seq<Term>, a: Seq<EWit>, b: Seq<EWit>, i: int, t: Term)
    requires
        a.is_prefix_of(b),
        wit_at(ts, a, i, t),
    ensures
        wit_at(ts, b, i, t),
{
    let z = choose|z: int|
        0 <= z < a.len() && (#[trigger] a[z]).inst == i && a[z].fact < ts.len()
            && ts[a[z].fact as int] == t;
    assert(b[z] == a[z]);
}

proof fn goals_wait(
    ts: Seq<Term>,
    a: Seq<EWit>,
    b: Seq<EWit>,
    i: int,
    gs: Seq<Term>,
    th: Map<nat, Term>,
)
    requires
        a.is_prefix_of(b),
        goals_listed(ts, a, i, gs, th),
    ensures
        goals_listed(ts, b, i, gs, th),
{
    assert forall|w: Map<nat, Term>, q: int|
        #![trigger all_in(held(ts), gs, w), gs[q]]
        extends(w, th) && all_in(held(ts), gs, w) && 0 <= q < gs.len() implies wit_at(
        ts,
        b,
        i,
        apply(gs[q], w),
    ) by {
        wit_waits(ts, a, b, i, apply(gs[q], w));
    }
}

fn no_tests(goals: &Vec<EGoal>) -> (r: bool)
    ensures
        r ==> forall|q: int| 0 <= q < goals@.len() ==> !(#[trigger] goals@[q]).test,
{
    let mut q = 0usize;
    while q < goals.len()
        invariant
            q <= goals@.len(),
            forall|p: int| 0 <= p < q ==> !(#[trigger] goals@[p]).test,
        decreases goals@.len() - q,
    {
        if goals[q].test {
            return false;
        }
        q += 1;
    }
    true
}

// With every fact passing, a conjunction over the table = its goals in it.
proof fn all_is_sat(
    s: &ETerms,
    pats: Seq<EPat>,
    j: &EJoin,
    st: &EState,
    goals: Seq<EGoal>,
    b: Set<nat>,
    w: Map<nat, Term>,
)
    requires
        terms_ok(s),
        facts_ok(s.arena.nodes@, j.facts@),
        goals_ok(s.arena.nodes@, pats, goals, 0, b),
        forall|q: int| 0 <= q < goals.len() ==> !(#[trigger] goals[q]).test,
    ensures
        all_in(held(terms_at(s.arena.nodes@, j.facts@)), goal_terms(s.arena.nodes@, goals), w)
            ==> goals_sat(
            passing(s.arena.nodes@, j.facts@, st, EPass::NotFalseBelow(0)),
            goal_terms(s.arena.nodes@, goals),
            0,
            w,
        ),
{
    let nodes = s.arena.nodes@;
    let ts = terms_at(nodes, j.facts@);
    let gs = goal_terms(nodes, goals);
    let m = passing(nodes, j.facts@, st, EPass::NotFalseBelow(0));
    if all_in(held(ts), gs, w) {
        assert forall|q: int| 0 <= q < gs.len() implies #[trigger] goal_ok(m, gs[q], w) by {
            goal_plain(nodes, pats, goals, 0, b, q);
            assert(held(ts).contains(apply(gs[q], w)));
            let f = choose|f: int| 0 <= f < ts.len() && ts[f] == apply(gs[q], w);
            assert(term_of(nodes, j.facts@[f]) == ts[f]);
            terms_arena(s);
            reveal(node_ok);
            assert(node_ok(nodes, j.facts@[f] as int));
            builtin_apply_iff(gs[q], w);
            assert(passes(st, EPass::NotFalseBelow(0), f));
            assert(m.contains(apply(gs[q], w)));
        }
    }
}

// A goal that is no test reads the table.
proof fn goal_plain(
    nodes: Seq<ENode>,
    pats: Seq<EPat>,
    goals: Seq<EGoal>,
    k: int,
    b: Set<nat>,
    q: int,
)
    requires
        0 <= k <= q < goals.len(),
        goals_ok(nodes, pats, goals, k, b),
    ensures
        goals[q].test == builtin(term_of(nodes, goals[q].lit.root)),
        term_of(nodes, goals[q].lit.root) is Comp,
    decreases q - k,
{
    if k < q {
        let t = term_of(nodes, goals[k].lit.root);
        goal_plain(nodes, pats, goals, k + 1, b.union(ckc_spec::model::binds(t)), q);
    }
}

// --- a negation's goals in the gate's order ---
spec fn same_terms(gs: Seq<Term>, rs: Seq<Term>) -> bool {
    &&& forall|q: int| 0 <= q < gs.len() ==> rs.contains(#[trigger] gs[q])
    &&& forall|q: int| 0 <= q < rs.len() ==> gs.contains(#[trigger] rs[q])
}

proof fn covers_terms(nodes: Seq<ENode>, a: Seq<EGoal>, b: Seq<EGoal>)
    requires
        covers(goal_roots(a), goal_roots(b)),
    ensures
        forall|q: int|
            0 <= q < a.len() ==> goal_terms(nodes, b).contains(#[trigger] goal_terms(nodes, a)[q]),
{
    assert forall|q: int| 0 <= q < a.len() implies goal_terms(nodes, b).contains(
        #[trigger] goal_terms(nodes, a)[q],
    ) by {
        assert(goal_roots(b).contains(goal_roots(a)[q]));
        let p = choose|p: int| 0 <= p < goal_roots(b).len() && goal_roots(b)[p] == goal_roots(a)[q];
        assert(goal_terms(nodes, b)[p] == goal_terms(nodes, a)[q]);
    }
}

proof fn run_is(nodes: Seq<ENode>, pats: Seq<EPat>, r: ERule, n: ENaf, run: Seq<EGoal>)
    requires
        rule_ok(nodes, pats, r),
        naf_ok(nodes, pats, r.body@, n),
        run == (match n.run {
            Some(g) => g@,
            None => n.goals@,
        }),
    ensures
        goals_ok(nodes, pats, run, 0, binders(body_items_view(nodes, r.body@))),
        conj_safe(goal_terms(nodes, run), binders(body_items_view(nodes, r.body@))),
        goals_in(nodes, run),
        goals_below(nodes, run, r.nv as nat),
        same_terms(goal_terms(nodes, n.goals@), goal_terms(nodes, run)),
{
    naf_below(nodes, pats, r, n);
    let gs = goal_terms(nodes, n.goals@);
    let rs = goal_terms(nodes, run);
    if n.run is None {
        assert forall|q: int| 0 <= q < gs.len() implies rs.contains(#[trigger] gs[q]) by {}
    } else {
        covers_terms(nodes, n.goals@, run);
        covers_terms(nodes, run, n.goals@);
        assert forall|q: int| 0 <= q < run.len() implies (#[trigger] run[q]).lit.root
            < nodes.len() by {
            assert(goal_roots(n.goals@).contains(goal_roots(run)[q]));
            let p = choose|p: int|
                0 <= p < goal_roots(n.goals@).len() && goal_roots(n.goals@)[p] == goal_roots(
                    run,
                )[q];
            assert(n.goals@[p].lit.root < nodes.len());
        }
        assert forall|q: int, x: nat| 0 <= q < run.len() && #[trigger] occurs(x, rs[q]) implies x
            < r.nv by {
            assert(gs.contains(rs[q]));
            let p = choose|p: int| 0 <= p < gs.len() && gs[p] == rs[q];
            assert(occurs(x, gs[p]));
        }
    }
}

proof fn sat_same(m: ISet<Term>, gs: Seq<Term>, rs: Seq<Term>, th: Map<nat, Term>)
    requires
        same_terms(gs, rs),
        goals_sat(m, rs, 0, th),
    ensures
        goals_sat(m, gs, 0, th),
{
    assert forall|q: int| 0 <= q < gs.len() implies #[trigger] goal_ok(m, gs[q], th) by {
        let p = choose|p: int| 0 <= p < rs.len() && rs[p] == gs[q];
        assert(goal_ok(m, rs[p], th));
    }
}

proof fn all_same(m: ISet<Term>, gs: Seq<Term>, rs: Seq<Term>, w: Map<nat, Term>)
    requires
        same_terms(gs, rs),
        all_in(m, gs, w),
    ensures
        all_in(m, rs, w),
{
    assert forall|q: int| 0 <= q < rs.len() implies m.contains(apply(rs[q], w)) by {
        let p = choose|p: int| 0 <= p < gs.len() && gs[p] == rs[q];
        assert(m.contains(apply(gs[p], w)));
    }
}

fn naf_wits(
    s: &mut ETerms,
    pats: &Vec<EPat>,
    rules: &Vec<ERule>,
    j: &EJoin,
    st: &EState,
    i: usize,
    inst: &EInst,
    k: usize,
    fuel: &mut usize,
    wits: &mut Vec<EWit>,
) -> (r: Result<(), EStop>)
    requires
        terms_ok(old(s)),
        rules_ok(old(s).arena.nodes@, pats@, rules@),
        solver_ok(old(s).arena.nodes@, pats@, j, st),
        at_ok(j.facts@, j.at@),
        inst_ok(old(s).arena.nodes@, rules@, j.facts@, *inst),
        k < rules@[inst.rule as int].nafs@.len(),
    ensures
        grown(old(s), final(s)),
        old(wits)@.is_prefix_of(final(wits)@),
        forall|z: int|
            old(wits)@.len() <= z < final(wits)@.len() ==> (#[trigger] final(wits)@[z]).inst == i
                && final(wits)@[z].fact < j.facts@.len(),
        r is Ok ==> goals_listed(
            terms_at(old(s).arena.nodes@, j.facts@),
            final(wits)@,
            i as int,
            goal_terms(old(s).arena.nodes@, rules@[inst.rule as int].nafs@[k as int].goals@),
            inst.th@,
        ),
{
    let ghost (nodes, w0) = (s.arena.nodes@, wits@);
    let r = &rules[inst.rule];
    let n = &r.nafs[k];
    let ghost gs = goal_terms(nodes, n.goals@);
    let ghost m = passing(nodes, j.facts@, st, EPass::NotFalseBelow(0));
    let ghost ts = terms_at(nodes, j.facts@);
    let ghost bs = binders(body_items_view(nodes, r.body@));
    proof {
        assert(rule_ok(nodes, pats@, *r));
        assert(naf_ok(nodes, pats@, r.body@, *n));
        assert(gs.skip(0) =~= gs);
        naf_below(nodes, pats@, *r, *n);
        grown_refl(s);
        prefix_refl(w0);
    }
    let goals = match &n.run {
        Some(g) => g,
        None => &n.goals,
    };
    let ghost rs = goal_terms(nodes, goals@);
    proof {
        run_is(nodes, pats@, *r, *n, goals@);
        assert(rs.skip(0) =~= rs);
    }
    if !no_tests(goals) {
        return Err(EStop::Unsettled);
    }
    let mut out: Vec<ESol> = Vec::new();
    if let Err(e) = solve(
        s,
        pats,
        j,
        goals,
        0,
        &inst.sub,
        Ghost(inst.th@),
        st,
        EPass::NotFalseBelow(0),
        false,
        fuel,
        &mut out,
    ) {
        return Err(EStop::Bound(e));
    }
    let ghost b = s.arena.nodes@;
    let mut e = 0usize;
    while e < out.len()
        invariant
            nodes == old(s).arena.nodes@,
            w0 == old(wits)@,
            terms_ok(s),
            nodes.is_prefix_of(b),
            b.is_prefix_of(s.arena.nodes@),
            n.goals@.len() == gs.len(),
            gs == goal_terms(nodes, n.goals@),
            goals_in(nodes, n.goals@),
            facts_ok(nodes, j.facts@),
            at_ok(j.facts@, j.at@),
            ts == terms_at(nodes, j.facts@),
            m == passing(nodes, j.facts@, st, EPass::NotFalseBelow(0)),
            same_terms(gs, rs),
            forall|x: int|
                0 <= x < out@.len() ==> sol_ok(
                    b,
                    #[trigger] out@[x],
                    inst.sub@.len(),
                    inst.th@,
                    m,
                    rs,
                    0,
                ),
            e <= out@.len(),
            w0.is_prefix_of(wits@),
            forall|z: int|
                w0.len() <= z < wits@.len() ==> (#[trigger] wits@[z]).inst == i && wits@[z].fact
                    < j.facts@.len(),
            forall|x: int, q: int|
                #![trigger out@[x], gs[q]]
                0 <= x < e && 0 <= q < gs.len() ==> wit_at(
                    ts,
                    wits@,
                    i as int,
                    apply(gs[q], out@[x].th@),
                ),
        decreases out@.len() - e,
    {
        let ghost th = out@[e as int].th@;
        assert(sol_ok(b, out@[e as int], inst.sub@.len(), inst.th@, m, rs, 0));
        proof {
            sat_same(m, gs, rs, th);
        }
        let mut q = 0usize;
        while q < n.goals.len()
            invariant
                nodes == old(s).arena.nodes@,
                w0 == old(wits)@,
                terms_ok(s),
                nodes.is_prefix_of(b),
                b.is_prefix_of(s.arena.nodes@),
                n.goals@.len() == gs.len(),
                gs == goal_terms(nodes, n.goals@),
                goals_in(nodes, n.goals@),
                facts_ok(nodes, j.facts@),
                at_ok(j.facts@, j.at@),
                ts == terms_at(nodes, j.facts@),
                e < out@.len(),
                th == out@[e as int].th@,
                sub_ok(b, out@[e as int].sub@, th),
                goals_sat(m, gs, 0, th),
                q <= gs.len(),
                w0.is_prefix_of(wits@),
                forall|z: int|
                    w0.len() <= z < wits@.len() ==> (#[trigger] wits@[z]).inst == i && wits@[z].fact
                        < j.facts@.len(),
                forall|x: int, p: int|
                    #![trigger out@[x], gs[p]]
                    0 <= x < e && 0 <= p < gs.len() ==> wit_at(
                        ts,
                        wits@,
                        i as int,
                        apply(gs[p], out@[x].th@),
                    ),
                forall|p: int|
                    0 <= p < q ==> wit_at(ts, wits@, i as int, apply(#[trigger] gs[p], th)),
            decreases gs.len() - q,
        {
            let root = n.goals[q].lit.root;
            let ghost (c, w1) = (s.arena.nodes@, wits@);
            proof {
                assert(root < nodes.len());
                assert(b[root as int] == nodes[root as int]);
                assert(c[root as int] == b[root as int]);
                assert(gs[q as int] == term_of(c, root));
                sub_ok_prefix(b, c, out@[e as int].sub@, th);
                sub_map(c, out@[e as int].sub@, th);
                assert(goal_ok(m, gs[q as int], th));
                assert forall|x: nat| #[trigger] occurs(x, gs[q as int]) implies th.contains_key(
                    x,
                ) by {
                    ground_apply_binds(gs[q as int], th, x);
                }
            }
            let node = match s.inst(root, &out[e].sub, Ghost(th)) {
                Ok(x) => x,
                Err(x) => {
                    proof {
                        prefix_trans(b, c, s.arena.nodes@);
                        prefix_trans(nodes, b, s.arena.nodes@);
                    }
                    return Err(EStop::Bound(x));
                },
            };
            proof {
                prefix_trans(b, c, s.arena.nodes@);
                prefix_trans(nodes, b, s.arena.nodes@);
            }
            let fact = match entry_of(j, node) {
                Some(f) => f,
                None => {
                    return Err(EStop::Unsettled);
                },
            };
            wits.push(EWit { inst: i, fact, naf: k, goal: q });
            proof {
                prefix_push(w1, wits@.last());
                prefix_trans(w0, w1, wits@);
                assert(ts[fact as int] == term_of(nodes, j.facts@[fact as int]));
                assert(s.arena.nodes@[node as int] == nodes[node as int]);
                assert(ts[fact as int] == apply(gs[q as int], th));
                assert(wits@[w1.len() as int].inst == i);
                assert(wit_at(ts, wits@, i as int, apply(gs[q as int], th)));
                assert forall|x: int, p: int|
                    #![trigger out@[x], gs[p]]
                    0 <= x < e && 0 <= p < gs.len() implies wit_at(
                    ts,
                    wits@,
                    i as int,
                    apply(gs[p], out@[x].th@),
                ) by {
                    wit_waits(ts, w1, wits@, i as int, apply(gs[p], out@[x].th@));
                }
                assert forall|p: int| 0 <= p <= q implies wit_at(
                    ts,
                    wits@,
                    i as int,
                    apply(#[trigger] gs[p], th),
                ) by {
                    if p < q {
                        wit_waits(ts, w1, wits@, i as int, apply(gs[p], th));
                    }
                }
            }
            q += 1;
        }
        e += 1;
    }
    proof {
        prefix_trans(nodes, b, s.arena.nodes@);
        assert forall|w: Map<nat, Term>, q: int|
            #![trigger all_in(held(ts), gs, w), gs[q]]
            extends(w, inst.th@) && all_in(held(ts), gs, w) && 0 <= q < gs.len() implies wit_at(
            ts,
            wits@,
            i as int,
            apply(gs[q], w),
        ) by {
            all_same(held(ts), gs, rs, w);
            all_is_sat(&*old(s), pats@, j, st, goals@, bs, w);
            assert(goals_sat(m, rs, 0, w));
            assert(caught(out@, 0, w));
            let x = choose|x: int| 0 <= x < out@.len() && extends(w, (#[trigger] out@[x]).th@);
            assert(sol_ok(b, out@[x], inst.sub@.len(), inst.th@, m, rs, 0));
            sat_same(m, gs, rs, out@[x].th@);
            assert(goal_ok(m, gs[q], out@[x].th@));
            ground_longer(gs[q], out@[x].th@, w);
            assert(wit_at(ts, wits@, i as int, apply(gs[q], out@[x].th@)));
        }
    }
    Ok(())
}

// Every negation of every instance, against the whole table.
pub fn witnesses(
    s: &mut ETerms,
    pats: &Vec<EPat>,
    rules: &Vec<ERule>,
    j: &EJoin,
    insts: &Vec<EInst>,
) -> (r: Result<Vec<EWit>, EStop>)
    requires
        world_ok(old(s), pats@, rules@, j, insts@),
        j.n == j.facts@.len(),
    ensures
        grown(old(s), final(s)),
        r matches Ok(w) ==> {
            &&& wits_in(w@, j.facts@.len() as int, insts@.len() as int)
            &&& all_listed(old(s).arena.nodes@, rules@, j.facts@, insts@, w@)
        },
{
    let ghost (s0, nodes) = (*s, s.arena.nodes@);
    let ghost ts = terms_at(nodes, j.facts@);
    let st = EState::empty(0).opened(j.facts.len());
    let mut fuel = MAX_WORK;
    let mut wits: Vec<EWit> = Vec::new();
    let mut i = 0usize;
    proof {
        world_parts(s, pats@, rules@, j, insts@);
        grown_refl(s);
    }
    while i < insts.len()
        invariant
            s0 == *old(s),
            nodes == s0.arena.nodes@,
            ts == terms_at(nodes, j.facts@),
            grown(&s0, s),
            world_ok(&s0, pats@, rules@, j, insts@),
            j.n == j.facts@.len(),
            st.covers(j.facts@.len() as int),
            i <= insts@.len(),
            wits_in(wits@, j.facts@.len() as int, insts@.len() as int),
            forall|x: int|
                0 <= x < i ==> inst_listed(nodes, rules@, ts, wits@, x, #[trigger] insts@[x]),
        decreases insts@.len() - i,
    {
        proof {
            world_parts(&s0, pats@, rules@, j, insts@);
            assert(inst_ok(nodes, rules@, j.facts@, insts@[i as int]));
        }
        let inst = &insts[i];
        let nk = rules[inst.rule].nafs.len();
        let ghost w0 = wits@;
        let mut k = 0usize;
        while k < nk
            invariant
                s0 == *old(s),
                nodes == s0.arena.nodes@,
                ts == terms_at(nodes, j.facts@),
                grown(&s0, s),
                world_ok(&s0, pats@, rules@, j, insts@),
                j.n == j.facts@.len(),
                st.covers(j.facts@.len() as int),
                i < insts@.len(),
                *inst == insts@[i as int],
                inst.rule < rules@.len(),
                nk == rules@[inst.rule as int].nafs@.len(),
                k <= nk,
                w0.is_prefix_of(wits@),
                wits_in(wits@, j.facts@.len() as int, insts@.len() as int),
                forall|q: int|
                    0 <= q < k ==> goals_listed(
                        ts,
                        wits@,
                        i as int,
                        goal_terms(nodes, (#[trigger] rules@[inst.rule as int].nafs@[q]).goals@),
                        inst.th@,
                    ),
            decreases nk - k,
        {
            let ghost (s1, w1) = (*s, wits@);
            let ghost a = s1.arena.nodes@;
            proof {
                world_grow(&s0, s, pats@, rules@, j, insts@);
                world_parts(s, pats@, rules@, j, insts@);
                assert(inst_ok(a, rules@, j.facts@, insts@[i as int]));
            }
            if let Err(e) = naf_wits(s, pats, rules, j, &st, i, inst, k, &mut fuel, &mut wits) {
                proof {
                    grown_trans(&s0, &s1, s);
                }
                return Err(e);
            }
            proof {
                grown_trans(&s0, &s1, s);
                prefix_trans(w0, w1, wits@);
                world_parts(&s0, pats@, rules@, j, insts@);
                terms_wait(nodes, a, j.facts@);
                let r = rules@[inst.rule as int];
                assert(rule_ok(nodes, pats@, r));
                assert(naf_ok(nodes, pats@, r.body@, r.nafs@[k as int]));
                naf_below(nodes, pats@, r, r.nafs@[k as int]);
                goal_terms_wait(nodes, a, r.nafs@[k as int].goals@);
                assert forall|z: int| 0 <= z < wits@.len() implies (#[trigger] wits@[z]).fact
                    < j.facts@.len() && wits@[z].inst < insts@.len() by {
                    if z < w1.len() {
                        assert(wits@[z] == w1[z]);
                    }
                }
                assert forall|q: int| 0 <= q <= k implies goals_listed(
                    ts,
                    wits@,
                    i as int,
                    goal_terms(nodes, (#[trigger] rules@[inst.rule as int].nafs@[q]).goals@),
                    inst.th@,
                ) by {
                    if q < k {
                        goals_wait(
                            ts,
                            w1,
                            wits@,
                            i as int,
                            goal_terms(nodes, r.nafs@[q].goals@),
                            inst.th@,
                        );
                    }
                }
            }
            k += 1;
        }
        proof {
            assert forall|x: int| 0 <= x <= i implies inst_listed(
                nodes,
                rules@,
                ts,
                wits@,
                x,
                #[trigger] insts@[x],
            ) by {
                if x < i {
                    let y = insts@[x];
                    assert(inst_listed(nodes, rules@, ts, w0, x, y));
                    assert forall|q: int|
                        0 <= q < rules@[y.rule as int].nafs@.len() implies goals_listed(
                        ts,
                        wits@,
                        x,
                        goal_terms(nodes, (#[trigger] rules@[y.rule as int].nafs@[q]).goals@),
                        y.th@,
                    ) by {
                        goals_wait(
                            ts,
                            w0,
                            wits@,
                            x,
                            goal_terms(nodes, rules@[y.rule as int].nafs@[q].goals@),
                            y.th@,
                        );
                    }
                }
            }
        }
        i += 1;
    }
    Ok(wits)
}

pub open spec fn all_listed(
    nodes: Seq<ENode>,
    rules: Seq<ERule>,
    facts: Seq<usize>,
    insts: Seq<EInst>,
    wits: Seq<EWit>,
) -> bool {
    forall|i: int|
        0 <= i < insts.len() ==> inst_listed(
            nodes,
            rules,
            terms_at(nodes, facts),
            wits,
            i,
            #[trigger] insts[i],
        )
}

pub proof fn terms_wait(a: Seq<ENode>, b: Seq<ENode>, facts: Seq<usize>)
    requires
        a.is_prefix_of(b),
        facts_ok(a, facts),
    ensures
        terms_at(b, facts) == terms_at(a, facts),
{
    assert forall|f: int| 0 <= f < facts.len() implies terms_at(b, facts)[f] == terms_at(
        a,
        facts,
    )[f] by {
        assert(facts[f] < a.len());
        assert(b[facts[f] as int] == a[facts[f] as int]);
    }
    assert(terms_at(b, facts) =~= terms_at(a, facts));
}

proof fn goal_terms_wait(a: Seq<ENode>, b: Seq<ENode>, goals: Seq<EGoal>)
    requires
        a.is_prefix_of(b),
        goals_in(a, goals),
    ensures
        goal_terms(b, goals) == goal_terms(a, goals),
{
    assert forall|q: int| 0 <= q < goals.len() implies goal_terms(b, goals)[q] == goal_terms(
        a,
        goals,
    )[q] by {
        assert(goals[q].lit.root < a.len());
        assert(b[goals[q].lit.root as int] == a[goals[q].lit.root as int]);
    }
    assert(goal_terms(b, goals) =~= goal_terms(a, goals));
}

// --- the levels ---
pub open spec fn head_over(facts: Seq<usize>, heads: Seq<usize>, st: &EState, n: usize) -> bool {
    forall|h: int, f: int|
        #![trigger heads[h], facts[f]]
        0 <= h < heads.len() && 0 <= f < facts.len() && facts[f] == heads[h] ==> n <= st.level(f)
}

// low[i] = a level every head of instance i reaches: no positive read stands above it, every fact a
// negation's witness reads stands below it.
pub open spec fn lows_ok(
    facts: Seq<usize>,
    insts: Seq<EInst>,
    wits: Seq<EWit>,
    st: &EState,
    low: Seq<usize>,
) -> bool {
    &&& low.len() == insts.len()
    &&& forall|i: int|
        0 <= i < insts.len() ==> head_over(facts, insts[i].heads@, st, #[trigger] low[i])
    &&& forall|i: int, p: int|
        #![trigger insts[i].from@[p]]
        0 <= i < insts.len() && 0 <= p < insts[i].from@.len() ==> st.level(insts[i].from@[p] as int)
            <= low[i]
    &&& forall|z: int|
        0 <= z < wits.len() ==> st.level((#[trigger] wits[z]).fact as int)
            < low[wits[z].inst as int]
}

pub open spec fn leveled(
    facts: Seq<usize>,
    insts: Seq<EInst>,
    wits: Seq<EWit>,
    st: &EState,
) -> bool {
    exists|low: Seq<usize>| #[trigger] lows_ok(facts, insts, wits, st, low)
}

// The least level of the instance's heads.
fn low_of(j: &EJoin, heads: &Vec<usize>, st: &EState) -> (r: Option<usize>)
    requires
        at_ok(j.facts@, j.at@),
        facts_distinct(j.facts@),
        st.covers(j.facts@.len() as int),
    ensures
        r matches Some(n) ==> head_over(j.facts@, heads@, st, n),
{
    let mut n = usize::MAX;
    let mut h = 0usize;
    while h < heads.len()
        invariant
            at_ok(j.facts@, j.at@),
            facts_distinct(j.facts@),
            st.covers(j.facts@.len() as int),
            h <= heads@.len(),
            head_over(j.facts@, heads@.take(h as int), st, n),
        decreases heads@.len() - h,
    {
        let f = match entry_of(j, heads[h]) {
            Some(f) => f,
            None => {
                return None;
            },
        };
        let v = st.rank(f);
        let ghost n0 = n;
        if v < n {
            n = v;
        }
        proof {
            let hs = heads@.take(h + 1);
            assert forall|x: int, e: int|
                #![trigger hs[x], j.facts@[e]]
                0 <= x < hs.len() && 0 <= e < j.facts@.len() && j.facts@[e] == hs[x] implies n
                <= st.level(e) by {
                if x < h {
                    assert(heads@.take(h as int)[x] == hs[x]);
                } else {
                    assert(j.facts@[e] == j.facts@[f as int]);
                    assert(e == f);
                }
            }
        }
        h += 1;
    }
    assert(heads@.take(h as int) =~= heads@);
    Some(n)
}

pub fn levels_hold(j: &EJoin, insts: &Vec<EInst>, wits: &Vec<EWit>, st: &EState) -> (ok: bool)
    requires
        at_ok(j.facts@, j.at@),
        facts_distinct(j.facts@),
        st.covers(j.facts@.len() as int),
        forall|i: int, p: int|
            #![trigger insts@[i].from@[p]]
            0 <= i < insts@.len() && 0 <= p < insts@[i].from@.len() ==> insts@[i].from@[p]
                < j.facts@.len(),
        wits_in(wits@, j.facts@.len() as int, insts@.len() as int),
    ensures
        ok ==> leveled(j.facts@, insts@, wits@, st),
{
    let mut low: Vec<usize> = Vec::with_capacity(insts.len());
    let mut i = 0usize;
    while i < insts.len()
        invariant
            at_ok(j.facts@, j.at@),
            facts_distinct(j.facts@),
            st.covers(j.facts@.len() as int),
            forall|x: int, p: int|
                #![trigger insts@[x].from@[p]]
                0 <= x < insts@.len() && 0 <= p < insts@[x].from@.len() ==> insts@[x].from@[p]
                    < j.facts@.len(),
            i <= insts@.len(),
            low@.len() == i,
            forall|x: int|
                0 <= x < i ==> head_over(j.facts@, insts@[x].heads@, st, #[trigger] low@[x]),
            forall|x: int, p: int|
                #![trigger insts@[x].from@[p]]
                0 <= x < i && 0 <= p < insts@[x].from@.len() ==> st.level(insts@[x].from@[p] as int)
                    <= low@[x],
        decreases insts@.len() - i,
    {
        let inst = &insts[i];
        let n = match low_of(j, &inst.heads, st) {
            Some(n) => n,
            None => {
                return false;
            },
        };
        let mut p = 0usize;
        while p < inst.from.len()
            invariant
                st.covers(j.facts@.len() as int),
                i < insts@.len(),
                *inst == insts@[i as int],
                forall|x: int, p: int|
                    #![trigger insts@[x].from@[p]]
                    0 <= x < insts@.len() && 0 <= p < insts@[x].from@.len() ==> insts@[x].from@[p]
                        < j.facts@.len(),
                p <= inst.from@.len(),
                forall|q: int| 0 <= q < p ==> st.level(#[trigger] inst.from@[q] as int) <= n,
            decreases inst.from@.len() - p,
        {
            assert(insts@[i as int].from@[p as int] < j.facts@.len());
            if st.rank(inst.from[p]) > n {
                return false;
            }
            p += 1;
        }
        low.push(n);
        i += 1;
    }
    let mut z = 0usize;
    while z < wits.len()
        invariant
            st.covers(j.facts@.len() as int),
            wits_in(wits@, j.facts@.len() as int, insts@.len() as int),
            low@.len() == insts@.len(),
            z <= wits@.len(),
            forall|x: int|
                0 <= x < z ==> st.level((#[trigger] wits@[x]).fact as int)
                    < low@[wits@[x].inst as int],
        decreases wits@.len() - z,
    {
        assert(wits@[z as int].fact < j.facts@.len() && wits@[z as int].inst < insts@.len());
        if st.rank(wits[z].fact) >= low[wits[z].inst] {
            return false;
        }
        z += 1;
    }
    assert(lows_ok(j.facts@, insts@, wits@, st, low@));
    true
}

// --- a rule's clauses ---
// The run of the gate: every abstract fact + every live abstract instance.
pub open spec fn gate_run(
    s: &ETerms,
    pats: Seq<EPat>,
    rules: Seq<ERule>,
    j: &EJoin,
    insts: Seq<EInst>,
) -> bool {
    &&& world_ok(s, pats, rules, j, insts)
    &&& j.n == j.facts@.len()
    &&& closed_in(j.facts@, insts)
    &&& handled(s.arena.nodes@, rules, j.facts@, j.facts@.len() as int, 0, insts, Seq::empty())
    &&& forall|g: int| 0 <= g < rules.len() ==> (#[trigger] rules[g]).tests@.len() == 0
}

// The instance that covers a valuation of a rule's body over the table.
pub proof fn covering(
    s: &ETerms,
    pats: Seq<EPat>,
    rules: Seq<ERule>,
    j: &EJoin,
    insts: Seq<EInst>,
    g: int,
    m: Map<nat, Term>,
) -> (i: int)
    requires
        gate_run(s, pats, rules, j, insts),
        0 <= g < rules.len(),
        rules[g].heads@.len() > 0,
        reads_in(held(terms_at(s.arena.nodes@, j.facts@)), body_of(s.arena.nodes@, rules[g]), m),
    ensures
        0 <= i < insts.len(),
        insts[i].rule == g,
        extends(m, insts[i].th@),
        inst_ok(s.arena.nodes@, rules, j.facts@, insts[i]),
{
    let nodes = s.arena.nodes@;
    let ts = terms_at(nodes, j.facts@);
    let r = rules[g];
    let n = j.facts@.len() as int;
    world_parts(s, pats, rules, j, insts);
    assert(rule_ok(nodes, pats, r));
    assert(reads(nodes, r.pos@, j.facts@, n, 0, r.pos@.len() as int, m)) by {
        assert forall|p: int| 0 <= p < r.pos@.len() implies is_fact(
            nodes,
            j.facts@,
            n,
            apply(term_of(nodes, (#[trigger] r.pos@[p]).root), m),
        ) by {
            let root = r.pos@[p].root;
            assert(stands(r.body@, root));
            let q = choose|q: int| 0 <= q < r.body@.len() && #[trigger] is_lit(r.body@[q], root);
            assert(body_of(nodes, r)[q] == body_item_view(nodes, &r.body@[q]));
            assert(body_of(nodes, r)[q] is Pos);
            let t = apply(term_of(nodes, root), m);
            assert(held(ts).contains(t));
            let f = choose|f: int| 0 <= f < ts.len() && ts[f] == t;
            assert(term_of(nodes, j.facts@[f]) == t);
        }
    }
    assert(tests_hold(nodes, r, m));
    assert(full(nodes, r, j.facts@, n, m));
    reveal(handled);
    assert(covered(nodes, rules, j.facts@, 0, insts, g, m));
    if derived(nodes, r, j.facts@, 0, m) {
        assert(is_fact(nodes, j.facts@, 0, apply(term_of(nodes, r.heads@[0]), m)));
    }
    let i = choose|i: int|
        0 <= i < insts.len() && (#[trigger] insts[i]).rule == g && extends(m, insts[i].th@);
    i
}

// What a term reads under a valuation, once the instance under it knows its fact.
pub proof fn read_level(
    s: &ETerms,
    facts: Seq<usize>,
    st: &EState,
    t: Term,
    th: Map<nat, Term>,
    m: Map<nat, Term>,
    f: int,
)
    requires
        terms_ok(s),
        facts_ok(s.arena.nodes@, facts),
        0 <= f < facts.len(),
        apply(t, th) == term_of(s.arena.nodes@, facts[f]),
        extends(m, th),
    ensures
        held(terms_at(s.arena.nodes@, facts)).contains(apply(t, m)),
        (settled_of(s.arena.nodes@, facts, st).r)(apply(t, m)) == st.level(f),
{
    let ts = terms_at(s.arena.nodes@, facts);
    ground_longer(t, th, m);
    at_entry(s, facts, st, f);
    assert(ts[f] == apply(t, m));
}

pub proof fn rule_gated(
    s: &ETerms,
    pats: Seq<EPat>,
    rules: Seq<ERule>,
    j: &EJoin,
    insts: Seq<EInst>,
    wits: Seq<EWit>,
    st: &EState,
    g: int,
    h: int,
)
    requires
        gate_run(s, pats, rules, j, insts),
        wits_in(wits, j.facts@.len() as int, insts.len() as int),
        all_listed(s.arena.nodes@, rules, j.facts@, insts, wits),
        leveled(j.facts@, insts, wits, st),
        0 <= g < rules.len(),
        0 <= h < rules[g].heads@.len(),
    ensures
        clause_gated(
            held(terms_at(s.arena.nodes@, j.facts@)),
            settled_of(s.arena.nodes@, j.facts@, st).r,
            clause_at(s.arena.nodes@, rules[g].body@, rules[g].heads@[h]),
        ),
{
    let nodes = s.arena.nodes@;
    let facts = j.facts@;
    let ts = terms_at(nodes, facts);
    let e = held(ts);
    let r = settled_of(nodes, facts, st).r;
    let c = clause_at(nodes, rules[g].body@, rules[g].heads@[h]);
    let low = choose|low: Seq<usize>| #[trigger] lows_ok(facts, insts, wits, st, low);
    world_parts(s, pats, rules, j, insts);
    assert(rule_ok(nodes, pats, rules[g]));
    assert(c.body == body_of(nodes, rules[g]));
    assert forall|m: Map<nat, Term>| #[trigger] reads_in(e, c.body, m) implies ranked(
        e,
        r,
        c,
        m,
    ) by {
        let i = covering(s, pats, rules, j, insts, g, m);
        let x = insts[i];
        let node = x.heads@[h];
        assert(inst_closed(facts, x));
        let f = choose|f: int| 0 <= f < facts.len() && facts[f] == node;
        assert(term_of(nodes, node) == apply(c.head, x.th@));
        read_level(s, facts, st, c.head, x.th@, m, f);
        assert(head_over(facts, x.heads@, st, low[i]));
        assert(low[i] <= st.level(f));
        let top = r(apply(c.head, m));
        assert forall|q: int| 0 <= q < c.body.len() implies below(
            e,
            r,
            #[trigger] c.body[q],
            m,
            top,
        ) by {
            item_below(s, pats, rules, j, insts, wits, st, low, i, q, m, top);
        }
    }
}

// One body item of a covered valuation stands as the levels say.
proof fn item_below(
    s: &ETerms,
    pats: Seq<EPat>,
    rules: Seq<ERule>,
    j: &EJoin,
    insts: Seq<EInst>,
    wits: Seq<EWit>,
    st: &EState,
    low: Seq<usize>,
    i: int,
    q: int,
    m: Map<nat, Term>,
    top: nat,
)
    requires
        gate_run(s, pats, rules, j, insts),
        wits_in(wits, j.facts@.len() as int, insts.len() as int),
        all_listed(s.arena.nodes@, rules, j.facts@, insts, wits),
        lows_ok(j.facts@, insts, wits, st, low),
        0 <= i < insts.len(),
        extends(m, insts[i].th@),
        low[i] <= top,
        0 <= q < rules[insts[i].rule as int].body@.len(),
    ensures
        below(
            held(terms_at(s.arena.nodes@, j.facts@)),
            settled_of(s.arena.nodes@, j.facts@, st).r,
            body_of(s.arena.nodes@, rules[insts[i].rule as int])[q],
            m,
            top,
        ),
{
    let nodes = s.arena.nodes@;
    let facts = j.facts@;
    let ts = terms_at(nodes, facts);
    let e = held(ts);
    let r = settled_of(nodes, facts, st).r;
    let x = insts[i];
    let rule = rules[x.rule as int];
    let it = body_of(nodes, rule)[q];
    world_parts(s, pats, rules, j, insts);
    assert(inst_ok(nodes, rules, facts, x));
    assert(rule_ok(nodes, pats, rule));
    assert(placed(nodes, rule, q));
    assert(it == body_item_view(nodes, &rule.body@[q]));
    match rule.body@[q] {
        EBodyItem::Pos { root } => {
            assert(!builtin(term_of(nodes, root)));
            let p = choose|p: int|
                0 <= p < rule.pos@.len() && (#[trigger] rule.pos@[p]).root == root;
            let f = x.from@[p] as int;
            assert(insts[i].from@[p] < facts.len());
            read_level(s, facts, st, term_of(nodes, root), x.th@, m, f);
            assert(st.level(f) <= low[i]);
        },
        EBodyItem::Naf { roots } => {
            let k = choose|k: int| 0 <= k < rule.nafs@.len() && (#[trigger] rule.nafs@[k]).at == q;
            let n = rule.nafs@[k];
            assert(naf_ok(nodes, pats, rule.body@, n));
            naf_below(nodes, pats, rule, n);
            let gs = goal_terms(nodes, n.goals@);
            assert(it == BodyItem::Naf(gs));
            assert(it->Naf_0 == gs);
            assert(inst_listed(nodes, rules, ts, wits, i, x));
            assert(goals_listed(ts, wits, i, gs, x.th@));
            assert forall|w: Map<nat, Term>, a: int|
                #![trigger all_in(e, gs, w), gs[a]]
                extends(w, m) && all_in(e, gs, w) && 0 <= a < gs.len() implies r(apply(gs[a], w))
                < top by {
                assert(extends(w, x.th@));
                assert(wit_at(ts, wits, i, apply(gs[a], w)));
                let z = choose|z: int|
                    0 <= z < wits.len() && (#[trigger] wits[z]).inst == i && wits[z].fact < ts.len()
                        && ts[wits[z].fact as int] == apply(gs[a], w);
                at_entry(s, facts, st, wits[z].fact as int);
                assert(st.level(wits[z].fact as int) < low[i]);
            }
        },
    }
}

} // verus!
