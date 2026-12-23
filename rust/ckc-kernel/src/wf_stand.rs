use crate::k2_term::*;
use crate::wf_check::*;
use crate::wf_eval::*;
use crate::wf_inst::*;
use crate::wf_join::*;
#[cfg(verus_keep_ghost)]
use crate::wf_plan::*;
use crate::wf_rank::EFinder;
use crate::wf_rules::*;
use crate::wf_run::*;
#[cfg(verus_keep_ghost)]
use crate::wf_settled::*;
use crate::wf_terms::*;
use crate::wf_verdict::*;
#[cfg(verus_keep_ghost)]
use ckc_spec::model::*;
use ckc_spec::term::Term;
use ckc_spec::v1text::BodyItem;
use ckc_spec::wfm::*;
use vstd::prelude::*;

verus! {

// --- the knowledge base's own call, kept ---
// keep names a founder at rank n for fact f.
pub open spec fn listed_by(
    facts: Seq<usize>,
    insts: Seq<EInst>,
    keep: Seq<(usize, usize)>,
    f: int,
    n: usize,
) -> bool {
    exists|q: int|
        0 <= q < keep.len() && (#[trigger] keep[q]).0 < insts.len() && keep[q].1 == n
            && insts[keep[q].0 as int].heads@.contains(facts[f])
}

// The statuses the knowledge base settles without a patient: a call that adds no witness to a
// founder's negation keeps them (`stands_on`).
pub open spec fn stood(
    nodes: Seq<ENode>,
    rules: Seq<ERule>,
    facts: Seq<usize>,
    low: int,
    insts: Seq<EInst>,
    st: &EState,
    keep: Seq<(usize, usize)>,
) -> bool {
    &&& st.low == low
    &&& st.covers(facts.len() as int)
    &&& insts_settled(nodes, rules, facts, insts, st, 0, insts.len() as int)
    &&& forall|f: int|
        low <= f < facts.len() && #[trigger] st.holds(f) ==> listed_by(
            facts,
            insts,
            keep,
            f,
            st.level(f),
        )
}

// The founders of the true facts past low, each instance + rank once in a row.
pub fn founders(
    j: &EJoin,
    insts: &Vec<EInst>,
    st: &EState,
    why: &Vec<(usize, usize)>,
    low: usize,
) -> (r: Option<Vec<(usize, usize)>>)
    requires
        st.covers(j.facts@.len() as int),
        low <= j.facts@.len(),
    ensures
        r matches Some(keep) ==> forall|f: int|
            low <= f < j.facts@.len() && #[trigger] st.holds(f) ==> listed_by(
                j.facts@,
                insts@,
                keep@,
                f,
                st.level(f),
            ),
{
    let ghost facts = j.facts@;
    let mut keep: Vec<(usize, usize)> = Vec::new();
    let mut f = low;
    while f < j.facts.len()
        invariant
            facts == j.facts@,
            st.covers(facts.len() as int),
            low <= f <= facts.len(),
            forall|e: int|
                low <= e < f && #[trigger] st.holds(e) ==> listed_by(
                    facts,
                    insts@,
                    keep@,
                    e,
                    st.level(e),
                ),
        decreases facts.len() - f,
    {
        if st.is(f) {
            if f - low >= why.len() {
                return None;
            }
            let (w, h) = why[f - low];
            if w >= insts.len() || !has_head(&insts[w], h, j.facts[f]) {
                return None;
            }
            let m = st.rank(f);
            let same = keep.len() > 0 && keep[keep.len() - 1].0 == w && keep[keep.len() - 1].1 == m;
            let ghost k0 = keep@;
            if !same {
                keep.push((w, m));
            }
            proof {
                assert forall|e: int| low <= e < f + 1 && #[trigger] st.holds(e) implies listed_by(
                    facts,
                    insts@,
                    keep@,
                    e,
                    st.level(e),
                ) by {
                    if e < f {
                        assert(listed_by(facts, insts@, k0, e, st.level(e)));
                        let q = choose|q: int|
                            0 <= q < k0.len() && (#[trigger] k0[q]).0 < insts@.len() && k0[q].1
                                == st.level(e) && insts@[k0[q].0 as int].heads@.contains(facts[e]);
                        assert(keep@[q] == k0[q]);
                    } else {
                        assert(keep@[keep@.len() - 1] == (w, m));
                    }
                }
            }
        }
        f += 1;
    }
    Some(keep)
}

