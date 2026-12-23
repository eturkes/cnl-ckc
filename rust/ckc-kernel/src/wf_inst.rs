#[cfg(verus_keep_ghost)]
use crate::k2_engine::{body_item_valid, body_item_view, body_items_view, root_terms, roots_valid};
use crate::k2_term::*;
#[cfg(verus_keep_ghost)]
use crate::mc_model::{goal_ok, goals_sat};
#[cfg(verus_keep_ghost)]
use crate::mc_safe::{vars_all_any, vars_occurs};
#[cfg(verus_keep_ghost)]
use crate::mc_subst::*;
#[cfg(verus_keep_ghost)]
use crate::wf_compile::{clause_at, group_grow, group_ok, items_grow};
use crate::wf_eval::test_step;
#[cfg(verus_keep_ghost)]
use crate::wf_eval::{binds_from, goal_terms, goals_grow, terms_same};
use crate::wf_join::*;
#[cfg(verus_keep_ghost)]
use crate::wf_plan::*;
use crate::wf_rules::*;
use crate::wf_terms::*;
#[cfg(verus_keep_ghost)]
use ckc_spec::engine::occurs;
#[cfg(verus_keep_ghost)]
use ckc_spec::model::*;
use ckc_spec::term::Term;
#[cfg(verus_keep_ghost)]
use ckc_spec::term::ground;
use ckc_spec::wfm::EResource;
use vstd::prelude::*;

