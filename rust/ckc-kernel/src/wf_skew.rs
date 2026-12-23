use crate::k2_term::*;
use crate::wf_chains::Chains;
use crate::wf_compile::EGroup;
#[cfg(verus_keep_ghost)]
use crate::wf_compile::{group_ok, groups_ok};
use crate::wf_rules::*;
use crate::wf_terms::*;
use vstd::prelude::*;

verus! {

// Counts by key. A guess reads them, so no count carries a proof.
pub struct ETally {
    ch: Chains,
    n: Vec<usize>,
}

impl ETally {
    pub closed spec fn ok(&self) -> bool {
        self.ch.ok() && self.n@.len() == self.ch.key@.len()
    }

    pub fn new() -> (t: ETally)
        ensures
            t.ok(),
    {
        ETally { ch: Chains::new(), n: Vec::new() }
    }

    pub fn count(&self, k: u64) -> (c: usize)
        requires
            self.ok(),
    {
        let e = self.ch.first(k);
        if e == 0 {
            0
        } else {
            self.n[(e - 1) as usize]
        }
    }

    // One more under k; the count so far.
    pub fn bump(&mut self, k: u64) -> (c: usize)
        requires
            old(self).ok(),
        ensures
            final(self).ok(),
    {
        let e = self.ch.first(k);
        if e == 0 {
            if self.ch.push(k) {
                self.n.push(1);
            }
            1
        } else {
            let i = (e - 1) as usize;
            let c = self.n[i];
            if c < usize::MAX {
                self.n.set(i, c + 1);
                c + 1
            } else {
                c
            }
        }
    }
}

// The join order of the static gate (contract wfc D7). The symbolic patient stands wherever a head
// leaves a variable open, so one value can carry most producers of a goal. A table holds, per
// predicate, bound arguments + constants, how many heads meet the patient, how many the other values
// + how many values these are; a variable's share = how often a partial match reads the patient in
// it.
pub struct ESkew {
    on: bool,
    pred: Vec<u64>,
    from: Vec<usize>,  // the heads of pred[i] = heads[from[i]..from[i + 1]]
    heads: Vec<usize>,
    built: ETally,
    patient: ETally,
    others: ETally,
    kinds: ETally,  // the values of `others`
    all: ETally,
    open: ETally,  // of `all`, those that leave the argument open
    share: Vec<usize>,  // per variable, out of SHARE
    part: Vec<bool>,  // the body items being joined
}

const SHARE: usize = 1000;

fn pred_of(s: &ETerms, root: usize) -> (p: u64)
    requires
        terms_ok(s),
        root < s.arena.nodes@.len(),
{
    match &s.arena.nodes[root].kind {
        ENodeKind::Comp { name, child_roots, .. } => hash_bytes(
            step(7, child_roots.len() as u64),
            name,
        ),
        _ => 0,
    }
}

// The literal's arguments: the ground ones, the variables the flags hold, how many stay open.
fn sides(s: &ETerms, root: usize, flags: &Vec<bool>) -> (r: (Vec<usize>, Vec<usize>, usize))
    requires
        terms_ok(s),
        root < s.arena.nodes@.len(),
{
    let mut fixed: Vec<usize> = Vec::new();
    let mut bound: Vec<usize> = Vec::new();
    let mut free = 0usize;
    if let ENodeKind::Comp { child_roots, .. } = &s.arena.nodes[root].kind {
        let mut j = 0usize;
        while j < child_roots.len()
            invariant
                free <= j <= child_roots@.len(),
            decreases child_roots@.len() - j,
        {
            let c = child_roots[j];
            if c < s.arena.nodes.len() {
                match &s.arena.nodes[c].kind {
                    ENodeKind::Var { key, .. } => {
                        if *key < flags.len() && flags[*key] {
                            bound.push(j);
                        } else {
                            free += 1;
                        }
                    },
                    _ => fixed.push(j),
                }
            }
            j += 1;
        }
    }
    (fixed, bound, free)
}

// The arguments at the given places as one key; every open one counts as the patient.
fn side_key(s: &ETerms, root: usize, side: &Vec<usize>, h: u64) -> (k: u64)
    requires
        terms_ok(s),
        root < s.arena.nodes@.len(),
{
    let mut k = h;
    if let ENodeKind::Comp { child_roots, .. } = &s.arena.nodes[root].kind {
        let mut j = 0usize;
        while j < side.len()
            decreases side@.len() - j,
        {
            if side[j] < child_roots.len() {
                let c = child_roots[side[j]];
                k =
                step(
                    k,
                    if is_open(s, c) {
                        0
                    } else {
                        (c as u64).wrapping_add(1)
                    },
                );
            }
            j += 1;
        }
    }
    k
}

fn is_open(s: &ETerms, c: usize) -> (r: bool) {
    c < s.arena.nodes.len() && matches!(&s.arena.nodes[c].kind, ENodeKind::Var { .. })
}

// The head leaves every argument at the given places open.
fn opens(s: &ETerms, head: usize, side: &Vec<usize>) -> (r: bool)
    requires
        head < s.arena.nodes@.len(),
{
    if let ENodeKind::Comp { child_roots, .. } = &s.arena.nodes[head].kind {
        let mut j = 0usize;
        while j < side.len()
            decreases side@.len() - j,
        {
            if side[j] < child_roots.len() && !is_open(s, child_roots[side[j]]) {
                return false;
            }
            j += 1;
        }
        true
    } else {
        false
    }
}

fn places_key(side: &Vec<usize>, h: u64) -> (k: u64) {
    let mut k = step(h, side.len() as u64);
    let mut j = 0usize;
    while j < side.len()
        decreases side@.len() - j,
    {
        k = step(k, side[j] as u64);
        j += 1;
    }
    k
}

fn holds(v: &Vec<u64>, x: u64) -> (r: bool) {
    let mut i = 0usize;
    while i < v.len()
        decreases v@.len() - i,
    {
        if v[i] == x {
            return true;
        }
        i += 1;
    }
    false
}

impl ESkew {
    pub closed spec fn ok(&self) -> bool {
        &&& self.built.ok()
        &&& self.patient.ok()
        &&& self.others.ok()
        &&& self.kinds.ok()
        &&& self.all.ok()
        &&& self.open.ok()
    }

    pub fn on(&self) -> (r: bool) {
        self.on
    }

    // The knowledge base's own order: no table.
    pub fn off() -> (k: ESkew)
        ensures
            k.ok(),
    {
        ESkew {
            on: false,
            pred: Vec::new(),
            from: Vec::new(),
            heads: Vec::new(),
            built: ETally::new(),
            patient: ETally::new(),
            others: ETally::new(),
            kinds: ETally::new(),
            all: ETally::new(),
            open: ETally::new(),
            share: Vec::new(),
            part: Vec::new(),
        }
    }

    // A new body: nothing bound, nothing joined.
    pub fn start(&mut self, nv: usize)
        requires
            old(self).ok(),
        ensures
            final(self).ok(),
    {
        let mut share: Vec<usize> = Vec::new();
        let mut x = 0usize;
        while x < nv
            decreases nv - x,
        {
            share.push(0);
            x += 1;
        }
        self.share = share;
        self.part = Vec::new();
    }

    pub fn joins(&self, j: usize) -> (r: bool) {
        j < self.part.len() && self.part[j]
    }

    pub fn join(&mut self, part: Vec<bool>)
        requires
            old(self).ok(),
        ensures
            final(self).ok(),
    {
        self.part = part;
    }

    pub fn new(s: &ETerms, groups: &Vec<EGroup>) -> (k: ESkew)
        requires
            terms_ok(s),
            groups_ok(s.arena.nodes@, groups@),
        ensures
            k.ok(),
    {
        let mut pred: Vec<u64> = Vec::new();
        let mut roots: Vec<usize> = Vec::new();
        let mut names: Vec<u64> = Vec::new();
        let mut g = 0usize;
        while g < groups.len()
            invariant
                terms_ok(s),
                groups_ok(s.arena.nodes@, groups@),
            decreases groups@.len() - g,
        {
            proof {
                assert(group_ok(s.arena.nodes@, groups@[g as int]));
            }
            let hs = &groups[g].heads;
            let mut h = 0usize;
            while h < hs.len()
                invariant
                    terms_ok(s),
                    g < groups@.len(),
                    group_ok(s.arena.nodes@, groups@[g as int]),
                    hs@ == groups@[g as int].heads@,
                decreases hs@.len() - h,
            {
                assert(groups@[g as int].heads@[h as int] < s.arena.nodes@.len());
                let p = pred_of(s, hs[h]);
                if !holds(&pred, p) {
                    pred.push(p);
                }
                roots.push(hs[h]);
                names.push(p);
                h += 1;
            }
            g += 1;
        }
        let mut from: Vec<usize> = Vec::new();
        let mut heads: Vec<usize> = Vec::with_capacity(roots.len());
        let mut i = 0usize;
        while i < pred.len()
            decreases pred@.len() - i,
        {
            from.push(heads.len());
            let mut e = 0usize;
            while e < roots.len() && e < names.len()
                invariant
                    i < pred@.len(),
                decreases roots@.len() - e,
            {
                if names[e] == pred[i] {
                    heads.push(roots[e]);
                }
                e += 1;
            }
            i += 1;
        }
        from.push(heads.len());
        let mut k = ESkew::off();
        k.on = true;
        k.pred = pred;
        k.from = from;
        k.heads = heads;
        k
    }

    // The heads of p: per table, how many meet the patient | another value, how many values.
    fn build(&mut self, s: &ETerms, p: u64, table: u64, fixed: &Vec<usize>, bound: &Vec<usize>)
        requires
            old(self).ok(),
            terms_ok(s),
        ensures
            final(self).ok(),
    {
        let mut count = ETally::new();
        let mut i = 0usize;
        while i < self.pred.len()
            invariant
                self.ok(),
                terms_ok(s),
                count.ok(),
            decreases self.pred@.len() - i,
        {
            if self.pred[i] == p && i < self.from.len() && self.from.len() - i > 1 {
                let (mut e, end) = (self.from[i], self.from[i + 1]);
                while e < end && e < self.heads.len()
                    invariant
                        self.ok(),
                        terms_ok(s),
                        count.ok(),
                    decreases self.heads@.len() - e,
                {
                    let head = self.heads[e];
                    if head < s.arena.nodes.len() {
                        let k = side_key(s, head, fixed, table);
                        if bound.len() > 0 && opens(s, head, bound) {
                            self.patient.bump(k);
                        } else {
                            self.others.bump(k);
                            if count.bump(side_key(s, head, bound, step(k, 1))) == 1 {
                                self.kinds.bump(k);
                            }
                        }
                    }
                    e += 1;
                }
            }
            i += 1;
        }
    }

    // The heads of p: how many share the constants, how many of these leave each argument open.
    fn build_open(&mut self, s: &ETerms, p: u64, table: u64, fixed: &Vec<usize>)
        requires
            old(self).ok(),
            terms_ok(s),
        ensures
            final(self).ok(),
    {
        let mut i = 0usize;
        while i < self.pred.len()
            invariant
                self.ok(),
                terms_ok(s),
            decreases self.pred@.len() - i,
        {
            if self.pred[i] == p && i < self.from.len() && self.from.len() - i > 1 {
                let (mut e, end) = (self.from[i], self.from[i + 1]);
                while e < end && e < self.heads.len()
                    invariant
                        self.ok(),
                        terms_ok(s),
                    decreases self.heads@.len() - e,
                {
                    let head = self.heads[e];
                    if head < s.arena.nodes.len() {
                        let k = side_key(s, head, fixed, table);
                        self.all.bump(k);
                        if let ENodeKind::Comp { child_roots, .. } = &s.arena.nodes[head].kind {
                            let mut j = 0usize;
                            while j < child_roots.len()
                                invariant
                                    self.ok(),
                                decreases child_roots@.len() - j,
                            {
                                if is_open(s, child_roots[j]) {
                                    self.open.bump(step(k, j as u64));
                                }
                                j += 1;
                            }
                        }
                    }
                    e += 1;
                }
            }
            i += 1;
        }
    }

    // The heads a partial match meets on average at the literal, times SHARE: it reads the arguments
    // at `bound`, one or more variables each.
    fn meets(&mut self, s: &ETerms, root: usize, fixed: &Vec<usize>, bound: &Vec<usize>) -> (r:
        usize)
        requires
            old(self).ok(),
            terms_ok(s),
            root < s.arena.nodes@.len(),
        ensures
            final(self).ok(),
    {
        let p = pred_of(s, root);
        let table = places_key(bound, places_key(fixed, p));
        if self.built.count(table) == 0 {
            self.build(s, p, table, fixed, bound);
            self.built.bump(table);
        }
        let k = side_key(s, root, fixed, table);
        let others = self.others.count(k).wrapping_mul(SHARE);
        if bound.len() == 0 {
            return others;
        }
        let kinds = self.kinds.count(k);
        let one = others / if kinds > 0 {
            kinds
        } else {
            1
        };
        let share = self.least(s, root, bound);
        let rest = SHARE - share;
        self.patient.count(k).wrapping_mul(share).wrapping_add(one.wrapping_mul(rest) / SHARE)
    }

    // The join's guess for a literal: the heads a partial match meets there, times SHARE, then the
    // arguments it leaves open. A literal without any is a mere test (0): the second number then
    // ranks the tests, the product of what each argument alone would meet.
    pub fn degree(&mut self, s: &ETerms, root: usize, flags: &Vec<bool>) -> (r: (usize, usize))
        requires
            old(self).ok(),
            terms_ok(s),
            root < s.arena.nodes@.len(),
        ensures
            final(self).ok(),
    {
        let (fixed, bound, free) = sides(s, root, flags);
        if free > 0 {
            return (self.meets(s, root, &fixed, &bound), free);
        }
        let mut x = 1usize;
        let mut j = 0usize;
        while j < bound.len()
            invariant
                self.ok(),
                terms_ok(s),
                root < s.arena.nodes@.len(),
            decreases bound@.len() - j,
        {
            let mut one: Vec<usize> = Vec::new();
            one.push(bound[j]);
            let d = self.meets(s, root, &fixed, &one);
            if x < 1_000_000_000 {
                x = x.wrapping_mul((d / SHARE).wrapping_add(1));
            }
            j += 1;
        }
        (0, x)
    }

    // How often all the bound arguments read the patient.
    fn least(&self, s: &ETerms, root: usize, bound: &Vec<usize>) -> (r: usize)
        requires
            terms_ok(s),
            root < s.arena.nodes@.len(),
        ensures
            r <= SHARE,
    {
        let mut least = SHARE;
        if let ENodeKind::Comp { child_roots, .. } = &s.arena.nodes[root].kind {
            let mut j = 0usize;
            while j < bound.len()
                invariant
                    least <= SHARE,
                decreases bound@.len() - j,
            {
                if bound[j] < child_roots.len() {
                    let c = child_roots[bound[j]];
                    if c < s.arena.nodes.len() {
                        if let ENodeKind::Var { key, .. } = &s.arena.nodes[c].kind {
                            if *key < self.share.len() && self.share[*key] < least {
                                least = self.share[*key];
                            }
                        }
                    }
                }
                j += 1;
            }
        }
        least
    }

    // The literal joins next: the share of each variable it binds.
    pub fn bind(&mut self, s: &ETerms, root: usize, flags: &Vec<bool>)
        requires
            old(self).ok(),
            terms_ok(s),
            root < s.arena.nodes@.len(),
        ensures
            final(self).ok(),
    {
        let (fixed, _, free) = sides(s, root, flags);
        if free == 0 {
            return;
        }
        let p = pred_of(s, root);
        let table = step(places_key(&fixed, p), 3);
        if self.built.count(table) == 0 {
            self.build_open(s, p, table, &fixed);
            self.built.bump(table);
        }
        let k = side_key(s, root, &fixed, table);
        let all = self.all.count(k);
        if let ENodeKind::Comp { child_roots, .. } = &s.arena.nodes[root].kind {
            let mut j = 0usize;
            while j < child_roots.len()
                invariant
                    self.ok(),
                decreases child_roots@.len() - j,
            {
                let c = child_roots[j];
                if c < s.arena.nodes.len() {
                    if let ENodeKind::Var { key, .. } = &s.arena.nodes[c].kind {
                        if *key < self.share.len() && !(*key < flags.len() && flags[*key]) {
                            let open = self.open.count(step(k, j as u64));
                            // The patient's own fact counts beside the heads.
                            let x = if open < all && all < usize::MAX {
                                (open + 1).wrapping_mul(SHARE) / (all + 1)
                            } else {
                                SHARE
                            };
                            self.share.set(
                                *key,
                                if x < SHARE {
                                    x
                                } else {
                                    SHARE
                                },
                            );
                        }
                    }
                }
                j += 1;
            }
        }
    }
}

} // verus!
