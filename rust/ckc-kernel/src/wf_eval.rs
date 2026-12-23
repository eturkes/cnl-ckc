use crate::k2_term::*;
#[cfg(verus_keep_ghost)]
use crate::mc_model::{goal_ok, goals_sat};
#[cfg(verus_keep_ghost)]
use crate::mc_subst::{extends, sub_ok, sub_ok_prefix};
use crate::wf_join::*;
use crate::wf_rules::*;
use crate::wf_terms::*;
#[cfg(verus_keep_ghost)]
use ckc_spec::engine::occurs;
#[cfg(verus_keep_ghost)]
use ckc_spec::model::{apply, binds, builtin, conj_safe, lit_safe, vars};
use ckc_spec::term::Term;
#[cfg(verus_keep_ghost)]
use ckc_spec::term::ground;
use ckc_spec::wfm::EResource;
use vstd::prelude::*;

verus! {

// Conjunctions evaluated over the settled facts (contract wfc D4, D5): a negation's witnesses, a
// question's solutions.
pub struct ESol {
    pub sub: Vec<Option<usize>>,
    pub th: Ghost<Map<nat, Term>>,
}

// Per fact entry: true | false + the rank it settled at. The entries below `low` = the knowledge
// base's own consequences, true at their positions' ranks by definition → no call fills or reads an
// array over them (contract wfc D5).
pub struct EState {
    pub low: usize,
    pub tr: Vec<bool>,  // the entries from low on
    pub rk: Vec<usize>,
}

impl EState {
    pub open spec fn covers(&self, n: int) -> bool {
        &&& self.low + self.tr@.len() == n
        &&& self.rk@.len() == self.tr@.len()
    }

    pub open spec fn holds(&self, f: int) -> bool {
        f < self.low || self.tr@[f - self.low]
    }

    pub open spec fn level(&self, f: int) -> usize {
        if f < self.low {
            f as usize
        } else {
            self.rk@[f - self.low]
        }
    }

    // No entry from low on yet.
    pub fn empty(low: usize) -> (st: EState)
        ensures
            st.low == low,
            st.covers(low as int),
    {
        EState { low, tr: Vec::new(), rk: Vec::new() }
    }

    // The same statuses, every further entry up to n open.
    pub fn opened(&self, n: usize) -> (st: EState)
        requires
            self.low + self.tr@.len() <= n,
            self.rk@.len() == self.tr@.len(),
        ensures
            st.low == self.low,
            st.covers(n as int),
    {
        let m = n - self.low;
        let mut tr: Vec<bool> = Vec::with_capacity(m);
        let mut rk: Vec<usize> = Vec::with_capacity(m);
        while tr.len() < m
            invariant
                tr@.len() <= m,
                rk@.len() == tr@.len(),
                self.rk@.len() == self.tr@.len(),
            decreases m - tr@.len(),
        {
            let i = tr.len();
            if i < self.tr.len() {
                tr.push(self.tr[i]);
                rk.push(self.rk[i]);
            } else {
                tr.push(false);
                rk.push(usize::MAX);
            }
        }
        EState { low: self.low, tr, rk }
    }

    // Both give the entries below m the same status + rank.
    pub open spec fn agrees(&self, o: &EState, m: int) -> bool {
        forall|f: int|
            0 <= f < m ==> #[trigger] self.holds(f) == o.holds(f) && self.level(f) == o.level(f)
    }

    pub fn agree(&self, o: &EState, m: usize) -> (r: bool)
        requires
            m <= self.low + self.tr@.len(),
            m <= o.low + o.tr@.len(),
            self.rk@.len() == self.tr@.len(),
            o.rk@.len() == o.tr@.len(),
        ensures
            r ==> self.low == o.low && self.agrees(o, m as int),
    {
        if self.low != o.low {
            return false;
        }
        let mut f = self.low;
        while f < m
            invariant
                self.low == o.low,
                self.low <= f,
                m <= self.low + self.tr@.len(),
                m <= o.low + o.tr@.len(),
                self.rk@.len() == self.tr@.len(),
                o.rk@.len() == o.tr@.len(),
                forall|e: int|
                    0 <= e < f && e < m ==> #[trigger] self.holds(e) == o.holds(e) && self.level(e)
                        == o.level(e),
            decreases m - f,
        {
            let i = f - self.low;
            if self.tr[i] != o.tr[i] || self.rk[i] != o.rk[i] {
                return false;
            }
            f += 1;
        }
        true
    }

    pub fn put(&mut self, f: usize, truth: bool, rank: usize)
        requires
            old(self).low <= f < old(self).low + old(self).tr@.len(),
            old(self).rk@.len() == old(self).tr@.len(),
        ensures
            final(self).low == old(self).low,
            final(self).tr@.len() == old(self).tr@.len(),
            final(self).rk@.len() == old(self).rk@.len(),
    {
        self.tr.set(f - self.low, truth);
        self.rk.set(f - self.low, rank);
    }

    pub fn is_open(&self, f: usize) -> (r: bool)
        requires
            f < self.low + self.tr@.len(),
            self.rk@.len() == self.tr@.len(),
    {
        !self.is(f) && self.rank(f) == usize::MAX
    }

    pub fn is(&self, f: usize) -> (r: bool)
        requires
            f < self.low + self.tr@.len(),
        ensures
            r == self.holds(f as int),
    {
        f < self.low || self.tr[f - self.low]
    }

    pub fn rank(&self, f: usize) -> (r: usize)
        requires
            f < self.low + self.tr@.len(),
            self.rk@.len() == self.tr@.len(),
        ensures
            r == self.level(f as int),
    {
        if f < self.low {
            f
        } else {
            self.rk[f - self.low]
        }
    }
}

// Which facts a conjunction may read.
#[derive(Clone, Copy)]
pub enum EPass {
    True,
    TrueBelow(usize),
    NotFalseBelow(usize),
}

pub open spec fn passes(st: &EState, p: EPass, f: int) -> bool {
    match p {
        EPass::True => st.holds(f),
        EPass::TrueBelow(n) => st.holds(f) && st.level(f) < n,
        EPass::NotFalseBelow(n) => st.holds(f) || st.level(f) >= n,
    }
}

// The facts among facts[0..] that pass.
pub open spec fn passing(nodes: Seq<ENode>, facts: Seq<usize>, st: &EState, p: EPass) -> ISet<
    Term,
> {
    ISet::new(
        |t: Term|
            exists|f: int|
                0 <= f < facts.len() && term_of(nodes, #[trigger] facts[f]) == t && passes(
                    st,
                    p,
                    f,
                ),
    )
}

pub proof fn passing_grow(a: Seq<ENode>, b: Seq<ENode>, facts: Seq<usize>, st: &EState, p: EPass)
    requires
        a.is_prefix_of(b),
        facts_ok(a, facts),
    ensures
        passing(b, facts, st, p) == passing(a, facts, st, p),
{
    assert forall|t: Term|
        passing(b, facts, st, p).contains(t) == passing(a, facts, st, p).contains(t) by {
        assert forall|f: int| 0 <= f < facts.len() implies term_of(b, #[trigger] facts[f])
            == term_of(a, facts[f]) by {}
    }
    assert(passing(b, facts, st, p) =~= passing(a, facts, st, p));
}

pub open spec fn goal_terms(nodes: Seq<ENode>, goals: Seq<EGoal>) -> Seq<Term> {
    goals.map_values(|g: EGoal| term_of(nodes, g.lit.root))
}

// Goals k.. can run from the bound set b: every pattern's masked argument is known by then.
pub open spec fn goals_ok(
    nodes: Seq<ENode>,
    pats: Seq<EPat>,
    goals: Seq<EGoal>,
    k: int,
    b: Set<nat>,
) -> bool
    decreases goals.len() - k,
{
    if k >= goals.len() {
        true
    } else {
        let g = goals[k];
        let t = term_of(nodes, g.lit.root);
        &&& g.lit.root < nodes.len()
        &&& t is Comp
        &&& g.test == builtin(t)
        &&& !g.test ==> g.lit.pat < pats.len() && pat_ok(
            nodes,
            pats[g.lit.pat as int],
            g.lit.root,
            |x: nat| b.contains(x),
        )
        &&& goals_ok(nodes, pats, goals, k + 1, b.union(binds(t)))
    }
}

pub open spec fn goals_below(nodes: Seq<ENode>, goals: Seq<EGoal>, nv: nat) -> bool {
    forall|q: int, x: nat|
        0 <= q < goals.len() && #[trigger] occurs(x, goal_terms(nodes, goals)[q]) ==> x < nv
}

pub proof fn goals_grow(
    s: &ETerms,
    b: Seq<ENode>,
    pats: Seq<EPat>,
    goals: Seq<EGoal>,
    k: int,
    bs: Set<nat>,
)
    requires
        terms_ok(s),
        s.arena.nodes@.is_prefix_of(b),
        0 <= k <= goals.len(),
        goals_ok(s.arena.nodes@, pats, goals, k, bs),
    ensures
        goals_ok(b, pats, goals, k, bs),
        forall|q: int|
            k <= q < goals.len() ==> #[trigger] goal_terms(b, goals)[q] == goal_terms(
                s.arena.nodes@,
                goals,
            )[q],
    decreases goals.len() - k,
{
    let a = s.arena.nodes@;
    if k < goals.len() {
        let g = goals[k];
        let t = term_of(a, g.lit.root);
        kids_grow(a, b, g.lit.root);
        goals_grow(s, b, pats, goals, k + 1, bs.union(binds(t)));
        if !g.test {
            let p = pats[g.lit.pat as int];
            terms_arena(s);
            assert(node_ok(a, g.lit.root as int));
            kids_ok(a, g.lit.root);
            assert forall|j: int| 0 <= j < p.mask@.len() implies {
                &&& (#[trigger] p.mask@[j]) < p.arity
                &&& known(
                    term_of(b, kids(b, g.lit.root)[p.mask@[j] as int]),
                    |x: nat| bs.contains(x),
                )
            } by {
                kids_grow(a, b, kids(a, g.lit.root)[p.mask@[j] as int]);
            }
        }
    }
}

// The index serves every pattern on every fact, at any later store.
pub proof fn index_grow(
    s: &ETerms,
    b: Seq<ENode>,
    pats: Seq<EPat>,
    facts: Seq<usize>,
    n: int,
    ix: &EIndex,
)
    requires
        terms_ok(s),
        s.arena.nodes@.is_prefix_of(b),
        facts_ok(s.arena.nodes@, facts),
        n <= facts.len(),
        index_ok(s.arena.nodes@, pats, facts, n, ix),
    ensures
        facts_ok(b, facts),
        index_ok(b, pats, facts, n, ix),
{
    let a = s.arena.nodes@;
    assert forall|f: int| 0 <= f < facts.len() implies {
        &&& (#[trigger] facts[f]) < b.len()
        &&& ground(term_of(b, facts[f]))
    } by {
        kids_grow(a, b, facts[f]);
    }
    assert forall|f: int, p: usize|
        0 <= f < n && p < pats.len() && #[trigger] applies(
            b,
            pats[p as int],
            facts[f],
        ) implies indexed(ix, f, pat_key(p, fact_ids(b, pats[p as int].mask@, facts[f]))) by {
        kids_grow(a, b, facts[f]);
        assert(applies(a, pats[p as int], facts[f]));
        assert(fact_ids(b, pats[p as int].mask@, facts[f]) =~= fact_ids(
            a,
            pats[p as int].mask@,
            facts[f],
        ));
    }
}

// --- built-ins ---
// A ground term's node in the scratch arena, or the store's node for a scratch one: the values of a
// substitution carried across.
fn values_out(
    s: &ETerms,
    sub: &Vec<Option<usize>>,
    Ghost(th): Ghost<Map<nat, Term>>,
    d: &mut ETermArena,
) -> (r: Vec<Option<usize>>)
    requires
        terms_ok(s),
        sub_ok(s.arena.nodes@, sub@, th),
        arena_ok(old(d)),
    ensures
        arena_ok(final(d)),
        old(d).nodes@.is_prefix_of(final(d).nodes@),
        r@.len() == sub@.len(),
        sub_ok(final(d).nodes@, r@, th),
{
    let ghost d0 = d.nodes@;
    proof {
        terms_arena(s);
        prefix_refl(d0);
    }
    let mut r: Vec<Option<usize>> = Vec::with_capacity(sub.len());
    while r.len() < sub.len()
        invariant
            terms_ok(s),
            arena_ok(&s.arena),
            sub_ok(s.arena.nodes@, sub@, th),
            arena_ok(d),
            d0.is_prefix_of(d.nodes@),
            r@.len() <= sub@.len(),
            forall|x: nat|
                x < r@.len() ==> {
                    &&& (#[trigger] r@[x as int] is Some) == th.contains_key(x)
                    &&& th.contains_key(x) ==> r@[x as int]->Some_0 < d.nodes@.len()
                        && d.nodes@[r@[x as int]->Some_0 as int].term@ == th[x]
                },
        decreases sub@.len() - r@.len(),
    {
        let x = r.len();
        let ghost (before, r0) = (d.nodes@, r@);
        let v = match sub[x] {
            Some(i) => {
                proof {
                    assert(th.contains_key(x as nat));
                }
                Some(copy_out(&s.arena, i, d))
            },
            None => {
                proof {
                    assert(!th.contains_key(x as nat));
                    prefix_refl(before);
                }
                None
            },
        };
        r.push(v);
        proof {
            prefix_trans(d0, before, d.nodes@);
            assert forall|y: nat| y < r@.len() implies {
                &&& (#[trigger] r@[y as int] is Some) == th.contains_key(y)
                &&& th.contains_key(y) ==> r@[y as int]->Some_0 < d.nodes@.len()
                    && d.nodes@[r@[y as int]->Some_0 as int].term@ == th[y]
            } by {
                if y < x {
                    assert(r@[y as int] == r0[y as int]);
                    if th.contains_key(y) {
                        assert(d.nodes@[r0[y as int]->Some_0 as int]
                            == before[r0[y as int]->Some_0 as int]);
                    }
                }
            }
        }
    }
    proof {
        assert forall|k: nat| #[trigger]
            th.contains_key(k) <==> (k < r@.len() && r@[k as int] is Some) by {
            if th.contains_key(k) {
                assert(k < sub@.len());
            }
        }
        assert forall|k: nat| #[trigger] th.contains_key(k) implies {
            &&& r@[k as int]->Some_0 < d.nodes@.len()
            &&& d.nodes@[r@[k as int]->Some_0 as int].term@ == th[k]
            &&& ground(th[k])
        } by {
            assert(r@[k as int] is Some);
        }
    }
    r
}

// The values a scratch substitution adds, brought into the store.
fn values_in(
    s: &mut ETerms,
    sub: &Vec<Option<usize>>,
    d: &ETermArena,
    got: &Vec<Option<usize>>,
    Ghost(th): Ghost<Map<nat, Term>>,
    Ghost(th2): Ghost<Map<nat, Term>>,
) -> (r: Result<Vec<Option<usize>>, EResource>)
    requires
        terms_ok(old(s)),
        sub_ok(old(s).arena.nodes@, sub@, th),
        arena_ok(d),
        sub_ok(d.nodes@, got@, th2),
        got@.len() == sub@.len(),
        extends(th2, th),
    ensures
        grown(old(s), final(s)),
        r matches Ok(v) ==> v@.len() == sub@.len() && sub_ok(final(s).arena.nodes@, v@, th2),
{
    let ghost a = s.arena.nodes@;
    proof {
        grown_refl(s);
    }
    let none: Vec<Option<usize>> = Vec::new();
    let mut r: Vec<Option<usize>> = Vec::with_capacity(sub.len());
    while r.len() < sub.len()
        invariant
            terms_ok(s),
            a == old(s).arena.nodes@,
            a.is_prefix_of(s.arena.nodes@),
            none@.len() == 0,
            sub_ok(a, sub@, th),
            arena_ok(d),
            sub_ok(d.nodes@, got@, th2),
            got@.len() == sub@.len(),
            extends(th2, th),
            r@.len() <= sub@.len(),
            forall|x: nat|
                x < r@.len() ==> {
                    &&& (#[trigger] r@[x as int] is Some) == th2.contains_key(x)
                    &&& th2.contains_key(x) ==> r@[x as int]->Some_0 < s.arena.nodes@.len()
                        && s.arena.nodes@[r@[x as int]->Some_0 as int].term@ == th2[x]
                },
        decreases sub@.len() - r@.len(),
    {
        let x = r.len();
        let ghost (before, r0) = (s.arena.nodes@, r@);
        proof {
            prefix_refl(before);
        }
        let v = match sub[x] {
            Some(i) => {
                proof {
                    assert(th.contains_key(x as nat));
                    assert(before[i as int] == a[i as int]);
                }
                Some(i)
            },
            None => match got[x] {
                Some(i) => {
                    let ghost e = Map::<nat, Term>::empty();
                    proof {
                        assert(th2.contains_key(x as nat));
                        assert(ground(d@[i as int]));
                        no_vars(d@[i as int]);
                        crate::mc_subst::apply_of_ground(d@[i as int], e);
                    }
                    match s.import(d, i, &none, Ghost(e), MAX_HEIGHT) {
                        Ok(j) => {
                            proof {
                                prefix_trans(a, before, s.arena.nodes@);
                            }
                            Some(j)
                        },
                        Err(k) => {
                            proof {
                                prefix_trans(a, before, s.arena.nodes@);
                            }
                            return Err(k);
                        },
                    }
                },
                None => {
                    proof {
                        assert(!th2.contains_key(x as nat));
                    }
                    None
                },
            },
        };
        r.push(v);
        proof {
            assert forall|y: nat| y < r@.len() implies {
                &&& (#[trigger] r@[y as int] is Some) == th2.contains_key(y)
                &&& th2.contains_key(y) ==> r@[y as int]->Some_0 < s.arena.nodes@.len()
                    && s.arena.nodes@[r@[y as int]->Some_0 as int].term@ == th2[y]
            } by {
                if y < x {
                    assert(r@[y as int] == r0[y as int]);
                    if th2.contains_key(y) {
                        assert(s.arena.nodes@[r0[y as int]->Some_0 as int]
                            == before[r0[y as int]->Some_0 as int]);
                    }
                }
            }
        }
    }
    proof {
        assert forall|k: nat| #[trigger]
            th2.contains_key(k) <==> (k < r@.len() && r@[k as int] is Some) by {
            if th2.contains_key(k) {
                assert(k < got@.len());
            }
        }
        assert forall|k: nat| #[trigger] th2.contains_key(k) implies {
            &&& r@[k as int]->Some_0 < s.arena.nodes@.len()
            &&& s.arena.nodes@[r@[k as int]->Some_0 as int].term@ == th2[k]
            &&& ground(th2[k])
        } by {
            assert(r@[k as int] is Some);
        }
    }
    Ok(r)
}

pub proof fn no_vars(t: Term)
    requires
        ground(t),
    ensures
        forall|x: nat| !#[trigger] occurs(x, t),
    decreases t,
{
    if let Term::Comp(f, args) = t {
        assert forall|x: nat| !#[trigger] occurs(x, t) by {
            crate::mc_safe::occurs_all_any(x, args);
            if occurs(x, t) {
                let q = choose|q: int| 0 <= q < args.len() && #[trigger] occurs(x, args[q]);
                crate::mc_patient::ground_all_at(args, q);
                no_vars(args[q]);
            }
        }
    }
}

// The one extension of th under which the built-in holds, if there is one (contract da1: its
// inputs fix its outputs).
pub fn test_step(
    s: &mut ETerms,
    root: usize,
    sub: &Vec<Option<usize>>,
    Ghost(th): Ghost<Map<nat, Term>>,
    Ghost(m): Ghost<ISet<Term>>,
) -> (r: Result<Option<ESol>, EResource>)
    requires
        terms_ok(old(s)),
        root < old(s).arena.nodes@.len(),
        builtin(term_of(old(s).arena.nodes@, root)),
        lit_safe(term_of(old(s).arena.nodes@, root), th.dom()),
        sub_ok(old(s).arena.nodes@, sub@, th),
        forall|x: nat| #[trigger] occurs(x, term_of(old(s).arena.nodes@, root)) ==> x < sub@.len(),
    ensures
        grown(old(s), final(s)),
        r matches Ok(Some(e)) ==> {
            &&& sub_ok(final(s).arena.nodes@, e.sub@, e.th@)
            &&& e.sub@.len() == sub@.len()
            &&& extends(e.th@, th)
            &&& e.th@.dom() == th.dom().union(binds(term_of(old(s).arena.nodes@, root)))
            &&& goal_ok(m, term_of(old(s).arena.nodes@, root), e.th@)
        },
        r is Ok ==> forall|t3: Map<nat, Term>| #[trigger]
            extends(t3, th) && goal_ok(m, term_of(old(s).arena.nodes@, root), t3) ==> (r matches Ok(
                Some(e),
            ) && extends(t3, e.th@)),
{
    let ghost t = term_of(s.arena.nodes@, root);
    let mut d = ETermArena { nodes: Vec::new() };
    proof {
        terms_arena(s);
    }
    let lit = copy_out(&s.arena, root, &mut d);
    let ghost d1 = d.nodes@;
    proof {
        terms_arena(s);
        grown_refl(s);
    }
    let vals = values_out(s, sub, Ghost(th), &mut d);
    proof {
        assert(d.nodes@[lit as int] == d1[lit as int]);
    }
    match crate::mc_join::builtin_step(&mut d, lit, &vals, Ghost(th), Ghost(m)) {
        None => Ok(None),
        Some((got, th2)) => match values_in(s, sub, &d, &got, Ghost(th), th2) {
            Err(k) => Err(k),
            Ok(v) => Ok(Some(ESol { sub: v, th: th2 })),
        },
    }
}

// --- conjunctions ---
pub open spec fn binds_from(gs: Seq<Term>, k: int, b: Set<nat>) -> Set<nat>
    decreases gs.len() - k,
{
    if k >= gs.len() {
        b
    } else {
        binds_from(gs, k + 1, b.union(binds(gs[k])))
    }
}

pub open spec fn sol_ok(
    nodes: Seq<ENode>,
    e: ESol,
    nv: nat,
    th: Map<nat, Term>,
    m: ISet<Term>,
    gs: Seq<Term>,
    k: int,
) -> bool {
    &&& e.sub@.len() == nv
    &&& sub_ok(nodes, e.sub@, e.th@)
    &&& extends(e.th@, th)
    &&& e.th@.dom() == binds_from(gs, k, th.dom())
    &&& goals_sat(m, gs, k, e.th@)
}

pub open spec fn caught(out: Seq<ESol>, lo: int, t3: Map<nat, Term>) -> bool {
    exists|i: int| lo <= i < out.len() && extends(t3, (#[trigger] out[i]).th@)
}

// Every solution of goals k.. over m is caught from entry lo on.
pub open spec fn complete(
    out: Seq<ESol>,
    lo: int,
    th: Map<nat, Term>,
    m: ISet<Term>,
    gs: Seq<Term>,
    k: int,
) -> bool {
    forall|t3: Map<nat, Term>|
        extends(t3, th) && #[trigger] goals_sat(m, gs, k, t3) ==> caught(out, lo, t3)
}

pub open spec fn solver_ok(nodes: Seq<ENode>, pats: Seq<EPat>, j: &EJoin, st: &EState) -> bool {
    &&& facts_ok(nodes, j.facts@)
    &&& pats_ok(pats)
    &&& index_ok(nodes, pats, j.facts@, j.facts@.len() as int, &j.ix)
    &&& st.covers(j.facts@.len() as int)
}

fn passes_exec(st: &EState, p: EPass, f: usize) -> (r: bool)
    requires
        f < st.low + st.tr@.len(),
        st.rk@.len() == st.tr@.len(),
    ensures
        r == passes(st, p, f as int),
{
    match p {
        EPass::True => st.is(f),
        EPass::TrueBelow(n) => st.is(f) && st.rank(f) < n,
        EPass::NotFalseBelow(n) => st.is(f) || st.rank(f) >= n,
    }
}

// The step from goal k to goal k + 1 under a longer valuation.
proof fn sat_step(m: ISet<Term>, gs: Seq<Term>, k: int, t3: Map<nat, Term>)
    requires
        0 <= k < gs.len(),
    ensures
        goals_sat(m, gs, k, t3) <==> goal_ok(m, gs[k], t3) && goals_sat(m, gs, k + 1, t3),
{
    if goal_ok(m, gs[k], t3) && goals_sat(m, gs, k + 1, t3) {
        assert forall|q: int| k <= q < gs.len() implies #[trigger] goal_ok(m, gs[q], t3) by {
            if q > k {
                assert(goal_ok(m, gs[q], t3));
            }
        }
    }
}

// A solution of goals k + 1.. under e's valuation, which meets goal k, solves goals k...
proof fn sol_step(
    nodes: Seq<ENode>,
    sol: ESol,
    nv: nat,
    th: Map<nat, Term>,
    th2: Map<nat, Term>,
    m: ISet<Term>,
    gs: Seq<Term>,
    k: int,
)
    requires
        0 <= k < gs.len(),
        sol_ok(nodes, sol, nv, th2, m, gs, k + 1),
        extends(th2, th),
        th2.dom() == th.dom().union(binds(gs[k])),
        goal_ok(m, gs[k], th2),
        forall|x: nat| #[trigger] occurs(x, gs[k]) ==> th2.contains_key(x),
    ensures
        sol_ok(nodes, sol, nv, th, m, gs, k),
{
    let t3 = sol.th@;
    assert(extends(t3, th)) by {
        assert forall|x: nat| #[trigger] th.contains_key(x) implies t3.contains_key(x) && t3[x]
            == th[x] by {
            assert(th2.contains_key(x));
        }
    }
    assert forall|x: nat| #[trigger] occurs(x, gs[k]) implies (t3.contains_key(x)
        == th2.contains_key(x) && (t3.contains_key(x) ==> t3[x] == th2[x])) by {}
    crate::mc_subst::apply_agree(gs[k], t3, th2);
    assert(goal_ok(m, gs[k], t3));
    sat_step(m, gs, k, t3);
}

proof fn sols_grow(
    a: Seq<ENode>,
    b: Seq<ENode>,
    out: Seq<ESol>,
    lo: int,
    nv: nat,
    th: Map<nat, Term>,
    m: ISet<Term>,
    gs: Seq<Term>,
    k: int,
)
    requires
        a.is_prefix_of(b),
        forall|i: int| lo <= i < out.len() ==> sol_ok(a, #[trigger] out[i], nv, th, m, gs, k),
    ensures
        forall|i: int| lo <= i < out.len() ==> sol_ok(b, #[trigger] out[i], nv, th, m, gs, k),
{
    assert forall|i: int| lo <= i < out.len() implies sol_ok(
        b,
        #[trigger] out[i],
        nv,
        th,
        m,
        gs,
        k,
    ) by {
        sub_ok_prefix(a, b, out[i].sub@, out[i].th@);
    }
}

// Entry e of the walk has been tried: every solution that reads its fact at goal k is caught.
spec fn tried(
    nodes: Seq<ENode>,
    facts: Seq<usize>,
    st: &EState,
    pass: EPass,
    f: usize,
    out: Seq<ESol>,
    lo: int,
    th: Map<nat, Term>,
    m: ISet<Term>,
    gs: Seq<Term>,
    k: int,
) -> bool {
    passes(st, pass, f as int) ==> forall|t3: Map<nat, Term>|
        extends(t3, th) && #[trigger] goals_sat(m, gs, k, t3) && apply(gs[k], t3) == term_of(
            nodes,
            facts[f as int],
        ) ==> caught(out, lo, t3)
}

proof fn caught_grow(a: Seq<ESol>, b: Seq<ESol>, lo: int, t3: Map<nat, Term>)
    requires
        a.is_prefix_of(b),
        lo >= 0,
        caught(a, lo, t3),
    ensures
        caught(b, lo, t3),
{
    let i = choose|i: int| lo <= i < a.len() && extends(t3, (#[trigger] a[i]).th@);
    assert(b[i] == a[i]);
}

proof fn tried_grow(
    nodes: Seq<ENode>,
    facts: Seq<usize>,
    st: &EState,
    pass: EPass,
    f: usize,
    a: Seq<ESol>,
    b: Seq<ESol>,
    lo: int,
    th: Map<nat, Term>,
    m: ISet<Term>,
    gs: Seq<Term>,
    k: int,
)
    requires
        a.is_prefix_of(b),
        lo >= 0,
        tried(nodes, facts, st, pass, f, a, lo, th, m, gs, k),
    ensures
        tried(nodes, facts, st, pass, f, b, lo, th, m, gs, k),
{
    if passes(st, pass, f as int) {
        assert forall|t3: Map<nat, Term>|
            extends(t3, th) && #[trigger] goals_sat(m, gs, k, t3) && apply(gs[k], t3) == term_of(
                nodes,
                facts[f as int],
            ) implies caught(b, lo, t3) by {
            caught_grow(a, b, lo, t3);
        }
    }
}

// Appends the solutions of goals k.. that extend th, over the facts that pass; `first` = one is
// enough. `fuel` bounds the calls + the candidates they read.
pub fn solve(
    s: &mut ETerms,
    pats: &Vec<EPat>,
    j: &EJoin,
    goals: &Vec<EGoal>,
    k: usize,
    sub: &Vec<Option<usize>>,
    Ghost(th): Ghost<Map<nat, Term>>,
    st: &EState,
    pass: EPass,
    first: bool,
    fuel: &mut usize,
    out: &mut Vec<ESol>,
) -> (r: Result<(), EResource>)
    requires
        terms_ok(old(s)),
        solver_ok(old(s).arena.nodes@, pats@, j, st),
        k <= goals@.len(),
        goals_ok(old(s).arena.nodes@, pats@, goals@, k as int, th.dom()),
        conj_safe(goal_terms(old(s).arena.nodes@, goals@).skip(k as int), th.dom()),
        goals_in(old(s).arena.nodes@, goals@),
        goals_below(old(s).arena.nodes@, goals@, sub@.len()),
        sub_ok(old(s).arena.nodes@, sub@, th),
    ensures
        grown(old(s), final(s)),
        old(out)@.is_prefix_of(final(out)@),
        r is Ok ==> {
            &&& forall|i: int|
                old(out)@.len() <= i < final(out)@.len() ==> sol_ok(
                    final(s).arena.nodes@,
                    #[trigger] final(out)@[i],
                    sub@.len(),
                    th,
                    passing(old(s).arena.nodes@, j.facts@, st, pass),
                    goal_terms(old(s).arena.nodes@, goals@),
                    k as int,
                )
            &&& (first && final(out)@.len() > old(out)@.len()) || complete(
                final(out)@,
                old(out)@.len() as int,
                th,
                passing(old(s).arena.nodes@, j.facts@, st, pass),
                goal_terms(old(s).arena.nodes@, goals@),
                k as int,
            )
        },
    decreases goals@.len() - k,
{
    let ghost a = s.arena.nodes@;
    let ghost gs = goal_terms(a, goals@);
    let ghost m = passing(a, j.facts@, st, pass);
    let ghost nv = sub@.len();
    let ghost lo = out@.len() as int;
    let ghost out0 = out@;
    let lo_x = out.len();
    proof {
        grown_refl(s);
        prefix_refl(out@);
    }
    if *fuel == 0 {
        return Err(EResource::Work);
    }
    *fuel -= 1;
    if k == goals.len() {
        let e = ESol { sub: copy_sub(sub), th: Ghost(th) };
        out.push(e);
        proof {
            prefix_push(out0, e);
            assert forall|t3: Map<nat, Term>|
                extends(t3, th) && #[trigger] goals_sat(m, gs, k as int, t3) implies caught(
                out@,
                lo,
                t3,
            ) by {
                assert(out@[lo] == e);
            }
        }
        return Ok(());
    }
    let ghost ki = k as int;
    proof {
        assert(gs.skip(ki)[0] == gs[ki]);
        assert(gs.skip(ki).drop_first() =~= gs.skip(ki + 1));
    }
    let goal = &goals[k];
    let root = goal.lit.root;
    let ghost g = gs[ki];
    proof {
        assert(g == term_of(a, root));
        assert forall|x: nat| #[trigger] occurs(x, term_of(a, root)) implies x < nv by {
            assert(occurs(x, gs[ki]));
        }
    }
    if goal.test {
        let step = test_step(s, root, sub, Ghost(th), Ghost(m));
        let ghost b = s.arena.nodes@;
        match step {
            Err(e) => return Err(e),
            Ok(None) => {
                proof {
                    assert forall|t3: Map<nat, Term>|
                        extends(t3, th) && #[trigger] goals_sat(m, gs, ki, t3) implies caught(
                        out@,
                        lo,
                        t3,
                    ) by {
                        sat_step(m, gs, ki, t3);
                    }
                }
                return Ok(());
            },
            Ok(Some(e)) => {
                let ghost th2 = e.th@;
                proof {
                    let ghost sa = *old(s);
                    goals_grow(&sa, b, pats@, goals@, ki + 1, th2.dom());
                    index_grow(&sa, b, pats@, j.facts@, j.facts@.len() as int, &j.ix);
                    passing_grow(a, b, j.facts@, st, pass);
                    terms_same(a, b, goals@);
                }
                let r = solve(
                    s,
                    pats,
                    j,
                    goals,
                    k + 1,
                    &e.sub,
                    Ghost(th2),
                    st,
                    pass,
                    first,
                    fuel,
                    out,
                );
                proof {
                    prefix_trans(a, b, s.arena.nodes@);
                }
                if r.is_ok() {
                    proof {
                        assert forall|x: nat| #[trigger] occurs(x, gs[ki]) implies th2.contains_key(
                            x,
                        ) by {
                            crate::mc_subst::ground_apply_binds(gs[ki], th2, x);
                        }
                        assert forall|i: int| lo <= i < out@.len() implies sol_ok(
                            s.arena.nodes@,
                            #[trigger] out@[i],
                            nv,
                            th,
                            m,
                            gs,
                            ki,
                        ) by {
                            sol_step(s.arena.nodes@, out@[i], nv, th, th2, m, gs, ki);
                        }
                        if complete(out@, lo, th2, m, gs, ki + 1) {
                            assert forall|t3: Map<nat, Term>|
                                extends(t3, th) && #[trigger] goals_sat(
                                    m,
                                    gs,
                                    ki,
                                    t3,
                                ) implies caught(out@, lo, t3) by {
                                sat_step(m, gs, ki, t3);
                                assert(extends(t3, th2));
                                assert(goals_sat(m, gs, ki + 1, t3));
                            }
                        }
                    }
                }
                return r;
            },
        }
    }
    let key = lit_key(s, pats, goal.lit.pat, root, sub);
    let k1 = k + 1;
    let mut x = j.ix.ch.first(key);
    while x > 0
        invariant
            terms_ok(old(s)),
            a == old(s).arena.nodes@,
            solver_ok(a, pats@, j, st),
            grown(old(s), s),
            gs == goal_terms(a, goals@),
            m == passing(a, j.facts@, st, pass),
            nv == sub@.len(),
            0 <= lo <= out@.len(),
            lo == lo_x,
            lo == out0.len(),
            out0 == old(out)@,
            out0.is_prefix_of(out@),
            k < goals@.len(),
            k1 == k + 1,
            ki == k as int,
            g == gs[ki],
            g == term_of(a, root),
            root < a.len(),
            root == goals@[ki].lit.root,
            g is Comp,
            !builtin(g),
            goals_ok(a, pats@, goals@, ki, th.dom()),
            goals_ok(a, pats@, goals@, ki + 1, th.dom().union(binds(g))),
            conj_safe(gs.skip(ki + 1), th.dom().union(binds(g))),
            goals_in(a, goals@),
            goals_below(a, goals@, nv),
            sub_ok(a, sub@, th),
            (x as int) <= j.ix.who@.len(),
            x > 0 ==> j.ix.ch.key@[x - 1] == key,
            forall|i: int|
                lo <= i < out@.len() ==> sol_ok(
                    s.arena.nodes@,
                    #[trigger] out@[i],
                    nv,
                    th,
                    m,
                    gs,
                    ki,
                ),
            forall|e: int|
                x <= e < j.ix.who@.len() && #[trigger] j.ix.ch.key@[e] == key ==> tried(
                    a,
                    j.facts@,
                    st,
                    pass,
                    j.ix.who@[e],
                    out@,
                    lo,
                    th,
                    m,
                    gs,
                    ki,
                ),
        decreases x,
    {
        // Each candidate read counts: one that fails to match costs as much.
        if *fuel == 0 {
            return Err(EResource::Work);
        }
        *fuel -= 1;
        let e = (x - 1) as usize;
        let f = j.ix.who[e];
        let ghost (b, out1) = (s.arena.nodes@, out@);
        proof {
            prefix_refl(out@);
        }
        if passes_exec(st, pass, f) {
            let node = j.facts[f];
            let mut sub2 = copy_sub(sub);
            proof {
                terms_arena(s);
                assert(b[root as int] == a[root as int]);
                assert(b[node as int] == a[node as int]);
                sub_ok_prefix(a, b, sub@, th);
                assert forall|y: nat| #[trigger] occurs(y, s.arena@[root as int]) implies y
                    < sub2@.len() by {
                    assert(occurs(y, gs[ki]));
                }
            }
            let (ok, th2) = crate::mc_subst::match_term(&s.arena, root, node, &mut sub2, Ghost(th));
            if ok {
                proof {
                    let ghost sa = *old(s);
                    assert(th2@.dom() =~= th.dom().union(binds(g))) by {
                        assert forall|y: nat|
                            th2@.dom().contains(y) == th.dom().union(binds(g)).contains(y) by {
                            crate::mc_safe::vars_occurs(g, y);
                        }
                    }
                    goals_grow(&sa, b, pats@, goals@, ki + 1, th2@.dom());
                    index_grow(&sa, b, pats@, j.facts@, j.facts@.len() as int, &j.ix);
                    passing_grow(a, b, j.facts@, st, pass);
                    terms_same(a, b, goals@);
                }
                let r = solve(s, pats, j, goals, k1, &sub2, th2, st, pass, first, fuel, out);
                proof {
                    prefix_trans(a, b, s.arena.nodes@);
                    prefix_trans(out0, out1, out@);
                }
                if r.is_err() {
                    return r;
                }
                proof {
                    let t = term_of(a, node);
                    assert(m.contains(t)) by {
                        assert(term_of(a, j.facts@[f as int]) == t);
                    }
                    crate::mc_subst::builtin_apply_iff(g, th2@);
                    assert(node_ok(a, node as int)) by {
                        terms_arena(&*old(s));
                    }
                    assert(goal_ok(m, g, th2@)) by {
                        reveal(node_ok);
                    }
                    assert forall|y: nat| #[trigger] occurs(y, gs[ki]) implies th2@.contains_key(
                        y,
                    ) by {}
                    sols_grow(b, s.arena.nodes@, out1, lo, nv, th, m, gs, ki);
                    assert forall|i: int| lo <= i < out@.len() implies sol_ok(
                        s.arena.nodes@,
                        #[trigger] out@[i],
                        nv,
                        th,
                        m,
                        gs,
                        ki,
                    ) by {
                        if i < out1.len() {
                            assert(out@[i] == out1[i]);
                        } else {
                            sol_step(s.arena.nodes@, out@[i], nv, th, th2@, m, gs, ki);
                        }
                    }
                }
                if first && out.len() > lo_x {
                    return Ok(());
                }
                proof {
                    assert(tried(a, j.facts@, st, pass, f, out@, lo, th, m, gs, ki)) by {
                        assert forall|t3: Map<nat, Term>|
                            extends(t3, th) && #[trigger] goals_sat(m, gs, ki, t3) && apply(
                                gs[ki],
                                t3,
                            ) == term_of(a, j.facts@[f as int]) implies caught(out@, lo, t3) by {
                            sat_step(m, gs, ki, t3);
                            assert(extends(t3, th2@));
                            assert(goals_sat(m, gs, ki + 1, t3));
                            assert(caught(out@, out1.len() as int, t3));
                            let i = choose|i: int|
                                out1.len() <= i < out@.len() && extends(
                                    t3,
                                    (#[trigger] out@[i]).th@,
                                );
                            assert(lo <= i);
                        }
                    }
                }
            } else {
                proof {
                    assert(tried(a, j.facts@, st, pass, f, out@, lo, th, m, gs, ki)) by {
                        assert forall|t3: Map<nat, Term>|
                            extends(t3, th) && #[trigger] goals_sat(m, gs, ki, t3) && apply(
                                gs[ki],
                                t3,
                            ) == term_of(a, j.facts@[f as int]) implies caught(out@, lo, t3) by {}
                    }
                }
            }
        }
        let y = j.ix.ch.after(key, e);
        proof {
            assert forall|q: int|
                y <= q < j.ix.who@.len() && #[trigger] j.ix.ch.key@[q] == key implies tried(
                a,
                j.facts@,
                st,
                pass,
                j.ix.who@[q],
                out@,
                lo,
                th,
                m,
                gs,
                ki,
            ) by {
                if q > e {
                    tried_grow(a, j.facts@, st, pass, j.ix.who@[q], out1, out@, lo, th, m, gs, ki);
                }
            }
        }
        x = y;
    }
    proof {
        assert forall|t3: Map<nat, Term>|
            extends(t3, th) && #[trigger] goals_sat(m, gs, ki, t3) implies caught(out@, lo, t3) by {
            sat_step(m, gs, ki, t3);
            crate::mc_subst::builtin_apply_iff(g, t3);
            let t = apply(g, t3);
            assert(m.contains(t));
            let f = choose|f: int|
                0 <= f < j.facts@.len() && term_of(a, #[trigger] j.facts@[f]) == t && passes(
                    st,
                    pass,
                    f,
                );
            let p = pats@[goals@[ki].lit.pat as int];
            keys_meet(&*old(s), p, |y: nat| th.dom().contains(y), root, j.facts@[f], sub@, th, t3);
            assert(applies(a, pats@[goals@[ki].lit.pat as int], j.facts@[f]));
            assert(indexed(&j.ix, f, key));
            let q = choose|q: int|
                0 <= q < j.ix.who@.len() && #[trigger] j.ix.who@[q] == f && j.ix.ch.key@[q] == key;
            assert(tried(a, j.facts@, st, pass, j.ix.who@[q], out@, lo, th, m, gs, ki));
        }
    }
    Ok(())
}

// The goals' terms are the store's at every later size.
pub open spec fn goals_in(nodes: Seq<ENode>, goals: Seq<EGoal>) -> bool {
    forall|q: int| 0 <= q < goals.len() ==> (#[trigger] goals[q]).lit.root < nodes.len()
}

pub proof fn terms_same(a: Seq<ENode>, b: Seq<ENode>, goals: Seq<EGoal>)
    requires
        a.is_prefix_of(b),
        goals_in(a, goals),
    ensures
        goals_in(b, goals),
        goal_terms(b, goals) == goal_terms(a, goals),
{
    assert forall|q: int| 0 <= q < goals.len() implies (#[trigger] goals[q]).lit.root < b.len()
        && goal_terms(b, goals)[q] == goal_terms(a, goals)[q] by {
        kids_grow(a, b, goals[q].lit.root);
    }
    assert(goal_terms(b, goals) =~= goal_terms(a, goals));
}

} // verus!
