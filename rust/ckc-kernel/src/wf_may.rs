use crate::k2_term::*;
#[cfg(verus_keep_ghost)]
use crate::mc_subst::{apply_all_index, apply_of_ground, extends, sub_ok};
use crate::wf_chains::Chains;
use crate::wf_rules::*;
use crate::wf_terms::*;
#[cfg(verus_keep_ghost)]
use ckc_spec::model::apply;
use ckc_spec::term::Term;
#[cfg(verus_keep_ghost)]
use ckc_spec::term::ground;
use vstd::prelude::*;
use vstd::slice::slice_to_vec;

verus! {

// What can hold at all: an instance of a rule's head, or a seed. The symbolic patient of the static
// gate (contract wfc D7) stands in most positions, so one guideline's events meet every guideline's
// rules and most partial matches wait for a term that no head writes: 2.3 of 2.8 million at 20
// guidelines, growing with their square. Such a match never goes on, so the join leaves it out.
pub struct EMay {
    pub on: bool,  // off = anything can hold
    pub pats: Vec<EPat>,  // the classes: a functor + the arguments that are ground in its entries
    pub ch: Chains,  // the heads + the seeds, each keyed under its class
    pub by: Vec<Option<Vec<usize>>>,  // join pattern ↦ the classes of its functor; None = a class reads
    // an argument that the pattern leaves open
    pub who: Ghost<Seq<usize>>,  // entry ↦ its node
    pub poss: Ghost<ISet<Term>>,
}

pub open spec fn one_functor(a: EPat, b: EPat) -> bool {
    a.name@ == b.name@ && a.arity == b.arity
}

pub open spec fn mask_in(a: Seq<usize>, b: Seq<usize>) -> bool {
    forall|j: int| 0 <= j < a.len() ==> b.contains(#[trigger] a[j])
}

pub open spec fn classed(nodes: Seq<ENode>, p: EPat, h: usize) -> bool {
    &&& h < nodes.len()
    &&& applies(nodes, p, h)
    &&& forall|j: int|
        0 <= j < p.mask@.len() ==> {
            &&& (#[trigger] p.mask@[j]) < p.arity
            &&& ground(term_of(nodes, kids(nodes, h)[p.mask@[j] as int]))
        }
}

pub open spec fn entry_at(nodes: Seq<ENode>, pats: Seq<EPat>, k: u64, h: usize) -> bool {
    exists|p: usize|
        p < pats.len() && #[trigger] classed(nodes, pats[p as int], h) && k == pat_key(
            p,
            fact_ids(nodes, pats[p as int].mask@, h),
        )
}

pub open spec fn instance_of(nodes: Seq<ENode>, who: Seq<usize>, t: Term) -> bool {
    exists|e: int, v: Map<nat, Term>|
        0 <= e < who.len() && #[trigger] apply(term_of(nodes, who[e]), v) == t
}

pub open spec fn serves(ps: Seq<EPat>, q: EPat, by: Seq<usize>) -> bool {
    &&& forall|i: int|
        0 <= i < by.len() ==> (#[trigger] by[i]) < ps.len() && one_functor(ps[by[i] as int], q)
    &&& forall|p: usize|
        p < ps.len() && #[trigger] one_functor(ps[p as int], q) ==> by.contains(p) && mask_in(
            ps[p as int].mask@,
            q.mask@,
        )
}

// Every instance of every head is one of these terms.
pub open spec fn heads_in(nodes: Seq<ENode>, rules: Seq<ERule>, poss: ISet<Term>) -> bool {
    forall|g: int, h: int, m: Map<nat, Term>|
        0 <= g < rules.len() && 0 <= h < rules[g].heads@.len() ==> poss.contains(
            #[trigger] apply(term_of(nodes, rules[g].heads@[h]), m),
        )
}

pub open spec fn heads_at_nodes(nodes: Seq<ENode>, rules: Seq<ERule>) -> bool {
    forall|g: int, h: int|
        0 <= g < rules.len() && 0 <= h < rules[g].heads@.len() ==> (#[trigger] rules[g].heads@[h])
            < nodes.len()
}

pub open spec fn none_under(key: Seq<u64>, k: u64) -> bool {
    forall|e: int| 0 <= e < key.len() ==> #[trigger] key[e] != k
}

impl EMay {
    pub open spec fn entries_ok(&self, nodes: Seq<ENode>) -> bool {
        &&& pats_ok(self.pats@)
        &&& self.ch.ok()
        &&& self.ch.key@.len() == self.who@.len()
        &&& forall|e: int|
            0 <= e < self.who@.len() ==> entry_at(
                nodes,
                self.pats@,
                self.ch.key@[e],
                #[trigger] self.who@[e],
            )
    }

    pub open spec fn ok(&self, nodes: Seq<ENode>, pats: Seq<EPat>) -> bool {
        if self.on {
            &&& self.entries_ok(nodes)
            &&& forall|t: Term| #[trigger]
                self.poss@.contains(t) ==> instance_of(nodes, self.who@, t)
            &&& self.by@.len() == pats.len()
            &&& forall|q: int|
                0 <= q < pats.len() ==> (#[trigger] self.by@[q] matches Some(ps) ==> serves(
                    self.pats@,
                    pats[q],
                    ps@,
                ))
        } else {
            forall|t: Term| #[trigger] self.poss@.contains(t)
        }
    }

    pub fn off() -> (m: EMay)
        ensures
            !m.on,
            forall|t: Term| #[trigger] m.poss@.contains(t),
            m.pats@.len() == 0,
            m.ch.ok(),
            m.ch.key@.len() == 0,
            m.who@.len() == 0,
            m.by@.len() == 0,
    {
        EMay {
            on: false,
            pats: Vec::new(),
            ch: Chains::new(),
            by: Vec::new(),
            who: Ghost(Seq::empty()),
            poss: Ghost(ISet::new(|t: Term| true)),
        }
    }

    // The class with this functor + these ground arguments, entered when it is new.
    fn class(&mut self, name: &Vec<u8>, arity: usize, mask: Vec<usize>) -> (p: usize)
        requires
            pats_ok(old(self).pats@),
            forall|j: int| 0 <= j < mask@.len() ==> #[trigger] mask@[j] < arity,
        ensures
            pats_ok(final(self).pats@),
            old(self).pats@.is_prefix_of(final(self).pats@),
            p < final(self).pats@.len(),
            final(self).pats@[p as int].name@ == name@,
            final(self).pats@[p as int].arity == arity,
            final(self).pats@[p as int].mask@ == mask@,
            final(self).on == old(self).on,
            final(self).ch == old(self).ch,
            final(self).by == old(self).by,
            final(self).who == old(self).who,
            final(self).poss == old(self).poss,
    {
        proof {
            crate::wf_join::prefix_refl(self.pats@);
        }
        let mut p = 0usize;
        while p < self.pats.len()
            invariant
                *self == *old(self),
                pats_ok(self.pats@),
                old(self).pats@.is_prefix_of(self.pats@),
                p <= self.pats@.len(),
            decreases self.pats@.len() - p,
        {
            let x = &self.pats[p];
            if x.arity == arity && ids_equal(&x.mask, &mask) && crate::k2_engine::vec_equal(
                &x.name,
                name,
            ) {
                return p;
            }
            p += 1;
        }
        let ghost ps = self.pats@;
        let x = EPat { name: slice_to_vec(name.as_slice()), arity, mask };
        let ghost x0 = x;
        self.pats.push(x);
        proof {
            crate::wf_join::prefix_push(ps, x0);
            assert(self.pats@[p as int] == x0);
            assert forall|q: int, j: int|
                0 <= q < self.pats@.len() && 0 <= j
                    < self.pats@[q].mask@.len() implies #[trigger] self.pats@[q].mask@[j]
                < self.pats@[q].arity by {
                if q < ps.len() {
                    assert(self.pats@[q] == ps[q]);
                }
            }
        }
        p
    }

    // One more head or seed; false = the table cannot hold it.
    fn enter(&mut self, s: &ETerms, h: usize) -> (ok: bool)
        requires
            terms_ok(s),
            h < s.arena.nodes@.len(),
            old(self).entries_ok(s.arena.nodes@),
        ensures
            final(self).entries_ok(s.arena.nodes@),
            final(self).on == old(self).on,
            final(self).by == old(self).by,
            ok ==> final(self).who@ == old(self).who@.push(h),
    {
        let ghost nodes = s.arena.nodes@;
        let ghost m0 = *self;
        proof {
            terms_arena(s);
            assert(node_ok(nodes, h as int));
            reveal(node_ok);
        }
        let (name, args) = match &s.arena.nodes[h].kind {
            ENodeKind::Comp { name, child_roots, .. } => (name, child_roots),
            _ => {
                return false;
            },
        };
        proof {
            kids_ok(nodes, h);
        }
        let n = args.len();
        let mut mask: Vec<usize> = Vec::new();
        let mut j = 0usize;
        while j < n
            invariant
                terms_ok(s),
                arena_ok(&s.arena),
                nodes == s.arena.nodes@,
                h < nodes.len(),
                args@ == kids(nodes, h),
                n == args@.len(),
                j <= n,
                forall|q: int| 0 <= q < args@.len() ==> #[trigger] args@[q] < nodes.len(),
                forall|q: int|
                    0 <= q < mask@.len() ==> (#[trigger] mask@[q]) < j && ground(
                        term_of(nodes, args@[mask@[q] as int]),
                    ),
            decreases n - j,
        {
            let a = args[j];
            if crate::k2_walk::ground_root(&s.arena, a) {
                mask.push(j);
            }
            j += 1;
        }
        let ghost mask0 = mask@;
        let p = self.class(name, n, mask);
        proof {
            assert(applies(nodes, self.pats@[p as int], h));
            assert(classed(nodes, self.pats@[p as int], h));
            assert forall|e: int| 0 <= e < self.who@.len() implies entry_at(
                nodes,
                self.pats@,
                self.ch.key@[e],
                #[trigger] self.who@[e],
            ) by {
                entry_more(nodes, m0.pats@, self.pats@, self.ch.key@[e], self.who@[e]);
            }
        }
        let key = fact_key(s, &self.pats, p, h);
        let ghost m1 = *self;
        if !self.ch.push(key) {
            return false;
        }
        self.who = Ghost(self.who@.push(h));
        proof {
            assert(entry_at(nodes, self.pats@, key, h));
            assert forall|e: int| 0 <= e < self.who@.len() implies entry_at(
                nodes,
                self.pats@,
                self.ch.key@[e],
                #[trigger] self.who@[e],
            ) by {
                if e < m1.who@.len() {
                    assert(self.who@[e] == m1.who@[e]);
                    assert(self.ch.key@[e] == m1.ch.key@[e]);
                }
            }
        }
        true
    }

    // The classes of the pattern's functor.
    fn serving(&self, q: &EPat) -> (r: Option<Vec<usize>>)
        ensures
            r matches Some(ps) ==> serves(self.pats@, *q, ps@),
    {
        let mut by: Vec<usize> = Vec::new();
        let mut p = 0usize;
        while p < self.pats.len()
            invariant
                p <= self.pats@.len(),
                forall|i: int|
                    0 <= i < by@.len() ==> (#[trigger] by@[i]) < p && one_functor(
                        self.pats@[by@[i] as int],
                        *q,
                    ),
                forall|x: usize|
                    x < p && #[trigger] one_functor(self.pats@[x as int], *q) ==> by@.contains(x)
                        && mask_in(self.pats@[x as int].mask@, q.mask@),
            decreases self.pats@.len() - p,
        {
            let c = &self.pats[p];
            if c.arity == q.arity && crate::k2_engine::vec_equal(&c.name, &q.name) {
                if !mask_in_exec(&c.mask, &q.mask) {
                    return None;
                }
                let ghost b0 = by@;
                by.push(p);
                proof {
                    assert(by@[b0.len() as int] == p);
                    assert forall|x: usize|
                        x < p + 1 && #[trigger] one_functor(
                            self.pats@[x as int],
                            *q,
                        ) implies by@.contains(x) && mask_in(
                        self.pats@[x as int].mask@,
                        q.mask@,
                    ) by {
                        if x < p {
                            let i = choose|i: int| 0 <= i < b0.len() && b0[i] == x;
                            assert(by@[i] == x);
                        }
                    }
                }
            }
            p += 1;
        }
        Some(by)
    }

    // True = no instance of the literal under a longer valuation can hold.
    pub fn dead(
        &self,
        s: &ETerms,
        Ghost(pats): Ghost<Seq<EPat>>,
        lit: &ELit,
        Ghost(b): Ghost<spec_fn(nat) -> bool>,
        sub: &Vec<Option<usize>>,
        Ghost(th): Ghost<Map<nat, Term>>,
    ) -> (r: bool)
        requires
            terms_ok(s),
            self.ok(s.arena.nodes@, pats),
            lit.pat < pats.len(),
            lit.root < s.arena.nodes@.len(),
            pat_ok(s.arena.nodes@, pats[lit.pat as int], lit.root, b),
            sub_ok(s.arena.nodes@, sub@, th),
            forall|x: nat| #[trigger] b(x) ==> th.contains_key(x),
        ensures
            r ==> forall|m: Map<nat, Term>| #[trigger]
                extends(m, th) ==> !self.poss@.contains(
                    apply(term_of(s.arena.nodes@, lit.root), m),
                ),
    {
        if !self.on {
            return false;
        }
        let ghost nodes = s.arena.nodes@;
        let ghost q = pats[lit.pat as int];
        let ps = match &self.by[lit.pat] {
            Some(ps) => ps,
            None => {
                return false;
            },
        };
        let mut i = 0usize;
        while i < ps.len()
            invariant
                terms_ok(s),
                nodes == s.arena.nodes@,
                self.entries_ok(nodes),
                lit.root < nodes.len(),
                applies(nodes, q, lit.root),
                serves(self.pats@, q, ps@),
                i <= ps@.len(),
                forall|k: int|
                    0 <= k < i ==> none_under(
                        self.ch.key@,
                        pat_key(
                            #[trigger] ps@[k],
                            lit_ids(nodes, self.pats@[ps@[k] as int].mask@, lit.root, sub@),
                        ),
                    ),
            decreases ps@.len() - i,
        {
            let p = ps[i];
            assert(one_functor(self.pats@[p as int], q));
            let key = lit_key(s, &self.pats, p, lit.root, sub);
            if self.ch.first(key) > 0 {
                return false;
            }
            i += 1;
        }
        proof {
            assert forall|m: Map<nat, Term>| #[trigger] extends(m, th) implies !self.poss@.contains(
                apply(term_of(nodes, lit.root), m),
            ) by {
                let t = apply(term_of(nodes, lit.root), m);
                if self.poss@.contains(t) {
                    let (e, v) = choose|e: int, v: Map<nat, Term>|
                        0 <= e < self.who@.len() && #[trigger] apply(
                            term_of(nodes, self.who@[e]),
                            v,
                        ) == t;
                    let h = self.who@[e];
                    let p = choose|p: usize|
                        p < self.pats@.len() && #[trigger] classed(nodes, self.pats@[p as int], h)
                            && self.ch.key@[e] == pat_key(
                            p,
                            fact_ids(nodes, self.pats@[p as int].mask@, h),
                        );
                    heads_meet(s, self.pats@[p as int], q, b, lit.root, h, sub@, th, m, v);
                    assert(one_functor(self.pats@[p as int], q));
                    let k = choose|k: int| 0 <= k < ps@.len() && ps@[k] == p;
                    assert(ps@[k] == p);
                    assert(self.ch.key@[e] == pat_key(
                        p,
                        lit_ids(nodes, self.pats@[p as int].mask@, lit.root, sub@),
                    ));
                }
            }
        }
        true
    }
}

