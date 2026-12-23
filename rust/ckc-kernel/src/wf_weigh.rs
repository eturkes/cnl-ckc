use crate::k2_engine::EBodyItem;
#[cfg(verus_keep_ghost)]
use crate::k2_engine::{body_item_valid, body_items_valid};
use crate::k2_term::*;
#[cfg(verus_keep_ghost)]
use crate::mc_safe::set_of;
use crate::wf_chains::Chains;
use crate::wf_compile::EGroup;
#[cfg(verus_keep_ghost)]
use crate::wf_compile::{group_ok, groups_ok};
#[cfg(verus_keep_ghost)]
use crate::wf_join::{prefix_refl, prefix_trans};
use crate::wf_plan::*;
use crate::wf_rules::*;
use crate::wf_terms::*;
#[cfg(verus_keep_ghost)]
use crate::wf_verdict::groups_of;
use vstd::prelude::*;

verus! {

// Every group → its rule (contract wfc D5). The join order reads two counts per literal: the unit
// facts with its constants + the bodies that use them; a guess, so no count carries a proof.
struct ETally {
    ch: Chains,
    n: Vec<usize>,
}

impl ETally {
    spec fn ok(&self) -> bool {
        self.ch.ok() && self.n@.len() == self.ch.key@.len()
    }

    fn new() -> (t: ETally)
        ensures
            t.ok(),
    {
        ETally { ch: Chains::new(), n: Vec::new() }
    }

    fn count(&self, k: u64) -> (c: usize)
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

    fn bump(&mut self, k: u64)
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
        } else {
            let i = (e - 1) as usize;
            let c = self.n[i];
            if c < usize::MAX {
                self.n.set(i, c + 1);
            }
        }
    }
}

// The literal's constants as a key: the pattern of its ground arguments + their nodes.
fn constants(
    s: &ETerms,
    pats: &mut Vec<EPat>,
    root: usize,
    none: &Vec<bool>,
    sub: &Vec<Option<usize>>,
) -> (k: Option<u64>)
    requires
        terms_ok(s),
        pats_ok(old(pats)@),
        root < s.arena.nodes@.len(),
        set_of(none@, Set::empty()),
    ensures
        pats_ok(final(pats)@),
{
    match pattern(s, pats, root, none, Ghost(Set::empty())) {
        Some(p) => Some(lit_key(s, pats, p, root, sub)),
        None => None,
    }
}

struct ECounts {
    pats: Vec<EPat>,
    uses: ETally,
    facts: ETally,
    none: Vec<bool>,
    sub: Vec<Option<usize>>,
}

spec fn counts_ok(c: &ECounts) -> bool {
    &&& pats_ok(c.pats@)
    &&& c.uses.ok()
    &&& c.facts.ok()
    &&& set_of(c.none@, Set::empty())
}

fn count_uses(s: &ETerms, g: &EGroup, c: &mut ECounts)
    requires
        terms_ok(s),
        body_items_valid(s.arena.nodes@, g.body@),
        counts_ok(old(c)),
    ensures
        counts_ok(final(c)),
{
    let mut i = 0usize;
    while i < g.body.len()
        invariant
            terms_ok(s),
            body_items_valid(s.arena.nodes@, g.body@),
            counts_ok(c),
        decreases g.body@.len() - i,
    {
        proof {
            assert(body_item_valid(s.arena.nodes@, &g.body@[i as int]));
        }
        if let EBodyItem::Pos { root } = &g.body[i] {
            if !is_test(s, *root) {
                if let Some(k) = constants(s, &mut c.pats, *root, &c.none, &c.sub) {
                    c.uses.bump(k);
                }
            }
        }
        i += 1;
    }
}

// The unit clauses' heads under every pattern some literal asks for.
fn count_facts(s: &ETerms, g: &EGroup, c: &mut ECounts)
    requires
        terms_ok(s),
        group_ok(s.arena.nodes@, *g),
        counts_ok(old(c)),
    ensures
        counts_ok(final(c)),
{
    if g.body.len() > 0 {
        return;
    }
    let mut h = 0usize;
    while h < g.heads.len()
        invariant
            terms_ok(s),
            group_ok(s.arena.nodes@, *g),
            counts_ok(c),
        decreases g.heads@.len() - h,
    {
        let head = g.heads[h];
        let mut p = 0usize;
        while p < c.pats.len()
            invariant
                terms_ok(s),
                head < s.arena.nodes@.len(),
                counts_ok(c),
            decreases c.pats@.len() - p,
        {
            if applies_exec(s, &c.pats[p], head) {
                let k = fact_key(s, &c.pats, p, head);
                c.facts.bump(k);
            }
            p += 1;
        }
        h += 1;
    }
}

fn weights(s: &ETerms, g: &EGroup, c: &mut ECounts) -> (w: Vec<EWeight>)
    requires
        terms_ok(s),
        body_items_valid(s.arena.nodes@, g.body@),
        counts_ok(old(c)),
    ensures
        counts_ok(final(c)),
{
    let mut w: Vec<EWeight> = Vec::with_capacity(g.body.len());
    while w.len() < g.body.len()
        invariant
            terms_ok(s),
            body_items_valid(s.arena.nodes@, g.body@),
            counts_ok(c),
        decreases g.body@.len() - w@.len(),
    {
        proof {
            assert(body_item_valid(s.arena.nodes@, &g.body@[w@.len() as int]));
        }
        let mut x = EWeight { facts: 0, uses: 0 };
        if let EBodyItem::Pos { root } = &g.body[w.len()] {
            if let Some(k) = constants(s, &mut c.pats, *root, &c.none, &c.sub) {
                x = EWeight { facts: c.facts.count(k), uses: c.uses.count(k) };
            }
        }
        w.push(x);
    }
    w
}

