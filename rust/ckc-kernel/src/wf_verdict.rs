#[cfg(verus_keep_ghost)]
use crate::k2_engine::{EBodyItem, body_item_valid, body_item_view, body_items_view, root_terms};
use crate::k2_term::*;
#[cfg(verus_keep_ghost)]
use crate::mc_model::{apply_wf, goal_ok, goals_sat};
#[cfg(verus_keep_ghost)]
use crate::mc_safe::vars_occurs;
#[cfg(verus_keep_ghost)]
use crate::mc_subst::*;
use crate::wf_check::*;
#[cfg(verus_keep_ghost)]
use crate::wf_compile::{EGroup, clause_at, group_ok, seat_ok, seated};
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
use ckc_spec::engine::fact_clause;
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

// The settled check over a whole call (contract wfc D4) + its theorem: it passes → the true facts
// are the well-founded model of the knowledge clauses + the patient's facts.
// The clause of a head, as the program holds it.
pub open spec fn groups_of(rules: Seq<ERule>) -> Seq<EGroup> {
    rules.map_values(|r: ERule| group_of(r))
}

pub open spec fn owns(nodes: Seq<ENode>, own: Seq<usize>) -> Seq<DocClause> {
    Seq::new(own.len(), |k: int| fact_clause(term_of(nodes, own[k])))
}

// A true fact past the base is the patient's or the head of an instance that holds below it.
pub open spec fn upheld(
    nodes: Seq<ENode>,
    rules: Seq<ERule>,
    facts: Seq<usize>,
    insts: Seq<EInst>,
    own: Seq<usize>,
    st: &EState,
    z: Settled,
    f: int,
) -> bool {
    own.contains(facts[f]) || exists|i: int|
        0 <= i < insts.len() && #[trigger] founds(nodes, rules, insts[i], facts[f], z, st.level(f))
}

pub open spec fn founds(
    nodes: Seq<ENode>,
    rules: Seq<ERule>,
    i: EInst,
    node: usize,
    z: Settled,
    n: usize,
) -> bool {
    i.heads@.contains(node) && body_below_n(
        z,
        body_of(nodes, rules[i.rule as int]),
        i.th@,
        n as nat,
    )
}

// The head is a fact: true, or false with the instance refuted no later.
pub open spec fn head_settled(
    nodes: Seq<ENode>,
    rules: Seq<ERule>,
    facts: Seq<usize>,
    st: &EState,
    z: Settled,
    i: EInst,
    h: int,
) -> bool {
    exists|f: int|
        0 <= f < facts.len() && #[trigger] facts[f] == i.heads@[h] && (st.holds(f) || refuted_at(
            z,
            body_of(nodes, rules[i.rule as int]),
            i.th@,
            st.level(f) as nat,
        ))
}

pub open spec fn heads_settled(
    nodes: Seq<ENode>,
    rules: Seq<ERule>,
    facts: Seq<usize>,
    st: &EState,
    z: Settled,
    i: EInst,
) -> bool {
    forall|h: int|
        0 <= h < i.heads@.len() ==> #[trigger] head_settled(nodes, rules, facts, st, z, i, h)
}

pub open spec fn stands_true(facts: Seq<usize>, st: &EState, node: usize) -> bool {
    exists|f: int| 0 <= f < facts.len() && #[trigger] facts[f] == node && st.holds(f)
}

// The true facts a..b have a founder.
pub open spec fn upheld_in(
    nodes: Seq<ENode>,
    rules: Seq<ERule>,
    facts: Seq<usize>,
    insts: Seq<EInst>,
    own: Seq<usize>,
    st: &EState,
    a: int,
    b: int,
) -> bool {
    let z = settled_of(nodes, facts, st);
    forall|f: int|
        a <= f < b && #[trigger] st.holds(f) ==> upheld(nodes, rules, facts, insts, own, st, z, f)
}