fn listed(b: &Vec<usize>, x: usize) -> (r: bool)
    ensures
        r == b@.contains(x),
{
    let mut j = 0usize;
    while j < b.len()
        invariant
            j <= b@.len(),
            forall|k: int| 0 <= k < j ==> b@[k] != x,
        decreases b@.len() - j,
    {
        if b[j] == x {
            assert(b@[j as int] == x);
            return true;
        }
        j += 1;
    }
    false
}

fn mask_in_exec(a: &Vec<usize>, b: &Vec<usize>) -> (r: bool)
    ensures
        r == mask_in(a@, b@),
{
    let mut i = 0usize;
    while i < a.len()
        invariant
            i <= a@.len(),
            forall|j: int| 0 <= j < i ==> b@.contains(#[trigger] a@[j]),
        decreases a@.len() - i,
    {
        if !listed(b, a[i]) {
            assert(!b@.contains(a@[i as int]));
            return false;
        }
        i += 1;
    }
    true
}

proof fn entry_more(nodes: Seq<ENode>, a: Seq<EPat>, b: Seq<EPat>, k: u64, h: usize)
    requires
        entry_at(nodes, a, k, h),
        a.is_prefix_of(b),
    ensures
        entry_at(nodes, b, k, h),
{
    let p = choose|p: usize|
        p < a.len() && #[trigger] classed(nodes, a[p as int], h) && k == pat_key(
            p,
            fact_ids(nodes, a[p as int].mask@, h),
        );
    assert(b[p as int] == a[p as int]);
    assert(classed(nodes, b[p as int], h));
}

