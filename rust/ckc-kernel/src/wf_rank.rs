use crate::k2_term::*;
use crate::wf_check::*;
use crate::wf_eval::*;
use crate::wf_inst::*;
use crate::wf_join::*;
use crate::wf_rules::*;
use crate::wf_run::*;
use crate::wf_terms::*;
use ckc_spec::wfm::EResource;
use vstd::prelude::*;

verus! {

// The finder (contract wfc D4): proposes a status + a rank per fact from `lo` on by the alternating
// fixpoint over the instances from `ilo` on; the facts below keep what they have. It proves nothing:
// `wf_verdict::check` grades every proposal, so a defect here = an unsettled outcome, never a wrong
// one.
pub struct EFinder {
    pub st: EState,
    pub lo: usize,
    pub why: Vec<(usize, usize)>,  // per fact from lo on its instance + which head | insts + the patient's clause
    pub now: usize,  // the next rank
}

// Fact from `lo` on ↦ the instances with a positive that reads it, as chains of entries.
struct EOcc {
    lo: usize,
    first: Vec<usize>,  // 0 = none | 1 + the newest entry
    next: Vec<usize>,
    who: Vec<usize>,  // counted from ilo
}

spec fn occ_ok(o: &EOcc, lo: int, n: int, ni: int) -> bool {
    &&& o.lo == lo
    &&& o.first@.len() == n - lo
    &&& o.next@.len() == o.who@.len()
    &&& forall|f: int| 0 <= f < n - lo ==> #[trigger] o.first@[f] <= o.who@.len()
    &&& forall|e: int| 0 <= e < o.who@.len() ==> #[trigger] o.next@[e] <= e
    &&& forall|e: int| 0 <= e < o.who@.len() ==> #[trigger] o.who@[e] < ni
}

spec fn finder_ok(x: &EFinder, lo: int, n: int) -> bool {
    &&& x.lo == lo
    &&& x.st.covers(n)
    &&& x.st.low <= lo <= n
    &&& x.why@.len() == n - lo
}

spec fn reads_in(insts: Seq<EInst>, n: int) -> bool {
    forall|i: int, p: int|
        0 <= i < insts.len() && 0 <= p < insts[i].from@.len() ==> #[trigger] insts[i].from@[p] < n
}

spec fn queue_ok(queue: Seq<usize>, ni: int) -> bool {
    forall|q: int| 0 <= q < queue.len() ==> #[trigger] queue[q] < ni
}

proof fn world_reads(s: &ETerms, pats: Seq<EPat>, rules: Seq<ERule>, j: &EJoin, insts: Seq<EInst>)
    requires
        world_ok(s, pats, rules, j, insts),
    ensures
        reads_in(insts, j.facts@.len() as int),
{
    world_parts(s, pats, rules, j, insts);
    assert forall|i: int, p: int|
        0 <= i < insts.len() && 0 <= p < insts[i].from@.len() implies #[trigger] insts[i].from@[p]
        < j.facts@.len() by {
        assert(inst_ok(s.arena.nodes@, rules, j.facts@, insts[i]));
    }
}

fn filled(n: usize, x: usize) -> (v: Vec<usize>)
    ensures
        v@.len() == n,
        forall|i: int| 0 <= i < n ==> v@[i] == x,
{
    let mut v: Vec<usize> = Vec::with_capacity(n);
    while v.len() < n
        invariant
            v@.len() <= n,
            forall|i: int| 0 <= i < v@.len() ==> v@[i] == x,
        decreases n - v@.len(),
    {
        v.push(x);
    }
    v
}

fn occurrences(insts: &Vec<EInst>, ilo: usize, lo: usize, n: usize) -> (o: EOcc)
    requires
        reads_in(insts@, n as int),
        ilo <= insts@.len(),
        lo <= n,
    ensures
        occ_ok(&o, lo as int, n as int, insts@.len() - ilo),
{
    let mut o = EOcc { lo, first: filled(n - lo, 0), next: Vec::new(), who: Vec::new() };
    let mut i = ilo;
    while i < insts.len()
        invariant
            ilo <= i <= insts@.len(),
            lo <= n,
            reads_in(insts@, n as int),
            occ_ok(&o, lo as int, n as int, insts@.len() - ilo),
        decreases insts@.len() - i,
    {
        let from = &insts[i].from;
        let mut p = 0usize;
        while p < from.len()
            invariant
                ilo <= i < insts@.len(),
                lo <= n,
                from@ == insts@[i as int].from@,
                p <= from@.len(),
                reads_in(insts@, n as int),
                occ_ok(&o, lo as int, n as int, insts@.len() - ilo),
            decreases from@.len() - p,
        {
            let f = from[p];
            assert(insts@[i as int].from@[p as int] < n);
            if f >= lo && o.who.len() < usize::MAX {
                let old_first = o.first[f - lo];
                o.next.push(old_first);
                o.who.push(i - ilo);
                o.first.set(f - lo, o.who.len());
            }
            p += 1;
        }
        i += 1;
    }
    o
}

// How many positives of the instance read a fact that is not true.
fn unmet_true(i: &EInst, st: &EState) -> (c: usize)
    requires
        forall|p: int| 0 <= p < i.from@.len() ==> #[trigger] i.from@[p] < st.low + st.tr@.len(),
    ensures
        c <= i.from@.len(),
{
    let mut c = 0usize;
    let mut p = 0usize;
    while p < i.from.len()
        invariant
            c <= p <= i.from@.len(),
            forall|p: int| 0 <= p < i.from@.len() ==> #[trigger] i.from@[p] < st.low + st.tr@.len(),
        decreases i.from@.len() - p,
    {
        if !st.is(i.from[p]) {
            c += 1;
        }
        p += 1;
    }
    c
}

// How many read a fact from lo on that is not marked.
fn unmet(i: &EInst, lo: usize, marked: &Vec<bool>) -> (c: usize)
    requires
        forall|p: int| 0 <= p < i.from@.len() ==> #[trigger] i.from@[p] < lo + marked@.len(),
    ensures
        c <= i.from@.len(),
{
    let mut c = 0usize;
    let mut p = 0usize;
    while p < i.from.len()
        invariant
            c <= p <= i.from@.len(),
            forall|p: int| 0 <= p < i.from@.len() ==> #[trigger] i.from@[p] < lo + marked@.len(),
        decreases i.from@.len() - p,
    {
        let f = i.from[p];
        if f >= lo && !marked[f - lo] {
            c += 1;
        }
        p += 1;
    }
    c
}

// One fact marked: the instances that wait for it alone join the queue.
fn mark(
    o: &EOcc,
    f: usize,
    cnt: &mut Vec<usize>,
    queue: &mut Vec<usize>,
    Ghost(lo): Ghost<int>,
    Ghost(n): Ghost<int>,
)
    requires
        occ_ok(o, lo, n, old(cnt)@.len() as int),
        lo <= f < n,
        queue_ok(old(queue)@, old(cnt)@.len() as int),
    ensures
        final(cnt)@.len() == old(cnt)@.len(),
        queue_ok(final(queue)@, final(cnt)@.len() as int),
        final(queue)@.len() >= old(queue)@.len(),
{
    let mut x = o.first[f - o.lo];
    while x > 0
        invariant
            occ_ok(o, lo, n, cnt@.len() as int),
            cnt@.len() == old(cnt)@.len(),
            x <= o.who@.len(),
            queue_ok(queue@, cnt@.len() as int),
            queue@.len() >= old(queue)@.len(),
        decreases x,
    {
        let i = o.who[x - 1];
        let c = cnt[i];
        if c > 0 && c < usize::MAX {
            cnt.set(i, c - 1);
            if c == 1 {
                queue.push(i);
            }
        }
        x = o.next[x - 1];
    }
}

fn head_entry(j: &EJoin, node: usize) -> (r: Option<usize>)
    requires
        at_ok(j.facts@, j.at@),
    ensures
        r matches Some(f) ==> f < j.facts@.len(),
{
    let e = j.entry(node);
    if e == 0 {
        None
    } else {
        Some(e - 1)
    }
}

// Some head of the instance is still open.
fn any_open(j: &EJoin, i: &EInst, x: &EFinder, Ghost(lo): Ghost<int>) -> (r: bool)
    requires
        at_ok(j.facts@, j.at@),
        finder_ok(x, lo, j.facts@.len() as int),
{
    let mut h = 0usize;
    while h < i.heads.len()
        invariant
            h <= i.heads@.len(),
            at_ok(j.facts@, j.at@),
            finder_ok(x, lo, j.facts@.len() as int),
        decreases i.heads@.len() - h,
    {
        if let Some(f) = head_entry(j, i.heads[h]) {
            if x.st.is_open(f) {
                return true;
            }
        }
        h += 1;
    }
    false
}

// Whether some negation of the instance has a witness among the facts that pass.
fn some_witness(
    s: &mut ETerms,
    pats: &Vec<EPat>,
    rules: &Vec<ERule>,
    j: &EJoin,
    st: &EState,
    i: &EInst,
    pass: EPass,
    fuel: &mut usize,
) -> (r: Result<bool, EResource>)
    requires
        terms_ok(old(s)),
        crate::wf_plan::rules_ok(old(s).arena.nodes@, pats@, rules@),
        solver_ok(old(s).arena.nodes@, pats@, j, st),
        inst_ok(old(s).arena.nodes@, rules@, j.facts@, *i),
    ensures
        grown(old(s), final(s)),
{
    let ghost s0 = *s;
    proof {
        grown_refl(s);
    }
    let r = &rules[i.rule];
    let mut k = 0usize;
    while k < r.nafs.len()
        invariant
            s0 == *old(s),
            grown(&s0, s),
            terms_ok(s),
            terms_ok(&s0),
            *r == rules@[i.rule as int],
            i.rule < rules@.len(),
            crate::wf_plan::rules_ok(s0.arena.nodes@, pats@, rules@),
            solver_ok(s0.arena.nodes@, pats@, j, st),
            inst_ok(s0.arena.nodes@, rules@, j.facts@, *i),
            k <= r.nafs@.len(),
        decreases r.nafs@.len() - k,
    {
        let ghost s1 = *s;
        proof {
            solver_grow(&s0, s, pats@, rules@, j, st, *i);
        }
        let found = finds(s, pats, rules, j, st, i, k, pass, fuel);
        proof {
            grown_trans(&s0, &s1, s);
        }
        match found {
            Err(e) => {
                return Err(e);
            },
            Ok(true) => {
                return Ok(true);
            },
            Ok(false) => {},
        }
        k += 1;
    }
    Ok(false)
}

// The consequences of what is settled: each instance that fires settles its open heads at one rank.
fn stage_true(
    s: &mut ETerms,
    pats: &Vec<EPat>,
    rules: &Vec<ERule>,
    j: &EJoin,
    insts: &Vec<EInst>,
    ilo: usize,
    o: &EOcc,
    x: &mut EFinder,
    fuel: &mut usize,
    Ghost(lo): Ghost<int>,
) -> (r: Result<bool, EResource>)
    requires
        world_ok(old(s), pats@, rules@, j, insts@),
        j.n == j.facts@.len(),
        ilo <= insts@.len(),
        occ_ok(o, lo, j.facts@.len() as int, insts@.len() - ilo),
        finder_ok(old(x), lo, j.facts@.len() as int),
    ensures
        grown(old(s), final(s)),
        finder_ok(final(x), lo, j.facts@.len() as int),
{
    let ghost s0 = *s;
    let ghost n = j.facts@.len() as int;
    let all = insts.len();
    let ni = all - ilo;
    let mut some = false;
    let mut cnt: Vec<usize> = Vec::with_capacity(ni);
    let mut queue: Vec<usize> = Vec::new();
    proof {
        world_parts(s, pats@, rules@, j, insts@);
        world_reads(s, pats@, rules@, j, insts@);
        grown_refl(s);
    }
    while cnt.len() < ni
        invariant
            all == insts@.len(),
            ilo + ni == all,
            cnt@.len() <= ni,
            reads_in(insts@, n),
            finder_ok(x, lo, n),
            queue_ok(queue@, cnt@.len() as int),
        decreases ni - cnt@.len(),
    {
        let k = cnt.len();
        let i = ilo + k;
        proof {
            assert forall|p: int|
                0 <= p < insts@[i as int].from@.len() implies #[trigger] insts@[i as int].from@[p]
                < x.st.low + x.st.tr@.len() by {}
        }
        let c = unmet_true(&insts[i], &x.st);
        cnt.push(c);
        if c == 0 {
            queue.push(k);
        }
    }
    let mut at = 0usize;
    let mut left = usize::MAX;
    while at < queue.len() && left > 0
        invariant
            s0 == *old(s),
            grown(&s0, s),
            terms_ok(s),
            world_ok(&s0, pats@, rules@, j, insts@),
            j.n == j.facts@.len(),
            n == j.facts@.len(),
            all == insts@.len(),
            ilo + ni == all,
            cnt@.len() == ni,
            occ_ok(o, lo, n, ni as int),
            finder_ok(x, lo, n),
            at <= queue@.len(),
            queue_ok(queue@, ni as int),
        decreases left,
    {
        left -= 1;
        let k = queue[at];
        let i = ilo + k;
        at += 1;
        let ghost s1 = *s;
        proof {
            world_grow(&s0, s, pats@, rules@, j, insts@);
            world_parts(s, pats@, rules@, j, insts@);
        }
        if any_open(j, &insts[i], x, Ghost(lo)) {
            let now = x.now;
            let bad = some_witness(
                s,
                pats,
                rules,
                j,
                &x.st,
                &insts[i],
                EPass::NotFalseBelow(now),
                fuel,
            );
            proof {
                grown_trans(&s0, &s1, s);
            }
            match bad {
                Err(e) => {
                    return Err(e);
                },
                Ok(true) => {},
                Ok(false) => {
                    if x.now >= usize::MAX - 1 {
                        return Err(EResource::Work);
                    }
                    some = true;
                    fire(j, &insts[i], i, o, x, &mut cnt, &mut queue, Ghost(lo));
                    x.now = now + 1;
                },
            }
        }
    }
    Ok(some)
}

fn fire(
    j: &EJoin,
    inst: &EInst,
    i: usize,
    o: &EOcc,
    x: &mut EFinder,
    cnt: &mut Vec<usize>,
    queue: &mut Vec<usize>,
    Ghost(lo): Ghost<int>,
)
    requires
        at_ok(j.facts@, j.at@),
        finder_ok(old(x), lo, j.facts@.len() as int),
        occ_ok(o, lo, j.facts@.len() as int, old(cnt)@.len() as int),
        queue_ok(old(queue)@, old(cnt)@.len() as int),
    ensures
        finder_ok(final(x), lo, j.facts@.len() as int),
        final(cnt)@.len() == old(cnt)@.len(),
        queue_ok(final(queue)@, final(cnt)@.len() as int),
        final(queue)@.len() >= old(queue)@.len(),
{
    let ghost n = j.facts@.len() as int;
    let now = x.now;
    let mut h = 0usize;
    while h < inst.heads.len()
        invariant
            h <= inst.heads@.len(),
            at_ok(j.facts@, j.at@),
            n == j.facts@.len(),
            finder_ok(x, lo, n),
            cnt@.len() == old(cnt)@.len(),
            occ_ok(o, lo, n, cnt@.len() as int),
            queue_ok(queue@, cnt@.len() as int),
            queue@.len() >= old(queue)@.len(),
        decreases inst.heads@.len() - h,
    {
        if let Some(f) = head_entry(j, inst.heads[h]) {
            if f >= x.lo && x.st.is_open(f) {
                x.st.put(f, true, now);
                x.why.set(f - x.lo, (i, h));
                mark(o, f, cnt, queue, Ghost(lo), Ghost(n));
            }
        }
        h += 1;
    }
}

// Some positive of the instance reads a fact settled false.
fn reads_settled_false(i: &EInst, st: &EState) -> (r: bool)
    requires
        forall|p: int| 0 <= p < i.from@.len() ==> #[trigger] i.from@[p] < st.low + st.tr@.len(),
        st.rk@.len() == st.tr@.len(),
{
    let mut p = 0usize;
    while p < i.from.len()
        invariant
            p <= i.from@.len(),
            forall|p: int| 0 <= p < i.from@.len() ==> #[trigger] i.from@[p] < st.low + st.tr@.len(),
            st.rk@.len() == st.tr@.len(),
        decreases i.from@.len() - p,
    {
        let f = i.from[p];
        if !st.is(f) && st.rank(f) < usize::MAX {
            return true;
        }
        p += 1;
    }
    false
}

// The greatest unfounded set: the open facts no live instance can still reach settle false at one
// rank.
fn stage_false(
    s: &mut ETerms,
    pats: &Vec<EPat>,
    rules: &Vec<ERule>,
    j: &EJoin,
    insts: &Vec<EInst>,
    ilo: usize,
    o: &EOcc,
    x: &mut EFinder,
    fuel: &mut usize,
    Ghost(lo): Ghost<int>,
) -> (r: Result<bool, EResource>)
    requires
        world_ok(old(s), pats@, rules@, j, insts@),
        j.n == j.facts@.len(),
        ilo <= insts@.len(),
        occ_ok(o, lo, j.facts@.len() as int, insts@.len() - ilo),
        finder_ok(old(x), lo, j.facts@.len() as int),
    ensures
        grown(old(s), final(s)),
        finder_ok(final(x), lo, j.facts@.len() as int),
{
    let ghost s0 = *s;
    let ghost n = j.facts@.len() as int;
    let all = insts.len();
    let ni = all - ilo;
    let mut maybe = true_from(x, j.facts.len(), Ghost(lo));
    let mut cnt: Vec<usize> = Vec::with_capacity(ni);
    let mut queue: Vec<usize> = Vec::new();
    proof {
        world_parts(s, pats@, rules@, j, insts@);
        world_reads(s, pats@, rules@, j, insts@);
        grown_refl(s);
    }
    while cnt.len() < ni
        invariant
            s0 == *old(s),
            grown(&s0, s),
            terms_ok(s),
            world_ok(&s0, pats@, rules@, j, insts@),
            j.n == j.facts@.len(),
            n == j.facts@.len(),
            all == insts@.len(),
            ilo + ni == all,
            cnt@.len() <= ni,
            reads_in(insts@, n),
            finder_ok(x, lo, n),
            maybe@.len() == n - lo,
            queue_ok(queue@, cnt@.len() as int),
        decreases ni - cnt@.len(),
    {
        let k = cnt.len();
        let i = ilo + k;
        let ghost s1 = *s;
        proof {
            world_grow(&s0, s, pats@, rules@, j, insts@);
            world_parts(s, pats@, rules@, j, insts@);
            assert forall|p: int|
                0 <= p < insts@[i as int].from@.len() implies #[trigger] insts@[i as int].from@[p]
                < n by {}
        }
        let mut dead = !any_open(j, &insts[i], x, Ghost(lo)) || reads_settled_false(
            &insts[i],
            &x.st,
        );
        if !dead {
            let now = x.now;
            let found = some_witness(
                s,
                pats,
                rules,
                j,
                &x.st,
                &insts[i],
                EPass::TrueBelow(now),
                fuel,
            );
            proof {
                grown_trans(&s0, &s1, s);
            }
            match found {
                Err(e) => {
                    return Err(e);
                },
                Ok(b) => {
                    dead = b;
                },
            }
        }
        let c = if dead {
            usize::MAX
        } else {
            unmet(&insts[i], x.lo, &maybe)
        };
        cnt.push(c);
        if c == 0 {
            queue.push(k);
        }
    }
    reach(j, insts, ilo, o, &mut maybe, &mut cnt, &mut queue, Ghost(lo));
    let mut some = false;
    let now = x.now;
    let end = j.facts.len();
    let mut m = 0usize;
    while m < maybe.len()
        invariant
            end == n,
            finder_ok(x, lo, n),
            maybe@.len() == n - lo,
        decreases maybe@.len() - m,
    {
        let f = x.lo + m;
        if !maybe[m] && x.st.is_open(f) {
            x.st.put(f, false, now);
            some = true;
        }
        m += 1;
    }
    if some {
        if x.now >= usize::MAX - 1 {
            return Err(EResource::Work);
        }
        x.now = now + 1;
    }
    Ok(some)
}

// Per fact from lo on whether it is true.
fn true_from(x: &EFinder, n: usize, Ghost(lo): Ghost<int>) -> (v: Vec<bool>)
    requires
        finder_ok(x, lo, n as int),
    ensures
        v@.len() == n - lo,
{
    let m = x.why.len();
    let mut v: Vec<bool> = Vec::with_capacity(m);
    while v.len() < m
        invariant
            m == n - lo,
            v@.len() <= m,
            finder_ok(x, lo, n as int),
        decreases m - v@.len(),
    {
        let b = x.st.is(x.lo + v.len());
        v.push(b);
    }
    v
}

fn reach(
    j: &EJoin,
    insts: &Vec<EInst>,
    ilo: usize,
    o: &EOcc,
    maybe: &mut Vec<bool>,
    cnt: &mut Vec<usize>,
    queue: &mut Vec<usize>,
    Ghost(lo): Ghost<int>,
)
    requires
        at_ok(j.facts@, j.at@),
        0 <= lo,
        ilo <= insts@.len(),
        old(maybe)@.len() == j.facts@.len() - lo,
        old(cnt)@.len() == insts@.len() - ilo,
        occ_ok(o, lo, j.facts@.len() as int, insts@.len() - ilo),
        queue_ok(old(queue)@, insts@.len() - ilo),
    ensures
        final(maybe)@.len() == j.facts@.len() - lo,
{
    let ghost n = j.facts@.len() as int;
    let all = insts.len();
    let mut at = 0usize;
    let mut left = usize::MAX;
    while at < queue.len() && left > 0
        invariant
            at_ok(j.facts@, j.at@),
            n == j.facts@.len(),
            0 <= lo,
            all == insts@.len(),
            ilo <= all,
            maybe@.len() == n - lo,
            cnt@.len() == insts@.len() - ilo,
            occ_ok(o, lo, n, insts@.len() - ilo),
            at <= queue@.len(),
            queue_ok(queue@, insts@.len() - ilo),
        decreases left,
    {
        left -= 1;
        let i = queue[at];
        at += 1;
        let inst = &insts[ilo + i];
        let mut h = 0usize;
        while h < inst.heads.len()
            invariant
                h <= inst.heads@.len(),
                at_ok(j.facts@, j.at@),
                n == j.facts@.len(),
                0 <= lo,
                all == insts@.len(),
                ilo <= all,
                maybe@.len() == n - lo,
                cnt@.len() == insts@.len() - ilo,
                occ_ok(o, lo, n, insts@.len() - ilo),
                at <= queue@.len(),
                queue_ok(queue@, insts@.len() - ilo),
            decreases inst.heads@.len() - h,
        {
            if let Some(f) = head_entry(j, inst.heads[h]) {
                if f >= o.lo && !maybe[f - o.lo] {
                    maybe.set(f - o.lo, true);
                    mark(o, f, cnt, queue, Ghost(lo), Ghost(n));
                }
            }
            h += 1;
        }
    }
}

fn spend(fuel: &mut usize, x: usize) -> bool {
    if *fuel < x {
        *fuel = 0;
        return false;
    }
    *fuel -= x;
    true
}

// The proposal over the statuses given: the patient's clauses at the first rank, then stage by stage.
pub fn settle(
    s: &mut ETerms,
    pats: &Vec<EPat>,
    rules: &Vec<ERule>,
    j: &EJoin,
    lo: usize,
    insts: &Vec<EInst>,
    ilo: usize,
    own: &Vec<usize>,
    st: EState,
    now: usize,
    fuel: &mut usize,
) -> (r: Result<EFinder, EResource>)
    requires
        world_ok(old(s), pats@, rules@, j, insts@),
        j.n == j.facts@.len(),
        st.covers(j.facts@.len() as int),
        st.low <= lo <= j.facts@.len(),
        ilo <= insts@.len(),
    ensures
        grown(old(s), final(s)),
        r matches Ok(x) ==> x.st.covers(j.facts@.len() as int),
{
    let ghost s0 = *s;
    let n = j.facts.len();
    proof {
        world_parts(s, pats@, rules@, j, insts@);
        world_reads(s, pats@, rules@, j, insts@);
        grown_refl(s);
    }
    if now >= usize::MAX - 2 {
        return Err(EResource::Work);
    }
    let mut why: Vec<(usize, usize)> = Vec::with_capacity(n - lo);
    while why.len() < n - lo
        invariant
            lo <= n,
            why@.len() <= n - lo,
        decreases n - lo - why@.len(),
    {
        why.push((usize::MAX, 0));
    }
    let mut x = EFinder { st, lo, why, now: now + 1 };
    let mut k = 0usize;
    while k < own.len()
        invariant
            at_ok(j.facts@, j.at@),
            finder_ok(&x, lo as int, j.facts@.len() as int),
            k <= own@.len(),
        decreases own@.len() - k,
    {
        if let Some(f) = head_entry(j, own[k]) {
            if f >= x.lo && !x.st.is(f) && k < usize::MAX - insts.len() {
                x.st.put(f, true, now);
                x.why.set(f - x.lo, (insts.len() + k, 0));
            }
        }
        k += 1;
    }
    let o = occurrences(insts, ilo, lo, n);
    let mut left = n;
    while left > 0
        invariant
            s0 == *old(s),
            grown(&s0, s),
            terms_ok(s),
            world_ok(&s0, pats@, rules@, j, insts@),
            j.n == j.facts@.len(),
            n == j.facts@.len(),
            ilo <= insts@.len(),
            occ_ok(&o, lo as int, n as int, insts@.len() - ilo),
            finder_ok(&x, lo as int, n as int),
        decreases left,
    {
        left -= 1;
        // Each turn passes the open instances + facts, so a long ladder of negations counts too.
        if !spend(fuel, insts.len() - ilo) || !spend(fuel, n - lo) {
            return Err(EResource::Work);
        }
        let ghost s1 = *s;
        proof {
            world_grow(&s0, s, pats@, rules@, j, insts@);
        }
        let a = match stage_true(
            s,
            pats,
            rules,
            j,
            insts,
            ilo,
            &o,
            &mut x,
            fuel,
            Ghost(lo as int),
        ) {
            Ok(b) => b,
            Err(e) => {
                proof {
                    grown_trans(&s0, &s1, s);
                }
                return Err(e);
            },
        };
        let ghost s2 = *s;
        proof {
            grown_trans(&s0, &s1, s);
            world_grow(&s0, s, pats@, rules@, j, insts@);
        }
        let b = match stage_false(
            s,
            pats,
            rules,
            j,
            insts,
            ilo,
            &o,
            &mut x,
            fuel,
            Ghost(lo as int),
        ) {
            Ok(b) => b,
            Err(e) => {
                proof {
                    grown_trans(&s0, &s2, s);
                }
                return Err(e);
            },
        };
        proof {
            grown_trans(&s0, &s2, s);
        }
        if !a && !b {
            return Ok(x);
        }
    }
    Ok(x)
}

} // verus!