pub open spec fn insts_settled(
    nodes: Seq<ENode>,
    rules: Seq<ERule>,
    facts: Seq<usize>,
    insts: Seq<EInst>,
    st: &EState,
    a: int,
    b: int,
) -> bool {
    let z = settled_of(nodes, facts, st);
    forall|i: int| a <= i < b ==> heads_settled(nodes, rules, facts, st, z, #[trigger] insts[i])
}

// What one check establishes: the facts from lo on, the instances from ilo on, the patient's facts.
pub open spec fn graded(
    nodes: Seq<ENode>,
    rules: Seq<ERule>,
    facts: Seq<usize>,
    insts: Seq<EInst>,
    own: Seq<usize>,
    st: &EState,
    lo: int,
    ilo: int,
) -> bool {
    &&& st.covers(facts.len() as int)
    &&& upheld_in(nodes, rules, facts, insts, own, st, lo, facts.len() as int)
    &&& insts_settled(nodes, rules, facts, insts, st, ilo, insts.len() as int)
    &&& forall|k: int| 0 <= k < own.len() ==> stands_true(facts, st, #[trigger] own[k])
}

pub open spec fn passed(
    nodes: Seq<ENode>,
    rules: Seq<ERule>,
    facts: Seq<usize>,
    base: int,
    insts: Seq<EInst>,
    own: Seq<usize>,
    st: &EState,
) -> bool {
    &&& st.low == base
    &&& graded(nodes, rules, facts, insts, own, st, base, 0)
}

// --- the theorem ---
// A valuation of a rule's body is one of each of its clauses.
proof fn seat_valuation(
    s: &ETerms,
    pats: Seq<EPat>,
    rules: Seq<ERule>,
    q: Seq<DocClause>,
    at: Seq<(int, int)>,
    g: int,
    h: int,
    th: Map<nat, Term>,
)
    requires
        rules_ok(s.arena.nodes@, pats, rules),
        seated(s.arena.nodes@, groups_of(rules), q, at),
        0 <= g < rules.len(),
        0 <= h < rules[g].heads@.len(),
        th.dom() == binders(body_of(s.arena.nodes@, rules[g])),
        forall|k: nat| #[trigger] th.contains_key(k) ==> ground_wf(th[k]),
    ensures
        rules[g].clauses@[h] < q.len(),
        q[rules[g].clauses@[h] as int] == clause_at(
            s.arena.nodes@,
            rules[g].body@,
            rules[g].heads@[h],
        ),
        valuation(q[rules[g].clauses@[h] as int], th),
{
    let nodes = s.arena.nodes@;
    let r = rules[g];
    assert(rule_ok(nodes, pats, r));
    let gr = groups_of(rules)[g];
    assert(gr == group_of(r));
    assert(group_ok(nodes, gr));
    assert(gr.clauses@[h] < q.len());
    let c = clause_at(nodes, gr.body@, gr.heads@[h]);
    assert(safe_clause(c));
    assert forall|x: nat| #[trigger] th.contains_key(x) <==> nonlocal(c, x) by {
        nonlocal_binders(c, x);
        assert(th.dom().contains(x) <==> binders(body_of(nodes, r)).contains(x));
    }
}

// The reads of a base fact are earlier base facts, so its body holds below its own entry.
proof fn base_body(
    s: &ETerms,
    pats: Seq<EPat>,
    rules: Seq<ERule>,
    facts: Seq<usize>,
    base: int,
    st: &EState,
    f: int,
    g: int,
    h: int,
    m: Map<nat, Term>,
)
    requires
        terms_ok(s),
        rules_ok(s.arena.nodes@, pats, rules),
        facts_ok(s.arena.nodes@, facts),
        0 <= f < base <= facts.len(),
        forall|e: int| 0 <= e < base ==> #[trigger] st.holds(e) && st.level(e) == e,
        founded_at(s.arena.nodes@, rules, facts, f, g, h, m),
    ensures
        body_below_n(
            settled_of(s.arena.nodes@, facts, st),
            body_of(s.arena.nodes@, rules[g]),
            m,
            f as nat,
        ),
{
    let nodes = s.arena.nodes@;
    let z = settled_of(nodes, facts, st);
    let r = rules[g];
    let body = body_of(nodes, r);
    assert(rule_ok(nodes, pats, r));
    assert forall|q: int| 0 <= q < body.len() implies #[trigger] holds_below(
        z,
        body[q],
        m,
        f as nat,
    ) by {
        assert(placed(nodes, r, q));
        assert(body[q] == body_item_view(nodes, &r.body@[q]));
        match r.body@[q] {
            EBodyItem::Pos { root } => {
                let t = term_of(nodes, root);
                if builtin(t) {
                    let k = choose|k: int| 0 <= k < r.tests@.len() && r.tests@[k] == root;
                    let ts = root_terms(nodes, r.tests@);
                    assert(ts[k] == t);
                    assert(goal_ok(ISet::<Term>::empty(), ts[k], m));
                    builtin_apply_iff(t, m);
                } else {
                    let p = choose|p: int|
                        0 <= p < r.pos@.len() && (#[trigger] r.pos@[p]).root == root;
                    pos_comp(nodes, pats, r, p);
                    builtin_apply_iff(t, m);
                    assert(is_fact(nodes, facts, f, apply(term_of(nodes, r.pos@[p].root), m)));
                    let e = choose|e: int|
                        0 <= e < f && term_of(nodes, #[trigger] facts[e]) == apply(t, m);
                    at_entry(s, facts, st, e);
                    assert(st.holds(e));
                }
            },
            _ => {
                let k = choose|k: int| 0 <= k < r.nafs@.len() && (#[trigger] r.nafs@[k]).at == q;
            },
        }
    }
}

// Every live instance of a knowledge clause is a full match of its rule.
proof fn live_full(
    s: &ETerms,
    pats: Seq<EPat>,
    rules: Seq<ERule>,
    facts: Seq<usize>,
    st: &EState,
    g: int,
    th: Map<nat, Term>,
)
    requires
        terms_ok(s),
        rules_ok(s.arena.nodes@, pats, rules),
        facts_ok(s.arena.nodes@, facts),
        0 <= g < rules.len(),
        th.dom() == binders(body_of(s.arena.nodes@, rules[g])),
        forall|k: nat| #[trigger] th.contains_key(k) ==> ground_wf(th[k]),
        forall|q: int|
            0 <= q < rules[g].body@.len() && body_of(s.arena.nodes@, rules[g])[q] is Pos
                ==> #[trigger] item_holds(
                envelope(settled_of(s.arena.nodes@, facts, st)),
                envelope(settled_of(s.arena.nodes@, facts, st)),
                body_of(s.arena.nodes@, rules[g])[q],
                th,
            ),
    ensures
        full(s.arena.nodes@, rules[g], facts, facts.len() as int, th),
{
    let nodes = s.arena.nodes@;
    let z = settled_of(nodes, facts, st);
    let env = envelope(z);
    let r = rules[g];
    let body = body_of(nodes, r);
    assert(rule_ok(nodes, pats, r));
    terms_arena(s);
    assert forall|p: int| 0 <= p < r.pos@.len() implies is_fact(
        nodes,
        facts,
        facts.len() as int,
        apply(term_of(nodes, (#[trigger] r.pos@[p]).root), th),
    ) by {
        let root = r.pos@[p].root;
        let t = term_of(nodes, root);
        assert(stands(r.body@, root));
        let q = choose|q: int| 0 <= q < r.body@.len() && #[trigger] is_lit(r.body@[q], root);
        assert(body[q] == body_item_view(nodes, &r.body@[q]));
        assert(item_holds(env, env, body[q], th));
        pos_comp(nodes, pats, r, p);
        builtin_apply_iff(t, th);
        let f = entry_in(s, facts, st, apply(t, th));
        assert(term_of(nodes, facts[f]) == apply(t, th));
    }
    let ts = root_terms(nodes, r.tests@);
    let none = ISet::<Term>::empty();
    binders_all(nodes, pats, r);
    assert forall|k: int| 0 <= k < ts.len() implies #[trigger] goal_ok(none, ts[k], th) by {
        let root = r.tests@[k];
        let t = term_of(nodes, root);
        assert(stands(r.body@, root) && builtin(t));
        let q = choose|q: int| 0 <= q < r.body@.len() && #[trigger] is_lit(r.body@[q], root);
        assert(body[q] == body_item_view(nodes, &r.body@[q]));
        assert(item_holds(env, env, body[q], th));
        assert(body_item_valid(nodes, &group_of(r).body@[q]));
        builtin_apply_iff(t, th);
        assert forall|x: nat| #[trigger] occurs(x, t) implies th.contains_key(x) && ground(
            th[x],
        ) by {
            vars_occurs(t, x);
            assert(item_vars(body[q]).contains(x));
            assert(th.dom().contains(x));
        }
        apply_ground(t, th);
        assert(node_ok(nodes, root as int));
        reveal(node_ok);
        apply_wf(t, th);
    }
}

// Every variable of a positive item is one the body binds.
proof fn binders_all(nodes: Seq<ENode>, pats: Seq<EPat>, r: ERule)
    requires
        rule_ok(nodes, pats, r),
    ensures
        forall|q: int, x: nat|
            0 <= q < r.body@.len() && body_of(nodes, r)[q] is Pos && #[trigger] item_vars(
                body_of(nodes, r)[q],
            ).contains(x) ==> binders(body_of(nodes, r)).contains(x),
{
    let body = body_of(nodes, r);
    assert(group_ok(nodes, group_of(r)));
    if r.heads@.len() > 0 {
        let c = clause_at(nodes, group_of(r).body@, group_of(r).heads@[0]);
        assert(safe_clause(c));
        assert(c.body == body);
        assert forall|q: int, x: nat|
            0 <= q < body.len() && body[q] is Pos && #[trigger] item_vars(body[q]).contains(
                x,
            ) implies binders(body).contains(x) by {
            nonlocal_binders(c, x);
        }
    } else {
        rule_binds(nodes, pats, r);
    }
}

// The same without a head: the rule's own plan binds them.
proof fn rule_binds(nodes: Seq<ENode>, pats: Seq<EPat>, r: ERule)
    requires
        rule_ok(nodes, pats, r),
    ensures
        forall|q: int, x: nat|
            0 <= q < r.body@.len() && body_of(nodes, r)[q] is Pos && #[trigger] item_vars(
                body_of(nodes, r)[q],
            ).contains(x) ==> binders(body_of(nodes, r)).contains(x),
{
    let body = body_of(nodes, r);
    let ts = root_terms(nodes, r.tests@);
    let b = pos_vars(nodes, r.pos@);
    assert forall|j: int| 0 <= j < r.body@.len() implies dealt(
        nodes,
        #[trigger] r.body@[j],
        r.pos@,
        r.tests@,
    ) by {
        assert(placed(nodes, r, j));
    }
    binders_are(nodes, r.body@, r.pos@, r.tests@);
    assert forall|q: int, x: nat|
        0 <= q < body.len() && body[q] is Pos && #[trigger] item_vars(body[q]).contains(
            x,
        ) implies binders(body).contains(x) by {
        assert(body[q] == body_item_view(nodes, &r.body@[q]));
        assert(dealt(nodes, r.body@[q], r.pos@, r.tests@));
        let root = r.body@[q]->Pos_root;
        let t = term_of(nodes, root);
        if builtin(t) {
            let k = choose|k: int| 0 <= k < r.tests@.len() && r.tests@[k] == root;
            assert(ts[k] == t);
            assert(ts.skip(0) =~= ts);
            tests_bound(ts, b, 0, k, x);
        } else {
            crate::mc_safe::binders_any(body, x);
            assert(item_binds(body[q]).contains(x));
        }
    }
}