// An instance shared by a literal + an entry: one functor, one key under the entry's class.
proof fn heads_meet(
    s: &ETerms,
    c: EPat,
    q: EPat,
    b: spec_fn(nat) -> bool,
    root: usize,
    h: usize,
    sub: Seq<Option<usize>>,
    th: Map<nat, Term>,
    m: Map<nat, Term>,
    v: Map<nat, Term>,
)
    requires
        terms_ok(s),
        root < s.arena.nodes@.len(),
        pat_ok(s.arena.nodes@, q, root, b),
        classed(s.arena.nodes@, c, h),
        one_functor(c, q) ==> mask_in(c.mask@, q.mask@),
        sub_ok(s.arena.nodes@, sub, th),
        forall|x: nat| #[trigger] b(x) ==> th.contains_key(x),
        extends(m, th),
        apply(term_of(s.arena.nodes@, h), v) == apply(term_of(s.arena.nodes@, root), m),
    ensures
        one_functor(c, q),
        lit_ids(s.arena.nodes@, c.mask@, root, sub) == fact_ids(s.arena.nodes@, c.mask@, h),
{
    terms_arena(s);
    let nodes = s.arena.nodes@;
    let args = term_of(nodes, root)->Comp_1;
    let hargs = term_of(nodes, h)->Comp_1;
    assert(node_ok(nodes, root as int));
    assert(node_ok(nodes, h as int));
    kids_ok(nodes, root);
    kids_ok(nodes, h);
    apply_all_index(args, m);
    apply_all_index(hargs, v);
    assert(ckc_spec::model::apply_all(args, m) == ckc_spec::model::apply_all(hargs, v));
    assert(one_functor(c, q));
    let (l, r) = (lit_ids(nodes, c.mask@, root, sub), fact_ids(nodes, c.mask@, h));
    assert forall|j: int| 0 <= j < l.len() implies l[j] == r[j] by {
        let k = c.mask@[j] as int;
        let a = kids(nodes, root)[k];
        let d = kids(nodes, h)[k];
        assert(ground(term_of(nodes, d)));
        assert(term_of(nodes, d) == hargs[k]);
        apply_of_ground(hargs[k], v);
        assert(ckc_spec::model::apply_all(args, m)[k] == apply(args[k], m));
        assert(ckc_spec::model::apply_all(hargs, v)[k] == apply(hargs[k], v));
        assert(node_ok(nodes, a as int));
        assert(q.mask@.contains(c.mask@[j]));
        let w = choose|w: int| 0 <= w < q.mask@.len() && q.mask@[w] == c.mask@[j];
        assert(known(term_of(nodes, kids(nodes, root)[q.mask@[w] as int]), b));
        if ground(args[k]) {
            apply_of_ground(args[k], m);
            same_node(s, a as int, d as int);
        } else {
            let x = args[k]->Var_0;
            assert(b(x));
            assert(th.contains_key(x));
            same_node(s, sub[x as int]->Some_0 as int, d as int);
        }
    }
    assert(l =~= r);
}