// Whether every founder on the list still founds: its negations now see the call's facts.
pub fn recheck(
    s: &mut ETerms,
    pats: &Vec<EPat>,
    rules: &Vec<ERule>,
    j: &EJoin,
    insts: &Vec<EInst>,
    st: &EState,
    keep: &Vec<(usize, usize)>,
    fuel: &mut usize,
) -> (r: Result<bool, EResource>)
    requires
        world_ok(old(s), pats@, rules@, j, insts@),
        j.n == j.facts@.len(),
        st.covers(j.facts@.len() as int),
    ensures
        grown(old(s), final(s)),
        r matches Ok(true) ==> refounded(
            old(s).arena.nodes@,
            rules@,
            insts@,
            settled_of(old(s).arena.nodes@, j.facts@, st),
            keep@,
            keep@.len() as int,
        ),
{
    let ghost s0 = *s;
    let ghost nodes = s.arena.nodes@;
    let ghost facts = j.facts@;
    let ghost z = settled_of(nodes, facts, st);
    proof {
        world_parts(s, pats@, rules@, j, insts@);
        grown_refl(s);
    }
    let mut q = 0usize;
    while q < keep.len()
        invariant
            s0 == *old(s),
            grown(&s0, s),
            terms_ok(s),
            nodes == s0.arena.nodes@,
            world_ok(&s0, pats@, rules@, j, insts@),
            facts == j.facts@,
            j.n == facts.len(),
            z == settled_of(nodes, facts, st),
            st.covers(facts.len() as int),
            q <= keep@.len(),
            refounded(nodes, rules@, insts@, z, keep@, q as int),
        decreases keep@.len() - q,
    {
        let (w, m) = keep[q];
        if w >= insts.len() {
            return Ok(false);
        }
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
        q += 1;
    }
    Ok(true)
}

// z says of every atom settled in z0 what z0 says.
pub open spec fn settles_more(z0: Settled, z: Settled) -> bool {
    &&& forall|a: Term| #[trigger] z0.t.contains(a) ==> z.t.contains(a) && (z.r)(a) == (z0.r)(a)
    &&& forall|a: Term| #[trigger] z0.f.contains(a) ==> z.f.contains(a) && (z.r)(a) == (z0.r)(a)
}