proof fn tests_bound(ts: Seq<Term>, b: Set<nat>, i: int, k: int, x: nat)
    requires
        0 <= i <= k < ts.len(),
        conj_safe(ts.skip(i), b),
        builtin(ts[k]),
        vars(ts[k]).contains(x),
    ensures
        binds_from(ts, i, b).contains(x),
    decreases k - i,
{
    let rest = ts.skip(i);
    assert(rest[0] == ts[i]);
    assert(rest.drop_first() =~= ts.skip(i + 1));
    let b1 = b.union(binds(ts[i]));
    if i == k {
        builtin_split(ts[k], x);
        binds_from_has(ts, i + 1, b1, x);
    } else {
        tests_bound(ts, b1, i + 1, k, x);
    }
}

pub proof fn passed_settles(
    s: &ETerms,
    pats: Seq<EPat>,
    rules: Seq<ERule>,
    j: &EJoin,
    base: int,
    insts: Seq<EInst>,
    own: Seq<usize>,
    st: &EState,
    q: Seq<DocClause>,
    at: Seq<(int, int)>,
    p: Program,
)
    requires
        world_ok(s, pats, rules, j, insts),
        0 <= base <= j.facts@.len(),
        base_ok(s.arena.nodes@, rules, j.facts@, base),
        handled(s.arena.nodes@, rules, j.facts@, j.facts@.len() as int, base, insts, Seq::empty()),
        seated(s.arena.nodes@, groups_of(rules), q, at),
        passed(s.arena.nodes@, rules, j.facts@, base, insts, own, st),
        p.clauses == q + owns(s.arena.nodes@, own),
        forall|k: int|
            0 <= k < own.len() ==> (#[trigger] own[k]) < s.arena.nodes@.len() && ground(
                term_of(s.arena.nodes@, own[k]),
            ),
    ensures
        settles(p, settled_of(s.arena.nodes@, j.facts@, st)),
{
    world_parts(s, pats, rules, j, insts);
    let nodes = s.arena.nodes@;
    let facts = j.facts@;
    let z = settled_of(nodes, facts, st);
    let env = envelope(z);
    assert forall|a: Term| #[trigger] z.t.contains(a) implies !z.f.contains(a) && exists|
        ci: int,
        th: Map<nat, Term>,
    |
        founded(p, z, a, ci, th) by {
        let f = entry_in(s, facts, st, a);
        at_entry(s, facts, st, f);
        assert(st.holds(f));
        if f < base {
            base_founds(s, pats, rules, facts, base, st, q, at, p, own, f);
        } else {
            assert(upheld(nodes, rules, facts, insts, own, st, z, f));
            if own.contains(facts[f]) {
                own_founds(s, facts, st, q, p, own, f);
            } else {
                inst_founds(s, pats, rules, facts, insts, st, q, at, p, own, f);
            }
        }
    }
    assert forall|ci: int, th: Map<nat, Term>| #[trigger] live(p, env, ci, th) implies z.t.contains(
        head_at(p, ci, th),
    ) || (z.f.contains(head_at(p, ci, th)) && dead(p, z, ci, th)) by {
        if ci < q.len() {
            live_settled(s, pats, rules, facts, base, insts, st, q, at, p, own, ci, th);
        } else {
            let k = ci - q.len();
            assert(p.clauses[ci] == owns(nodes, own)[k]);
            apply_of_ground(term_of(nodes, own[k]), th);
            assert(stands_true(facts, st, own[k]));
            let f = choose|f: int|
                0 <= f < facts.len() && #[trigger] facts[f] == own[k] && st.holds(f);
            at_entry(s, facts, st, f);
        }
    }
}