pub proof fn may_grow(s: &ETerms, b: Seq<ENode>, pats: Seq<EPat>, m: &EMay)
    requires
        terms_ok(s),
        s.arena.nodes@.is_prefix_of(b),
        m.ok(s.arena.nodes@, pats),
    ensures
        m.ok(b, pats),
{
    if m.on {
        terms_arena(s);
        let a = s.arena.nodes@;
        assert forall|e: int| 0 <= e < m.who@.len() implies entry_at(
            b,
            m.pats@,
            m.ch.key@[e],
            #[trigger] m.who@[e],
        ) by {
            let h = m.who@[e];
            assert(entry_at(a, m.pats@, m.ch.key@[e], h));
            let p = choose|p: usize|
                p < m.pats@.len() && #[trigger] classed(a, m.pats@[p as int], h) && m.ch.key@[e]
                    == pat_key(p, fact_ids(a, m.pats@[p as int].mask@, h));
            let c = m.pats@[p as int];
            kids_grow(a, b, h);
            assert(node_ok(a, h as int));
            kids_ok(a, h);
            assert(classed(b, c, h)) by {
                assert forall|j: int| 0 <= j < c.mask@.len() implies {
                    &&& (#[trigger] c.mask@[j]) < c.arity
                    &&& ground(term_of(b, kids(b, h)[c.mask@[j] as int]))
                } by {
                    let k = kids(a, h)[c.mask@[j] as int];
                    assert(ground(term_of(a, k)));
                    kids_grow(a, b, k);
                }
            }
            assert(fact_ids(b, c.mask@, h) =~= fact_ids(a, c.mask@, h));
        }
        assert forall|t: Term| #[trigger] m.poss@.contains(t) implies instance_of(b, m.who@, t) by {
            assert(instance_of(a, m.who@, t));
            let (e, v) = choose|e: int, v: Map<nat, Term>|
                0 <= e < m.who@.len() && #[trigger] apply(term_of(a, m.who@[e]), v) == t;
            assert(entry_at(a, m.pats@, m.ch.key@[e], m.who@[e]));
            kids_grow(a, b, m.who@[e]);
            assert(apply(term_of(b, m.who@[e]), v) == t);
        }
    }
}

