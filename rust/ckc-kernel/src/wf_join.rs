use crate::k2_term::*;
use crate::mc_subst::match_term;
#[cfg(verus_keep_ghost)]
use crate::mc_subst::{extends, sub_ok};
use crate::wf_chains::Chains;
use crate::wf_may::EMay;
#[cfg(verus_keep_ghost)]
use crate::wf_may::*;
use crate::wf_rules::*;
use crate::wf_terms::ETerms;
#[cfg(verus_keep_ghost)]
use crate::wf_terms::*;
#[cfg(verus_keep_ghost)]
use ckc_spec::engine::occurs;
#[cfg(verus_keep_ghost)]
use ckc_spec::model::apply;
use ckc_spec::term::Term;
#[cfg(verus_keep_ghost)]
use ckc_spec::term::ground;
use vstd::prelude::*;

verus! {

// The enumerator (contract wfc D5): facts arrive one by one; each partial match of a rule's
// positives over the facts read so far is a stored record, and the next fact resumes every record
// it can extend. So each match is found once, at its first position that reads the newest fact, and
// a call's work is what its own facts extend.
pub struct ERec {
    pub rule: usize,
    pub at: usize,  // positives matched
    pub sub: Vec<Option<usize>>,
    pub from: Vec<usize>,  // the fact entry each one read
    pub th: Ghost<Map<nat, Term>>,
}

pub struct EIndex {
    pub ch: Chains,
    pub who: Vec<usize>,  // index entry ↦ fact entry
}

pub struct EJoin {
    pub facts: Vec<usize>,  // fact entry ↦ term node, no node twice
    pub at: Vec<usize>,  // term node ↦ 0 | 1 + its fact entry; absent = 0
    pub n: usize,  // facts read: the entries below n are indexed
    pub ix: EIndex,
    pub recs: Vec<ERec>,  // the partial matches over the facts read
    pub rix: Chains,  // recs keyed by their next literal
    // What can hold: a partial match that waits for anything else is dropped.
    pub may: EMay,
}

// Work bounds (contract wfc D5): reaching one ends the run as `resource(work)`.
pub const MAX_RECS: usize = 50_000_000;

pub open spec fn facts_ok(nodes: Seq<ENode>, facts: Seq<usize>) -> bool {
    &&& forall|f: int|
        0 <= f < facts.len() ==> {
            &&& (#[trigger] facts[f]) < nodes.len()
            &&& ground(term_of(nodes, facts[f]))
        }
    &&& forall|f: int, g: int|
        0 <= f < facts.len() && 0 <= g < facts.len() && #[trigger] facts[f] == #[trigger] facts[g]
            ==> f == g
}

pub open spec fn at_ok(facts: Seq<usize>, at: Seq<usize>) -> bool {
    &&& forall|i: int|
        0 <= i < at.len() && #[trigger] at[i] > 0 ==> at[i] <= facts.len() && facts[at[i] - 1] == i
    &&& forall|f: int|
        0 <= f < facts.len() ==> (#[trigger] facts[f]) < at.len() && at[facts[f] as int] == f + 1
}

// t is one of the first n facts.
pub open spec fn is_fact(nodes: Seq<ENode>, facts: Seq<usize>, n: int, t: Term) -> bool {
    exists|f: int| 0 <= f < n && term_of(nodes, #[trigger] facts[f]) == t
}

pub open spec fn indexed(ix: &EIndex, f: int, k: u64) -> bool {
    exists|e: int| 0 <= e < ix.who@.len() && #[trigger] ix.who@[e] == f && ix.ch.key@[e] == k
}

pub open spec fn index_ok(
    nodes: Seq<ENode>,
    pats: Seq<EPat>,
    facts: Seq<usize>,
    n: int,
    ix: &EIndex,
) -> bool {
    &&& ix.ch.ok()
    &&& ix.who@.len() == ix.ch.key@.len()
    &&& forall|e: int| 0 <= e < ix.who@.len() ==> #[trigger] ix.who@[e] < n
    &&& forall|f: int, p: usize|
        0 <= f < n && p < pats.len() && #[trigger] applies(nodes, pats[p as int], facts[f])
            ==> indexed(ix, f, pat_key(p, fact_ids(nodes, pats[p as int].mask@, facts[f])))
}

// The record's substitution binds the variables of the positives it matched, nothing else, and each
// of them reads the fact entry named.
pub open spec fn rec_ok(
    nodes: Seq<ENode>,
    rules: Seq<ERule>,
    facts: Seq<usize>,
    n: int,
    r: ERec,
) -> bool {
    &&& r.rule < rules.len()
    &&& r.at <= rules[r.rule as int].pos@.len()
    &&& r.sub@.len() == rules[r.rule as int].nv
    &&& sub_ok(nodes, r.sub@, r.th@)
    &&& r.from@.len() == r.at
    &&& forall|j: int|
        0 <= j < r.at ==> {
            &&& (#[trigger] r.from@[j]) < n
            &&& apply(term_of(nodes, rules[r.rule as int].pos@[j].root), r.th@) == term_of(
                nodes,
                facts[r.from@[j] as int],
            )
        }
    &&& forall|x: nat| #[trigger]
        r.th@.contains_key(x) <==> bound_by(nodes, rules[r.rule as int].pos@, r.at as int, x)
}

pub open spec fn rec_key(nodes: Seq<ENode>, pats: Seq<EPat>, rules: Seq<ERule>, r: ERec) -> u64 {
    let l = rules[r.rule as int].pos@[r.at as int];
    pat_key(l.pat, lit_ids(nodes, pats[l.pat as int].mask@, l.root, r.sub@))
}

pub open spec fn recs_ok(
    nodes: Seq<ENode>,
    pats: Seq<EPat>,
    rules: Seq<ERule>,
    facts: Seq<usize>,
    n: int,
    recs: Seq<ERec>,
    rix: &Chains,
) -> bool {
    &&& rix.ok()
    &&& rix.key@.len() == recs.len()
    &&& forall|r: int|
        0 <= r < recs.len() ==> {
            &&& rec_ok(nodes, rules, facts, n, #[trigger] recs[r])
            &&& recs[r].at < rules[recs[r].rule as int].pos@.len()
            &&& rix.key@[r] == rec_key(nodes, pats, rules, recs[r])
        }
}

pub open spec fn fulls_ok(
    nodes: Seq<ENode>,
    rules: Seq<ERule>,
    facts: Seq<usize>,
    n: int,
    out: Seq<ERec>,
) -> bool {
    forall|r: int|
        0 <= r < out.len() ==> {
            &&& rec_ok(nodes, rules, facts, n, #[trigger] out[r])
            &&& out[r].at == rules[out[r].rule as int].pos@.len()
        }
}

// Under m the positives i0..i of the rule are among the first n facts.
pub open spec fn reads(
    nodes: Seq<ENode>,
    pos: Seq<ELit>,
    facts: Seq<usize>,
    n: int,
    i0: int,
    i: int,
    m: Map<nat, Term>,
) -> bool {
    forall|j: int|
        i0 <= j < i ==> is_fact(nodes, facts, n, apply(term_of(nodes, (#[trigger] pos[j]).root), m))
}

pub open spec fn has_rec(recs: Seq<ERec>, g: int, i: int, m: Map<nat, Term>) -> bool {
    exists|r: int|
        0 <= r < recs.len() && (#[trigger] recs[r]).rule == g && recs[r].at == i && extends(
            m,
            recs[r].th@,
        )
}

// Under m the literal at place i can never hold.
pub open spec fn lost(
    nodes: Seq<ENode>,
    pos: Seq<ELit>,
    i: int,
    m: Map<nat, Term>,
    poss: ISet<Term>,
) -> bool {
    !poss.contains(apply(term_of(nodes, pos[i].root), m))
}

pub open spec fn facts_in(nodes: Seq<ENode>, facts: Seq<usize>, poss: ISet<Term>) -> bool {
    forall|f: int| 0 <= f < facts.len() ==> poss.contains(term_of(nodes, #[trigger] facts[f]))
}

// A match of i positives: a full one is handed out, a partial one stored unless what it waits for
// can never hold.
pub open spec fn found(
    recs: Seq<ERec>,
    out: Seq<ERec>,
    k: int,
    g: int,
    i: int,
    m: Map<nat, Term>,
    nodes: Seq<ENode>,
    pos: Seq<ELit>,
    poss: ISet<Term>,
) -> bool {
    if i < k {
        has_rec(recs, g, i, m) || lost(nodes, pos, i, m, poss)
    } else {
        has_rec(out, g, i, m)
    }
}

pub proof fn has_rec_mono(a: Seq<ERec>, b: Seq<ERec>, g: int, i: int, m: Map<nat, Term>)
    requires
        a.is_prefix_of(b),
        has_rec(a, g, i, m),
    ensures
        has_rec(b, g, i, m),
{
    let r = choose|r: int|
        0 <= r < a.len() && (#[trigger] a[r]).rule == g && a[r].at == i && extends(m, a[r].th@);
    assert(b[r] == a[r]);
}

// Every partial match over the facts read is stored, unless it waits for what can never hold.
pub open spec fn joined(
    nodes: Seq<ENode>,
    rules: Seq<ERule>,
    facts: Seq<usize>,
    n: int,
    recs: Seq<ERec>,
    poss: ISet<Term>,
) -> bool {
    forall|g: int, i: int, m: Map<nat, Term>|
        0 <= g < rules.len() && 0 <= i < rules[g].pos@.len() && #[trigger] reads(
            nodes,
            rules[g].pos@,
            facts,
            n,
            0,
            i,
            m,
        ) ==> has_rec(recs, g, i, m) || lost(nodes, rules[g].pos@, i, m, poss)
}

// Every match that extends th past fact f at positive i1 - 1 is found.
pub open spec fn served(
    nodes: Seq<ENode>,
    pos: Seq<ELit>,
    facts: Seq<usize>,
    n: int,
    g: int,
    i1: int,
    th: Map<nat, Term>,
    f: usize,
    recs: Seq<ERec>,
    out: Seq<ERec>,
    poss: ISet<Term>,
) -> bool {
    forall|i: int, m: Map<nat, Term>|
        #![trigger found(recs, out, pos.len() as int, g, i, m, nodes, pos, poss)]
        i1 <= i <= pos.len() && extends(m, th) && apply(term_of(nodes, pos[i1 - 1].root), m)
            == term_of(nodes, facts[f as int]) && reads(nodes, pos, facts, n, i1, i, m) ==> found(
            recs,
            out,
            pos.len() as int,
            g,
            i,
            m,
            nodes,
            pos,
            poss,
        )
}

proof fn served_mono(
    nodes: Seq<ENode>,
    pos: Seq<ELit>,
    facts: Seq<usize>,
    n: int,
    g: int,
    i1: int,
    th: Map<nat, Term>,
    f: usize,
    a: (Seq<ERec>, Seq<ERec>),
    b: (Seq<ERec>, Seq<ERec>),
    poss: ISet<Term>,
)
    requires
        served(nodes, pos, facts, n, g, i1, th, f, a.0, a.1, poss),
        a.0.is_prefix_of(b.0),
        a.1.is_prefix_of(b.1),
    ensures
        served(nodes, pos, facts, n, g, i1, th, f, b.0, b.1, poss),
{
    let k = pos.len() as int;
    assert forall|i: int, m: Map<nat, Term>|
        #![trigger found(b.0, b.1, k, g, i, m, nodes, pos, poss)]
        i1 <= i <= pos.len() && extends(m, th) && apply(term_of(nodes, pos[i1 - 1].root), m)
            == term_of(nodes, facts[f as int]) && reads(
            nodes,
            pos,
            facts,
            n,
            i1,
            i,
            m,
        ) implies found(b.0, b.1, k, g, i, m, nodes, pos, poss) by {
        assert(found(a.0, a.1, k, g, i, m, nodes, pos, poss));
        if i < k {
            if has_rec(a.0, g, i, m) {
                has_rec_mono(a.0, b.0, g, i, m);
            }
        } else {
            has_rec_mono(a.1, b.1, g, i, m);
        }
    }
}

// Every match that extends the record's is found.
pub open spec fn extended(
    nodes: Seq<ENode>,
    pos: Seq<ELit>,
    facts: Seq<usize>,
    n: int,
    g: int,
    i0: int,
    th: Map<nat, Term>,
    recs: Seq<ERec>,
    out: Seq<ERec>,
    poss: ISet<Term>,
) -> bool {
    forall|i: int, m: Map<nat, Term>|
        #![trigger found(recs, out, pos.len() as int, g, i, m, nodes, pos, poss)]
        i0 <= i <= pos.len() && extends(m, th) && reads(nodes, pos, facts, n, i0, i, m) ==> found(
            recs,
            out,
            pos.len() as int,
            g,
            i,
            m,
            nodes,
            pos,
            poss,
        )
}

pub proof fn prefix_refl<A>(s: Seq<A>)
    ensures
        s.is_prefix_of(s),
{
    assert(s.take(s.len() as int) =~= s);
}

pub proof fn prefix_push<A>(s: Seq<A>, x: A)
    ensures
        s.is_prefix_of(s.push(x)),
{
    assert(s.push(x).take(s.len() as int) =~= s);
}

pub proof fn prefix_trans<A>(a: Seq<A>, b: Seq<A>, c: Seq<A>)
    requires
        a.is_prefix_of(b),
        b.is_prefix_of(c),
    ensures
        a.is_prefix_of(c),
{
    assert(a =~= c.take(a.len() as int)) by {
        assert forall|i: int| 0 <= i < a.len() implies a[i] == c[i] by {
            assert(a[i] == b[i]);
            assert(b[i] == c[i]);
        }
    }
}

pub fn copy_sub(s: &Vec<Option<usize>>) -> (r: Vec<Option<usize>>)
    ensures
        r@ == s@,
{
    let mut r: Vec<Option<usize>> = Vec::with_capacity(s.len());
    let mut i = 0usize;
    while i < s.len()
        invariant
            i <= s@.len(),
            r@ == s@.take(i as int),
        decreases s@.len() - i,
    {
        r.push(s[i]);
        proof {
            assert(r@ =~= s@.take(i as int + 1));
        }
        i += 1;
    }
    proof {
        assert(s@.take(i as int) =~= s@);
    }
    r
}

fn copy_ids(s: &Vec<usize>, extra: usize) -> (r: Vec<usize>)
    ensures
        r@ == s@.push(extra),
{
    let mut r: Vec<usize> = Vec::with_capacity(s.len());
    let mut i = 0usize;
    while i < s.len()
        invariant
            i <= s@.len(),
            r@ == s@.take(i as int),
        decreases s@.len() - i,
    {
        r.push(s[i]);
        proof {
            assert(r@ =~= s@.take(i as int + 1));
        }
        i += 1;
    }
    r.push(extra);
    proof {
        assert(s@.take(i as int) =~= s@);
    }
    r
}

// The record advanced by the fact its next literal reads; None = that fact does not match.
fn advance(
    s: &ETerms,
    pats: Ghost<Seq<EPat>>,
    rules: &Vec<ERule>,
    facts: &Vec<usize>,
    Ghost(n): Ghost<int>,
    rec: &ERec,
    f: usize,
) -> (r: Option<ERec>)
    requires
        terms_ok(s),
        joins_ok(s.arena.nodes@, pats@, rules@),
        facts_ok(s.arena.nodes@, facts@),
        n <= facts@.len(),
        f < n,
        rec_ok(s.arena.nodes@, rules@, facts@, n, *rec),
        rec.at < rules@[rec.rule as int].pos@.len(),
    ensures
        r matches Some(e) ==> {
            &&& rec_ok(s.arena.nodes@, rules@, facts@, n, e)
            &&& e.rule == rec.rule
            &&& e.at == rec.at + 1
        },
        forall|m: Map<nat, Term>| #[trigger]
            extends(m, rec.th@) && apply(
                term_of(s.arena.nodes@, rules@[rec.rule as int].pos@[rec.at as int].root),
                m,
            ) == term_of(s.arena.nodes@, facts@[f as int]) ==> (r matches Some(e) && extends(
                m,
                e.th@,
            )),
{
    let ghost nodes = s.arena.nodes@;
    let ghost g = rec.rule as int;
    let ghost pos = rules@[g].pos@;
    proof {
        terms_arena(s);
        assert(pos_ok(nodes, pats@, rules@[g].nv, pos));
    }
    let lits = &rules[rec.rule].pos;
    assert(rec.at < lits.len());
    let root = lits[rec.at].root;
    let mut sub = copy_sub(&rec.sub);
    let (ok, th2) = match_term(&s.arena, root, facts[f], &mut sub, Ghost(rec.th@));
    if !ok {
        return None;
    }
    let from = copy_ids(&rec.from, f);
    let e = ERec { rule: rec.rule, at: rec.at + 1, sub, from, th: th2 };
    proof {
        let th0 = rec.th@;
        assert forall|j: int| 0 <= j < e.at implies {
            &&& (#[trigger] e.from@[j]) < n
            &&& apply(term_of(nodes, pos[j].root), e.th@) == term_of(
                nodes,
                facts@[e.from@[j] as int],
            )
        } by {
            if j < rec.at {
                assert(e.from@[j] == rec.from@[j]);
                assert forall|x: nat| #[trigger] occurs(x, term_of(nodes, pos[j].root)) implies (
                e.th@.contains_key(x) == th0.contains_key(x) && (e.th@.contains_key(x) ==> e.th@[x]
                    == th0[x])) by {
                    assert(bound_by(nodes, pos, rec.at as int, x));
                    assert(th0.contains_key(x));
                }
                crate::mc_subst::apply_agree(term_of(nodes, pos[j].root), e.th@, th0);
            }
        }
        assert forall|x: nat| #[trigger]
            e.th@.contains_key(x) <==> bound_by(nodes, pos, e.at as int, x) by {
            if bound_by(nodes, pos, e.at as int, x) {
                let q = choose|q: int|
                    0 <= q < e.at && #[trigger] occurs(x, term_of(nodes, pos[q].root));
                if q < rec.at {
                    assert(bound_by(nodes, pos, rec.at as int, x));
                }
            }
            if th0.contains_key(x) {
                assert(bound_by(nodes, pos, rec.at as int, x));
                let q = choose|q: int|
                    0 <= q < rec.at && #[trigger] occurs(x, term_of(nodes, pos[q].root));
                assert(occurs(x, term_of(nodes, pos[q].root)));
            }
        }
    }
    Some(e)
}

impl EJoin {
    // What holds between steps, whatever the facts read (every partial match stored = `joined`).
    pub open spec fn core_ok(&self, nodes: Seq<ENode>, pats: Seq<EPat>, rules: Seq<ERule>) -> bool {
        &&& facts_ok(nodes, self.facts@)
        &&& at_ok(self.facts@, self.at@)
        &&& self.n <= self.facts@.len()
        &&& index_ok(nodes, pats, self.facts@, self.n as int, &self.ix)
        &&& recs_ok(nodes, pats, rules, self.facts@, self.n as int, self.recs@, &self.rix)
        &&& self.may.ok(nodes, pats)
        &&& facts_in(nodes, self.facts@, self.may.poss@)
    }

    // Everything but the records + the index stands; those only grew.
    pub open spec fn grew(&self, old: &EJoin) -> bool {
        &&& self.facts@ == old.facts@
        &&& self.at@ == old.at@
        &&& old.ix.who@.is_prefix_of(self.ix.who@)
        &&& old.ix.ch.key@.is_prefix_of(self.ix.ch.key@)
        &&& old.recs@.is_prefix_of(self.recs@)
        &&& old.rix.key@.is_prefix_of(self.rix.key@)
        &&& self.may == old.may
    }

    // Stores the record + every match that extends it over the facts read; false = a bound reached.
    pub fn extend(
        &mut self,
        s: &ETerms,
        pats: &Vec<EPat>,
        rules: &Vec<ERule>,
        rec: ERec,
        out: &mut Vec<ERec>,
    ) -> (ok: bool)
        requires
            terms_ok(s),
            joins_ok(s.arena.nodes@, pats@, rules@),
            old(self).core_ok(s.arena.nodes@, pats@, rules@),
            rec_ok(s.arena.nodes@, rules@, old(self).facts@, old(self).n as int, rec),
            fulls_ok(s.arena.nodes@, rules@, old(self).facts@, old(self).n as int, old(out)@),
        ensures
            final(self).core_ok(s.arena.nodes@, pats@, rules@),
            final(self).grew(old(self)),
            final(self).n == old(self).n,
            final(self).ix == old(self).ix,
            old(out)@.is_prefix_of(final(out)@),
            fulls_ok(s.arena.nodes@, rules@, old(self).facts@, old(self).n as int, final(out)@),
            ok ==> extended(
                s.arena.nodes@,
                rules@[rec.rule as int].pos@,
                old(self).facts@,
                old(self).n as int,
                rec.rule as int,
                rec.at as int,
                rec.th@,
                final(self).recs@,
                final(out)@,
                old(self).may.poss@,
            ),
        decreases rules@[rec.rule as int].pos@.len() - rec.at,
    {
        let ghost nodes = s.arena.nodes@;
        let ghost (g, i0, th) = (rec.rule as int, rec.at as int, rec.th@);
        let ghost pos = rules@[g].pos@;
        let ghost k = pos.len() as int;
        let ghost (facts, n) = (self.facts@, self.n as int);
        let ghost poss = self.may.poss@;
        proof {
            prefix_refl(self.recs@);
            prefix_refl(self.rix.key@);
            prefix_refl(self.ix.who@);
            prefix_refl(self.ix.ch.key@);
            prefix_refl(out@);
        }
        if out.len() >= MAX_RECS {
            return false;
        }
        if rec.at == rules[rec.rule].pos.len() {
            let ghost out0 = out@;
            out.push(rec);
            proof {
                prefix_push(out0, rec);
                assert forall|i: int, m: Map<nat, Term>|
                    #![trigger found(self.recs@, out@, k, g, i, m, nodes, pos, poss)]
                    i0 <= i <= k && extends(m, th) && reads(
                        nodes,
                        pos,
                        facts,
                        n,
                        i0,
                        i,
                        m,
                    ) implies found(self.recs@, out@, k, g, i, m, nodes, pos, poss) by {
                    assert(out@[out0.len() as int].rule == g);
                }
            }
            return true;
        }
        if self.recs.len() >= MAX_RECS {
            return false;
        }
        let lit = &rules[rec.rule].pos[rec.at];
        proof {
            assert(pos_ok(nodes, pats@, rules@[g].nv, pos));
            assert(pats@[lit.pat as int] == pats@[pos[i0].pat as int]);
        }
        let ghost b = |x: nat| bound_by(nodes, pos, i0, x);
        if self.may.dead(s, Ghost(pats@), lit, Ghost(b), &rec.sub, Ghost(rec.th@)) {
            proof {
                assert forall|i: int, m: Map<nat, Term>|
                    #![trigger found(self.recs@, out@, k, g, i, m, nodes, pos, poss)]
                    i0 <= i <= k && extends(m, th) && reads(
                        nodes,
                        pos,
                        facts,
                        n,
                        i0,
                        i,
                        m,
                    ) implies found(self.recs@, out@, k, g, i, m, nodes, pos, poss) by {
                    let t = apply(term_of(nodes, pos[i0].root), m);
                    assert(!poss.contains(t));
                    if i > i0 {
                        assert(is_fact(nodes, facts, n, t));
                        let f = choose|f: int|
                            0 <= f < n && term_of(nodes, #[trigger] facts[f]) == t;
                        assert(poss.contains(term_of(nodes, facts[f])));
                    }
                }
            }
            return true;
        }
        let key = lit_key(s, pats, lit.pat, lit.root, &rec.sub);
        let r0 = self.recs.len();
        if !self.rix.push(key) {
            return false;
        }
        let ghost self0 = *old(self);
        self.recs.push(rec);
        proof {
            prefix_push(self0.recs@, rec);
            prefix_push(self0.rix.key@, key);
            assert(recs_ok(nodes, pats@, rules@, facts, n, self.recs@, &self.rix)) by {
                assert forall|r: int| 0 <= r < self.recs@.len() implies {
                    &&& rec_ok(nodes, rules@, facts, n, #[trigger] self.recs@[r])
                    &&& self.recs@[r].at < rules@[self.recs@[r].rule as int].pos@.len()
                    &&& self.rix.key@[r] == rec_key(nodes, pats@, rules@, self.recs@[r])
                } by {
                    if r < r0 {
                        assert(self.recs@[r] == self0.recs@[r]);
                        assert(self.rix.key@[r] == self0.rix.key@[r]);
                    }
                }
            }
        }
        let mut x = self.ix.ch.first(key);
        while x > 0
            invariant
                terms_ok(s),
                nodes == s.arena.nodes@,
                joins_ok(nodes, pats@, rules@),
                pos == rules@[g].pos@,
                k == pos.len(),
                0 <= g < rules@.len(),
                0 <= i0 < k,
                self.core_ok(nodes, pats@, rules@),
                self.grew(&self0),
                self.n == self0.n,
                self.ix == self0.ix,
                facts == self0.facts@,
                n == self0.n,
                self0 == *old(self),
                r0 < self.recs@.len(),
                self.recs@[r0 as int] == rec,
                g == rec.rule,
                i0 == rec.at,
                th == rec.th@,
                poss == self0.may.poss@,
                old(out)@.is_prefix_of(out@),
                fulls_ok(nodes, rules@, facts, n, out@),
                (x as int) <= self.ix.who@.len(),
                x > 0 ==> self.ix.ch.key@[x - 1] == key,
                forall|e: int|
                    x <= e < self.ix.who@.len() && #[trigger] self.ix.ch.key@[e] == key ==> served(
                        nodes,
                        pos,
                        facts,
                        n,
                        g,
                        i0 + 1,
                        th,
                        self.ix.who@[e],
                        self.recs@,
                        out@,
                        poss,
                    ),
            decreases x,
        {
            let e = (x - 1) as usize;
            let f = self.ix.who[e];
            let ghost (before, out1) = (*self, out@);
            let next = advance(s, Ghost(pats@), rules, &self.facts, Ghost(n), &self.recs[r0], f);
            if let Some(rec2) = next {
                let ghost th2 = rec2.th@;
                if !self.extend(s, pats, rules, rec2, out) {
                    proof {
                        grew_trans(&self0, &before, self);
                        prefix_trans(old(out)@, out1, out@);
                    }
                    return false;
                }
                proof {
                    grew_trans(&self0, &before, self);
                    prefix_trans(old(out)@, out1, out@);
                    assert(self.recs@[r0 as int] == before.recs@[r0 as int]);
                    assert(served(nodes, pos, facts, n, g, i0 + 1, th, f, self.recs@, out@, poss))
                        by {
                        assert forall|i: int, m: Map<nat, Term>|
                            #![trigger found(self.recs@, out@, k, g, i, m, nodes, pos, poss)]
                            i0 + 1 <= i <= k && extends(m, th) && apply(
                                term_of(nodes, pos[i0 + 1 - 1].root),
                                m,
                            ) == term_of(nodes, facts[f as int]) && reads(
                                nodes,
                                pos,
                                facts,
                                n,
                                i0 + 1,
                                i,
                                m,
                            ) implies found(self.recs@, out@, k, g, i, m, nodes, pos, poss) by {
                            assert(extends(m, th2));
                        }
                    }
                }
            } else {
                proof {
                    prefix_refl(self.recs@);
                    prefix_refl(out@);
                    assert(served(nodes, pos, facts, n, g, i0 + 1, th, f, self.recs@, out@, poss))
                        by {
                        assert forall|i: int, m: Map<nat, Term>|
                            #![trigger found(self.recs@, out@, k, g, i, m, nodes, pos, poss)]
                            i0 + 1 <= i <= k && extends(m, th) && apply(
                                term_of(nodes, pos[i0 + 1 - 1].root),
                                m,
                            ) == term_of(nodes, facts[f as int]) && reads(
                                nodes,
                                pos,
                                facts,
                                n,
                                i0 + 1,
                                i,
                                m,
                            ) implies found(self.recs@, out@, k, g, i, m, nodes, pos, poss) by {}
                    }
                }
            }
            let y = self.ix.ch.after(key, e);
            proof {
                assert forall|q: int|
                    y <= q < self.ix.who@.len() && #[trigger] self.ix.ch.key@[q]
                        == key implies served(
                    nodes,
                    pos,
                    facts,
                    n,
                    g,
                    i0 + 1,
                    th,
                    self.ix.who@[q],
                    self.recs@,
                    out@,
                    poss,
                ) by {
                    if q > e {
                        served_mono(
                            nodes,
                            pos,
                            facts,
                            n,
                            g,
                            i0 + 1,
                            th,
                            self.ix.who@[q],
                            (before.recs@, out1),
                            (self.recs@, out@),
                            poss,
                        );
                    }
                }
            }
            x = y;
        }
        proof {
            assert forall|i: int, m: Map<nat, Term>|
                #![trigger found(self.recs@, out@, k, g, i, m, nodes, pos, poss)]
                i0 <= i <= k && extends(m, th) && reads(
                    nodes,
                    pos,
                    facts,
                    n,
                    i0,
                    i,
                    m,
                ) implies found(self.recs@, out@, k, g, i, m, nodes, pos, poss) by {
                if i == i0 {
                    assert(self.recs@[r0 as int].at == i);
                } else {
                    let t = apply(term_of(nodes, pos[i0].root), m);
                    assert(is_fact(nodes, facts, n, t));
                    let f = choose|f: int| 0 <= f < n && term_of(nodes, #[trigger] facts[f]) == t;
                    entry_of(s, pats@, rules@, facts, n, &self.ix, rec, f, m);
                    let q = choose|q: int|
                        0 <= q < self.ix.who@.len() && #[trigger] self.ix.who@[q] == f
                            && self.ix.ch.key@[q] == key;
                    assert(served(
                        nodes,
                        pos,
                        facts,
                        n,
                        g,
                        i0 + 1,
                        th,
                        self.ix.who@[q],
                        self.recs@,
                        out@,
                        poss,
                    ));
                    assert(reads(nodes, pos, facts, n, i0 + 1, i, m)) by {
                        assert forall|j: int| i0 + 1 <= j < i implies is_fact(
                            nodes,
                            facts,
                            n,
                            apply(term_of(nodes, (#[trigger] pos[j]).root), m),
                        ) by {}
                    }
                }
            }
        }
        true
    }
}

pub proof fn grew_refl(a: &EJoin)
    ensures
        a.grew(a),
{
    prefix_refl(a.recs@);
    prefix_refl(a.rix.key@);
    prefix_refl(a.ix.who@);
    prefix_refl(a.ix.ch.key@);
}

// Nothing stored is lost.
pub proof fn grew_rec(a: &EJoin, b: &EJoin)
    requires
        b.grew(a),
    ensures
        b.recs@.len() >= a.recs@.len(),
        b.facts@ == a.facts@,
{
}

pub proof fn grew_trans(a: &EJoin, b: &EJoin, c: &EJoin)
    requires
        b.grew(a),
        c.grew(b),
    ensures
        c.grew(a),
{
    prefix_trans(a.ix.who@, b.ix.who@, c.ix.who@);
    prefix_trans(a.ix.ch.key@, b.ix.ch.key@, c.ix.ch.key@);
    prefix_trans(a.recs@, b.recs@, c.recs@);
    prefix_trans(a.rix.key@, b.rix.key@, c.rix.key@);
}

// A fact that the record's next literal reads under m sits in the index under the record's key.
proof fn entry_of(
    s: &ETerms,
    pats: Seq<EPat>,
    rules: Seq<ERule>,
    facts: Seq<usize>,
    n: int,
    ix: &EIndex,
    rec: ERec,
    f: int,
    m: Map<nat, Term>,
)
    requires
        terms_ok(s),
        joins_ok(s.arena.nodes@, pats, rules),
        facts_ok(s.arena.nodes@, facts),
        index_ok(s.arena.nodes@, pats, facts, n, ix),
        n <= facts.len(),
        rec_ok(s.arena.nodes@, rules, facts, n, rec),
        rec.at < rules[rec.rule as int].pos@.len(),
        0 <= f < n,
        extends(m, rec.th@),
        apply(term_of(s.arena.nodes@, rules[rec.rule as int].pos@[rec.at as int].root), m)
            == term_of(s.arena.nodes@, facts[f]),
    ensures
        indexed(ix, f, rec_key(s.arena.nodes@, pats, rules, rec)),
        applies(
            s.arena.nodes@,
            pats[rules[rec.rule as int].pos@[rec.at as int].pat as int],
            facts[f],
        ),
        pat_key(
            rules[rec.rule as int].pos@[rec.at as int].pat,
            fact_ids(
                s.arena.nodes@,
                pats[rules[rec.rule as int].pos@[rec.at as int].pat as int].mask@,
                facts[f],
            ),
        ) == rec_key(s.arena.nodes@, pats, rules, rec),
{
    let nodes = s.arena.nodes@;
    let pos = rules[rec.rule as int].pos@;
    assert(pos_ok(nodes, pats, rules[rec.rule as int].nv, pos));
    let l = pos[rec.at as int];
    let b = |x: nat| bound_by(nodes, pos, rec.at as int, x);
    assert(facts[f] < nodes.len());
    keys_meet(s, pats[l.pat as int], b, l.root, facts[f], rec.sub@, rec.th@, m);
}

pub open spec fn next_pat(rules: Seq<ERule>, r: ERec) -> usize {
    rules[r.rule as int].pos@[r.at as int].pat
}

// The full matches that read fact n.
pub open spec fn completes(
    nodes: Seq<ENode>,
    rules: Seq<ERule>,
    facts: Seq<usize>,
    n: int,
    out: Seq<ERec>,
) -> bool {
    forall|g: int, m: Map<nat, Term>|
        0 <= g < rules.len() && #[trigger] reads(
            nodes,
            rules[g].pos@,
            facts,
            n + 1,
            0,
            rules[g].pos@.len() as int,
            m,
        ) && !reads(nodes, rules[g].pos@, facts, n, 0, rules[g].pos@.len() as int, m) ==> has_rec(
            out,
            g,
            rules[g].pos@.len() as int,
            m,
        )
}

// One more fact read keeps what the records say.
pub proof fn rec_read(
    nodes: Seq<ENode>,
    rules: Seq<ERule>,
    a: Seq<usize>,
    b: Seq<usize>,
    n: int,
    n1: int,
    r: ERec,
)
    requires
        rec_ok(nodes, rules, a, n, r),
        a.is_prefix_of(b),
        n <= n1,
        n <= a.len(),
    ensures
        rec_ok(nodes, rules, b, n1, r),
{
    assert forall|j: int| 0 <= j < r.at implies {
        &&& (#[trigger] r.from@[j]) < n1
        &&& apply(term_of(nodes, rules[r.rule as int].pos@[j].root), r.th@) == term_of(
            nodes,
            b[r.from@[j] as int],
        )
    } by {
        assert(r.from@[j] < n);
        assert(b[r.from@[j] as int] == a[r.from@[j] as int]);
    }
}

// The first position of a match that reads fact n alone.
proof fn first_new(
    nodes: Seq<ENode>,
    pos: Seq<ELit>,
    facts: Seq<usize>,
    n: int,
    i: int,
    m: Map<nat, Term>,
) -> (j: int)
    requires
        0 <= i <= pos.len(),
        reads(nodes, pos, facts, n + 1, 0, i, m),
        !reads(nodes, pos, facts, n, 0, i, m),
    ensures
        0 <= j < i,
        reads(nodes, pos, facts, n, 0, j, m),
        apply(term_of(nodes, pos[j].root), m) == term_of(nodes, facts[n]),
        reads(nodes, pos, facts, n + 1, j + 1, i, m),
    decreases i,
{
    if i > 0 && !reads(nodes, pos, facts, n, 0, i - 1, m) {
        assert(reads(nodes, pos, facts, n + 1, 0, i - 1, m));
        let j = first_new(nodes, pos, facts, n, i - 1, m);
        j
    } else {
        let bad = choose|q: int|
            0 <= q < i && !is_fact(
                nodes,
                facts,
                n,
                apply(term_of(nodes, (#[trigger] pos[q]).root), m),
            );
        assert(bad == i - 1) by {
            if bad < i - 1 {
                assert(is_fact(nodes, facts, n, apply(term_of(nodes, pos[bad].root), m)));
            }
        }
        let t = apply(term_of(nodes, pos[i - 1].root), m);
        assert(is_fact(nodes, facts, n + 1, t));
        let f = choose|f: int| 0 <= f < n + 1 && term_of(nodes, #[trigger] facts[f]) == t;
        assert(f == n);
        i - 1
    }
}

// What the reading of fact n still owes: every stored match below r0 whose next literal reads it.
pub open spec fn owes_none(
    nodes: Seq<ENode>,
    pats: Seq<EPat>,
    rules: Seq<ERule>,
    facts: Seq<usize>,
    n: int,
    key: Seq<u64>,
    r: int,
    recs: Seq<ERec>,
    out: Seq<ERec>,
    poss: ISet<Term>,
) -> bool {
    let p = next_pat(rules, recs[r]);
    applies(nodes, pats[p as int], facts[n]) && key[r] == pat_key(
        p,
        fact_ids(nodes, pats[p as int].mask@, facts[n]),
    ) ==> served(
        nodes,
        rules[recs[r].rule as int].pos@,
        facts,
        n + 1,
        recs[r].rule as int,
        recs[r].at + 1,
        recs[r].th@,
        n as usize,
        recs,
        out,
        poss,
    )
}

// Every match stored before r0 whose next literal has a pattern below p, or p itself from entry x
// on, has met fact n.
pub open spec fn paid(
    nodes: Seq<ENode>,
    pats: Seq<EPat>,
    rules: Seq<ERule>,
    facts: Seq<usize>,
    n: int,
    r0: int,
    p: int,
    x: int,
    at: (Seq<u64>, Seq<ERec>, Seq<ERec>),
    poss: ISet<Term>,
) -> bool {
    forall|r: int|
        0 <= r < r0 && (#[trigger] next_pat(rules, at.1[r]) < p || (next_pat(rules, at.1[r]) == p
            && x <= r)) ==> owes_none(nodes, pats, rules, facts, n, at.0, r, at.1, at.2, poss)
}

// Entry r served + every entry from y to r under another key ⇒ paid from y on.
proof fn paid_step(
    nodes: Seq<ENode>,
    pats: Seq<EPat>,
    rules: Seq<ERule>,
    facts: Seq<usize>,
    n: int,
    r0: int,
    p: usize,
    y: int,
    r: int,
    a: (Seq<u64>, Seq<ERec>, Seq<ERec>),
    b: (Seq<u64>, Seq<ERec>, Seq<ERec>),
    poss: ISet<Term>,
)
    requires
        paid(nodes, pats, rules, facts, n, r0, p as int, r + 1, a, poss),
        0 <= y <= r < a.1.len(),
        r0 <= a.1.len(),
        a.0.len() == a.1.len(),
        a.0.is_prefix_of(b.0),
        a.1.is_prefix_of(b.1),
        a.2.is_prefix_of(b.2),
        r < r0 && next_pat(rules, a.1[r]) == p ==> owes_none(
            nodes,
            pats,
            rules,
            facts,
            n,
            b.0,
            r,
            b.1,
            b.2,
            poss,
        ),
        forall|q: int|
            y <= q < r ==> #[trigger] b.0[q] != pat_key(
                p,
                fact_ids(nodes, pats[p as int].mask@, facts[n]),
            ),
    ensures
        paid(nodes, pats, rules, facts, n, r0, p as int, y, b, poss),
{
    assert forall|q: int|
        0 <= q < r0 && (#[trigger] next_pat(rules, b.1[q]) < p || (next_pat(rules, b.1[q]) == p && y
            <= q)) implies owes_none(nodes, pats, rules, facts, n, b.0, q, b.1, b.2, poss) by {
        assert(a.1[q] == b.1[q]);
        assert(a.0[q] == b.0[q]);
        if q == r && next_pat(rules, b.1[q]) == p {
        } else if next_pat(rules, b.1[q]) < p || q > r {
            assert(next_pat(rules, a.1[q]) <= p);
            assert(owes_none(nodes, pats, rules, facts, n, a.0, q, a.1, a.2, poss));
            owes_mono(nodes, pats, rules, facts, n, q, a, b, poss);
        } else {
            assert(b.0[q] != pat_key(p, fact_ids(nodes, pats[p as int].mask@, facts[n])));
        }
    }
}

impl EJoin {
    // Serves entry x - 1 of the chain under fact n's key + names the next one; None = a bound.
    fn serve(
        &mut self,
        s: &ETerms,
        pats: &Vec<EPat>,
        rules: &Vec<ERule>,
        p: usize,
        key: u64,
        x: u32,
        r0: usize,
        out: &mut Vec<ERec>,
    ) -> (y: Option<u32>)
        requires
            terms_ok(s),
            joins_ok(s.arena.nodes@, pats@, rules@),
            old(self).core_ok(s.arena.nodes@, pats@, rules@),
            old(self).n > 0,
            r0 <= old(self).recs@.len(),
            0 < x <= old(self).recs@.len(),
            p < pats@.len(),
            applies(s.arena.nodes@, pats@[p as int], old(self).facts@[old(self).n - 1]),
            key == pat_key(
                p,
                fact_ids(s.arena.nodes@, pats@[p as int].mask@, old(self).facts@[old(self).n - 1]),
            ),
            old(self).rix.key@[x - 1] == key,
            fulls_ok(s.arena.nodes@, rules@, old(self).facts@, old(self).n as int, old(out)@),
            paid(
                s.arena.nodes@,
                pats@,
                rules@,
                old(self).facts@,
                old(self).n - 1,
                r0 as int,
                p as int,
                x as int,
                (old(self).rix.key@, old(self).recs@, old(out)@),
                old(self).may.poss@,
            ),
        ensures
            final(self).core_ok(s.arena.nodes@, pats@, rules@),
            final(self).grew(old(self)),
            final(self).n == old(self).n,
            fulls_ok(s.arena.nodes@, rules@, old(self).facts@, old(self).n as int, final(out)@),
            y matches Some(z) ==> {
                &&& z < x
                &&& z > 0 ==> final(self).rix.key@[z - 1] == key
                &&& paid(
                    s.arena.nodes@,
                    pats@,
                    rules@,
                    old(self).facts@,
                    old(self).n - 1,
                    r0 as int,
                    p as int,
                    z as int,
                    (final(self).rix.key@, final(self).recs@, final(out)@),
                    old(self).may.poss@,
                )
            },
    {
        let r = (x - 1) as usize;
        let ghost a = (self.rix.key@, self.recs@, out@);
        proof {
            prefix_refl(self.recs@);
            prefix_refl(self.rix.key@);
            prefix_refl(self.ix.who@);
            prefix_refl(self.ix.ch.key@);
            prefix_refl(out@);
        }
        if r < r0 && self.next_is(rules, r, p, s, pats) {
            if !self.resume(s, pats, rules, r, out) {
                return None;
            }
        }
        assert(self.rix.key@[r as int] == a.0[r as int]);
        let y = self.rix.after(key, r);
        proof {
            paid_step(
                s.arena.nodes@,
                pats@,
                rules@,
                self.facts@,
                self.n - 1,
                r0 as int,
                p,
                y as int,
                r as int,
                a,
                (self.rix.key@, self.recs@, out@),
                old(self).may.poss@,
            );
        }
        Some(y)
    }

    // 1 + the newest stored match under key, 0 = none.
    fn first_rec(
        &self,
        key: u64,
        Ghost(nodes): Ghost<Seq<ENode>>,
        Ghost(pats): Ghost<Seq<EPat>>,
        Ghost(rules): Ghost<Seq<ERule>>,
    ) -> (x: u32)
        requires
            self.core_ok(nodes, pats, rules),
        ensures
            x <= self.recs@.len(),
            x > 0 ==> self.rix.key@[x - 1] == key,
            forall|r: int| x <= r < self.recs@.len() ==> #[trigger] self.rix.key@[r] != key,
    {
        self.rix.first(key)
    }

    // The newest fact read.
    fn newest(
        &self,
        Ghost(nodes): Ghost<Seq<ENode>>,
        Ghost(pats): Ghost<Seq<EPat>>,
        Ghost(rules): Ghost<Seq<ERule>>,
    ) -> (f: usize)
        requires
            self.core_ok(nodes, pats, rules),
            self.n > 0,
        ensures
            f == self.facts@[self.n - 1],
            f < nodes.len(),
            self.n <= self.facts@.len(),
    {
        self.facts[self.n - 1]
    }

    // Serves the chain from entry x - 1 down; false = a bound.
    fn chain(
        &mut self,
        s: &ETerms,
        pats: &Vec<EPat>,
        rules: &Vec<ERule>,
        p: usize,
        key: u64,
        x: u32,
        r0: usize,
        out: &mut Vec<ERec>,
    ) -> (ok: bool)
        requires
            terms_ok(s),
            joins_ok(s.arena.nodes@, pats@, rules@),
            old(self).core_ok(s.arena.nodes@, pats@, rules@),
            old(self).n > 0,
            r0 <= old(self).recs@.len(),
            x <= old(self).recs@.len(),
            p < pats@.len(),
            applies(s.arena.nodes@, pats@[p as int], old(self).facts@[old(self).n - 1]),
            key == pat_key(
                p,
                fact_ids(s.arena.nodes@, pats@[p as int].mask@, old(self).facts@[old(self).n - 1]),
            ),
            x > 0 ==> old(self).rix.key@[x - 1] == key,
            fulls_ok(s.arena.nodes@, rules@, old(self).facts@, old(self).n as int, old(out)@),
            paid(
                s.arena.nodes@,
                pats@,
                rules@,
                old(self).facts@,
                old(self).n - 1,
                r0 as int,
                p as int,
                x as int,
                (old(self).rix.key@, old(self).recs@, old(out)@),
                old(self).may.poss@,
            ),
        ensures
            final(self).core_ok(s.arena.nodes@, pats@, rules@),
            final(self).grew(old(self)),
            final(self).n == old(self).n,
            fulls_ok(s.arena.nodes@, rules@, old(self).facts@, old(self).n as int, final(out)@),
            ok ==> paid(
                s.arena.nodes@,
                pats@,
                rules@,
                old(self).facts@,
                old(self).n - 1,
                r0 as int,
                p as int,
                0,
                (final(self).rix.key@, final(self).recs@, final(out)@),
                old(self).may.poss@,
            ),
    {
        hide(EJoin::core_ok);
        hide(joins_ok);
        hide(fulls_ok);
        hide(paid);
        let ghost j0 = *self;
        proof {
            grew_refl(self);
        }
        let mut x = x;
        while x > 0
            invariant
                terms_ok(s),
                joins_ok(s.arena.nodes@, pats@, rules@),
                self.core_ok(s.arena.nodes@, pats@, rules@),
                j0 == *old(self),
                self.grew(&j0),
                self.n == j0.n,
                j0.n > 0,
                r0 <= j0.recs@.len(),
                x <= self.recs@.len(),
                p < pats@.len(),
                applies(s.arena.nodes@, pats@[p as int], j0.facts@[j0.n - 1]),
                key == pat_key(
                    p,
                    fact_ids(s.arena.nodes@, pats@[p as int].mask@, j0.facts@[j0.n - 1]),
                ),
                x > 0 ==> self.rix.key@[x - 1] == key,
                fulls_ok(s.arena.nodes@, rules@, j0.facts@, j0.n as int, out@),
                paid(
                    s.arena.nodes@,
                    pats@,
                    rules@,
                    j0.facts@,
                    j0.n - 1,
                    r0 as int,
                    p as int,
                    x as int,
                    (self.rix.key@, self.recs@, out@),
                    j0.may.poss@,
                ),
            decreases x,
        {
            let ghost j1 = *self;
            proof {
                grew_rec(&j0, &j1);
            }
            let next = self.serve(s, pats, rules, p, key, x, r0, out);
            proof {
                grew_trans(&j0, &j1, self);
                grew_rec(&j1, self);
            }
            match next {
                Some(y) => {
                    x = y;
                },
                None => {
                    return false;
                },
            }
        }
        true
    }

    // Serves every stored match whose next literal has pattern p.
    fn sweep_pat(
        &mut self,
        s: &ETerms,
        pats: &Vec<EPat>,
        rules: &Vec<ERule>,
        p: usize,
        r0: usize,
        out: &mut Vec<ERec>,
    ) -> (ok: bool)
        requires
            terms_ok(s),
            joins_ok(s.arena.nodes@, pats@, rules@),
            old(self).core_ok(s.arena.nodes@, pats@, rules@),
            old(self).n > 0,
            r0 <= old(self).recs@.len(),
            p < pats@.len(),
            fulls_ok(s.arena.nodes@, rules@, old(self).facts@, old(self).n as int, old(out)@),
            paid(
                s.arena.nodes@,
                pats@,
                rules@,
                old(self).facts@,
                old(self).n - 1,
                r0 as int,
                p as int,
                r0 as int,
                (old(self).rix.key@, old(self).recs@, old(out)@),
                old(self).may.poss@,
            ),
        ensures
            final(self).core_ok(s.arena.nodes@, pats@, rules@),
            final(self).grew(old(self)),
            final(self).n == old(self).n,
            fulls_ok(s.arena.nodes@, rules@, old(self).facts@, old(self).n as int, final(out)@),
            ok ==> paid(
                s.arena.nodes@,
                pats@,
                rules@,
                old(self).facts@,
                old(self).n - 1,
                r0 as int,
                p + 1,
                r0 as int,
                (final(self).rix.key@, final(self).recs@, final(out)@),
                old(self).may.poss@,
            ),
    {
        hide(EJoin::core_ok);
        hide(fulls_ok);
        let ghost nodes = s.arena.nodes@;
        let f = self.newest(Ghost(nodes), Ghost(pats@), Ghost(rules@));
        if !applies_exec(s, &pats[p], f) {
            proof {
                grew_refl(self);
            }
            return true;
        }
        let key = fact_key(s, pats, p, f);
        let x = self.first_rec(key, Ghost(nodes), Ghost(pats@), Ghost(rules@));
        let ghost at = (self.rix.key@, self.recs@, out@);
        proof {
            assert forall|r: int|
                0 <= r < r0 && (#[trigger] next_pat(rules@, at.1[r]) < p || (next_pat(
                    rules@,
                    at.1[r],
                ) == p && x <= r)) implies owes_none(
                nodes,
                pats@,
                rules@,
                self.facts@,
                self.n - 1,
                at.0,
                r,
                at.1,
                at.2,
                old(self).may.poss@,
            ) by {
                if next_pat(rules@, at.1[r]) == p {
                    assert(at.0[r] != key);
                }
            }
        }
        self.chain(s, pats, rules, p, key, x, r0, out)
    }

    // Serves every stored match the newest fact advances; false = a bound.
    fn sweep(
        &mut self,
        s: &ETerms,
        pats: &Vec<EPat>,
        rules: &Vec<ERule>,
        r0: usize,
        out: &mut Vec<ERec>,
    ) -> (ok: bool)
        requires
            terms_ok(s),
            joins_ok(s.arena.nodes@, pats@, rules@),
            old(self).core_ok(s.arena.nodes@, pats@, rules@),
            old(self).n > 0,
            r0 <= old(self).recs@.len(),
            fulls_ok(s.arena.nodes@, rules@, old(self).facts@, old(self).n as int, old(out)@),
            paid(
                s.arena.nodes@,
                pats@,
                rules@,
                old(self).facts@,
                old(self).n - 1,
                r0 as int,
                0,
                r0 as int,
                (old(self).rix.key@, old(self).recs@, old(out)@),
                old(self).may.poss@,
            ),
        ensures
            final(self).core_ok(s.arena.nodes@, pats@, rules@),
            final(self).grew(old(self)),
            final(self).n == old(self).n,
            fulls_ok(s.arena.nodes@, rules@, old(self).facts@, old(self).n as int, final(out)@),
            ok ==> paid(
                s.arena.nodes@,
                pats@,
                rules@,
                old(self).facts@,
                old(self).n - 1,
                r0 as int,
                pats@.len() as int,
                r0 as int,
                (final(self).rix.key@, final(self).recs@, final(out)@),
                old(self).may.poss@,
            ),
    {
        hide(EJoin::core_ok);
        hide(joins_ok);
        hide(fulls_ok);
        hide(paid);
        let ghost j0 = *self;
        proof {
            grew_refl(self);
        }
        let mut p = 0usize;
        while p < pats.len()
            invariant
                terms_ok(s),
                joins_ok(s.arena.nodes@, pats@, rules@),
                self.core_ok(s.arena.nodes@, pats@, rules@),
                j0 == *old(self),
                self.grew(&j0),
                self.n == j0.n,
                j0.n > 0,
                r0 <= j0.recs@.len(),
                p <= pats@.len(),
                fulls_ok(s.arena.nodes@, rules@, j0.facts@, j0.n as int, out@),
                paid(
                    s.arena.nodes@,
                    pats@,
                    rules@,
                    j0.facts@,
                    j0.n - 1,
                    r0 as int,
                    p as int,
                    r0 as int,
                    (self.rix.key@, self.recs@, out@),
                    j0.may.poss@,
                ),
            decreases pats@.len() - p,
        {
            let ghost j1 = *self;
            proof {
                grew_rec(&j0, &j1);
            }
            let ok = self.sweep_pat(s, pats, rules, p, r0, out);
            proof {
                grew_trans(&j0, &j1, self);
            }
            if !ok {
                return false;
            }
            p += 1;
        }
        true
    }

    pub fn new(may: EMay) -> (j: EJoin)
        ensures
            j.facts@.len() == 0,
            j.recs@.len() == 0,
            j.n == 0,
            j.may == may,
            forall|nodes: Seq<ENode>, pats: Seq<EPat>, rules: Seq<ERule>|
                may.ok(nodes, pats) ==> #[trigger] j.core_ok(nodes, pats, rules),
    {
        EJoin {
            facts: Vec::new(),
            at: Vec::new(),
            n: 0,
            ix: EIndex { ch: Chains::new(), who: Vec::new() },
            recs: Vec::new(),
            rix: Chains::new(),
            may,
        }
    }

    // 1 + the entry of the fact at this node, 0 when it is none.
    pub fn entry(&self, node: usize) -> (r: usize)
        requires
            at_ok(self.facts@, self.at@),
        ensures
            r <= self.facts@.len(),
            r > 0 ==> self.facts@[r - 1] == node,
            r == 0 ==> forall|f: int|
                0 <= f < self.facts@.len() ==> #[trigger] self.facts@[f] != node,
    {
        if node < self.at.len() {
            self.at[node]
        } else {
            0
        }
    }

    // The node as a fact, appended when it is none yet.
    pub fn add(&mut self, s: &ETerms, pats: &Vec<EPat>, rules: &Vec<ERule>, node: usize)
        requires
            terms_ok(s),
            node < s.arena.nodes@.len(),
            ground(term_of(s.arena.nodes@, node)),
            old(self).may.poss@.contains(term_of(s.arena.nodes@, node)),
            old(self).core_ok(s.arena.nodes@, pats@, rules@),
        ensures
            final(self).core_ok(s.arena.nodes@, pats@, rules@),
            final(self).n == old(self).n,
            final(self).ix == old(self).ix,
            final(self).recs == old(self).recs,
            final(self).rix == old(self).rix,
            final(self).may == old(self).may,
            old(self).facts@.is_prefix_of(final(self).facts@),
            final(self).facts@.contains(node),
            final(self).facts@.len() <= old(self).facts@.len() + 1,
            forall|f: int|
                old(self).facts@.len() <= f < final(self).facts@.len() ==> final(self).facts@[f]
                    == node,
    {
        proof {
            prefix_refl(self.facts@);
        }
        if self.entry(node) > 0 {
            return;
        }
        let ghost j0 = *self;
        let ghost nodes = s.arena.nodes@;
        while self.at.len() <= node
            invariant
                node < s.arena.nodes@.len(),
                self.facts@ == j0.facts@,
                self.n == j0.n,
                self.ix == j0.ix,
                self.recs == j0.recs,
                self.rix == j0.rix,
                self.may == j0.may,
                at_ok(self.facts@, self.at@),
            decreases node + 1 - self.at@.len(),
        {
            self.at.push(0);
        }
        self.facts.push(node);
        let e = self.facts.len();
        self.at.set(node, e);
        proof {
            let (a, b) = (j0.facts@, self.facts@);
            prefix_push(a, node);
            assert(b[a.len() as int] == node);
            assert(at_ok(b, self.at@));
            assert(facts_ok(nodes, b));
            index_push(nodes, pats@, a, b, self.n as int, &self.ix);
            assert forall|f: int| 0 <= f < b.len() implies self.may.poss@.contains(
                term_of(nodes, #[trigger] b[f]),
            ) by {
                if f < a.len() {
                    assert(b[f] == a[f]);
                }
            }
            assert forall|r: int| 0 <= r < self.recs@.len() implies rec_ok(
                nodes,
                rules@,
                b,
                self.n as int,
                #[trigger] self.recs@[r],
            ) by {
                rec_read(nodes, rules@, a, b, self.n as int, self.n as int, self.recs@[r]);
            }
        }
    }

    fn next_is(&self, rules: &Vec<ERule>, r: usize, p: usize, s: &ETerms, pats: &Vec<EPat>) -> (b:
        bool)
        requires
            self.core_ok(s.arena.nodes@, pats@, rules@),
            r < self.recs@.len(),
        ensures
            b == (next_pat(rules@, self.recs@[r as int]) == p),
    {
        assert(rec_ok(s.arena.nodes@, rules@, self.facts@, self.n as int, self.recs@[r as int]));
        rules[self.recs[r].rule].pos[self.recs[r].at].pat == p
    }

    // Extends stored match r past the newest fact read; false = a bound reached.
    fn resume(
        &mut self,
        s: &ETerms,
        pats: &Vec<EPat>,
        rules: &Vec<ERule>,
        r: usize,
        out: &mut Vec<ERec>,
    ) -> (ok: bool)
        requires
            terms_ok(s),
            joins_ok(s.arena.nodes@, pats@, rules@),
            old(self).core_ok(s.arena.nodes@, pats@, rules@),
            old(self).n > 0,
            r < old(self).recs@.len(),
            fulls_ok(s.arena.nodes@, rules@, old(self).facts@, old(self).n as int, old(out)@),
        ensures
            final(self).core_ok(s.arena.nodes@, pats@, rules@),
            final(self).grew(old(self)),
            final(self).n == old(self).n,
            final(self).ix == old(self).ix,
            old(out)@.is_prefix_of(final(out)@),
            fulls_ok(s.arena.nodes@, rules@, old(self).facts@, old(self).n as int, final(out)@),
            ok ==> served(
                s.arena.nodes@,
                rules@[old(self).recs@[r as int].rule as int].pos@,
                old(self).facts@,
                old(self).n as int,
                old(self).recs@[r as int].rule as int,
                old(self).recs@[r as int].at + 1,
                old(self).recs@[r as int].th@,
                (old(self).n - 1) as usize,
                final(self).recs@,
                final(out)@,
                old(self).may.poss@,
            ),
    {
        let ghost poss = self.may.poss@;
        let ghost nodes = s.arena.nodes@;
        let ghost rec = self.recs@[r as int];
        let ghost (facts, n) = (self.facts@, self.n as int);
        proof {
            prefix_refl(self.recs@);
            prefix_refl(self.rix.key@);
            prefix_refl(self.ix.who@);
            prefix_refl(self.ix.ch.key@);
            prefix_refl(out@);
            assert(rec_ok(nodes, rules@, facts, n, rec));
        }
        let next = advance(
            s,
            Ghost(pats@),
            rules,
            &self.facts,
            Ghost(n),
            &self.recs[r],
            self.n - 1,
        );
        match next {
            Some(rec2) => {
                let ghost th2 = rec2.th@;
                if !self.extend(s, pats, rules, rec2, out) {
                    return false;
                }
                proof {
                    advanced(nodes, rules@, facts, n - 1, rec, th2, self.recs@, out@, poss);
                }
                true
            },
            None => {
                proof {
                    let pos = rules@[rec.rule as int].pos@;
                    let k = pos.len() as int;
                    assert forall|i: int, m: Map<nat, Term>|
                        #![trigger found(self.recs@, out@, k, rec.rule as int, i, m, nodes, pos, poss)]
                        rec.at + 1 <= i <= k && extends(m, rec.th@) && apply(
                            term_of(nodes, pos[rec.at + 1 - 1].root),
                            m,
                        ) == term_of(nodes, facts[n - 1]) && reads(
                            nodes,
                            pos,
                            facts,
                            n,
                            rec.at + 1,
                            i,
                            m,
                        ) implies found(
                        self.recs@,
                        out@,
                        k,
                        rec.rule as int,
                        i,
                        m,
                        nodes,
                        pos,
                        poss,
                    ) by {}
                }
                true
            },
        }
    }

    // Reads the next fact: indexes it, then extends every stored match it advances. Some = the full
    // matches that read it; None = a bound reached.
    pub fn step(&mut self, s: &ETerms, pats: &Vec<EPat>, rules: &Vec<ERule>) -> (r: Option<
        Vec<ERec>,
    >)
        requires
            terms_ok(s),
            joins_ok(s.arena.nodes@, pats@, rules@),
            old(self).core_ok(s.arena.nodes@, pats@, rules@),
            old(self).n < old(self).facts@.len(),
        ensures
            final(self).grew(old(self)),
            final(self).ix.ch.ok(),
            final(self).ix.ch.key@.len() == final(self).ix.who@.len(),
            final(self).rix.ok(),
            final(self).rix.key@.len() == final(self).recs@.len(),
            r matches Some(out) ==> {
                &&& final(self).core_ok(s.arena.nodes@, pats@, rules@)
                &&& final(self).n == old(self).n + 1
                &&& fulls_ok(s.arena.nodes@, rules@, final(self).facts@, final(self).n as int, out@)
                &&& joined(
                    s.arena.nodes@,
                    rules@,
                    old(self).facts@,
                    old(self).n as int,
                    old(self).recs@,
                    old(self).may.poss@,
                ) ==> {
                    &&& joined(
                        s.arena.nodes@,
                        rules@,
                        final(self).facts@,
                        final(self).n as int,
                        final(self).recs@,
                        old(self).may.poss@,
                    )
                    &&& completes(
                        s.arena.nodes@,
                        rules@,
                        final(self).facts@,
                        old(self).n as int,
                        out@,
                    )
                }
            },
    {
        let ghost j0 = *self;
        proof {
            prefix_refl(self.recs@);
            prefix_refl(self.rix.key@);
            prefix_refl(self.ix.who@);
            prefix_refl(self.ix.ch.key@);
        }
        if !self.index_next(s, pats, Ghost(rules@)) {
            return None;
        }
        let n = self.n;
        assert(n < self.facts.len());
        self.n = n + 1;
        let f = self.facts[n];
        let ghost nodes = s.arena.nodes@;
        let ghost facts = self.facts@;
        let mut out: Vec<ERec> = Vec::new();
        proof {
            prefix_refl(facts);
            assert forall|r: int| 0 <= r < self.recs@.len() implies rec_ok(
                nodes,
                rules@,
                facts,
                n + 1,
                #[trigger] self.recs@[r],
            ) by {
                rec_read(nodes, rules@, facts, facts, n as int, n + 1, self.recs@[r]);
            }
            assert(self.core_ok(nodes, pats@, rules@));
        }
        let ghost j1 = *self;
        let r0 = self.recs.len();
        assert(paid(
            nodes,
            pats@,
            rules@,
            facts,
            n as int,
            r0 as int,
            0,
            r0 as int,
            (self.rix.key@, self.recs@, out@),
            self.may.poss@,
        ));
        if !self.sweep(s, pats, rules, r0, &mut out) {
            proof {
                grew_trans(&j0, &j1, self);
            }
            return None;
        }
        proof {
            grew_trans(&j0, &j1, self);
            if joined(nodes, rules@, facts, n as int, j0.recs@, j0.may.poss@) {
                step_done(s, pats@, rules@, &j0, self, n as int, out@);
            }
        }
        Some(out)
    }

    // The index entries of fact n, one per pattern of its functor; false = the index is full.
    fn index_next(&mut self, s: &ETerms, pats: &Vec<EPat>, Ghost(rules): Ghost<Seq<ERule>>) -> (ok:
        bool)
        requires
            terms_ok(s),
            pats_ok(pats@),
            old(self).core_ok(s.arena.nodes@, pats@, rules),
            old(self).n < old(self).facts@.len(),
        ensures
            final(self).grew(old(self)),
            final(self).n == old(self).n,
            final(self).recs == old(self).recs,
            final(self).rix == old(self).rix,
            final(self).ix.ch.ok(),
            final(self).ix.ch.key@.len() == final(self).ix.who@.len(),
            ok ==> index_ok(
                s.arena.nodes@,
                pats@,
                final(self).facts@,
                final(self).n + 1,
                &final(self).ix,
            ),
    {
        let ghost j0 = *self;
        let n = self.n;
        let f = self.facts[n];
        proof {
            prefix_refl(self.recs@);
            prefix_refl(self.rix.key@);
            prefix_refl(self.facts@);
        }
        if !enter_all(&mut self.ix, s, pats, f, n) {
            return false;
        }
        proof {
            index_step(s.arena.nodes@, pats@, self.facts@, n as int, &j0.ix, &self.ix);
        }
        true
    }

    // Takes back every fact, index entry + record past the mark.
    pub fn cut(&mut self, facts: usize, ix: usize, recs: usize, n: usize)
        requires
            at_ok(old(self).facts@, old(self).at@),
            facts_distinct(old(self).facts@),
            facts <= old(self).facts@.len(),
            old(self).ix.ch.ok(),
            old(self).ix.who@.len() == old(self).ix.ch.key@.len(),
            ix <= old(self).ix.who@.len(),
            old(self).rix.ok(),
            old(self).rix.key@.len() == old(self).recs@.len(),
            recs <= old(self).recs@.len(),
        ensures
            final(self).facts@ == old(self).facts@.take(facts as int),
            at_ok(final(self).facts@, final(self).at@),
            final(self).ix.ch.ok(),
            final(self).ix.who@ == old(self).ix.who@.take(ix as int),
            final(self).ix.ch.key@ == old(self).ix.ch.key@.take(ix as int),
            final(self).recs@ == old(self).recs@.take(recs as int),
            final(self).rix.ok(),
            final(self).rix.key@ == old(self).rix.key@.take(recs as int),
            final(self).n == n,
            final(self).may == old(self).may,
    {
        let ghost j0 = *self;
        while self.facts.len() > facts
            invariant
                facts <= self.facts@.len() <= j0.facts@.len(),
                self.facts@ == j0.facts@.take(self.facts@.len() as int),
                facts_distinct(j0.facts@),
                at_ok(self.facts@, self.at@),
                self.ix == j0.ix,
                self.recs == j0.recs,
                self.rix == j0.rix,
                self.may == j0.may,
            decreases self.facts@.len(),
        {
            let ghost before = *self;
            let e = self.facts.len() - 1;
            let node = self.facts[e];
            self.at.set(node, 0);
            self.facts.pop();
            proof {
                assert(self.facts@ =~= j0.facts@.take(e as int));
                let (a, b) = (before.facts@, self.facts@);
                assert forall|i: int|
                    0 <= i < self.at@.len() && #[trigger] self.at@[i] > 0 implies self.at@[i]
                    <= b.len() && b[self.at@[i] - 1] == i by {
                    assert(before.at@[i] == self.at@[i]);
                    assert(a[before.at@[i] - 1] == i);
                }
                assert forall|f: int| 0 <= f < b.len() implies (#[trigger] b[f]) < self.at@.len()
                    && self.at@[b[f] as int] == f + 1 by {
                    assert(a[f] == b[f]);
                    assert(j0.facts@[f] == a[f] && j0.facts@[e as int] == a[e as int]);
                    assert(a[f] != a[e as int]);
                }
            }
        }
        proof {
            assert(j0.facts@.take(facts as int) =~= self.facts@);
        }
        self.ix.ch.cut(ix);
        self.ix.who.truncate(ix);
        self.rix.cut(recs);
        self.recs.truncate(recs);
        self.n = n;
        proof {
            assert(self.ix.who@ =~= j0.ix.who@.take(ix as int));
            assert(self.recs@ =~= j0.recs@.take(recs as int));
        }
    }
}

// The entries of fact n (node f) in the index, one per pattern of its functor.
fn enter_all(ix: &mut EIndex, s: &ETerms, pats: &Vec<EPat>, f: usize, n: usize) -> (ok: bool)
    requires
        terms_ok(s),
        pats_ok(pats@),
        f < s.arena.nodes@.len(),
        old(ix).ch.ok(),
        old(ix).who@.len() == old(ix).ch.key@.len(),
        forall|e: int| 0 <= e < old(ix).who@.len() ==> #[trigger] old(ix).who@[e] < n + 1,
    ensures
        final(ix).ch.ok(),
        final(ix).who@.len() == final(ix).ch.key@.len(),
        old(ix).who@.is_prefix_of(final(ix).who@),
        old(ix).ch.key@.is_prefix_of(final(ix).ch.key@),
        forall|e: int| 0 <= e < final(ix).who@.len() ==> #[trigger] final(ix).who@[e] < n + 1,
        ok ==> entered(s.arena.nodes@, pats@, f, n as int, pats@.len() as int, final(ix)),
{
    let ghost ix0 = *ix;
    let ghost nodes = s.arena.nodes@;
    proof {
        prefix_refl(ix.who@);
        prefix_refl(ix.ch.key@);
    }
    let mut p = 0usize;
    while p < pats.len()
        invariant
            terms_ok(s),
            nodes == s.arena.nodes@,
            pats_ok(pats@),
            f < nodes.len(),
            ix.ch.ok(),
            ix.who@.len() == ix.ch.key@.len(),
            ix0 == *old(ix),
            ix0.who@.is_prefix_of(ix.who@),
            ix0.ch.key@.is_prefix_of(ix.ch.key@),
            forall|e: int| 0 <= e < ix.who@.len() ==> #[trigger] ix.who@[e] < n + 1,
            p <= pats@.len(),
            entered(nodes, pats@, f, n as int, p as int, ix),
        decreases pats@.len() - p,
    {
        if applies_exec(s, &pats[p], f) {
            let key = fact_key(s, pats, p, f);
            let ghost before = *ix;
            if !ix.ch.push(key) {
                return false;
            }
            ix.who.push(n);
            proof {
                prefix_push(before.who@, n);
                prefix_push(before.ch.key@, key);
                prefix_trans(ix0.who@, before.who@, ix.who@);
                prefix_trans(ix0.ch.key@, before.ch.key@, ix.ch.key@);
                entered_push(nodes, pats@, f, n, p, &before, ix, key);
            }
        }
        p += 1;
    }
    true
}

// Fact n met every stored match, so the matches over n + 1 facts are stored or handed out.
proof fn step_done(
    s: &ETerms,
    pats: Seq<EPat>,
    rules: Seq<ERule>,
    a: &EJoin,
    b: &EJoin,
    n: int,
    out: Seq<ERec>,
)
    requires
        terms_ok(s),
        joins_ok(s.arena.nodes@, pats, rules),
        b.core_ok(s.arena.nodes@, pats, rules),
        b.n == n + 1,
        0 <= n < b.facts@.len(),
        a.facts@ == b.facts@,
        a.recs@.is_prefix_of(b.recs@),
        a.rix.key@.len() == a.recs@.len(),
        joined(s.arena.nodes@, rules, a.facts@, n, a.recs@, b.may.poss@),
        paid(
            s.arena.nodes@,
            pats,
            rules,
            b.facts@,
            n,
            a.recs@.len() as int,
            pats.len() as int,
            a.recs@.len() as int,
            (b.rix.key@, b.recs@, out),
            b.may.poss@,
        ),
    ensures
        joined(s.arena.nodes@, rules, b.facts@, n + 1, b.recs@, b.may.poss@),
        completes(s.arena.nodes@, rules, b.facts@, n, out),
{
    let nodes = s.arena.nodes@;
    let facts = b.facts@;
    let poss = b.may.poss@;
    assert forall|g: int, i: int, m: Map<nat, Term>|
        0 <= g < rules.len() && 0 <= i <= rules[g].pos@.len() && #[trigger] reads(
            nodes,
            rules[g].pos@,
            facts,
            n + 1,
            0,
            i,
            m,
        ) && !reads(nodes, rules[g].pos@, facts, n, 0, i, m) implies found(
        b.recs@,
        out,
        rules[g].pos@.len() as int,
        g,
        i,
        m,
        nodes,
        rules[g].pos@,
        poss,
    ) by {
        let pos = rules[g].pos@;
        let j = first_new(nodes, pos, facts, n, i, m);
        assert(poss.contains(term_of(nodes, facts[n])));
        assert(!lost(nodes, pos, j, m, poss));
        assert(has_rec(a.recs@, g, j, m));
        let r = choose|r: int|
            0 <= r < a.recs@.len() && (#[trigger] a.recs@[r]).rule == g && a.recs@[r].at == j
                && extends(m, a.recs@[r].th@);
        assert(b.recs@[r] == a.recs@[r]);
        assert(pos_ok(nodes, pats, rules[g].nv, pos));
        entry_of(s, pats, rules, facts, n + 1, &b.ix, b.recs@[r], n, m);
        let at = (b.rix.key@, b.recs@, out);
        assert(next_pat(rules, at.1[r]) < pats.len());
        assert(owes_none(nodes, pats, rules, facts, n, b.rix.key@, r, b.recs@, out, poss));
    }
    assert forall|g: int, i: int, m: Map<nat, Term>|
        0 <= g < rules.len() && 0 <= i < rules[g].pos@.len() && #[trigger] reads(
            nodes,
            rules[g].pos@,
            facts,
            n + 1,
            0,
            i,
            m,
        ) implies has_rec(b.recs@, g, i, m) || lost(nodes, rules[g].pos@, i, m, poss) by {
        if reads(nodes, rules[g].pos@, facts, n, 0, i, m) {
            if has_rec(a.recs@, g, i, m) {
                has_rec_mono(a.recs@, b.recs@, g, i, m);
            }
        } else {
            assert(found(
                b.recs@,
                out,
                rules[g].pos@.len() as int,
                g,
                i,
                m,
                nodes,
                rules[g].pos@,
                poss,
            ));
        }
    }
    assert forall|g: int, m: Map<nat, Term>|
        0 <= g < rules.len() && #[trigger] reads(
            nodes,
            rules[g].pos@,
            facts,
            n + 1,
            0,
            rules[g].pos@.len() as int,
            m,
        ) && !reads(
            nodes,
            rules[g].pos@,
            facts,
            n,
            0,
            rules[g].pos@.len() as int,
            m,
        ) implies has_rec(out, g, rules[g].pos@.len() as int, m) by {
        assert(found(
            b.recs@,
            out,
            rules[g].pos@.len() as int,
            g,
            rules[g].pos@.len() as int,
            m,
            nodes,
            rules[g].pos@,
            poss,
        ));
    }
}

// Fact n is indexed under each of the first p patterns that its functor has.
pub open spec fn entered(
    nodes: Seq<ENode>,
    pats: Seq<EPat>,
    f: usize,
    n: int,
    p: int,
    ix: &EIndex,
) -> bool {
    forall|q: usize|
        q < p && #[trigger] applies(nodes, pats[q as int], f) ==> indexed(
            ix,
            n,
            pat_key(q, fact_ids(nodes, pats[q as int].mask@, f)),
        )
}

proof fn entered_push(
    nodes: Seq<ENode>,
    pats: Seq<EPat>,
    f: usize,
    n: usize,
    p: usize,
    a: &EIndex,
    b: &EIndex,
    key: u64,
)
    requires
        entered(nodes, pats, f, n as int, p as int, a),
        a.who@.len() == a.ch.key@.len(),
        b.who@ == a.who@.push(n),
        b.ch.key@ == a.ch.key@.push(key),
        key == pat_key(p, fact_ids(nodes, pats[p as int].mask@, f)),
    ensures
        entered(nodes, pats, f, n as int, p + 1, b),
{
    prefix_push(a.who@, n);
    prefix_push(a.ch.key@, key);
    let e = a.who@.len() as int;
    assert(b.who@[e] == n && b.ch.key@[e] == key);
    assert forall|q: usize|
        q < p + 1 && #[trigger] applies(nodes, pats[q as int], f) implies indexed(
        b,
        n as int,
        pat_key(q, fact_ids(nodes, pats[q as int].mask@, f)),
    ) by {
        if q < p {
            indexed_mono(a, b, n as int, pat_key(q, fact_ids(nodes, pats[q as int].mask@, f)));
        }
    }
}

// The index over n facts + fact n's entries = the index over n + 1.
proof fn index_step(
    nodes: Seq<ENode>,
    pats: Seq<EPat>,
    facts: Seq<usize>,
    n: int,
    a: &EIndex,
    b: &EIndex,
)
    requires
        index_ok(nodes, pats, facts, n, a),
        0 <= n < facts.len(),
        a.who@.is_prefix_of(b.who@),
        a.ch.key@.is_prefix_of(b.ch.key@),
        b.ch.ok(),
        b.who@.len() == b.ch.key@.len(),
        forall|e: int| 0 <= e < b.who@.len() ==> #[trigger] b.who@[e] < n + 1,
        entered(nodes, pats, facts[n], n, pats.len() as int, b),
    ensures
        index_ok(nodes, pats, facts, n + 1, b),
{
    assert forall|g: int, q: usize|
        0 <= g < n + 1 && q < pats.len() && #[trigger] applies(
            nodes,
            pats[q as int],
            facts[g],
        ) implies indexed(b, g, pat_key(q, fact_ids(nodes, pats[q as int].mask@, facts[g]))) by {
        if g < n {
            indexed_mono(a, b, g, pat_key(q, fact_ids(nodes, pats[q as int].mask@, facts[g])));
        }
    }
}

pub open spec fn facts_distinct(facts: Seq<usize>) -> bool {
    forall|f: int, g: int|
        0 <= f < facts.len() && 0 <= g < facts.len() && #[trigger] facts[f] == #[trigger] facts[g]
            ==> f == g
}

pub proof fn indexed_mono(a: &EIndex, b: &EIndex, f: int, k: u64)
    requires
        indexed(a, f, k),
        a.who@.len() == a.ch.key@.len(),
        a.who@.is_prefix_of(b.who@),
        a.ch.key@.is_prefix_of(b.ch.key@),
    ensures
        indexed(b, f, k),
{
    let e = choose|e: int| 0 <= e < a.who@.len() && #[trigger] a.who@[e] == f && a.ch.key@[e] == k;
    assert(b.who@[e] == a.who@[e]);
    assert(b.ch.key@[e] == a.ch.key@[e]);
}

// The index reads the entries below n alone.
proof fn index_push(
    nodes: Seq<ENode>,
    pats: Seq<EPat>,
    a: Seq<usize>,
    b: Seq<usize>,
    n: int,
    ix: &EIndex,
)
    requires
        index_ok(nodes, pats, a, n, ix),
        a.is_prefix_of(b),
        n <= a.len(),
    ensures
        index_ok(nodes, pats, b, n, ix),
{
    assert forall|f: int, p: usize|
        0 <= f < n && p < pats.len() && #[trigger] applies(
            nodes,
            pats[p as int],
            b[f],
        ) implies indexed(ix, f, pat_key(p, fact_ids(nodes, pats[p as int].mask@, b[f]))) by {
        assert(a[f] == b[f]);
        assert(applies(nodes, pats[p as int], a[f]));
    }
}

// The record is served once its advance over fact n is extended.
proof fn advanced(
    nodes: Seq<ENode>,
    rules: Seq<ERule>,
    facts: Seq<usize>,
    n: int,
    rec: ERec,
    th2: Map<nat, Term>,
    recs: Seq<ERec>,
    out: Seq<ERec>,
    poss: ISet<Term>,
)
    requires
        0 <= n < usize::MAX,
        extended(
            nodes,
            rules[rec.rule as int].pos@,
            facts,
            n + 1,
            rec.rule as int,
            rec.at + 1,
            th2,
            recs,
            out,
            poss,
        ),
        forall|m: Map<nat, Term>| #[trigger]
            extends(m, rec.th@) && apply(
                term_of(nodes, rules[rec.rule as int].pos@[rec.at as int].root),
                m,
            ) == term_of(nodes, facts[n]) ==> extends(m, th2),
    ensures
        served(
            nodes,
            rules[rec.rule as int].pos@,
            facts,
            n + 1,
            rec.rule as int,
            rec.at + 1,
            rec.th@,
            n as usize,
            recs,
            out,
            poss,
        ),
{
    let pos = rules[rec.rule as int].pos@;
    let k = pos.len() as int;
    let g = rec.rule as int;
    assert forall|i: int, m: Map<nat, Term>|
        #![trigger found(recs, out, k, g, i, m, nodes, pos, poss)]
        rec.at + 1 <= i <= k && extends(m, rec.th@) && apply(
            term_of(nodes, pos[rec.at + 1 - 1].root),
            m,
        ) == term_of(nodes, facts[n]) && reads(
            nodes,
            pos,
            facts,
            n + 1,
            rec.at + 1,
            i,
            m,
        ) implies found(recs, out, k, g, i, m, nodes, pos, poss) by {
        assert(extends(m, th2));
    }
}

proof fn owes_mono(
    nodes: Seq<ENode>,
    pats: Seq<EPat>,
    rules: Seq<ERule>,
    facts: Seq<usize>,
    n: int,
    r: int,
    a: (Seq<u64>, Seq<ERec>, Seq<ERec>),
    b: (Seq<u64>, Seq<ERec>, Seq<ERec>),
    poss: ISet<Term>,
)
    requires
        owes_none(nodes, pats, rules, facts, n, a.0, r, a.1, a.2, poss),
        0 <= r < a.1.len(),
        a.0.len() == a.1.len(),
        a.0.is_prefix_of(b.0),
        a.1.is_prefix_of(b.1),
        a.2.is_prefix_of(b.2),
    ensures
        owes_none(nodes, pats, rules, facts, n, b.0, r, b.1, b.2, poss),
{
    assert(a.0[r] == b.0[r]);
    assert(a.1[r] == b.1[r]);
    let rec = a.1[r];
    let p = next_pat(rules, rec);
    if applies(nodes, pats[p as int], facts[n]) && a.0[r] == pat_key(
        p,
        fact_ids(nodes, pats[p as int].mask@, facts[n]),
    ) {
        served_mono(
            nodes,
            rules[rec.rule as int].pos@,
            facts,
            n + 1,
            rec.rule as int,
            rec.at + 1,
            rec.th@,
            n as usize,
            (a.1, a.2),
            (b.1, b.2),
            poss,
        );
    }
}

} // verus!