verus! {

// A live instance of a rule (contract wfc D4, D5): every variable bound, the built-ins hold, each
// positive reads the fact entry named, each head stands in the store.
pub struct EInst {
    pub rule: usize,
    pub sub: Vec<Option<usize>>,
    pub from: Vec<usize>,
    pub heads: Vec<usize>,
    pub th: Ghost<Map<nat, Term>>,
}

pub open spec fn tests_hold(nodes: Seq<ENode>, r: ERule, m: Map<nat, Term>) -> bool {
    goals_sat(ISet::empty(), root_terms(nodes, r.tests@), 0, m)
}

pub open spec fn inst_ok(
    nodes: Seq<ENode>,
    rules: Seq<ERule>,
    facts: Seq<usize>,
    i: EInst,
) -> bool {
    &&& i.rule < rules.len()
    &&& i.sub@.len() == rules[i.rule as int].nv
    &&& sub_ok(nodes, i.sub@, i.th@)
    &&& i.th@.dom() == binders(body_of(nodes, rules[i.rule as int]))
    &&& reads_from(nodes, rules[i.rule as int], facts, i)
    &&& tests_hold(nodes, rules[i.rule as int], i.th@)
    &&& heads_at(nodes, rules[i.rule as int], i)
}

pub open spec fn reads_from(nodes: Seq<ENode>, r: ERule, facts: Seq<usize>, i: EInst) -> bool {
    &&& i.from@.len() == r.pos@.len()
    &&& forall|p: int|
        0 <= p < r.pos@.len() ==> (#[trigger] i.from@[p]) < facts.len() && apply(
            term_of(nodes, r.pos@[p].root),
            i.th@,
        ) == term_of(nodes, facts[i.from@[p] as int])
}

pub open spec fn heads_at(nodes: Seq<ENode>, r: ERule, i: EInst) -> bool {
    &&& i.heads@.len() == r.heads@.len()
    &&& forall|h: int|
        0 <= h < r.heads@.len() ==> (#[trigger] i.heads@[h]) < nodes.len() && term_of(
            nodes,
            i.heads@[h],
        ) == apply(term_of(nodes, r.heads@[h]), i.th@)
}

// --- a rule at every later size of the store ---
pub proof fn rule_grow(s: &ETerms, b: Seq<ENode>, pats: Seq<EPat>, r: ERule)
    requires
        terms_ok(s),
        s.arena.nodes@.is_prefix_of(b),
        rule_ok(s.arena.nodes@, pats, r),
        pats_ok(pats),
    ensures
        rule_ok(b, pats, r),
        body_of(b, r) == body_of(s.arena.nodes@, r),
        root_terms(b, r.tests@) == root_terms(s.arena.nodes@, r.tests@),
        lit_terms(b, r.pos@) == lit_terms(s.arena.nodes@, r.pos@),
        forall|h: int|
            0 <= h < r.heads@.len() ==> term_of(b, #[trigger] r.heads@[h]) == term_of(
                s.arena.nodes@,
                r.heads@[h],
            ),
{
    let a = s.arena.nodes@;
    group_grow(a, b, group_of(r));
    items_grow(a, b, r.body@);
    let bs = binders(body_of(a, r));
    assert forall|j: int| 0 <= j < r.body@.len() implies #[trigger] placed(b, r, j) by {
        assert(placed(a, r, j));
        assert(body_item_valid(a, &r.body@[j]));
    }
    assert forall|p: int| 0 <= p < r.pos@.len() implies term_of(b, (#[trigger] r.pos@[p]).root)
        == term_of(a, r.pos@[p].root) by {}
    assert(lit_terms(b, r.pos@) =~= lit_terms(a, r.pos@));
    assert forall|t: int| 0 <= t < r.tests@.len() implies r.tests@[t] < a.len() && term_of(
        b,
        #[trigger] r.tests@[t],
    ) == term_of(a, r.tests@[t]) by {
        assert(stands(r.body@, r.tests@[t]));
        let j = choose|j: int| 0 <= j < r.body@.len() && #[trigger] is_lit(r.body@[j], r.tests@[t]);
        assert(body_item_valid(a, &r.body@[j]));
    }
    assert(root_terms(b, r.tests@) =~= root_terms(a, r.tests@));
    assert forall|k: int| 0 <= k < r.nafs@.len() implies naf_ok(
        b,
        pats,
        r.body@,
        #[trigger] r.nafs@[k],
    ) by {
        let n = r.nafs@[k];
        assert(naf_ok(a, pats, r.body@, n));
        goals_grow(s, b, pats, n.goals@, 0, bs);
        assert(goal_terms(b, n.goals@) =~= goal_terms(a, n.goals@));
        if let Some(g) = n.run {
            goals_grow(s, b, pats, g@, 0, bs);
            assert(goal_terms(b, g@) =~= goal_terms(a, g@));
        }
    }
    assert(joins_ok(a, pats, seq![r])) by {
        assert forall|g: int| 0 <= g < seq![r].len() implies pos_ok(
            a,
            pats,
            (#[trigger] seq![r][g]).nv,
            seq![r][g].pos@,
        ) by {}
    }
    joins_grow(s, b, pats, seq![r]);
    assert(pos_ok(b, pats, seq![r][0].nv, seq![r][0].pos@));
}

pub proof fn rules_grow(s: &ETerms, b: Seq<ENode>, pats: Seq<EPat>, rules: Seq<ERule>)
    requires
        terms_ok(s),
        s.arena.nodes@.is_prefix_of(b),
        rules_ok(s.arena.nodes@, pats, rules),
    ensures
        rules_ok(b, pats, rules),
{
    assert forall|g: int| 0 <= g < rules.len() implies rule_ok(b, pats, #[trigger] rules[g]) by {
        rule_grow(s, b, pats, rules[g]);
    }
}

pub proof fn rules_join(nodes: Seq<ENode>, pats: Seq<EPat>, rules: Seq<ERule>)
    requires
        rules_ok(nodes, pats, rules),
    ensures
        joins_ok(nodes, pats, rules),
{
    assert forall|g: int| 0 <= g < rules.len() implies pos_ok(
        nodes,
        pats,
        (#[trigger] rules[g]).nv,
        rules[g].pos@,
    ) by {
        assert(rule_ok(nodes, pats, rules[g]));
    }
}

// An instance stands at every later size of the store + of the fact table.
pub proof fn inst_grow(
    s: &ETerms,
    b: Seq<ENode>,
    pats: Seq<EPat>,
    rules: Seq<ERule>,
    f0: Seq<usize>,
    f1: Seq<usize>,
    i: EInst,
)
    requires
        terms_ok(s),
        s.arena.nodes@.is_prefix_of(b),
        rules_ok(s.arena.nodes@, pats, rules),
        facts_ok(s.arena.nodes@, f0),
        f0.is_prefix_of(f1),
        inst_ok(s.arena.nodes@, rules, f0, i),
    ensures
        inst_ok(b, rules, f1, i),
{
    let a = s.arena.nodes@;
    let r = rules[i.rule as int];
    assert(rule_ok(a, pats, r));
    rule_grow(s, b, pats, r);
    sub_ok_prefix(a, b, i.sub@, i.th@);
    assert forall|p: int| 0 <= p < r.pos@.len() implies (#[trigger] i.from@[p]) < f1.len() && apply(
        term_of(b, r.pos@[p].root),
        i.th@,
    ) == term_of(b, f1[i.from@[p] as int]) by {
        assert(lit_terms(b, r.pos@)[p] == lit_terms(a, r.pos@)[p]);
        assert(f1[i.from@[p] as int] == f0[i.from@[p] as int]);
        assert(f0[i.from@[p] as int] < a.len());
    }
    assert forall|h: int| 0 <= h < r.heads@.len() implies (#[trigger] i.heads@[h]) < b.len()
        && term_of(b, i.heads@[h]) == apply(term_of(b, r.heads@[h]), i.th@) by {
        assert(i.heads@[h] < a.len());
    }
}

// --- valuations ---
pub proof fn goal_longer(m: ISet<Term>, g: Term, a: Map<nat, Term>, b: Map<nat, Term>)
    requires
        goal_ok(m, g, a),
        extends(b, a),
    ensures
        goal_ok(m, g, b),
        apply(g, b) == apply(g, a),
{
    assert forall|x: nat| #[trigger] occurs(x, g) implies (a.contains_key(x) == b.contains_key(x)
        && (a.contains_key(x) ==> a[x] == b[x])) by {
        ground_apply_binds(g, a, x);
    }
    apply_agree(g, a, b);
}

pub proof fn ground_longer(g: Term, a: Map<nat, Term>, b: Map<nat, Term>)
    requires
        ground(apply(g, a)),
        extends(b, a),
    ensures
        apply(g, b) == apply(g, a),
{
    assert forall|x: nat| #[trigger] occurs(x, g) implies (a.contains_key(x) == b.contains_key(x)
        && (a.contains_key(x) ==> a[x] == b[x])) by {
        ground_apply_binds(g, a, x);
    }
    apply_agree(g, a, b);
}

pub proof fn sub_map(nodes: Seq<ENode>, sub: Seq<Option<usize>>, th: Map<nat, Term>)
    requires
        sub_ok(nodes, sub, th),
    ensures
        map_ok(nodes, sub, th),
{
}

// A rule's head names what its body binds.
pub proof fn head_bound(nodes: Seq<ENode>, pats: Seq<EPat>, r: ERule, h: int, x: nat)
    requires
        rule_ok(nodes, pats, r),
        0 <= h < r.heads@.len(),
        occurs(x, term_of(nodes, r.heads@[h])),
    ensures
        binders(body_of(nodes, r)).contains(x),
{
    let g = group_of(r);
    assert(group_ok(nodes, g));
    assert(safe_clause(clause_at(nodes, g.body@, g.heads@[h])));
    vars_occurs(term_of(nodes, r.heads@[h]), x);
    assert(vars(clause_at(nodes, g.body@, g.heads@[h]).head).contains(x));
}

// The variables a full match binds = those of the schema positives.
proof fn full_dom(nodes: Seq<ENode>, rules: Seq<ERule>, facts: Seq<usize>, n: int, rec: ERec)
    requires
        rec_ok(nodes, rules, facts, n, rec),
        rec.at == rules[rec.rule as int].pos@.len(),
    ensures
        rec.th@.dom() == pos_vars(nodes, rules[rec.rule as int].pos@),
{
    let pos = rules[rec.rule as int].pos@;
    assert forall|x: nat| #[trigger]
        rec.th@.dom().contains(x) == pos_vars(nodes, pos).contains(x) by {
        pos_vars_has(nodes, pos, x);
        assert(rec.th@.contains_key(x) <==> bound_by(nodes, pos, rec.at as int, x));
    }
    assert(rec.th@.dom() =~= pos_vars(nodes, pos));
}

// Runs the built-ins of a full match: Some = the one valuation under which they hold.
fn run_tests(
    s: &mut ETerms,
    rules: &Vec<ERule>,
    rec: &ERec,
    Ghost(pats): Ghost<Seq<EPat>>,
    Ghost(facts): Ghost<Seq<usize>>,
    Ghost(n): Ghost<int>,
) -> (out: Result<Option<(Vec<Option<usize>>, Ghost<Map<nat, Term>>)>, EResource>)
    requires
        terms_ok(old(s)),
        rules_ok(old(s).arena.nodes@, pats, rules@),
        rec_ok(old(s).arena.nodes@, rules@, facts, n, *rec),
        rec.at == rules@[rec.rule as int].pos@.len(),
    ensures
        grown(old(s), final(s)),
        out matches Ok(Some((sub, th))) ==> {
            &&& sub@.len() == rules@[rec.rule as int].nv
            &&& sub_ok(final(s).arena.nodes@, sub@, th@)
            &&& extends(th@, rec.th@)
            &&& th@.dom() == binders(body_of(old(s).arena.nodes@, rules@[rec.rule as int]))
            &&& tests_hold(old(s).arena.nodes@, rules@[rec.rule as int], th@)
        },
        out is Ok ==> forall|m: Map<nat, Term>| #[trigger]
            extends(m, rec.th@) && tests_hold(old(s).arena.nodes@, rules@[rec.rule as int], m) ==> (
            out matches Ok(Some((_, th))) && extends(m, th@)),
{
    let ghost a = s.arena.nodes@;
    let ghost s0 = *s;
    let r = &rules[rec.rule];
    let ghost ts = root_terms(a, r.tests@);
    let ghost none = ISet::<Term>::empty();
    let ghost b0 = rec.th@.dom();
    let mut sub = copy_sub(&rec.sub);
    let ghost mut th = rec.th@;
    let mut t = 0usize;
    proof {
        grown_refl(s);
        assert(rule_ok(a, pats, *r));
        full_dom(a, rules@, facts, n, *rec);
        assert(ts.skip(0) =~= ts);
        assert forall|j: int| 0 <= j < r.body@.len() implies dealt(
            a,
            #[trigger] r.body@[j],
            r.pos@,
            r.tests@,
        ) by {
            assert(placed(a, *r, j));
        }
        binders_are(a, r.body@, r.pos@, r.tests@);
        assert forall|q: int, x: nat| 0 <= q < ts.len() && #[trigger] occurs(x, ts[q]) implies x
            < r.nv by {
            let root = r.tests@[q];
            assert(stands(r.body@, root));
            let j = choose|j: int| 0 <= j < r.body@.len() && #[trigger] is_lit(r.body@[j], root);
            vars_occurs(ts[q], x);
            assert(item_vars(body_item_view(a, &group_of(*r).body@[j])).contains(x));
        }
        assert forall|q: int| 0 <= q < r.tests@.len() implies r.tests@[q] < a.len() && builtin(
            term_of(a, #[trigger] r.tests@[q]),
        ) by {
            let root = r.tests@[q];
            assert(stands(r.body@, root));
            let j = choose|j: int| 0 <= j < r.body@.len() && #[trigger] is_lit(r.body@[j], root);
            assert(body_item_valid(a, &group_of(*r).body@[j]));
        }
    }
    while t < r.tests.len()
        invariant
            s0 == *old(s),
            grown(&s0, s),
            terms_ok(s),
            a == s0.arena.nodes@,
            *r == rules@[rec.rule as int],
            ts == root_terms(a, r.tests@),
            none == ISet::<Term>::empty(),
            t <= r.tests@.len(),
            forall|q: int|
                0 <= q < r.tests@.len() ==> r.tests@[q] < a.len() && builtin(
                    term_of(a, #[trigger] r.tests@[q]),
                ),
            forall|q: int, x: nat| 0 <= q < ts.len() && #[trigger] occurs(x, ts[q]) ==> x < r.nv,
            sub@.len() == r.nv,
            sub_ok(s.arena.nodes@, sub@, th),
            extends(th, rec.th@),
            binds_from(ts, t as int, th.dom()) == binds_from(ts, 0, b0),
            conj_safe(ts.skip(t as int), th.dom()),
            forall|q: int| 0 <= q < t ==> #[trigger] goal_ok(none, ts[q], th),
            forall|m: Map<nat, Term>| #[trigger]
                extends(m, rec.th@) && goals_sat(none, ts, 0, m) ==> extends(m, th),
        decreases r.tests@.len() - t,
    {
        let root = r.tests[t];
        let ghost (s1, g, th1) = (*s, ts[t as int], th);
        proof {
            assert(term_of(s.arena.nodes@, root) == g);
            assert(ts.skip(t as int)[0] == g);
            assert(ts.skip(t as int).drop_first() =~= ts.skip(t + 1));
        }
        match test_step(s, root, &sub, Ghost(th), Ghost(none)) {
            Err(e) => {
                proof {
                    grown_trans(&s0, &s1, s);
                }
                return Err(e);
            },
            Ok(None) => {
                proof {
                    grown_trans(&s0, &s1, s);
                    assert forall|m: Map<nat, Term>| #[trigger]
                        extends(m, rec.th@) && goals_sat(none, ts, 0, m) implies false by {
                        assert(extends(m, th));
                        assert(goal_ok(none, ts[t as int], m));
                    }
                }
                return Ok(None);
            },
            Ok(Some(e)) => {
                proof {
                    grown_trans(&s0, &s1, s);
                    th = e.th@;
                    assert forall|q: int| 0 <= q < t + 1 implies #[trigger] goal_ok(
                        none,
                        ts[q],
                        th,
                    ) by {
                        if q < t {
                            goal_longer(none, ts[q], th1, th);
                        }
                    }
                    assert forall|m: Map<nat, Term>| #[trigger]
                        extends(m, rec.th@) && goals_sat(none, ts, 0, m) implies extends(m, th) by {
                        assert(extends(m, th1));
                        assert(goal_ok(none, ts[t as int], m));
                    }
                }
                sub = e.sub;
            },
        }
        t += 1;
    }
    Ok(Some((sub, Ghost(th))))
}

// The heads of the rule under a valuation of its body.
fn build_heads(
    s: &mut ETerms,
    r: &ERule,
    sub: &Vec<Option<usize>>,
    Ghost(th): Ghost<Map<nat, Term>>,
    Ghost(pats): Ghost<Seq<EPat>>,
) -> (out: Result<Vec<usize>, EResource>)
    requires
        terms_ok(old(s)),
        rule_ok(old(s).arena.nodes@, pats, *r),
        sub_ok(old(s).arena.nodes@, sub@, th),
        th.dom() == binders(body_of(old(s).arena.nodes@, *r)),
    ensures
        grown(old(s), final(s)),
        out matches Ok(v) ==> v@.len() == r.heads@.len() && forall|h: int|
            0 <= h < v@.len() ==> holds_at(
                final(s),
                #[trigger] v@[h],
                apply(term_of(old(s).arena.nodes@, r.heads@[h]), th),
            ),
{
    let ghost s0 = *s;
    let ghost a = s.arena.nodes@;
    let mut v: Vec<usize> = Vec::with_capacity(r.heads.len());
    proof {
        grown_refl(s);
        assert(group_ok(a, group_of(*r)));
    }
    while v.len() < r.heads.len()
        invariant
            s0 == *old(s),
            grown(&s0, s),
            terms_ok(s),
            a == s0.arena.nodes@,
            rule_ok(a, pats, *r),
            group_ok(a, group_of(*r)),
            sub_ok(a, sub@, th),
            th.dom() == binders(body_of(a, *r)),
            v@.len() <= r.heads@.len(),
            forall|h: int|
                0 <= h < v@.len() ==> holds_at(
                    s,
                    #[trigger] v@[h],
                    apply(term_of(a, r.heads@[h]), th),
                ),
        decreases r.heads@.len() - v@.len(),
    {
        let ghost (s1, v0) = (*s, v@);
        let root = r.heads[v.len()];
        proof {
            assert(group_of(*r).heads@[v@.len() as int] < a.len());
            sub_map(a, sub@, th);
            map_grow(a, s.arena.nodes@, sub@, th);
            assert forall|x: nat| #[trigger]
                occurs(x, term_of(s.arena.nodes@, root)) implies th.contains_key(x) by {
                head_bound(a, pats, *r, v@.len() as int, x);
            }
        }
        match s.inst(root, sub, Ghost(th)) {
            Ok(i) => {
                v.push(i);
            },
            Err(e) => {
                proof {
                    grown_trans(&s0, &s1, s);
                }
                return Err(e);
            },
        }
        proof {
            grown_trans(&s0, &s1, s);
            assert forall|h: int| 0 <= h < v@.len() implies holds_at(
                s,
                #[trigger] v@[h],
                apply(term_of(a, r.heads@[h]), th),
            ) by {
                if h < v0.len() {
                    assert(v@[h] == v0[h]);
                    assert(holds_at(&s1, v0[h], apply(term_of(a, r.heads@[h]), th)));
                }
            }
        }
    }
    Ok(v)
}

// A full match → its instance; None = a built-in fails, so no valuation of the body extends it.
pub fn finish(
    s: &mut ETerms,
    rules: &Vec<ERule>,
    rec: ERec,
    Ghost(pats): Ghost<Seq<EPat>>,
    Ghost(facts): Ghost<Seq<usize>>,
    Ghost(n): Ghost<int>,
) -> (out: Result<Option<EInst>, EResource>)
    requires
        terms_ok(old(s)),
        rules_ok(old(s).arena.nodes@, pats, rules@),
        facts_ok(old(s).arena.nodes@, facts),
        0 <= n <= facts.len(),
        rec_ok(old(s).arena.nodes@, rules@, facts, n, rec),
        rec.at == rules@[rec.rule as int].pos@.len(),
    ensures
        grown(old(s), final(s)),
        out matches Ok(Some(i)) ==> {
            &&& inst_ok(final(s).arena.nodes@, rules@, facts, i)
            &&& i.rule == rec.rule
            &&& forall|p: int| 0 <= p < i.from@.len() ==> #[trigger] i.from@[p] < n
        },
        out is Ok ==> forall|m: Map<nat, Term>| #[trigger]
            extends(m, rec.th@) && tests_hold(old(s).arena.nodes@, rules@[rec.rule as int], m) ==> (
            out matches Ok(Some(i)) && extends(m, i.th@)),
{
    let ghost s0 = *s;
    let ghost a = s.arena.nodes@;
    let r = &rules[rec.rule];
    proof {
        assert(rule_ok(a, pats, *r));
    }
    let (sub, th) = match run_tests(s, rules, &rec, Ghost(pats), Ghost(facts), Ghost(n)) {
        Err(e) => {
            return Err(e);
        },
        Ok(None) => {
            return Ok(None);
        },
        Ok(Some(x)) => x,
    };
    let ghost s1 = *s;
    proof {
        rule_grow(&s0, s1.arena.nodes@, pats, *r);
    }
    let heads = match build_heads(s, r, &sub, th, Ghost(pats)) {
        Err(e) => {
            proof {
                grown_trans(&s0, &s1, s);
            }
            return Err(e);
        },
        Ok(v) => v,
    };
    let ghost b = s.arena.nodes@;
    let i = EInst { rule: rec.rule, sub, from: rec.from, heads, th };
    proof {
        grown_trans(&s0, &s1, s);
        rule_grow(&s1, b, pats, *r);
        sub_ok_prefix(s1.arena.nodes@, b, i.sub@, i.th@);
        assert forall|p: int| 0 <= p < r.pos@.len() implies (#[trigger] i.from@[p]) < facts.len()
            && apply(term_of(b, r.pos@[p].root), i.th@) == term_of(b, facts[i.from@[p] as int]) by {
            assert(lit_terms(b, r.pos@)[p] == lit_terms(a, r.pos@)[p]);
            assert(rec.from@[p] < n);
            let f = facts[rec.from@[p] as int];
            assert(f < a.len() && ground(term_of(a, f)));
            ground_longer(term_of(a, r.pos@[p].root), rec.th@, i.th@);
        }
        assert forall|h: int| 0 <= h < r.heads@.len() implies (#[trigger] i.heads@[h]) < b.len()
            && term_of(b, i.heads@[h]) == apply(term_of(b, r.heads@[h]), i.th@) by {
            assert(holds_at(s, i.heads@[h], apply(term_of(s1.arena.nodes@, r.heads@[h]), th@)));
        }
    }
    Ok(Some(i))
}

} // verus!