proof fn own_founds(
    s: &ETerms,
    facts: Seq<usize>,
    st: &EState,
    q: Seq<DocClause>,
    p: Program,
    own: Seq<usize>,
    f: int,
)
    requires
        0 <= f < facts.len(),
        own.contains(facts[f]),
        p.clauses == q + owns(s.arena.nodes@, own),
        ground(term_of(s.arena.nodes@, facts[f])),
    ensures
        exists|ci: int, th: Map<nat, Term>|
            founded(
                p,
                settled_of(s.arena.nodes@, facts, st),
                term_of(s.arena.nodes@, facts[f]),
                ci,
                th,
            ),
{
    let nodes = s.arena.nodes@;
    let t = term_of(nodes, facts[f]);
    let k = choose|k: int| 0 <= k < own.len() && own[k] == facts[f];
    let ci = q.len() + k;
    let th = Map::<nat, Term>::empty();
    assert(p.clauses[ci] == owns(nodes, own)[k]);
    let c = p.clauses[ci];
    assert(c == fact_clause(t));
    apply_of_ground(t, th);
    assert forall|x: nat| #[trigger] th.contains_key(x) <==> nonlocal(c, x) by {
        vars_occurs(t, x);
        crate::wf_eval::no_vars(t);
    }
    assert(valuation(c, th));
    assert(founded(p, settled_of(nodes, facts, st), t, ci, th));
}

proof fn base_founds(
    s: &ETerms,
    pats: Seq<EPat>,
    rules: Seq<ERule>,
    facts: Seq<usize>,
    base: int,
    st: &EState,
    q: Seq<DocClause>,
    at: Seq<(int, int)>,
    p: Program,
    own: Seq<usize>,
    f: int,
)
    requires
        terms_ok(s),
        rules_ok(s.arena.nodes@, pats, rules),
        facts_ok(s.arena.nodes@, facts),
        0 <= f < base <= facts.len(),
        forall|e: int| 0 <= e < base ==> #[trigger] st.holds(e) && st.level(e) == e,
        base_ok(s.arena.nodes@, rules, facts, base),
        seated(s.arena.nodes@, groups_of(rules), q, at),
        p.clauses == q + owns(s.arena.nodes@, own),
    ensures
        exists|ci: int, th: Map<nat, Term>|
            founded(
                p,
                settled_of(s.arena.nodes@, facts, st),
                term_of(s.arena.nodes@, facts[f]),
                ci,
                th,
            ),
{
    let nodes = s.arena.nodes@;
    let z = settled_of(nodes, facts, st);
    let t = term_of(nodes, facts[f]);
    reveal(base_ok);
    assert(base_from(nodes, rules, facts, f));
    let (g, h, m) = choose|g: int, h: int, m: Map<nat, Term>|
        founded_at(nodes, rules, facts, f, g, h, m);
    base_body(s, pats, rules, facts, base, st, f, g, h, m);
    seat_valuation(s, pats, rules, q, at, g, h, m);
    at_entry(s, facts, st, f);
    let ci = rules[g].clauses@[h] as int;
    assert(p.clauses[ci] == q[ci]);
    assert(st.holds(f));
    let body = body_of(nodes, rules[g]);
    assert(p.clauses[ci].body == body);
    assert forall|j: int| 0 <= j < p.clauses[ci].body.len() implies #[trigger] holds_below(
        z,
        p.clauses[ci].body[j],
        m,
        (z.r)(t),
    ) by {
        assert(holds_below(z, body[j], m, f as nat));
    }
    assert(founded(p, z, t, ci, m));
}

