use crate::k2_term::*;
#[cfg(verus_keep_ghost)]
use crate::mc_subst::*;
use crate::wf_inst::*;
use crate::wf_join::*;
use crate::wf_may::*;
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

// The one loop that enumerates a program's live instances (contract wfc D5): over the knowledge
// base at load, resumed over a patient's facts at a call.
pub const MAX_FACTS: usize = 20_000_000;

pub const MAX_INSTS: usize = 10_000_000;

// --- the enumerator at every later size of the store ---
proof fn pos_grow(
    s: &ETerms,
    b: Seq<ENode>,
    pats: Seq<EPat>,
    nv: usize,
    pos: Seq<ELit>,
    x: nat,
    i: int,
)
    requires
        terms_ok(s),
        s.arena.nodes@.is_prefix_of(b),
        pos_ok(s.arena.nodes@, pats, nv, pos),
        0 <= i <= pos.len(),
    ensures
        bound_by(b, pos, i, x) == bound_by(s.arena.nodes@, pos, i, x),
{
    let a = s.arena.nodes@;
    if bound_by(a, pos, i, x) {
        let q = choose|q: int| 0 <= q < i && #[trigger] occurs(x, term_of(a, pos[q].root));
        assert(term_of(b, pos[q].root) == term_of(a, pos[q].root));
    }
    if bound_by(b, pos, i, x) {
        let q = choose|q: int| 0 <= q < i && #[trigger] occurs(x, term_of(b, pos[q].root));
        assert(term_of(b, pos[q].root) == term_of(a, pos[q].root));
    }
}