proof fn refuted_more(z0: Settled, z: Settled, body: Seq<BodyItem>, th: Map<nat, Term>, n: nat)
    requires
        settles_more(z0, z),
        refuted_at(z0, body, th, n),
    ensures
        refuted_at(z, body, th, n),
{
    let q = choose|q: int| 0 <= q < body.len() && #[trigger] refutes(z0, body[q], th, n);
    match body[q] {
        BodyItem::Pos(l) => {
            assert(z0.f.contains(apply(l, th)));
        },
        BodyItem::Naf(gs) => {
            let w = choose|w: Map<nat, Term>| #[trigger]
                conj_holds(z0.t, witness(gs, th, w)) && forall|k: int|
                    0 <= k < witness(gs, th, w).len() && !builtin(#[trigger] witness(gs, th, w)[k])
                        ==> (z0.r)(witness(gs, th, w)[k]) < n;
            let v = witness(gs, th, w);
            assert(conj_holds(z.t, v)) by {
                assert forall|k: int| 0 <= k < v.len() implies #[trigger] holds(z.t, v[k]) by {
                    assert(holds(z0.t, v[k]));
                }
            }
            assert forall|k: int| 0 <= k < v.len() && !builtin(#[trigger] v[k]) implies (z.r)(v[k])
                < n by {
                assert(holds(z0.t, v[k]));
                assert(z0.t.contains(v[k]));
            }
        },
    }
    assert(refutes(z, body[q], th, n));
}

// The kept statuses hold beside the call's: the new facts + instances are graded, every founder of
// an old fact founds it still, and a refutation read old facts alone.
pub proof fn stands_on(
    s0: &ETerms,
    s: &ETerms,
    pats: Seq<EPat>,
    rules: Seq<ERule>,
    j0: &EJoin,
    j: &EJoin,
    low: int,
    insts0: Seq<EInst>,
    insts: Seq<EInst>,
    own: Seq<usize>,
    st0: &EState,
    st: &EState,
    keep: Seq<(usize, usize)>,
)
    requires
        world_ok(s0, pats, rules, j0, insts0),
        world_ok(s, pats, rules, j, insts),
        grown(s0, s),
        j0.facts@.is_prefix_of(j.facts@),
        insts0.is_prefix_of(insts),
        stood(s0.arena.nodes@, rules, j0.facts@, low, insts0, st0, keep),
        st.low == st0.low,
        st0.agrees(st, j0.facts@.len() as int),
        refounded(
            s.arena.nodes@,
            rules,
            insts,
            settled_of(s.arena.nodes@, j.facts@, st),
            keep,
            keep.len() as int,
        ),
        graded(
            s.arena.nodes@,
            rules,
            j.facts@,
            insts,
            own,
            st,
            j0.facts@.len() as int,
            insts0.len() as int,
        ),
    ensures
        passed(s.arena.nodes@, rules, j.facts@, low, insts, own, st),
{
    let (n0, n1) = (s0.arena.nodes@, s.arena.nodes@);
    let (f0, f1) = (j0.facts@, j.facts@);
    let z0 = settled_of(n0, f0, st0);
    let z = settled_of(n1, f1, st);
    world_parts(s0, pats, rules, j0, insts0);
    world_parts(s, pats, rules, j, insts);
    assert forall|f: int| 0 <= f < f0.len() implies ({
        let a = term_of(n0, #[trigger] f0[f]);
        &&& z0.t.contains(a) <==> st0.holds(f)
        &&& z0.f.contains(a) <==> !st0.holds(f)
        &&& z.t.contains(a) <==> st0.holds(f)
        &&& z.f.contains(a) <==> !st0.holds(f)
        &&& (z.r)(a) == (z0.r)(a)
    }) by {
        at_entry(s0, f0, st0, f);
        at_entry(s, f1, st, f);
        assert(f1[f] == f0[f]);
        assert(f0[f] < n0.len());
        assert(n1[f0[f] as int] == n0[f0[f] as int]);
        assert(st0.holds(f) == st.holds(f));
    }
    assert(settles_more(z0, z)) by {
        assert forall|a: Term| #[trigger] z0.t.contains(a) implies z.t.contains(a) && (z.r)(a) == (
        z0.r)(a) by {
            let f = entry_in(s0, f0, st0, a);
            assert(term_of(n0, f0[f]) == a);
        }
        assert forall|a: Term| #[trigger] z0.f.contains(a) implies z.f.contains(a) && (z.r)(a) == (
        z0.r)(a) by {
            let f = entry_in(s0, f0, st0, a);
            assert(term_of(n0, f0[f]) == a);
        }
    }
    assert(upheld_in(n1, rules, f1, insts, own, st, low, f1.len() as int)) by {
        assert forall|f: int| low <= f < f1.len() && #[trigger] st.holds(f) implies upheld(
            n1,
            rules,
            f1,
            insts,
            own,
            st,
            z,
            f,
        ) by {
            if f < f0.len() {
                assert(st0.holds(f));
                assert(listed_by(f0, insts0, keep, f, st0.level(f)));
                let q = choose|q: int|
                    0 <= q < keep.len() && (#[trigger] keep[q]).0 < insts0.len() && keep[q].1
                        == st0.level(f) && insts0[keep[q].0 as int].heads@.contains(f0[f]);
                let w = keep[q].0 as int;
                assert(insts[w] == insts0[w]);
                assert(f1[f] == f0[f]);
                assert(founds(n1, rules, insts[w], f1[f], z, st.level(f)));
            }
        }
    }
    assert(insts_settled(n1, rules, f1, insts, st, 0, insts.len() as int)) by {
        assert forall|i: int| 0 <= i < insts.len() implies heads_settled(
            n1,
            rules,
            f1,
            st,
            z,
            #[trigger] insts[i],
        ) by {
            if i < insts0.len() {
                let x = insts0[i];
                assert(insts[i] == x);
                assert(heads_settled(n0, rules, f0, st0, z0, x));
                assert(inst_ok(n0, rules, f0, x));
                let r = rules[x.rule as int];
                assert(rule_ok(n0, pats, r));
                rule_grow(s0, n1, pats, r);
                assert forall|h: int| 0 <= h < x.heads@.len() implies #[trigger] head_settled(
                    n1,
                    rules,
                    f1,
                    st,
                    z,
                    x,
                    h,
                ) by {
                    assert(head_settled(n0, rules, f0, st0, z0, x, h));
                    let f = choose|f: int|
                        0 <= f < f0.len() && #[trigger] f0[f] == x.heads@[h] && (st0.holds(f)
                            || refuted_at(z0, body_of(n0, r), x.th@, st0.level(f) as nat));
                    assert(f1[f] == x.heads@[h]);
                    assert(st0.holds(f) == st.holds(f));
                    if !st.holds(f) {
                        refuted_more(z0, z, body_of(n0, r), x.th@, st0.level(f) as nat);
                    }
                }
            }
        }
    }
}