// One pattern without arguments per schema predicate: every question goal has an index to walk.
fn open_pats(pats: &mut Vec<EPat>)
    requires
        pats_ok(old(pats)@),
    ensures
        old(pats)@.is_prefix_of(final(pats)@),
        pats_ok(final(pats)@),
{
    let ghost p0 = pats@;
    proof {
        prefix_refl(pats@);
    }
    let mut i = 0usize;
    while i < 22
        invariant
            p0.is_prefix_of(pats@),
            pats_ok(pats@),
        decreases 22 - i,
    {
        let ghost p1 = pats@;
        let (name, arity) = crate::k2_recursion::indicator_exec(i);
        let mask: Vec<usize> = Vec::new();
        find_pat(pats, &name, arity, mask);
        proof {
            prefix_trans(p0, p1, pats@);
        }
        i += 1;
    }
}

proof fn rules_pats(nodes: Seq<ENode>, a: Seq<EPat>, b: Seq<EPat>, rules: Seq<ERule>)
    requires
        a.is_prefix_of(b),
        pats_ok(b),
        rules_ok(nodes, a, rules),
    ensures
        rules_ok(nodes, b, rules),
{
    assert forall|g: int| 0 <= g < rules.len() implies rule_ok(nodes, b, #[trigger] rules[g]) by {
        rule_pats(nodes, a, b, rules[g]);
    }
}

pub fn plan_all(s: &ETerms, groups: Vec<EGroup>) -> (r: Option<(Vec<EPat>, Vec<ERule>)>)
    requires
        terms_ok(s),
        groups_ok(s.arena.nodes@, groups@),
    ensures
        r matches Some((pats, rules)) ==> rules_ok(s.arena.nodes@, pats@, rules@) && groups_of(
            rules@,
        ) == groups@,
{
    let ghost nodes = s.arena.nodes@;
    let ghost g0 = groups@;
    let n = groups.len();
    let mut c = ECounts {
        pats: Vec::new(),
        uses: ETally::new(),
        facts: ETally::new(),
        none: crate::mc_safe::none_flags(0),
        sub: Vec::new(),
    };
    let mut i = 0usize;
    while i < n
        invariant
            terms_ok(s),
            nodes == s.arena.nodes@,
            n == groups@.len(),
            groups_ok(nodes, groups@),
            counts_ok(&c),
        decreases n - i,
    {
        proof {
            assert(group_ok(nodes, groups@[i as int]));
        }
        count_uses(s, &groups[i], &mut c);
        i += 1;
    }
    i = 0;
    while i < n
        invariant
            terms_ok(s),
            nodes == s.arena.nodes@,
            n == groups@.len(),
            groups_ok(nodes, groups@),
            counts_ok(&c),
        decreases n - i,
    {
        proof {
            assert(group_ok(nodes, groups@[i as int]));
        }
        count_facts(s, &groups[i], &mut c);
        i += 1;
    }
    // Taken from the back twice, the groups come out in order.
    let mut rest: Vec<EGroup> = groups;
    let mut back: Vec<EGroup> = Vec::with_capacity(n);
    while let Some(g) = rest.pop()
        invariant
            rest@.len() + back@.len() == g0.len(),
            forall|q: int| 0 <= q < rest@.len() ==> #[trigger] rest@[q] == g0[q],
            forall|q: int| 0 <= q < back@.len() ==> #[trigger] back@[q] == g0[g0.len() - 1 - q],
        ensures
            rest@.len() == 0,
        decreases rest@.len(),
    {
        back.push(g);
    }
    let mut pats: Vec<EPat> = Vec::new();
    let mut rules: Vec<ERule> = Vec::with_capacity(n);
    while let Some(g) = back.pop()
        invariant
            terms_ok(s),
            nodes == s.arena.nodes@,
            groups_ok(nodes, g0),
            counts_ok(&c),
            rules@.len() + back@.len() == g0.len(),
            forall|q: int| 0 <= q < back@.len() ==> #[trigger] back@[q] == g0[g0.len() - 1 - q],
            forall|q: int| 0 <= q < rules@.len() ==> group_of(#[trigger] rules@[q]) == g0[q],
            pats_ok(pats@),
            rules_ok(nodes, pats@, rules@),
        ensures
            back@.len() == 0,
        decreases back@.len(),
    {
        let ghost (p0, r0) = (pats@, rules@);
        proof {
            assert(g == g0[r0.len() as int]);
            assert(group_ok(nodes, g0[r0.len() as int]));
        }
        let w = weights(s, &g, &mut c);
        let r = match plan(s, &mut pats, g, &w) {
            Some(r) => r,
            None => {
                return None;
            },
        };
        rules.push(r);
        proof {
            rules_pats(nodes, p0, pats@, r0);
            assert forall|q: int| 0 <= q < rules@.len() implies rule_ok(
                nodes,
                pats@,
                #[trigger] rules@[q],
            ) && group_of(rules@[q]) == g0[q] by {
                if q < r0.len() {
                    assert(rules@[q] == r0[q]);
                }
            }
        }
    }
    let ghost p1 = pats@;
    open_pats(&mut pats);
    proof {
        rules_pats(nodes, p1, pats@, rules@);
        assert(groups_of(rules@) =~= g0);
    }
    Some((pats, rules))
}

} // verus!