proof fn inst_founds(
    s: &ETerms,
    pats: Seq<EPat>,
    rules: Seq<ERule>,
    facts: Seq<usize>,
    insts: Seq<EInst>,
    st: &EState,
    q: Seq<DocClause>,
    at: Seq<(int, int)>,
    p: Program,
    own: Seq<usize>,
    f: int,
)
    requires
        terms_ok(s),
        rules_ok(s.arena.nodes@, pats, rules),
        facts_ok(s.arena.nodes@, facts),
        forall|i: int|
            0 <= i < insts.len() ==> inst_ok(s.arena.nodes@, rules, facts, #[trigger] insts[i]),
        0 <= f < facts.len(),
        !own.contains(facts[f]),
        upheld(
            s.arena.nodes@,
            rules,
            facts,
            insts,
            own,
            st,
            settled_of(s.arena.nodes@, facts, st),
            f,
        ),
        seated(s.arena.nodes@, groups_of(rules), q, at),
        p.clauses == q + owns(s.arena.nodes@, own),
    ensures
        exists|ci: int, th: Map<nat, Term>|
            founded(
                p,
                settled_of(s.arena.nodes@, facts, st),
                term_of(s.arena.nodes@, facts[f]),
                ci,
                th,
            ),
{
    let nodes = s.arena.nodes@;
    let z = settled_of(nodes, facts, st);
    let t = term_of(nodes, facts[f]);
    let w = choose|i: int|
        0 <= i < insts.len() && #[trigger] founds(nodes, rules, insts[i], facts[f], z, st.level(f));
    let i = insts[w];
    let g = i.rule as int;
    let h = choose|h: int| 0 <= h < i.heads@.len() && i.heads@[h] == facts[f];
    terms_arena(s);
    crate::mc_model::sub_vals_wf(&s.arena, i.sub@, i.th@);
    seat_valuation(s, pats, rules, q, at, g, h, i.th@);
    at_entry(s, facts, st, f);
    let ci = rules[g].clauses@[h] as int;
    assert(p.clauses[ci] == q[ci]);
    let body = body_of(nodes, rules[g]);
    assert(p.clauses[ci].body == body);
    assert(term_of(nodes, i.heads@[h]) == apply(term_of(nodes, rules[g].heads@[h]), i.th@));
    assert forall|j: int| 0 <= j < p.clauses[ci].body.len() implies #[trigger] holds_below(
        z,
        p.clauses[ci].body[j],
        i.th@,
        (z.r)(t),
    ) by {
        assert(holds_below(z, body[j], i.th@, st.level(f) as nat));
    }
    assert(founded(p, z, t, ci, i.th@));
}

proof fn live_settled(
    s: &ETerms,
    pats: Seq<EPat>,
    rules: Seq<ERule>,
    facts: Seq<usize>,
    base: int,
    insts: Seq<EInst>,
    st: &EState,
    q: Seq<DocClause>,
    at: Seq<(int, int)>,
    p: Program,
    own: Seq<usize>,
    ci: int,
    th: Map<nat, Term>,
)
    requires
        terms_ok(s),
        rules_ok(s.arena.nodes@, pats, rules),
        facts_ok(s.arena.nodes@, facts),
        forall|i: int|
            0 <= i < insts.len() ==> inst_ok(s.arena.nodes@, rules, facts, #[trigger] insts[i]),
        0 <= base <= facts.len(),
        handled(s.arena.nodes@, rules, facts, facts.len() as int, base, insts, Seq::empty()),
        seated(s.arena.nodes@, groups_of(rules), q, at),
        passed(s.arena.nodes@, rules, facts, base, insts, own, st),
        p.clauses == q + owns(s.arena.nodes@, own),
        0 <= ci < q.len(),
        live(p, envelope(settled_of(s.arena.nodes@, facts, st)), ci, th),
    ensures
        ({
            let z = settled_of(s.arena.nodes@, facts, st);
            z.t.contains(head_at(p, ci, th)) || (z.f.contains(head_at(p, ci, th)) && dead(
                p,
                z,
                ci,
                th,
            ))
        }),
{
    let nodes = s.arena.nodes@;
    let z = settled_of(nodes, facts, st);
    let env = envelope(z);
    let (g, h) = at[ci];
    assert(seat_ok(nodes, groups_of(rules), q, ci, at[ci]));
    let r = rules[g];
    assert(groups_of(rules)[g] == group_of(r));
    assert(rule_ok(nodes, pats, r));
    assert(group_ok(nodes, group_of(r)));
    let c = clause_at(nodes, r.body@, r.heads@[h]);
    let body = body_of(nodes, r);
    assert(p.clauses[ci] == c);
    assert(safe_clause(clause_at(nodes, group_of(r).body@, group_of(r).heads@[h])));
    assert(valuation(c, th));
    assert forall|x: nat| #[trigger] th.dom().contains(x) == binders(body).contains(x) by {
        nonlocal_binders(c, x);
        assert(th.contains_key(x) <==> nonlocal(c, x));
    }
    assert(th.dom() =~= binders(body));
    assert forall|k: int| 0 <= k < r.body@.len() && body[k] is Pos implies #[trigger] item_holds(
        env,
        env,
        body[k],
        th,
    ) by {
        assert(p.clauses[ci].body[k] == body[k]);
    }
    live_full(s, pats, rules, facts, st, g, th);
    reveal(handled);
    assert(full(nodes, rules[g], facts, facts.len() as int, th));
    assert(covered(nodes, rules, facts, base, insts, g, th));
    let t = apply(term_of(nodes, r.heads@[h]), th);
    assert(head_at(p, ci, th) == t);
    if derived(nodes, r, facts, base, th) {
        assert(is_fact(nodes, facts, base, apply(term_of(nodes, r.heads@[h]), th)));
        let f = choose|f: int| 0 <= f < base && term_of(nodes, #[trigger] facts[f]) == t;
        assert(st.holds(f));
        at_entry(s, facts, st, f);
    } else {
        let w = choose|i: int|
            0 <= i < insts.len() && (#[trigger] insts[i]).rule == g && extends(th, insts[i].th@);
        let i = insts[w];
        assert(inst_ok(nodes, rules, facts, i));
        assert(i.th@ =~= th) by {
            assert forall|x: nat| #[trigger] i.th@.dom().contains(x) implies i.th@[x] == th[x] by {
                assert(i.th@.contains_key(x));
            }
        }
        assert(i.heads@.len() == r.heads@.len());
        assert(term_of(nodes, i.heads@[h]) == t);
        assert(heads_settled(nodes, rules, facts, st, z, i));
        assert(head_settled(nodes, rules, facts, st, z, i, h));
        let f = choose|f: int|
            0 <= f < facts.len() && #[trigger] facts[f] == i.heads@[h] && (st.holds(f)
                || refuted_at(z, body_of(nodes, rules[i.rule as int]), i.th@, st.level(f) as nat));
        at_entry(s, facts, st, f);
        if !st.holds(f) {
            let k = choose|k: int|
                0 <= k < body.len() && #[trigger] refutes(z, body[k], th, st.level(f) as nat);
            assert(refutes(z, p.clauses[ci].body[k], th, (z.r)(head_at(p, ci, th))));
        }
    }
}