pub proof fn rec_grow(
    s: &ETerms,
    b: Seq<ENode>,
    pats: Seq<EPat>,
    rules: Seq<ERule>,
    facts: Seq<usize>,
    n: int,
    r: ERec,
)
    requires
        terms_ok(s),
        s.arena.nodes@.is_prefix_of(b),
        joins_ok(s.arena.nodes@, pats, rules),
        facts_ok(s.arena.nodes@, facts),
        n <= facts.len(),
        rec_ok(s.arena.nodes@, rules, facts, n, r),
    ensures
        rec_ok(b, rules, facts, n, r),
{
    let a = s.arena.nodes@;
    let pos = rules[r.rule as int].pos@;
    assert(pos_ok(a, pats, rules[r.rule as int].nv, pos));
    sub_ok_prefix(a, b, r.sub@, r.th@);
    assert forall|j: int| 0 <= j < r.at implies {
        &&& (#[trigger] r.from@[j]) < n
        &&& apply(term_of(b, pos[j].root), r.th@) == term_of(b, facts[r.from@[j] as int])
    } by {
        assert(facts[r.from@[j] as int] < a.len());
        assert(pos[j].root < a.len());
    }
    assert forall|x: nat| #[trigger]
        r.th@.contains_key(x) <==> bound_by(b, pos, r.at as int, x) by {
        pos_grow(s, b, pats, rules[r.rule as int].nv, pos, x, r.at as int);
    }
}

proof fn rec_key_grow(
    s: &ETerms,
    b: Seq<ENode>,
    pats: Seq<EPat>,
    rules: Seq<ERule>,
    facts: Seq<usize>,
    n: int,
    r: ERec,
)
    requires
        terms_ok(s),
        s.arena.nodes@.is_prefix_of(b),
        joins_ok(s.arena.nodes@, pats, rules),
        rec_ok(s.arena.nodes@, rules, facts, n, r),
        r.at < rules[r.rule as int].pos@.len(),
    ensures
        rec_key(b, pats, rules, r) == rec_key(s.arena.nodes@, pats, rules, r),
{
    let a = s.arena.nodes@;
    let pos = rules[r.rule as int].pos@;
    let l = pos[r.at as int];
    assert(pos_ok(a, pats, rules[r.rule as int].nv, pos));
    let p = pats[l.pat as int];
    assert(pat_ok(a, p, l.root, |x: nat| bound_by(a, pos, r.at as int, x)));
    terms_arena(s);
    assert(node_ok(a, l.root as int));
    kids_ok(a, l.root);
    kids_grow(a, b, l.root);
    let (x, y) = (lit_ids(a, p.mask@, l.root, r.sub@), lit_ids(b, p.mask@, l.root, r.sub@));
    assert forall|j: int| 0 <= j < x.len() implies x[j] == y[j] by {
        let c = kids(a, l.root)[p.mask@[j] as int];
        assert(p.mask@[j] < p.arity);
        assert(c < a.len());
        assert(b[c as int] == a[c as int]);
    }
    assert(x =~= y);
}

pub proof fn core_grow(s: &ETerms, b: Seq<ENode>, pats: Seq<EPat>, rules: Seq<ERule>, j: &EJoin)
    requires
        terms_ok(s),
        s.arena.nodes@.is_prefix_of(b),
        joins_ok(s.arena.nodes@, pats, rules),
        j.core_ok(s.arena.nodes@, pats, rules),
    ensures
        j.core_ok(b, pats, rules),
{
    let a = s.arena.nodes@;
    crate::wf_eval::index_grow(s, b, pats, j.facts@, j.n as int, &j.ix);
    may_grow(s, b, pats, &j.may);
    assert forall|f: int| 0 <= f < j.facts@.len() implies j.may.poss@.contains(
        term_of(b, #[trigger] j.facts@[f]),
    ) by {
        assert(j.facts@[f] < a.len());
        assert(j.may.poss@.contains(term_of(a, j.facts@[f])));
    }
    assert forall|r: int| 0 <= r < j.recs@.len() implies {
        &&& rec_ok(b, rules, j.facts@, j.n as int, #[trigger] j.recs@[r])
        &&& j.recs@[r].at < rules[j.recs@[r].rule as int].pos@.len()
        &&& j.rix.key@[r] == rec_key(b, pats, rules, j.recs@[r])
    } by {
        rec_grow(s, b, pats, rules, j.facts@, j.n as int, j.recs@[r]);
        rec_key_grow(s, b, pats, rules, j.facts@, j.n as int, j.recs@[r]);
    }
}

pub proof fn reads_grow(
    s: &ETerms,
    b: Seq<ENode>,
    pats: Seq<EPat>,
    nv: usize,
    pos: Seq<ELit>,
    f0: Seq<usize>,
    f1: Seq<usize>,
    n: int,
    i0: int,
    i: int,
    m: Map<nat, Term>,
)
    requires
        terms_ok(s),
        s.arena.nodes@.is_prefix_of(b),
        pos_ok(s.arena.nodes@, pats, nv, pos),
        facts_ok(s.arena.nodes@, f0),
        f0.is_prefix_of(f1),
        0 <= n <= f0.len(),
        0 <= i0,
        i <= pos.len(),
    ensures
        reads(b, pos, f1, n, i0, i, m) == reads(s.arena.nodes@, pos, f0, n, i0, i, m),
{
    let a = s.arena.nodes@;
    assert forall|j: int| i0 <= j < i implies is_fact(
        b,
        f1,
        n,
        apply(term_of(b, (#[trigger] pos[j]).root), m),
    ) == is_fact(a, f0, n, apply(term_of(a, pos[j].root), m)) by {
        assert(term_of(b, pos[j].root) == term_of(a, pos[j].root));
        let t = apply(term_of(a, pos[j].root), m);
        fact_grow(a, b, f0, f1, n, t);
    }
    if reads(b, pos, f1, n, i0, i, m) {
        assert forall|j: int| i0 <= j < i implies is_fact(
            a,
            f0,
            n,
            apply(term_of(a, (#[trigger] pos[j]).root), m),
        ) by {
            assert(is_fact(b, f1, n, apply(term_of(b, pos[j].root), m)));
        }
    }
    if reads(a, pos, f0, n, i0, i, m) {
        assert forall|j: int| i0 <= j < i implies is_fact(
            b,
            f1,
            n,
            apply(term_of(b, (#[trigger] pos[j]).root), m),
        ) by {
            assert(is_fact(a, f0, n, apply(term_of(a, pos[j].root), m)));
        }
    }
}

pub proof fn fact_grow(
    a: Seq<ENode>,
    b: Seq<ENode>,
    f0: Seq<usize>,
    f1: Seq<usize>,
    n: int,
    t: Term,
)
    requires
        a.is_prefix_of(b),
        facts_ok(a, f0),
        f0.is_prefix_of(f1),
        0 <= n <= f0.len(),
    ensures
        is_fact(b, f1, n, t) == is_fact(a, f0, n, t),
{
    assert forall|f: int| 0 <= f < n implies f1[f] == f0[f] && #[trigger] term_of(b, f1[f])
        == term_of(a, f0[f]) by {
        assert(f0[f] < a.len());
    }
    if is_fact(b, f1, n, t) {
        let f = choose|f: int| 0 <= f < n && term_of(b, #[trigger] f1[f]) == t;
        assert(term_of(a, f0[f]) == t);
    }
    if is_fact(a, f0, n, t) {
        let f = choose|f: int| 0 <= f < n && term_of(a, #[trigger] f0[f]) == t;
        assert(term_of(b, f1[f]) == t);
    }
}

pub proof fn joined_grow(
    s: &ETerms,
    b: Seq<ENode>,
    pats: Seq<EPat>,
    rules: Seq<ERule>,
    f0: Seq<usize>,
    f1: Seq<usize>,
    n: int,
    recs: Seq<ERec>,
    poss: ISet<Term>,
)
    requires
        terms_ok(s),
        s.arena.nodes@.is_prefix_of(b),
        joins_ok(s.arena.nodes@, pats, rules),
        facts_ok(s.arena.nodes@, f0),
        f0.is_prefix_of(f1),
        0 <= n <= f0.len(),
        joined(s.arena.nodes@, rules, f0, n, recs, poss),
    ensures
        joined(b, rules, f1, n, recs, poss),
{
    let a = s.arena.nodes@;
    assert forall|g: int, i: int, m: Map<nat, Term>|
        0 <= g < rules.len() && 0 <= i < rules[g].pos@.len() && #[trigger] reads(
            b,
            rules[g].pos@,
            f1,
            n,
            0,
            i,
            m,
        ) implies has_rec(recs, g, i, m) || lost(b, rules[g].pos@, i, m, poss) by {
        assert(pos_ok(a, pats, rules[g].nv, rules[g].pos@));
        reads_grow(s, b, pats, rules[g].nv, rules[g].pos@, f0, f1, n, 0, i, m);
        assert(rules[g].pos@[i].root < a.len());
        assert(term_of(b, rules[g].pos@[i].root) == term_of(a, rules[g].pos@[i].root));
    }
}

// --- what a call may have to take back ---
// b = a with entries appended everywhere: a cut restores a, whatever the append left behind.
pub open spec fn later(a: &EJoin, b: &EJoin) -> bool {
    &&& cuttable(b)
    &&& a.facts@.is_prefix_of(b.facts@)
    &&& a.ix.who@.is_prefix_of(b.ix.who@)
    &&& a.ix.ch.key@.is_prefix_of(b.ix.ch.key@)
    &&& a.recs@.is_prefix_of(b.recs@)
    &&& a.rix.key@.is_prefix_of(b.rix.key@)
    &&& b.may == a.may
}

pub open spec fn cuttable(j: &EJoin) -> bool {
    &&& at_ok(j.facts@, j.at@)
    &&& facts_distinct(j.facts@)
    &&& j.ix.ch.ok()
    &&& j.ix.who@.len() == j.ix.ch.key@.len()
    &&& j.rix.ok()
    &&& j.rix.key@.len() == j.recs@.len()
}

pub proof fn core_cuttable(j: &EJoin, nodes: Seq<ENode>, pats: Seq<EPat>, rules: Seq<ERule>)
    requires
        j.core_ok(nodes, pats, rules),
    ensures
        cuttable(j),
        later(j, j),
{
    prefix_refl(j.facts@);
    prefix_refl(j.ix.who@);
    prefix_refl(j.ix.ch.key@);
    prefix_refl(j.recs@);
    prefix_refl(j.rix.key@);
}

pub proof fn later_trans(a: &EJoin, b: &EJoin, c: &EJoin)
    requires
        later(a, b),
        later(b, c),
    ensures
        later(a, c),
{
    prefix_trans(a.facts@, b.facts@, c.facts@);
    prefix_trans(a.ix.who@, b.ix.who@, c.ix.who@);
    prefix_trans(a.ix.ch.key@, b.ix.ch.key@, c.ix.ch.key@);
    prefix_trans(a.recs@, b.recs@, c.recs@);
    prefix_trans(a.rix.key@, b.rix.key@, c.rix.key@);
}

// --- the enumerated world ---
#[verifier::opaque]
pub open spec fn world_ok(
    s: &ETerms,
    pats: Seq<EPat>,
    rules: Seq<ERule>,
    j: &EJoin,
    insts: Seq<EInst>,
) -> bool {
    &&& terms_ok(s)
    &&& rules_ok(s.arena.nodes@, pats, rules)
    &&& j.core_ok(s.arena.nodes@, pats, rules)
    &&& joined(s.arena.nodes@, rules, j.facts@, j.n as int, j.recs@, j.may.poss@)
    &&& heads_in(s.arena.nodes@, rules, j.may.poss@)
    &&& forall|i: int|
        0 <= i < insts.len() ==> inst_ok(s.arena.nodes@, rules, j.facts@, #[trigger] insts[i])
}

// Every head of the rule under m is one of the first `base` facts, and nothing in it is negated.
pub open spec fn derived(
    nodes: Seq<ENode>,
    r: ERule,
    facts: Seq<usize>,
    base: int,
    m: Map<nat, Term>,
) -> bool {
    &&& r.nafs@.len() == 0
    &&& forall|h: int|
        0 <= h < r.heads@.len() ==> is_fact(
            nodes,
            facts,
            base,
            apply(term_of(nodes, #[trigger] r.heads@[h]), m),
        )
}

pub open spec fn has_inst(insts: Seq<EInst>, g: int, m: Map<nat, Term>) -> bool {
    exists|i: int|
        0 <= i < insts.len() && (#[trigger] insts[i]).rule == g && extends(m, insts[i].th@)
}

pub open spec fn covered(
    nodes: Seq<ENode>,
    rules: Seq<ERule>,
    facts: Seq<usize>,
    base: int,
    insts: Seq<EInst>,
    g: int,
    m: Map<nat, Term>,
) -> bool {
    derived(nodes, rules[g], facts, base, m) || has_inst(insts, g, m)
}

pub open spec fn full(
    nodes: Seq<ENode>,
    r: ERule,
    facts: Seq<usize>,
    n: int,
    m: Map<nat, Term>,
) -> bool {
    reads(nodes, r.pos@, facts, n, 0, r.pos@.len() as int, m) && tests_hold(nodes, r, m)
}

// Every live instance over the first n facts is covered, or still waits in `out`.
#[verifier::opaque]
pub open spec fn handled(
    nodes: Seq<ENode>,
    rules: Seq<ERule>,
    facts: Seq<usize>,
    n: int,
    base: int,
    insts: Seq<EInst>,
    out: Seq<ERec>,
) -> bool {
    forall|g: int, m: Map<nat, Term>|
        0 <= g < rules.len() && #[trigger] full(nodes, rules[g], facts, n, m) ==> covered(
            nodes,
            rules,
            facts,
            base,
            insts,
            g,
            m,
        ) || has_rec(out, g, rules[g].pos@.len() as int, m)
}

// Base fact f follows from earlier ones by a rule without a negation.
pub open spec fn founded_at(
    nodes: Seq<ENode>,
    rules: Seq<ERule>,
    facts: Seq<usize>,
    f: int,
    g: int,
    h: int,
    m: Map<nat, Term>,
) -> bool {
    &&& 0 <= g < rules.len()
    &&& 0 <= h < rules[g].heads@.len()
    &&& rules[g].nafs@.len() == 0
    &&& m.dom() == binders(body_of(nodes, rules[g]))
    &&& forall|k: nat| #[trigger] m.contains_key(k) ==> ground_wf(m[k])
    &&& apply(term_of(nodes, rules[g].heads@[h]), m) == term_of(nodes, facts[f])
    &&& full(nodes, rules[g], facts, f, m)
}

pub open spec fn base_from(
    nodes: Seq<ENode>,
    rules: Seq<ERule>,
    facts: Seq<usize>,
    f: int,
) -> bool {
    exists|g: int, h: int, m: Map<nat, Term>| founded_at(nodes, rules, facts, f, g, h, m)
}

#[verifier::opaque]
pub open spec fn base_ok(
    nodes: Seq<ENode>,
    rules: Seq<ERule>,
    facts: Seq<usize>,
    base: int,
) -> bool {
    forall|f: int| 0 <= f < base ==> #[trigger] base_from(nodes, rules, facts, f)
}

pub open spec fn inst_closed(facts: Seq<usize>, i: EInst) -> bool {
    forall|h: int| 0 <= h < i.heads@.len() ==> facts.contains(#[trigger] i.heads@[h])
}

// Every head of every stored instance is a fact.
pub open spec fn closed_in(facts: Seq<usize>, insts: Seq<EInst>) -> bool {
    forall|i: int| 0 <= i < insts.len() ==> inst_closed(facts, #[trigger] insts[i])
}

// --- growth of what was found ---
pub proof fn full_grow(
    s: &ETerms,
    b: Seq<ENode>,
    pats: Seq<EPat>,
    r: ERule,
    f0: Seq<usize>,
    f1: Seq<usize>,
    n: int,
    m: Map<nat, Term>,
)
    requires
        terms_ok(s),
        s.arena.nodes@.is_prefix_of(b),
        pats_ok(pats),
        rule_ok(s.arena.nodes@, pats, r),
        facts_ok(s.arena.nodes@, f0),
        f0.is_prefix_of(f1),
        0 <= n <= f0.len(),
    ensures
        full(b, r, f1, n, m) == full(s.arena.nodes@, r, f0, n, m),
{
    rule_grow(s, b, pats, r);
    reads_grow(s, b, pats, r.nv, r.pos@, f0, f1, n, 0, r.pos@.len() as int, m);
}

proof fn fact_mono(nodes: Seq<ENode>, facts: Seq<usize>, n: int, n1: int, t: Term)
    requires
        is_fact(nodes, facts, n, t),
        n <= n1,
    ensures
        is_fact(nodes, facts, n1, t),
{
    let f = choose|f: int| 0 <= f < n && term_of(nodes, #[trigger] facts[f]) == t;
    assert(term_of(nodes, facts[f]) == t);
}

pub proof fn handled_grow(
    s: &ETerms,
    b: Seq<ENode>,
    pats: Seq<EPat>,
    rules: Seq<ERule>,
    f0: Seq<usize>,
    f1: Seq<usize>,
    n: int,
    b0: int,
    b1: int,
    i0: Seq<EInst>,
    i1: Seq<EInst>,
    out: Seq<ERec>,
)
    requires
        terms_ok(s),
        s.arena.nodes@.is_prefix_of(b),
        rules_ok(s.arena.nodes@, pats, rules),
        facts_ok(s.arena.nodes@, f0),
        f0.is_prefix_of(f1),
        0 <= n <= f0.len(),
        0 <= b0 <= f0.len(),
        b0 <= b1,
        i0.is_prefix_of(i1),
        handled(s.arena.nodes@, rules, f0, n, b0, i0, out),
    ensures
        handled(b, rules, f1, n, b1, i1, out),
{
    reveal(handled);
    let a = s.arena.nodes@;
    assert forall|g: int, m: Map<nat, Term>|
        0 <= g < rules.len() && #[trigger] full(b, rules[g], f1, n, m) implies covered(
        b,
        rules,
        f1,
        b1,
        i1,
        g,
        m,
    ) || has_rec(out, g, rules[g].pos@.len() as int, m) by {
        assert(rule_ok(a, pats, rules[g]));
        full_grow(s, b, pats, rules[g], f0, f1, n, m);
        assert(full(a, rules[g], f0, n, m));
        if derived(a, rules[g], f0, b0, m) {
            rule_grow(s, b, pats, rules[g]);
            assert forall|h: int| 0 <= h < rules[g].heads@.len() implies is_fact(
                b,
                f1,
                b1,
                apply(term_of(b, #[trigger] rules[g].heads@[h]), m),
            ) by {
                let t = apply(term_of(a, rules[g].heads@[h]), m);
                fact_grow(a, b, f0, f1, b0, t);
                fact_mono(b, f1, b0, b1, t);
            }
        } else if has_inst(i0, g, m) {
            let i = choose|i: int|
                0 <= i < i0.len() && (#[trigger] i0[i]).rule == g && extends(m, i0[i].th@);
            assert(i1[i] == i0[i]);
        }
    }
}

pub proof fn base_grow(
    s: &ETerms,
    b: Seq<ENode>,
    pats: Seq<EPat>,
    rules: Seq<ERule>,
    f0: Seq<usize>,
    f1: Seq<usize>,
    base: int,
)
    requires
        terms_ok(s),
        s.arena.nodes@.is_prefix_of(b),
        rules_ok(s.arena.nodes@, pats, rules),
        facts_ok(s.arena.nodes@, f0),
        f0.is_prefix_of(f1),
        base <= f0.len(),
        base_ok(s.arena.nodes@, rules, f0, base),
    ensures
        base_ok(b, rules, f1, base),
{
    reveal(base_ok);
    let a = s.arena.nodes@;
    assert forall|f: int| 0 <= f < base implies #[trigger] base_from(b, rules, f1, f) by {
        assert(base_from(a, rules, f0, f));
        let (g, h, m) = choose|g: int, h: int, m: Map<nat, Term>|
            founded_at(a, rules, f0, f, g, h, m);
        assert(rule_ok(a, pats, rules[g]));
        rule_grow(s, b, pats, rules[g]);
        full_grow(s, b, pats, rules[g], f0, f1, f, m);
        assert(f0[f] < a.len());
        assert(f1[f] == f0[f]);
        assert(founded_at(b, rules, f1, f, g, h, m));
    }
}

proof fn heads_seated(nodes: Seq<ENode>, pats: Seq<EPat>, rules: Seq<ERule>)
    requires
        rules_ok(nodes, pats, rules),
    ensures
        heads_at_nodes(nodes, rules),
{
    assert forall|g: int, h: int| 0 <= g < rules.len() && 0 <= h < rules[g].heads@.len() implies (
    #[trigger] rules[g].heads@[h]) < nodes.len() by {
        assert(rule_ok(nodes, pats, rules[g]));
        assert(crate::wf_compile::group_ok(nodes, group_of(rules[g])));
        assert(group_of(rules[g]).heads@[h] < nodes.len());
    }
}

pub proof fn world_parts(
    s: &ETerms,
    pats: Seq<EPat>,
    rules: Seq<ERule>,
    j: &EJoin,
    insts: Seq<EInst>,
)
    requires
        world_ok(s, pats, rules, j, insts),
    ensures
        terms_ok(s),
        rules_ok(s.arena.nodes@, pats, rules),
        pats_ok(pats),
        joins_ok(s.arena.nodes@, pats, rules),
        j.core_ok(s.arena.nodes@, pats, rules),
        joined(s.arena.nodes@, rules, j.facts@, j.n as int, j.recs@, j.may.poss@),
        facts_ok(s.arena.nodes@, j.facts@),
        j.n <= j.facts@.len(),
        heads_in(s.arena.nodes@, rules, j.may.poss@),
        heads_at_nodes(s.arena.nodes@, rules),
        forall|i: int|
            0 <= i < insts.len() ==> inst_ok(s.arena.nodes@, rules, j.facts@, #[trigger] insts[i]),
{
    reveal(world_ok);
    rules_join(s.arena.nodes@, pats, rules);
    heads_seated(s.arena.nodes@, pats, rules);
}

// The world at a later size of the store.
pub proof fn world_grow(
    s: &ETerms,
    s1: &ETerms,
    pats: Seq<EPat>,
    rules: Seq<ERule>,
    j: &EJoin,
    insts: Seq<EInst>,
)
    requires
        world_ok(s, pats, rules, j, insts),
        grown(s, s1),
    ensures
        world_ok(s1, pats, rules, j, insts),
{
    world_parts(s, pats, rules, j, insts);
    let b = s1.arena.nodes@;
    prefix_refl(j.facts@);
    rules_grow(s, b, pats, rules);
    core_grow(s, b, pats, rules, j);
    heads_in_grow(s.arena.nodes@, b, rules, j.may.poss@);
    joined_grow(s, b, pats, rules, j.facts@, j.facts@, j.n as int, j.recs@, j.may.poss@);
    assert forall|i: int| 0 <= i < insts.len() implies inst_ok(
        b,
        rules,
        j.facts@,
        #[trigger] insts[i],
    ) by {
        inst_grow(s, b, pats, rules, j.facts@, j.facts@, insts[i]);
    }
    reveal(world_ok);
}

pub proof fn world_push(
    s: &ETerms,
    pats: Seq<EPat>,
    rules: Seq<ERule>,
    j: &EJoin,
    insts: Seq<EInst>,
    i: EInst,
)
    requires
        world_ok(s, pats, rules, j, insts),
        inst_ok(s.arena.nodes@, rules, j.facts@, i),
    ensures
        world_ok(s, pats, rules, j, insts.push(i)),
{
    reveal(world_ok);
}

// --- facts ---
// The node as a fact; false = the fact table is full.
pub fn add_fact(
    s: &ETerms,
    pats: &Vec<EPat>,
    rules: &Vec<ERule>,
    j: &mut EJoin,
    node: usize,
    Ghost(insts): Ghost<Seq<EInst>>,
) -> (ok: bool)
    requires
        world_ok(s, pats@, rules@, old(j), insts),
        node < s.arena.nodes@.len(),
        ground(term_of(s.arena.nodes@, node)),
        old(j).may.poss@.contains(term_of(s.arena.nodes@, node)),
    ensures
        later(old(j), final(j)),
        ok ==> {
            &&& world_ok(s, pats@, rules@, final(j), insts)
            &&& final(j).n == old(j).n
            &&& final(j).facts@.contains(node)
            &&& final(j).facts@.len() <= old(j).facts@.len() + 1
            &&& forall|f: int|
                old(j).facts@.len() <= f < final(j).facts@.len() ==> final(j).facts@[f] == node
        },
{
    let ghost j0 = *j;
    proof {
        world_parts(s, pats@, rules@, j, insts);
        core_cuttable(j, s.arena.nodes@, pats@, rules@);
    }
    if j.facts.len() >= MAX_FACTS {
        return false;
    }
    j.add(s, pats, rules, node);
    proof {
        let nodes = s.arena.nodes@;
        core_cuttable(j, nodes, pats@, rules@);
        prefix_refl(nodes);
        prefix_refl(j0.ix.who@);
        prefix_refl(j0.ix.ch.key@);
        prefix_refl(j0.recs@);
        prefix_refl(j0.rix.key@);
        joined_grow(s, nodes, pats@, rules@, j0.facts@, j.facts@, j.n as int, j.recs@, j.may.poss@);
        assert forall|i: int| 0 <= i < insts.len() implies inst_ok(
            nodes,
            rules@,
            j.facts@,
            #[trigger] insts[i],
        ) by {
            inst_grow(s, nodes, pats@, rules@, j0.facts@, j.facts@, insts[i]);
        }
        reveal(world_ok);
    }
    true
}

proof fn head_ground(
    nodes: Seq<ENode>,
    pats: Seq<EPat>,
    rules: Seq<ERule>,
    facts: Seq<usize>,
    i: EInst,
    h: int,
)
    requires
        rules_ok(nodes, pats, rules),
        inst_ok(nodes, rules, facts, i),
        0 <= h < i.heads@.len(),
    ensures
        i.heads@[h] < nodes.len(),
        ground(term_of(nodes, i.heads@[h])),
{
    let r = rules[i.rule as int];
    assert(rule_ok(nodes, pats, r));
    let t = term_of(nodes, r.heads@[h]);
    assert forall|x: nat| #[trigger] occurs(x, t) implies i.th@.contains_key(x) && ground(
        i.th@[x],
    ) by {
        head_bound(nodes, pats, r, h, x);
        assert(i.th@.dom().contains(x));
    }
    apply_ground(t, i.th@);
}

// The heads of an instance as facts. At load (`base`) each new one follows from earlier ones.
pub fn add_heads(
    s: &ETerms,
    pats: &Vec<EPat>,
    rules: &Vec<ERule>,
    j: &mut EJoin,
    i: &EInst,
    Ghost(insts): Ghost<Seq<EInst>>,
    Ghost(load): Ghost<bool>,
) -> (ok: bool)
    requires
        world_ok(s, pats@, rules@, old(j), insts),
        inst_ok(s.arena.nodes@, rules@, old(j).facts@, *i),
        load ==> {
            &&& rules@[i.rule as int].nafs@.len() == 0
            &&& forall|p: int| 0 <= p < i.from@.len() ==> #[trigger] i.from@[p] < old(j).n
            &&& base_ok(s.arena.nodes@, rules@, old(j).facts@, old(j).facts@.len() as int)
        },
    ensures
        later(old(j), final(j)),
        ok ==> {
            &&& world_ok(s, pats@, rules@, final(j), insts)
            &&& final(j).n == old(j).n
            &&& inst_closed(final(j).facts@, *i)
            &&& load ==> base_ok(
                s.arena.nodes@,
                rules@,
                final(j).facts@,
                final(j).facts@.len() as int,
            )
        },
{
    let ghost j0 = *j;
    let ghost nodes = s.arena.nodes@;
    proof {
        world_parts(s, pats@, rules@, j, insts);
        core_cuttable(j, nodes, pats@, rules@);
    }
    let mut h = 0usize;
    while h < i.heads.len()
        invariant
            nodes == s.arena.nodes@,
            j0 == *old(j),
            world_ok(s, pats@, rules@, j, insts),
            j.n == j0.n,
            j0.n <= j0.facts@.len(),
            facts_ok(nodes, j0.facts@),
            later(&j0, j),
            inst_ok(nodes, rules@, j0.facts@, *i),
            h <= i.heads@.len(),
            forall|q: int| 0 <= q < h ==> j.facts@.contains(#[trigger] i.heads@[q]),
            load ==> {
                &&& rules@[i.rule as int].nafs@.len() == 0
                &&& forall|p: int| 0 <= p < i.from@.len() ==> #[trigger] i.from@[p] < j0.n
                &&& base_ok(nodes, rules@, j.facts@, j.facts@.len() as int)
            },
        decreases i.heads@.len() - h,
    {
        let ghost j1 = *j;
        proof {
            world_parts(s, pats@, rules@, j, insts);
            head_ground(nodes, pats@, rules@, j0.facts@, *i, h as int);
            assert(rules@[i.rule as int].heads@.len() == i.heads@.len());
            assert(term_of(nodes, i.heads@[h as int]) == apply(
                term_of(nodes, rules@[i.rule as int].heads@[h as int]),
                i.th@,
            ));
        }
        if !add_fact(s, pats, rules, j, i.heads[h], Ghost(insts)) {
            proof {
                later_trans(&j0, &j1, j);
            }
            return false;
        }
        proof {
            later_trans(&j0, &j1, j);
            assert forall|q: int| 0 <= q < h + 1 implies j.facts@.contains(
                #[trigger] i.heads@[q],
            ) by {
                if q < h {
                    let f = choose|f: int| 0 <= f < j1.facts@.len() && j1.facts@[f] == i.heads@[q];
                    assert(j.facts@[f] == i.heads@[q]);
                }
            }
            if load {
                prefix_refl(nodes);
                base_grow(s, nodes, pats@, rules@, j1.facts@, j.facts@, j1.facts@.len() as int);
                if j.facts@.len() > j1.facts@.len() {
                    let f = j1.facts@.len() as int;
                    prefix_trans(j0.facts@, j1.facts@, j.facts@);
                    new_founded(s, pats@, rules@, j0.facts@, j.facts@, *i, h as int, f);
                    base_more(nodes, rules@, j.facts@, f);
                }
            }
        }
        h += 1;
    }
    true
}

proof fn base_more(nodes: Seq<ENode>, rules: Seq<ERule>, facts: Seq<usize>, f: int)
    requires
        base_ok(nodes, rules, facts, f),
        base_from(nodes, rules, facts, f),
    ensures
        base_ok(nodes, rules, facts, f + 1),
{
    reveal(base_ok);
}

// A new fact is founded by the instance whose head it is.
proof fn new_founded(
    s: &ETerms,
    pats: Seq<EPat>,
    rules: Seq<ERule>,
    f0: Seq<usize>,
    f1: Seq<usize>,
    i: EInst,
    h: int,
    f: int,
)
    requires
        terms_ok(s),
        rules_ok(s.arena.nodes@, pats, rules),
        facts_ok(s.arena.nodes@, f0),
        f0.is_prefix_of(f1),
        inst_ok(s.arena.nodes@, rules, f0, i),
        rules[i.rule as int].nafs@.len() == 0,
        forall|p: int| 0 <= p < i.from@.len() ==> #[trigger] i.from@[p] < f,
        0 <= h < i.heads@.len(),
        f0.len() <= f < f1.len(),
        f1[f] == i.heads@[h],
    ensures
        base_from(s.arena.nodes@, rules, f1, f),
{
    let nodes = s.arena.nodes@;
    let r = rules[i.rule as int];
    terms_arena(s);
    crate::mc_model::sub_vals_wf(&s.arena, i.sub@, i.th@);
    assert forall|p: int| 0 <= p < r.pos@.len() implies is_fact(
        nodes,
        f1,
        f,
        apply(term_of(nodes, (#[trigger] r.pos@[p]).root), i.th@),
    ) by {
        let e = i.from@[p] as int;
        assert(f1[e] == f0[e]);
        assert(term_of(nodes, f1[e]) == apply(term_of(nodes, r.pos@[p].root), i.th@));
    }
    assert(founded_at(nodes, rules, f1, f, i.rule as int, h, i.th@));
}

// --- one full match ---
// Its instance is stored; at load, without a negation, its heads join the base instead.
fn absorb(
    s: &mut ETerms,
    pats: &Vec<EPat>,
    rules: &Vec<ERule>,
    j: &mut EJoin,
    insts: &mut Vec<EInst>,
    rec: ERec,
    load: bool,
    Ghost(base): Ghost<int>,
    Ghost(out): Ghost<Seq<ERec>>,
) -> (r: Result<Ghost<int>, EResource>)
    requires
        world_ok(old(s), pats@, rules@, old(j), old(insts)@),
        rec_ok(old(s).arena.nodes@, rules@, old(j).facts@, old(j).n as int, rec),
        rec.at == rules@[rec.rule as int].pos@.len(),
        0 <= base <= old(j).facts@.len(),
        load ==> base == old(j).facts@.len(),
        base_ok(old(s).arena.nodes@, rules@, old(j).facts@, base),
        !load ==> closed_in(old(j).facts@, old(insts)@),
        handled(
            old(s).arena.nodes@,
            rules@,
            old(j).facts@,
            old(j).n as int,
            base,
            old(insts)@,
            out.push(rec),
        ),
    ensures
        grown(old(s), final(s)),
        later(old(j), final(j)),
        old(insts)@.is_prefix_of(final(insts)@),
        r matches Ok(b1) ==> {
            &&& world_ok(final(s), pats@, rules@, final(j), final(insts)@)
            &&& final(j).n == old(j).n
            &&& base <= b1@ <= final(j).facts@.len()
            &&& load ==> b1@ == final(j).facts@.len()
            &&& !load ==> b1@ == base && closed_in(final(j).facts@, final(insts)@)
            &&& base_ok(final(s).arena.nodes@, rules@, final(j).facts@, b1@)
            &&& handled(
                final(s).arena.nodes@,
                rules@,
                final(j).facts@,
                final(j).n as int,
                b1@,
                final(insts)@,
                out,
            )
        },
{
    let ghost (s0, j0, i0) = (*s, *j, insts@);
    proof {
        world_parts(s, pats@, rules@, j, insts@);
        core_cuttable(j, s.arena.nodes@, pats@, rules@);
        prefix_refl(insts@);
        prefix_refl(j.facts@);
    }
    let rule = rec.rule;
    let ghost th0 = rec.th@;
    let done = finish(s, rules, rec, Ghost(pats@), Ghost(j.facts@), Ghost(j.n as int));
    let ghost nodes = s.arena.nodes@;
    let i = match done {
        Err(e) => {
            return Err(e);
        },
        Ok(None) => {
            proof {
                world_grow(&s0, s, pats@, rules@, j, insts@);
                base_grow(&s0, nodes, pats@, rules@, j.facts@, j.facts@, base);
                handled_pop(&s0, pats@, rules@, j.facts@, j.n as int, base, insts@, out, rec);
                handled_grow(
                    &s0,
                    nodes,
                    pats@,
                    rules@,
                    j.facts@,
                    j.facts@,
                    j.n as int,
                    base,
                    base,
                    insts@,
                    insts@,
                    out,
                );
            }
            return Ok(Ghost(base));
        },
        Ok(Some(i)) => i,
    };
    proof {
        world_grow(&s0, s, pats@, rules@, j, insts@);
        base_grow(&s0, nodes, pats@, rules@, j.facts@, j.facts@, base);
        handled_grow(
            &s0,
            nodes,
            pats@,
            rules@,
            j.facts@,
            j.facts@,
            j.n as int,
            base,
            base,
            insts@,
            insts@,
            out.push(rec),
        );
        world_parts(s, pats@, rules@, j, insts@);
        rule_grow(&s0, nodes, pats@, rules@[rule as int]);
    }
    if load && rules[i.rule].nafs.len() == 0 {
        if !add_heads(s, pats, rules, j, &i, Ghost(insts@), Ghost(true)) {
            return Err(EResource::Work);
        }
        let ghost b1 = j.facts@.len() as int;
        proof {
            world_parts(s, pats@, rules@, j, insts@);
            prefix_refl(nodes);
            handled_grow(
                s,
                nodes,
                pats@,
                rules@,
                j0.facts@,
                j.facts@,
                j.n as int,
                base,
                b1,
                insts@,
                insts@,
                out.push(rec),
            );
            assert forall|m: Map<nat, Term>| #[trigger]
                extends(m, th0) && tests_hold(nodes, rules@[rule as int], m) implies covered(
                nodes,
                rules@,
                j.facts@,
                b1,
                insts@,
                rule as int,
                m,
            ) by {
                inst_grow(s, nodes, pats@, rules@, j0.facts@, j.facts@, i);
                heads_derived(nodes, pats@, rules@, j.facts@, i, m);
            }
            handled_take(nodes, rules@, j.facts@, j.n as int, b1, insts@, out, rec);
        }
        return Ok(Ghost(b1));
    }
    if insts.len() >= MAX_INSTS {
        return Err(EResource::Work);
    }
    if !load {
        if !add_heads(s, pats, rules, j, &i, Ghost(insts@), Ghost(false)) {
            return Err(EResource::Work);
        }
    }
    insts.push(i);
    proof {
        prefix_push(i0, i);
        prefix_refl(nodes);
        world_parts(s, pats@, rules@, j, i0);
        inst_grow(s, nodes, pats@, rules@, j0.facts@, j.facts@, i);
        world_push(s, pats@, rules@, j, i0, i);
        base_grow(s, nodes, pats@, rules@, j0.facts@, j.facts@, base);
        handled_grow(
            s,
            nodes,
            pats@,
            rules@,
            j0.facts@,
            j.facts@,
            j.n as int,
            base,
            base,
            i0,
            insts@,
            out.push(rec),
        );
        assert forall|m: Map<nat, Term>| #[trigger]
            extends(m, th0) && tests_hold(nodes, rules@[rule as int], m) implies covered(
            nodes,
            rules@,
            j.facts@,
            base,
            insts@,
            rule as int,
            m,
        ) by {
            assert(insts@[i0.len() as int].rule == rule);
        }
        handled_take(nodes, rules@, j.facts@, j.n as int, base, insts@, out, rec);
        if !load {
            closed_more(j0.facts@, j.facts@, i0, i);
        }
    }
    Ok(Ghost(base))
}

proof fn closed_more(f0: Seq<usize>, f1: Seq<usize>, insts: Seq<EInst>, i: EInst)
    requires
        closed_in(f0, insts),
        f0.is_prefix_of(f1),
        inst_closed(f1, i),
    ensures
        closed_in(f1, insts.push(i)),
{
    assert forall|k: int| 0 <= k < insts.len() + 1 implies inst_closed(
        f1,
        #[trigger] insts.push(i)[k],
    ) by {
        if k < insts.len() {
            assert(inst_closed(f0, insts[k]));
            assert forall|h: int| 0 <= h < insts[k].heads@.len() implies f1.contains(
                #[trigger] insts[k].heads@[h],
            ) by {
                let f = choose|f: int| 0 <= f < f0.len() && f0[f] == insts[k].heads@[h];
                assert(f1[f] == insts[k].heads@[h]);
            }
        }
    }
}

// Every head of a closed instance without a negation is a fact, under every longer valuation.
proof fn heads_derived(
    nodes: Seq<ENode>,
    pats: Seq<EPat>,
    rules: Seq<ERule>,
    facts: Seq<usize>,
    i: EInst,
    m: Map<nat, Term>,
)
    requires
        rules_ok(nodes, pats, rules),
        inst_ok(nodes, rules, facts, i),
        inst_closed(facts, i),
        rules[i.rule as int].nafs@.len() == 0,
        extends(m, i.th@),
    ensures
        derived(nodes, rules[i.rule as int], facts, facts.len() as int, m),
{
    let r = rules[i.rule as int];
    assert forall|h: int| 0 <= h < r.heads@.len() implies is_fact(
        nodes,
        facts,
        facts.len() as int,
        apply(term_of(nodes, #[trigger] r.heads@[h]), m),
    ) by {
        head_ground(nodes, pats, rules, facts, i, h);
        ground_longer(term_of(nodes, r.heads@[h]), i.th@, m);
        let f = choose|f: int| 0 <= f < facts.len() && facts[f] == i.heads@[h];
        assert(term_of(nodes, facts[f]) == apply(term_of(nodes, r.heads@[h]), m));
    }
}

// The record handled ⇒ it waits no longer.
proof fn handled_take(
    nodes: Seq<ENode>,
    rules: Seq<ERule>,
    facts: Seq<usize>,
    n: int,
    base: int,
    insts: Seq<EInst>,
    out: Seq<ERec>,
    rec: ERec,
)
    requires
        handled(nodes, rules, facts, n, base, insts, out.push(rec)),
        rec.at == rules[rec.rule as int].pos@.len(),
        forall|m: Map<nat, Term>| #[trigger]
            extends(m, rec.th@) && tests_hold(nodes, rules[rec.rule as int], m) ==> covered(
                nodes,
                rules,
                facts,
                base,
                insts,
                rec.rule as int,
                m,
            ),
    ensures
        handled(nodes, rules, facts, n, base, insts, out),
{
    reveal(handled);
    let all = out.push(rec);
    assert forall|g: int, m: Map<nat, Term>|
        0 <= g < rules.len() && #[trigger] full(nodes, rules[g], facts, n, m) implies covered(
        nodes,
        rules,
        facts,
        base,
        insts,
        g,
        m,
    ) || has_rec(out, g, rules[g].pos@.len() as int, m) by {
        if !covered(nodes, rules, facts, base, insts, g, m) {
            let k = rules[g].pos@.len() as int;
            assert(has_rec(all, g, k, m));
            let r = choose|r: int|
                0 <= r < all.len() && (#[trigger] all[r]).rule == g && all[r].at == k && extends(
                    m,
                    all[r].th@,
                );
            if r < out.len() {
                assert(out[r] == all[r]);
            } else {
                assert(all[r] == rec);
                assert(extends(m, rec.th@));
            }
        }
    }
}

// A record none of whose extensions passes the built-ins covers nothing.
proof fn handled_pop(
    s: &ETerms,
    pats: Seq<EPat>,
    rules: Seq<ERule>,
    facts: Seq<usize>,
    n: int,
    base: int,
    insts: Seq<EInst>,
    out: Seq<ERec>,
    rec: ERec,
)
    requires
        handled(s.arena.nodes@, rules, facts, n, base, insts, out.push(rec)),
        rec.at == rules[rec.rule as int].pos@.len(),
        forall|m: Map<nat, Term>| #[trigger]
            extends(m, rec.th@) ==> !tests_hold(s.arena.nodes@, rules[rec.rule as int], m),
    ensures
        handled(s.arena.nodes@, rules, facts, n, base, insts, out),
{
    handled_take(s.arena.nodes@, rules, facts, n, base, insts, out, rec);
}

// --- the loops ---
proof fn fulls_grow(
    s: &ETerms,
    b: Seq<ENode>,
    pats: Seq<EPat>,
    rules: Seq<ERule>,
    f0: Seq<usize>,
    f1: Seq<usize>,
    n: int,
    out: Seq<ERec>,
)
    requires
        terms_ok(s),
        s.arena.nodes@.is_prefix_of(b),
        joins_ok(s.arena.nodes@, pats, rules),
        facts_ok(s.arena.nodes@, f0),
        f0.is_prefix_of(f1),
        0 <= n <= f0.len(),
        fulls_ok(s.arena.nodes@, rules, f0, n, out),
    ensures
        fulls_ok(b, rules, f1, n, out),
{
    assert forall|r: int| 0 <= r < out.len() implies {
        &&& rec_ok(b, rules, f1, n, #[trigger] out[r])
        &&& out[r].at == rules[out[r].rule as int].pos@.len()
    } by {
        rec_grow(s, b, pats, rules, f0, n, out[r]);
        rec_read(b, rules, f0, f1, n, n, out[r]);
    }
}

// Every full match that waits, one after the other.
fn drain(
    s: &mut ETerms,
    pats: &Vec<EPat>,
    rules: &Vec<ERule>,
    j: &mut EJoin,
    insts: &mut Vec<EInst>,
    out: Vec<ERec>,
    load: bool,
    Ghost(base): Ghost<int>,
) -> (r: Result<Ghost<int>, EResource>)
    requires
        world_ok(old(s), pats@, rules@, old(j), old(insts)@),
        fulls_ok(old(s).arena.nodes@, rules@, old(j).facts@, old(j).n as int, out@),
        0 <= base <= old(j).facts@.len(),
        load ==> base == old(j).facts@.len(),
        base_ok(old(s).arena.nodes@, rules@, old(j).facts@, base),
        !load ==> closed_in(old(j).facts@, old(insts)@),
        handled(
            old(s).arena.nodes@,
            rules@,
            old(j).facts@,
            old(j).n as int,
            base,
            old(insts)@,
            out@,
        ),
    ensures
        grown(old(s), final(s)),
        later(old(j), final(j)),
        old(insts)@.is_prefix_of(final(insts)@),
        r matches Ok(b1) ==> {
            &&& world_ok(final(s), pats@, rules@, final(j), final(insts)@)
            &&& final(j).n == old(j).n
            &&& base <= b1@ <= final(j).facts@.len()
            &&& load ==> b1@ == final(j).facts@.len()
            &&& !load ==> b1@ == base && closed_in(final(j).facts@, final(insts)@)
            &&& base_ok(final(s).arena.nodes@, rules@, final(j).facts@, b1@)
            &&& handled(
                final(s).arena.nodes@,
                rules@,
                final(j).facts@,
                final(j).n as int,
                b1@,
                final(insts)@,
                Seq::empty(),
            )
        },
{
    let ghost (s0, j0, i0) = (*s, *j, insts@);
    let ghost mut b = base;
    let mut out = out;
    proof {
        world_parts(s, pats@, rules@, j, insts@);
        core_cuttable(j, s.arena.nodes@, pats@, rules@);
        grown_refl(s);
        prefix_refl(insts@);
    }
    while out.len() > 0
        invariant
            s0 == *old(s),
            j0 == *old(j),
            i0 == old(insts)@,
            grown(&s0, s),
            later(&j0, j),
            i0.is_prefix_of(insts@),
            world_ok(s, pats@, rules@, j, insts@),
            j.n == j0.n,
            fulls_ok(s.arena.nodes@, rules@, j.facts@, j.n as int, out@),
            base <= b <= j.facts@.len(),
            0 <= base,
            load ==> b == j.facts@.len(),
            !load ==> b == base && closed_in(j.facts@, insts@),
            base_ok(s.arena.nodes@, rules@, j.facts@, b),
            handled(s.arena.nodes@, rules@, j.facts@, j.n as int, b, insts@, out@),
        decreases out@.len(),
    {
        let ghost (s1, j1, i1, o1) = (*s, *j, insts@, out@);
        let rec = match out.pop() {
            Some(x) => x,
            None => {
                return Err(EResource::Work);
            },
        };
        proof {
            world_parts(s, pats@, rules@, j, insts@);
            assert(o1 =~= out@.push(rec));
            assert(o1[out@.len() as int] == rec);
        }
        let r = absorb(s, pats, rules, j, insts, rec, load, Ghost(b), Ghost(out@));
        proof {
            grown_trans(&s0, &s1, s);
            later_trans(&j0, &j1, j);
            prefix_trans(i0, i1, insts@);
        }
        match r {
            Err(e) => {
                return Err(e);
            },
            Ok(b1) => {
                proof {
                    b = b1@;
                    assert(fulls_ok(s1.arena.nodes@, rules@, j1.facts@, j1.n as int, out@)) by {
                        assert forall|r: int| 0 <= r < out@.len() implies {
                            &&& rec_ok(
                                s1.arena.nodes@,
                                rules@,
                                j1.facts@,
                                j1.n as int,
                                #[trigger] out@[r],
                            )
                            &&& out@[r].at == rules@[out@[r].rule as int].pos@.len()
                        } by {
                            assert(o1[r] == out@[r]);
                        }
                    }
                    fulls_grow(
                        &s1,
                        s.arena.nodes@,
                        pats@,
                        rules@,
                        j1.facts@,
                        j.facts@,
                        j.n as int,
                        out@,
                    );
                }
            },
        }
    }
    assert(out@ =~= Seq::empty());
    Ok(Ghost(b))
}

// What one more fact read leaves to handle = the full matches that read it.
proof fn handled_step(
    nodes: Seq<ENode>,
    rules: Seq<ERule>,
    facts: Seq<usize>,
    n: int,
    base: int,
    insts: Seq<EInst>,
    out: Seq<ERec>,
)
    requires
        handled(nodes, rules, facts, n, base, insts, Seq::empty()),
        completes(nodes, rules, facts, n, out),
    ensures
        handled(nodes, rules, facts, n + 1, base, insts, out),
{
    reveal(handled);
    assert forall|g: int, m: Map<nat, Term>|
        0 <= g < rules.len() && #[trigger] full(nodes, rules[g], facts, n + 1, m) implies covered(
        nodes,
        rules,
        facts,
        base,
        insts,
        g,
        m,
    ) || has_rec(out, g, rules[g].pos@.len() as int, m) by {
        if reads(nodes, rules[g].pos@, facts, n, 0, rules[g].pos@.len() as int, m) {
            assert(full(nodes, rules[g], facts, n, m));
        }
    }
}

// Reads every fact, new ones included, until none is left.
pub fn run(
    s: &mut ETerms,
    pats: &Vec<EPat>,
    rules: &Vec<ERule>,
    j: &mut EJoin,
    insts: &mut Vec<EInst>,
    load: bool,
    Ghost(base): Ghost<int>,
) -> (r: Result<Ghost<int>, EResource>)
    requires
        world_ok(old(s), pats@, rules@, old(j), old(insts)@),
        0 <= base <= old(j).facts@.len(),
        load ==> base == old(j).facts@.len(),
        base_ok(old(s).arena.nodes@, rules@, old(j).facts@, base),
        !load ==> closed_in(old(j).facts@, old(insts)@),
        handled(
            old(s).arena.nodes@,
            rules@,
            old(j).facts@,
            old(j).n as int,
            base,
            old(insts)@,
            Seq::empty(),
        ),
    ensures
        grown(old(s), final(s)),
        later(old(j), final(j)),
        old(insts)@.is_prefix_of(final(insts)@),
        r matches Ok(b1) ==> {
            &&& world_ok(final(s), pats@, rules@, final(j), final(insts)@)
            &&& final(j).n == final(j).facts@.len()
            &&& base <= b1@ <= final(j).facts@.len()
            &&& load ==> b1@ == final(j).facts@.len()
            &&& !load ==> b1@ == base && closed_in(final(j).facts@, final(insts)@)
            &&& base_ok(final(s).arena.nodes@, rules@, final(j).facts@, b1@)
            &&& handled(
                final(s).arena.nodes@,
                rules@,
                final(j).facts@,
                final(j).n as int,
                b1@,
                final(insts)@,
                Seq::empty(),
            )
        },
{
    let ghost (s0, j0, i0) = (*s, *j, insts@);
    let ghost mut b = base;
    proof {
        world_parts(s, pats@, rules@, j, insts@);
        core_cuttable(j, s.arena.nodes@, pats@, rules@);
        grown_refl(s);
        prefix_refl(insts@);
    }
    let mut left = MAX_FACTS;
    while left > 0
        invariant
            s0 == *old(s),
            j0 == *old(j),
            i0 == old(insts)@,
            grown(&s0, s),
            later(&j0, j),
            i0.is_prefix_of(insts@),
            world_ok(s, pats@, rules@, j, insts@),
            base <= b <= j.facts@.len(),
            0 <= base,
            load ==> b == j.facts@.len(),
            !load ==> b == base && closed_in(j.facts@, insts@),
            base_ok(s.arena.nodes@, rules@, j.facts@, b),
            handled(s.arena.nodes@, rules@, j.facts@, j.n as int, b, insts@, Seq::empty()),
        decreases left,
    {
        proof {
            world_parts(s, pats@, rules@, j, insts@);
        }
        if j.n >= j.facts.len() {
            return Ok(Ghost(b));
        }
        let ghost (s1, j1, i1) = (*s, *j, insts@);
        let got = j.step(s, pats, rules);
        proof {
            core_cuttable(&j1, s.arena.nodes@, pats@, rules@);
            later_trans(&j0, &j1, j);
        }
        let out = match got {
            Some(v) => v,
            None => {
                return Err(EResource::Work);
            },
        };
        let ghost j2 = *j;
        proof {
            world_step(s, pats@, rules@, &j1, j, insts@);
            handled_step(s.arena.nodes@, rules@, j.facts@, j1.n as int, b, insts@, out@);
        }
        let r = drain(s, pats, rules, j, insts, out, load, Ghost(b));
        proof {
            grown_trans(&s0, &s1, s);
            later_trans(&j0, &j2, j);
            prefix_trans(i0, i1, insts@);
        }
        match r {
            Err(e) => {
                return Err(e);
            },
            Ok(b1) => {
                proof {
                    b = b1@;
                }
            },
        }
        left -= 1;
    }
    Err(EResource::Work)
}

proof fn world_step(
    s: &ETerms,
    pats: Seq<EPat>,
    rules: Seq<ERule>,
    a: &EJoin,
    b: &EJoin,
    insts: Seq<EInst>,
)
    requires
        world_ok(s, pats, rules, a, insts),
        b.core_ok(s.arena.nodes@, pats, rules),
        b.facts@ == a.facts@,
        b.may == a.may,
        joined(s.arena.nodes@, rules, b.facts@, b.n as int, b.recs@, b.may.poss@),
    ensures
        world_ok(s, pats, rules, b, insts),
{
    reveal(world_ok);
}

// Every partial match over no facts + the full matches of the rules without positives.
pub fn seed(s: &ETerms, pats: &Vec<EPat>, rules: &Vec<ERule>, may: EMay) -> (r: Option<
    (EJoin, Vec<ERec>),
>)
    requires
        terms_ok(s),
        rules_ok(s.arena.nodes@, pats@, rules@),
        may.ok(s.arena.nodes@, pats@),
        heads_in(s.arena.nodes@, rules@, may.poss@),
    ensures
        r matches Some((j, out)) ==> {
            &&& world_ok(s, pats@, rules@, &j, Seq::empty())
            &&& j.facts@.len() == 0
            &&& j.n == 0
            &&& j.may == may
            &&& fulls_ok(s.arena.nodes@, rules@, j.facts@, 0, out@)
            &&& handled(s.arena.nodes@, rules@, j.facts@, 0, 0, Seq::empty(), out@)
            &&& base_ok(s.arena.nodes@, rules@, j.facts@, 0)
        },
{
    let ghost nodes = s.arena.nodes@;
    let mut j = EJoin::new(may);
    let mut out: Vec<ERec> = Vec::new();
    let ghost poss = may.poss@;
    proof {
        rules_join(nodes, pats@, rules@);
        assert(j.core_ok(nodes, pats@, rules@));
    }
    let mut g = 0usize;
    while g < rules.len()
        invariant
            nodes == s.arena.nodes@,
            terms_ok(s),
            joins_ok(nodes, pats@, rules@),
            j.core_ok(nodes, pats@, rules@),
            j.facts@.len() == 0,
            j.n == 0,
            j.may == may,
            poss == may.poss@,
            g <= rules@.len(),
            fulls_ok(nodes, rules@, j.facts@, 0, out@),
            forall|q: int, i: int, m: Map<nat, Term>|
                0 <= q < g && 0 <= i <= rules@[q].pos@.len() && #[trigger] reads(
                    nodes,
                    rules@[q].pos@,
                    j.facts@,
                    0,
                    0,
                    i,
                    m,
                ) ==> found(
                    j.recs@,
                    out@,
                    rules@[q].pos@.len() as int,
                    q,
                    i,
                    m,
                    nodes,
                    rules@[q].pos@,
                    poss,
                ),
        decreases rules@.len() - g,
    {
        let ghost (r0, o0, f0) = (j.recs@, out@, j.facts@);
        let rec = first_rec(rules, g, Ghost(nodes), Ghost(j.facts@));
        if !j.extend(s, pats, rules, rec, &mut out) {
            return None;
        }
        proof {
            assert forall|q: int, i: int, m: Map<nat, Term>|
                0 <= q < g + 1 && 0 <= i <= rules@[q].pos@.len() && #[trigger] reads(
                    nodes,
                    rules@[q].pos@,
                    j.facts@,
                    0,
                    0,
                    i,
                    m,
                ) implies found(
                j.recs@,
                out@,
                rules@[q].pos@.len() as int,
                q,
                i,
                m,
                nodes,
                rules@[q].pos@,
                poss,
            ) by {
                let k = rules@[q].pos@.len() as int;
                if q < g {
                    assert(reads(nodes, rules@[q].pos@, f0, 0, 0, i, m));
                    assert(found(r0, o0, k, q, i, m, nodes, rules@[q].pos@, poss));
                    if i < k {
                        if has_rec(r0, q, i, m) {
                            has_rec_mono(r0, j.recs@, q, i, m);
                        }
                    } else {
                        has_rec_mono(o0, out@, q, i, m);
                    }
                } else {
                    assert(extends(m, Map::<nat, Term>::empty()));
                }
            }
        }
        g += 1;
    }
    proof {
        reveal(world_ok);
        reveal(handled);
        reveal(base_ok);
        assert forall|g: int, i: int, m: Map<nat, Term>|
            0 <= g < rules@.len() && 0 <= i < rules@[g].pos@.len() && #[trigger] reads(
                nodes,
                rules@[g].pos@,
                j.facts@,
                0,
                0,
                i,
                m,
            ) implies has_rec(j.recs@, g, i, m) || lost(nodes, rules@[g].pos@, i, m, poss) by {
            assert(found(
                j.recs@,
                out@,
                rules@[g].pos@.len() as int,
                g,
                i,
                m,
                nodes,
                rules@[g].pos@,
                poss,
            ));
        }
        assert forall|g: int, m: Map<nat, Term>|
            0 <= g < rules@.len() && #[trigger] full(
                nodes,
                rules@[g],
                j.facts@,
                0,
                m,
            ) implies has_rec(out@, g, rules@[g].pos@.len() as int, m) by {
            let k = rules@[g].pos@.len() as int;
            assert(reads(nodes, rules@[g].pos@, j.facts@, 0, 0, k, m));
            assert(found(j.recs@, out@, k, g, k, m, nodes, rules@[g].pos@, poss));
        }
    }
    Some((j, out))
}

// The match of no positive.
fn first_rec(
    rules: &Vec<ERule>,
    g: usize,
    Ghost(nodes): Ghost<Seq<ENode>>,
    Ghost(facts): Ghost<Seq<usize>>,
) -> (r: ERec)
    requires
        g < rules@.len(),
    ensures
        rec_ok(nodes, rules@, facts, 0, r),
        r.rule == g,
        r.at == 0,
        r.th@ == Map::<nat, Term>::empty(),
{
    let nv = rules[g].nv;
    let mut sub: Vec<Option<usize>> = Vec::with_capacity(nv);
    while sub.len() < nv
        invariant
            sub@.len() <= nv,
            forall|x: int| 0 <= x < sub@.len() ==> sub@[x] is None,
        decreases nv - sub@.len(),
    {
        sub.push(None);
    }
    ERec { rule: g, at: 0, sub, from: Vec::new(), th: Ghost(Map::empty()) }
}

pub proof fn closed_longer(a: Seq<usize>, b: Seq<usize>, i: EInst)
    requires
        a.is_prefix_of(b),
        inst_closed(a, i),
    ensures
        inst_closed(b, i),
{
    assert forall|h: int| 0 <= h < i.heads@.len() implies b.contains(#[trigger] i.heads@[h]) by {
        let f = choose|f: int| 0 <= f < a.len() && a[f] == i.heads@[h];
        assert(b[f] == a[f]);
    }
}

// The load's enumeration (contract wfc D5): the base = every consequence of the clauses without a
// negation, each founded on earlier ones; an instance with a negation waits in `insts` for a call.
pub fn enumerate(s: &mut ETerms, pats: &Vec<EPat>, rules: &Vec<ERule>) -> (r: Result<
    (EJoin, Vec<EInst>),
    EResource,
>)
    requires
        terms_ok(old(s)),
        rules_ok(old(s).arena.nodes@, pats@, rules@),
    ensures
        r matches Ok((j, insts)) ==> {
            &&& grown(old(s), final(s))
            &&& world_ok(final(s), pats@, rules@, &j, insts@)
            &&& j.n == j.facts@.len()
            &&& !j.may.on
            &&& base_ok(final(s).arena.nodes@, rules@, j.facts@, j.facts@.len() as int)
            &&& handled(
                final(s).arena.nodes@,
                rules@,
                j.facts@,
                j.n as int,
                j.facts@.len() as int,
                insts@,
                Seq::empty(),
            )
        },
{
    let ghost s0 = *s;
    let (mut j, out) = match seed(s, pats, rules, EMay::off()) {
        Some(x) => x,
        None => {
            return Err(EResource::Work);
        },
    };
    let mut insts: Vec<EInst> = Vec::new();
    assert(insts@ =~= Seq::empty());
    let ghost mut b = 0int;
    match drain(s, pats, rules, &mut j, &mut insts, out, true, Ghost(0)) {
        Ok(b1) => {
            proof {
                b = b1@;
            }
        },
        Err(e) => {
            return Err(e);
        },
    }
    let ghost s1 = *s;
    match run(s, pats, rules, &mut j, &mut insts, true, Ghost(b)) {
        Ok(_) => {},
        Err(e) => {
            return Err(e);
        },
    }
    proof {
        grown_trans(&s0, &s1, s);
    }
    Ok((j, insts))
}

pub open spec fn own_ok(nodes: Seq<ENode>, own: Seq<usize>) -> bool {
    forall|k: int|
        0 <= k < own.len() ==> (#[trigger] own[k]) < nodes.len() && ground(term_of(nodes, own[k]))
}

// The static gate's enumeration (contract wfc D7): the given nodes + every consequence with the
// negations dropped, each live instance kept.
pub fn enumerate_from(s: &mut ETerms, pats: &Vec<EPat>, rules: &Vec<ERule>, own: &Vec<usize>) -> (r:
    Result<(EJoin, Vec<EInst>), EResource>)
    requires
        terms_ok(old(s)),
        rules_ok(old(s).arena.nodes@, pats@, rules@),
        own_ok(old(s).arena.nodes@, own@),
    ensures
        r matches Ok((j, insts)) ==> {
            &&& grown(old(s), final(s))
            &&& world_ok(final(s), pats@, rules@, &j, insts@)
            &&& j.n == j.facts@.len()
            &&& closed_in(j.facts@, insts@)
            &&& forall|k: int| 0 <= k < own@.len() ==> j.facts@.contains(#[trigger] own@[k])
            &&& handled(
                final(s).arena.nodes@,
                rules@,
                j.facts@,
                j.facts@.len() as int,
                0,
                insts@,
                Seq::empty(),
            )
        },
{
    let ghost s0 = *s;
    proof {
        heads_seated(s.arena.nodes@, pats@, rules@);
    }
    let may = table(s, pats, rules, own);
    let ghost poss = may.poss@;
    let (mut j, out) = match seed(s, pats, rules, may) {
        Some(x) => x,
        None => {
            return Err(EResource::Work);
        },
    };
    let mut insts: Vec<EInst> = Vec::new();
    assert(insts@ =~= Seq::empty());
    if let Err(e) = drain(s, pats, rules, &mut j, &mut insts, out, false, Ghost(0)) {
        return Err(e);
    }
    let ghost (s1, j1) = (*s, j);
    proof {
        world_parts(s, pats@, rules@, &j, insts@);
        prefix_refl(j.facts@);
        assert forall|k: int| 0 <= k < own@.len() implies (#[trigger] own@[k])
            < s.arena.nodes@.len() && ground(term_of(s.arena.nodes@, own@[k])) by {
            assert(s.arena.nodes@[own@[k] as int] == s0.arena.nodes@[own@[k] as int]);
        }
        assert forall|k: int| 0 <= k < own@.len() implies poss.contains(
            term_of(s.arena.nodes@, #[trigger] own@[k]),
        ) by {
            assert(s.arena.nodes@[own@[k] as int] == s0.arena.nodes@[own@[k] as int]);
        }
    }
    let mut k = 0usize;
    while k < own.len()
        invariant
            *s == s1,
            own_ok(s.arena.nodes@, own@),
            world_ok(s, pats@, rules@, &j, insts@),
            j.n == j1.n,
            j.may.poss@ == poss,
            forall|q: int|
                0 <= q < own@.len() ==> poss.contains(term_of(s.arena.nodes@, #[trigger] own@[q])),
            j1.facts@.is_prefix_of(j.facts@),
            closed_in(j.facts@, insts@),
            k <= own@.len(),
            forall|q: int| 0 <= q < k ==> j.facts@.contains(#[trigger] own@[q]),
        decreases own@.len() - k,
    {
        let ghost f0 = j.facts@;
        if !add_fact(s, pats, rules, &mut j, own[k], Ghost(insts@)) {
            return Err(EResource::Work);
        }
        proof {
            prefix_trans(j1.facts@, f0, j.facts@);
            assert forall|q: int| 0 <= q < insts@.len() implies inst_closed(
                j.facts@,
                #[trigger] insts@[q],
            ) by {
                closed_longer(f0, j.facts@, insts@[q]);
            }
            assert forall|q: int| 0 <= q <= k implies j.facts@.contains(#[trigger] own@[q]) by {
                if q < k {
                    let f = choose|f: int| 0 <= f < f0.len() && f0[f] == own@[q];
                    assert(j.facts@[f] == f0[f]);
                }
            }
        }
        k += 1;
    }
    let ghost f2 = j.facts@;
    proof {
        let nodes = s.arena.nodes@;
        world_parts(s, pats@, rules@, &j1, insts@);
        prefix_refl(insts@);
        prefix_refl(nodes);
        handled_grow(
            s,
            nodes,
            pats@,
            rules@,
            j1.facts@,
            f2,
            j1.n as int,
            0,
            0,
            insts@,
            insts@,
            Seq::empty(),
        );
        base_grow(s, nodes, pats@, rules@, j1.facts@, f2, 0);
    }
    if let Err(e) = run(s, pats, rules, &mut j, &mut insts, false, Ghost(0)) {
        return Err(e);
    }
    proof {
        grown_trans(&s0, &s1, s);
        assert forall|q: int| 0 <= q < own@.len() implies j.facts@.contains(#[trigger] own@[q]) by {
            let f = choose|f: int| 0 <= f < f2.len() && f2[f] == own@[q];
            assert(j.facts@[f] == f2[f]);
        }
    }
    Ok((j, insts))
}

} // verus!