pub proof fn heads_in_grow(a: Seq<ENode>, b: Seq<ENode>, rules: Seq<ERule>, poss: ISet<Term>)
    requires
        a.is_prefix_of(b),
        heads_at_nodes(a, rules),
        heads_in(a, rules, poss),
    ensures
        heads_in(b, rules, poss),
{
    assert forall|g: int, h: int, m: Map<nat, Term>|
        0 <= g < rules.len() && 0 <= h < rules[g].heads@.len() implies poss.contains(
        #[trigger] apply(term_of(b, rules[g].heads@[h]), m),
    ) by {
        assert(rules[g].heads@[h] < a.len());
        kids_grow(a, b, rules[g].heads@[h]);
        assert(poss.contains(apply(term_of(a, rules[g].heads@[h]), m)));
    }
}

proof fn pushed_in(s: Seq<usize>, x: usize, y: usize)
    ensures
        s.push(x).contains(x),
        s.contains(y) ==> s.push(x).contains(y),
{
    assert(s.push(x)[s.len() as int] == x);
    if s.contains(y) {
        let i = choose|i: int| 0 <= i < s.len() && s[i] == y;
        assert(s.push(x)[i] == y);
    }
}

// The table over the heads of the rules + the seeds; a head that is no compound = no table.
pub fn table(s: &ETerms, pats: &Vec<EPat>, rules: &Vec<ERule>, own: &Vec<usize>) -> (m: EMay)
    requires
        terms_ok(s),
        heads_at_nodes(s.arena.nodes@, rules@),
        forall|k: int| 0 <= k < own@.len() ==> #[trigger] own@[k] < s.arena.nodes@.len(),
        forall|k: int| 0 <= k < own@.len() ==> ground(term_of(s.arena.nodes@, #[trigger] own@[k])),
    ensures
        m.ok(s.arena.nodes@, pats@),
        heads_in(s.arena.nodes@, rules@, m.poss@),
        forall|k: int|
            0 <= k < own@.len() ==> m.poss@.contains(term_of(s.arena.nodes@, #[trigger] own@[k])),
{
    let ghost nodes = s.arena.nodes@;
    let mut m = EMay::off();
    let mut g = 0usize;
    while g < rules.len()
        invariant
            terms_ok(s),
            nodes == s.arena.nodes@,
            heads_at_nodes(nodes, rules@),
            !m.on,
            m.by@.len() == 0,
            m.entries_ok(nodes),
            g <= rules@.len(),
            forall|x: int, h: int|
                0 <= x < g && 0 <= h < rules@[x].heads@.len() ==> m.who@.contains(
                    #[trigger] rules@[x].heads@[h],
                ),
        decreases rules@.len() - g,
    {
        let hs = &rules[g].heads;
        let mut h = 0usize;
        while h < hs.len()
            invariant
                terms_ok(s),
                nodes == s.arena.nodes@,
                heads_at_nodes(nodes, rules@),
                !m.on,
                m.by@.len() == 0,
                m.entries_ok(nodes),
                g < rules@.len(),
                hs@ == rules@[g as int].heads@,
                h <= hs@.len(),
                forall|x: int, y: int|
                    0 <= x < g && 0 <= y < rules@[x].heads@.len() ==> m.who@.contains(
                        #[trigger] rules@[x].heads@[y],
                    ),
                forall|y: int| 0 <= y < h ==> m.who@.contains(#[trigger] hs@[y]),
            decreases hs@.len() - h,
        {
            let x = hs[h];
            assert(rules@[g as int].heads@[h as int] == x);
            let ghost w0 = m.who@;
            if !m.enter(s, x) {
                return EMay::off();
            }
            proof {
                assert forall|a: int, y: int|
                    0 <= a < g && 0 <= y < rules@[a].heads@.len() implies m.who@.contains(
                    #[trigger] rules@[a].heads@[y],
                ) by {
                    pushed_in(w0, x, rules@[a].heads@[y]);
                }
                assert forall|y: int| 0 <= y < h + 1 implies m.who@.contains(#[trigger] hs@[y]) by {
                    pushed_in(w0, x, hs@[y]);
                }
            }
            h += 1;
        }
        g += 1;
    }
    let mut k = 0usize;
    while k < own.len()
        invariant
            terms_ok(s),
            nodes == s.arena.nodes@,
            !m.on,
            m.by@.len() == 0,
            m.entries_ok(nodes),
            k <= own@.len(),
            forall|q: int| 0 <= q < own@.len() ==> #[trigger] own@[q] < nodes.len(),
            forall|x: int, y: int|
                0 <= x < rules@.len() && 0 <= y < rules@[x].heads@.len() ==> m.who@.contains(
                    #[trigger] rules@[x].heads@[y],
                ),
            forall|q: int| 0 <= q < k ==> m.who@.contains(#[trigger] own@[q]),
        decreases own@.len() - k,
    {
        let x = own[k];
        let ghost w0 = m.who@;
        if !m.enter(s, x) {
            return EMay::off();
        }
        proof {
            assert forall|a: int, y: int|
                0 <= a < rules@.len() && 0 <= y < rules@[a].heads@.len() implies m.who@.contains(
                #[trigger] rules@[a].heads@[y],
            ) by {
                pushed_in(w0, x, rules@[a].heads@[y]);
            }
            assert forall|q: int| 0 <= q < k + 1 implies m.who@.contains(#[trigger] own@[q]) by {
                pushed_in(w0, x, own@[q]);
            }
        }
        k += 1;
    }
    let mut q = 0usize;
    while q < pats.len()
        invariant
            m.entries_ok(nodes),
            !m.on,
            q <= pats@.len(),
            m.by@.len() == q,
            forall|x: int, y: int|
                0 <= x < rules@.len() && 0 <= y < rules@[x].heads@.len() ==> m.who@.contains(
                    #[trigger] rules@[x].heads@[y],
                ),
            forall|x: int| 0 <= x < own@.len() ==> m.who@.contains(#[trigger] own@[x]),
            forall|x: int|
                0 <= x < q ==> (#[trigger] m.by@[x] matches Some(ps) ==> serves(
                    m.pats@,
                    pats@[x],
                    ps@,
                )),
        decreases pats@.len() - q,
    {
        let by = m.serving(&pats[q]);
        m.by.push(by);
        q += 1;
    }
    m.on = true;
    m.poss = Ghost(ISet::new(|t: Term| instance_of(nodes, m.who@, t)));
    proof {
        assert forall|g: int, h: int, v: Map<nat, Term>|
            0 <= g < rules@.len() && 0 <= h < rules@[g].heads@.len() implies m.poss@.contains(
            #[trigger] apply(term_of(nodes, rules@[g].heads@[h]), v),
        ) by {
            let x = rules@[g].heads@[h];
            assert(m.who@.contains(x));
            let e = choose|e: int| 0 <= e < m.who@.len() && m.who@[e] == x;
            assert(instance_of(nodes, m.who@, apply(term_of(nodes, m.who@[e]), v)));
        }
        assert forall|k: int| 0 <= k < own@.len() implies m.poss@.contains(
            term_of(nodes, #[trigger] own@[k]),
        ) by {
            let x = own@[k];
            assert(m.who@.contains(x));
            let e = choose|e: int| 0 <= e < m.who@.len() && m.who@[e] == x;
            let v = Map::<nat, Term>::empty();
            apply_of_ground(term_of(nodes, x), v);
            assert(apply(term_of(nodes, m.who@[e]), v) == term_of(nodes, x));
        }
    }
    m
}

} // verus!