// --- the check ---
pub const MAX_WORK: usize = 400_000_000;

// The entry of a node in the fact table.
pub fn entry_of(j: &EJoin, node: usize) -> (r: Option<usize>)
    requires
        at_ok(j.facts@, j.at@),
    ensures
        r matches Some(f) ==> f < j.facts@.len() && j.facts@[f as int] == node,
{
    let e = j.entry(node);
    if e == 0 {
        None
    } else {
        Some(e - 1)
    }
}

// Every head of the instance is true, or false with a body item that refutes it no later.
fn check_inst(
    s: &mut ETerms,
    pats: &Vec<EPat>,
    rules: &Vec<ERule>,
    j: &EJoin,
    st: &EState,
    i: &EInst,
    fuel: &mut usize,
) -> (r: Result<bool, EResource>)
    requires
        terms_ok(old(s)),
        rules_ok(old(s).arena.nodes@, pats@, rules@),
        solver_ok(old(s).arena.nodes@, pats@, j, st),
        at_ok(j.facts@, j.at@),
        inst_ok(old(s).arena.nodes@, rules@, j.facts@, *i),
    ensures
        grown(old(s), final(s)),
        r matches Ok(true) ==> heads_settled(
            old(s).arena.nodes@,
            rules@,
            j.facts@,
            st,
            settled_of(old(s).arena.nodes@, j.facts@, st),
            *i,
        ),
{
    let ghost s0 = *s;
    let ghost nodes = s.arena.nodes@;
    let ghost z = settled_of(nodes, j.facts@, st);
    let ghost body = body_of(nodes, rules@[i.rule as int]);
    let mut seen: Option<usize> = None;
    let mut h = 0usize;
    proof {
        grown_refl(s);
    }
    while h < i.heads.len()
        invariant
            s0 == *old(s),
            grown(&s0, s),
            terms_ok(s),
            terms_ok(&s0),
            nodes == s0.arena.nodes@,
            z == settled_of(nodes, j.facts@, st),
            body == body_of(nodes, rules@[i.rule as int]),
            rules_ok(nodes, pats@, rules@),
            solver_ok(nodes, pats@, j, st),
            at_ok(j.facts@, j.at@),
            inst_ok(nodes, rules@, j.facts@, *i),
            h <= i.heads@.len(),
            seen matches Some(n) ==> refuted_at(z, body, i.th@, n as nat),
            forall|q: int|
                0 <= q < h ==> #[trigger] head_settled(nodes, rules@, j.facts@, st, z, *i, q),
        decreases i.heads@.len() - h,
    {
        let f = match entry_of(j, i.heads[h]) {
            Some(f) => f,
            None => {
                return Ok(false);
            },
        };
        if !st.is(f) {
            let n = st.rank(f);
            let known = match seen {
                Some(m) => m == n,
                None => false,
            };
            if !known {
                let ghost s1 = *s;
                proof {
                    solver_grow(&s0, s, pats@, rules@, j, st, *i);
                }
                let ok = refuted(s, pats, rules, j, st, i, n, fuel);
                proof {
                    grown_trans(&s0, &s1, s);
                }
                match ok {
                    Err(e) => {
                        return Err(e);
                    },
                    Ok(false) => {
                        return Ok(false);
                    },
                    Ok(true) => {},
                }
                proof {
                    settled_grow(&s0, &s1, j.facts@, st);
                    assert(rule_ok(nodes, pats@, rules@[i.rule as int]));
                    rule_grow(&s0, s1.arena.nodes@, pats@, rules@[i.rule as int]);
                }
                seen = Some(n);
            }
        }
        assert(head_settled(nodes, rules@, j.facts@, st, z, *i, h as int)) by {
            assert(j.facts@[f as int] == i.heads@[h as int]);
        }
        h += 1;
    }
    Ok(true)
}

// Head h of the instance is the node: a rule can hold a head per clause of the knowledge base, so a
// search per fact would be quadratic.
pub fn has_head(i: &EInst, h: usize, node: usize) -> (r: bool)
    ensures
        r ==> i.heads@.contains(node),
{
    if h < i.heads.len() && i.heads[h] == node {
        assert(i.heads@[h as int] == node);
        true
    } else {
        false
    }
}