// Every status from low on settled anew.
pub fn settle_all(
    s: &mut ETerms,
    pats: &Vec<EPat>,
    rules: &Vec<ERule>,
    j: &EJoin,
    low: usize,
    insts: &Vec<EInst>,
    own: &Vec<usize>,
    fuel: &mut usize,
) -> (r: Result<Option<EFinder>, EResource>)
    requires
        world_ok(old(s), pats@, rules@, j, insts@),
        j.n == j.facts@.len(),
        low <= j.facts@.len(),
    ensures
        grown(old(s), final(s)),
        r matches Ok(Some(x)) ==> passed(
            final(s).arena.nodes@,
            rules@,
            j.facts@,
            low as int,
            insts@,
            own@,
            &x.st,
        ),
{
    let ghost s0 = *s;
    let st = EState::empty(low).opened(j.facts.len());
    let x = match crate::wf_rank::settle(s, pats, rules, j, low, insts, 0, own, st, low, fuel) {
        Ok(x) => x,
        Err(e) => {
            return Err(e);
        },
    };
    if x.st.low != low {
        return Ok(None);
    }
    let ghost s1 = *s;
    proof {
        world_grow(&s0, s, pats@, rules@, j, insts@);
    }
    let ok = check(s, pats, rules, j, low, insts, 0, own, &x.st, &x.why, fuel);
    proof {
        grown_trans(&s0, &s1, s);
    }
    match ok {
        Ok(true) => {
            proof {
                graded_grow(&s1, s, pats@, rules@, j, insts@, own@, &x.st, low as int, 0);
            }
            Ok(Some(x))
        },
        Ok(false) => Ok(None),
        Err(e) => Err(e),
    }
}

// The kept statuses beside new ones for what the call added; None = the call touches a kept one.
pub fn settle_on(
    s: &mut ETerms,
    pats: &Vec<EPat>,
    rules: &Vec<ERule>,
    j: &EJoin,
    insts: &Vec<EInst>,
    own: &Vec<usize>,
    st0: &EState,
    keep: &Vec<(usize, usize)>,
    now: usize,
    n0: usize,
    i0: usize,
    fuel: &mut usize,
    Ghost(s0): Ghost<ETerms>,
    Ghost(j0): Ghost<EJoin>,
    Ghost(insts0): Ghost<Seq<EInst>>,
) -> (r: Result<Option<EState>, EResource>)
    requires
        world_ok(&s0, pats@, rules@, &j0, insts0),
        world_ok(old(s), pats@, rules@, j, insts@),
        grown(&s0, old(s)),
        j.n == j.facts@.len(),
        j0.facts@.is_prefix_of(j.facts@),
        insts0.is_prefix_of(insts@),
        n0 == j0.facts@.len(),
        i0 == insts0.len(),
        st0.low <= n0,
        stood(s0.arena.nodes@, rules@, j0.facts@, st0.low as int, insts0, st0, keep@),
    ensures
        grown(old(s), final(s)),
        r matches Ok(Some(st)) ==> passed(
            final(s).arena.nodes@,
            rules@,
            j.facts@,
            st0.low as int,
            insts@,
            own@,
            &st,
        ),
{
    let ghost a = *s;
    let st = st0.opened(j.facts.len());
    let x = match crate::wf_rank::settle(s, pats, rules, j, n0, insts, i0, own, st, now, fuel) {
        Ok(x) => x,
        Err(e) => {
            return Err(e);
        },
    };
    if !st0.agree(&x.st, n0) {
        return Ok(None);
    }
    let ghost s1 = *s;
    proof {
        world_grow(&a, s, pats@, rules@, j, insts@);
    }
    let again = recheck(s, pats, rules, j, insts, &x.st, keep, fuel);
    let ghost s2 = *s;
    proof {
        grown_trans(&a, &s1, s);
        world_grow(&s1, s, pats@, rules@, j, insts@);
    }
    match again {
        Ok(true) => {},
        Ok(false) => {
            return Ok(None);
        },
        Err(e) => {
            return Err(e);
        },
    }
    let ok = check(s, pats, rules, j, n0, insts, i0, own, &x.st, &x.why, fuel);
    proof {
        grown_trans(&a, &s2, s);
    }
    match ok {
        Ok(true) => {
            proof {
                refounded_grow(&s1, &s2, pats@, rules@, j, insts@, &x.st, keep@);
                grown_trans(&s0, &a, &s2);
                stands_on(
                    &s0,
                    &s2,
                    pats@,
                    rules@,
                    &j0,
                    j,
                    st0.low as int,
                    insts0,
                    insts@,
                    own@,
                    st0,
                    &x.st,
                    keep@,
                );
                graded_grow(&s2, s, pats@, rules@, j, insts@, own@, &x.st, st0.low as int, 0);
            }
            Ok(Some(x.st))
        },
        Ok(false) => Ok(None),
        Err(e) => Err(e),
    }
}

} // verus!