// The settled check (contract wfc D4) of the facts from lo + the instances from ilo on: `why` names
// per fact the instance that founds it, or past them the patient's clause that states it. false =
// the proposal settles nothing.
pub fn check(
    s: &mut ETerms,
    pats: &Vec<EPat>,
    rules: &Vec<ERule>,
    j: &EJoin,
    lo: usize,
    insts: &Vec<EInst>,
    ilo: usize,
    own: &Vec<usize>,
    st: &EState,
    why: &Vec<(usize, usize)>,
    fuel: &mut usize,
) -> (r: Result<bool, EResource>)
    requires
        world_ok(old(s), pats@, rules@, j, insts@),
        j.n == j.facts@.len(),
        lo <= j.facts@.len(),
        ilo <= insts@.len(),
        st.covers(j.facts@.len() as int),
    ensures
        grown(old(s), final(s)),
        r matches Ok(true) ==> graded(
            old(s).arena.nodes@,
            rules@,
            j.facts@,
            insts@,
            own@,
            st,
            lo as int,
            ilo as int,
        ),
{
    let ghost s0 = *s;
    let ghost nodes = s.arena.nodes@;
    let ghost facts = j.facts@;
    let n = j.facts.len();
    proof {
        world_parts(s, pats@, rules@, j, insts@);
        grown_refl(s);
    }
    let ghost z = settled_of(nodes, facts, st);
    let mut f = lo;
    let mut last: Option<(usize, usize)> = None;
    while f < n
        invariant
            s0 == *old(s),
            grown(&s0, s),
            terms_ok(s),
            nodes == s0.arena.nodes@,
            world_ok(&s0, pats@, rules@, j, insts@),
            facts == j.facts@,
            j.n == n,
            z == settled_of(nodes, facts, st),
            lo <= f <= n,
            n == facts.len(),
            st.covers(n as int),
            last matches Some((i, m)) ==> i < insts@.len() && body_below_n(
                z,
                body_of(nodes, rules@[insts@[i as int].rule as int]),
                insts@[i as int].th@,
                m as nat,
            ),
            upheld_in(nodes, rules@, facts, insts@, own@, st, lo as int, f as int),
        decreases n - f,
    {
        if st.is(f) {
            if f - lo >= why.len() {
                return Ok(false);
            }
            let (w, h) = why[f - lo];
            let node = j.facts[f];
            if w >= insts.len() {
                let k = w - insts.len();
                if k >= own.len() || own[k] != node {
                    return Ok(false);
                }
                assert(own@.contains(facts[f as int]));
            } else {
                if !has_head(&insts[w], h, node) {
                    return Ok(false);
                }
                let m = st.rank(f);
                let known = match last {
                    Some((i, x)) => i == w && x == m,
                    None => false,
                };
                if !known {
                    let ghost s1 = *s;
                    proof {
                        world_grow(&s0, s, pats@, rules@, j, insts@);
                        world_parts(s, pats@, rules@, j, insts@);
                    }
                    let ok = supports(s, pats, rules, j, st, &insts[w], m, fuel);
                    proof {
                        grown_trans(&s0, &s1, s);
                    }
                    match ok {
                        Err(e) => {
                            return Err(e);
                        },
                        Ok(false) => {
                            return Ok(false);
                        },
                        Ok(true) => {},
                    }
                    proof {
                        world_parts(&s0, pats@, rules@, j, insts@);
                        settled_grow(&s0, &s1, facts, st);
                        let r = rules@[insts@[w as int].rule as int];
                        assert(rule_ok(nodes, pats@, r));
                        rule_grow(&s0, s1.arena.nodes@, pats@, r);
                    }
                    last = Some((w, m));
                }
                assert(founds(nodes, rules@, insts@[w as int], facts[f as int], z, m));
            }
            assert(upheld(nodes, rules@, facts, insts@, own@, st, z, f as int));
        }
        f += 1;
    }
    let mut i = ilo;
    while i < insts.len()
        invariant
            s0 == *old(s),
            grown(&s0, s),
            terms_ok(s),
            nodes == s0.arena.nodes@,
            world_ok(&s0, pats@, rules@, j, insts@),
            facts == j.facts@,
            j.n == n,
            z == settled_of(nodes, facts, st),
            n == facts.len(),
            st.covers(n as int),
            ilo <= i <= insts@.len(),
            insts_settled(nodes, rules@, facts, insts@, st, ilo as int, i as int),
        decreases insts@.len() - i,
    {
        let ghost s1 = *s;
        proof {
            world_grow(&s0, s, pats@, rules@, j, insts@);
            world_parts(s, pats@, rules@, j, insts@);
        }
        let ok = check_inst(s, pats, rules, j, st, &insts[i], fuel);
        proof {
            grown_trans(&s0, &s1, s);
        }
        match ok {
            Err(e) => {
                return Err(e);
            },
            Ok(false) => {
                return Ok(false);
            },
            Ok(true) => {},
        }
        proof {
            world_parts(&s0, pats@, rules@, j, insts@);
            settled_grow(&s0, &s1, facts, st);
            let r = rules@[insts@[i as int].rule as int];
            assert(rule_ok(nodes, pats@, r));
            rule_grow(&s0, s1.arena.nodes@, pats@, r);
            assert forall|h: int| 0 <= h < insts@[i as int].heads@.len() implies head_settled(
                nodes,
                rules@,
                facts,
                st,
                z,
                insts@[i as int],
                h,
            ) by {
                assert(head_settled(s1.arena.nodes@, rules@, facts, st, z, insts@[i as int], h));
            }
            assert(heads_settled(nodes, rules@, facts, st, z, insts@[i as int]));
        }
        i += 1;
    }
    let mut k = 0usize;
    while k < own.len()
        invariant
            s0 == *old(s),
            grown(&s0, s),
            at_ok(facts, j.at@),
            facts == j.facts@,
            st.covers(facts.len() as int),
            k <= own@.len(),
            forall|q: int| 0 <= q < k ==> stands_true(facts, st, #[trigger] own@[q]),
        decreases own@.len() - k,
    {
        match entry_of(j, own[k]) {
            Some(f) => {
                if !st.is(f) {
                    return Ok(false);
                }
                assert(facts[f as int] == own@[k as int]);
            },
            None => {
                return Ok(false);
            },
        }
        k += 1;
    }
    Ok(true)
}

// A longer store changes no term, so what was graded stays.
proof fn bodies_grow(
    a: &ETerms,
    b: &ETerms,
    pats: Seq<EPat>,
    rules: Seq<ERule>,
    j: &EJoin,
    insts: Seq<EInst>,
)
    requires
        world_ok(a, pats, rules, j, insts),
        grown(a, b),
    ensures
        forall|i: int|
            0 <= i < insts.len() ==> body_of(
                b.arena.nodes@,
                rules[(#[trigger] insts[i]).rule as int],
            ) == body_of(a.arena.nodes@, rules[insts[i].rule as int]),
{
    world_parts(a, pats, rules, j, insts);
    let nodes = a.arena.nodes@;
    assert forall|i: int| 0 <= i < insts.len() implies body_of(
        b.arena.nodes@,
        rules[(#[trigger] insts[i]).rule as int],
    ) == body_of(nodes, rules[insts[i].rule as int]) by {
        assert(inst_ok(nodes, rules, j.facts@, insts[i]));
        let r = rules[insts[i].rule as int];
        assert(rule_ok(nodes, pats, r));
        rule_grow(a, b.arena.nodes@, pats, r);
    }
}

pub proof fn graded_grow(
    a: &ETerms,
    b: &ETerms,
    pats: Seq<EPat>,
    rules: Seq<ERule>,
    j: &EJoin,
    insts: Seq<EInst>,
    own: Seq<usize>,
    st: &EState,
    lo: int,
    ilo: int,
)
    requires
        world_ok(a, pats, rules, j, insts),
        grown(a, b),
        0 <= ilo,
        graded(a.arena.nodes@, rules, j.facts@, insts, own, st, lo, ilo),
    ensures
        graded(b.arena.nodes@, rules, j.facts@, insts, own, st, lo, ilo),
{
    let (x, y) = (a.arena.nodes@, b.arena.nodes@);
    let facts = j.facts@;
    world_parts(a, pats, rules, j, insts);
    settled_grow(a, b, facts, st);
    bodies_grow(a, b, pats, rules, j, insts);
    let z = settled_of(y, facts, st);
    assert(upheld_in(y, rules, facts, insts, own, st, lo, facts.len() as int)) by {
        assert forall|f: int| lo <= f < facts.len() && #[trigger] st.holds(f) implies upheld(
            y,
            rules,
            facts,
            insts,
            own,
            st,
            z,
            f,
        ) by {
            assert(upheld(x, rules, facts, insts, own, st, z, f));
            if !own.contains(facts[f]) {
                let i = choose|i: int|
                    0 <= i < insts.len() && #[trigger] founds(
                        x,
                        rules,
                        insts[i],
                        facts[f],
                        z,
                        st.level(f),
                    );
                assert(founds(y, rules, insts[i], facts[f], z, st.level(f)));
            }
        }
    }
    assert(insts_settled(y, rules, facts, insts, st, ilo, insts.len() as int)) by {
        assert forall|i: int| ilo <= i < insts.len() implies heads_settled(
            y,
            rules,
            facts,
            st,
            z,
            #[trigger] insts[i],
        ) by {
            assert(heads_settled(x, rules, facts, st, z, insts[i]));
            assert forall|h: int| 0 <= h < insts[i].heads@.len() implies #[trigger] head_settled(
                y,
                rules,
                facts,
                st,
                z,
                insts[i],
                h,
            ) by {
                assert(head_settled(x, rules, facts, st, z, insts[i], h));
            }
        }
    }
}

pub open spec fn refounded(
    nodes: Seq<ENode>,
    rules: Seq<ERule>,
    insts: Seq<EInst>,
    z: Settled,
    keep: Seq<(usize, usize)>,
    n: int,
) -> bool {
    forall|q: int|
        0 <= q < n ==> (#[trigger] keep[q]).0 < insts.len() && body_below_n(
            z,
            body_of(nodes, rules[insts[keep[q].0 as int].rule as int]),
            insts[keep[q].0 as int].th@,
            keep[q].1 as nat,
        )
}

pub proof fn refounded_grow(
    a: &ETerms,
    b: &ETerms,
    pats: Seq<EPat>,
    rules: Seq<ERule>,
    j: &EJoin,
    insts: Seq<EInst>,
    st: &EState,
    keep: Seq<(usize, usize)>,
)
    requires
        world_ok(a, pats, rules, j, insts),
        grown(a, b),
        refounded(
            a.arena.nodes@,
            rules,
            insts,
            settled_of(a.arena.nodes@, j.facts@, st),
            keep,
            keep.len() as int,
        ),
    ensures
        refounded(
            b.arena.nodes@,
            rules,
            insts,
            settled_of(b.arena.nodes@, j.facts@, st),
            keep,
            keep.len() as int,
        ),
{
    world_parts(a, pats, rules, j, insts);
    settled_grow(a, b, j.facts@, st);
    bodies_grow(a, b, pats, rules, j, insts);
    assert forall|q: int| 0 <= q < keep.len() implies (#[trigger] keep[q]).0 < insts.len()
        && body_below_n(
        settled_of(b.arena.nodes@, j.facts@, st),
        body_of(b.arena.nodes@, rules[insts[keep[q].0 as int].rule as int]),
        insts[keep[q].0 as int].th@,
        keep[q].1 as nat,
    ) by {
        assert(keep[q].0 < insts.len());
        let i = insts[keep[q].0 as int];
        assert(body_of(b.arena.nodes@, rules[i.rule as int]) == body_of(
            a.arena.nodes@,
            rules[i.rule as int],
        ));
    }
}

} // verus!
