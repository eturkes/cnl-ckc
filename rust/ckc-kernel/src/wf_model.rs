use crate::k2_term::*;
#[cfg(verus_keep_ghost)]
use crate::mc_model::iset_of_seq;
#[cfg(verus_keep_ghost)]
use crate::mc_order::{sort_unique_canonical, strict};
#[cfg(verus_keep_ghost)]
use crate::wf_eval::passing;
use crate::wf_eval::{EPass, EState};
use crate::wf_join::*;
use crate::wf_rules::*;
use crate::wf_standard::*;
use crate::wf_terms::*;
#[cfg(verus_keep_ghost)]
use ckc_spec::engine::{sort_unique, term_lt as below};
use ckc_spec::term::Term;
#[cfg(verus_keep_ghost)]
use ckc_spec::term::ground;
use ckc_spec::wfm::*;
use vstd::prelude::*;

verus! {

// The true facts in standard order, printed + compared with a proposed list (contract wfc D3, D9).
// --- which facts are true ---
// v = the true entries from `from` on, each once.
pub open spec fn picked(facts: Seq<usize>, st: &EState, from: int, n: int, v: Seq<usize>) -> bool {
    &&& forall|f: int| from <= f < n && #[trigger] st.holds(f) ==> v.contains(facts[f])
    &&& forall|k: int| 0 <= k < v.len() ==> #[trigger] picked_at(facts, st, from, n, v[k])
    &&& forall|k: int, l: int|
        0 <= k < v.len() && 0 <= l < v.len() && #[trigger] v[k] == #[trigger] v[l] ==> k == l
}

pub open spec fn picked_at(facts: Seq<usize>, st: &EState, from: int, n: int, x: usize) -> bool {
    exists|f: int| from <= f < n && #[trigger] facts[f] == x && st.holds(f)
}

pub fn true_facts(j: &EJoin, st: &EState, from: usize) -> (v: Vec<usize>)
    requires
        facts_distinct(j.facts@),
        st.covers(j.facts@.len() as int),
        from <= j.facts@.len(),
    ensures
        picked(j.facts@, st, from as int, j.facts@.len() as int, v@),
{
    let ghost facts = j.facts@;
    let mut v: Vec<usize> = Vec::new();
    let mut f = from;
    while f < j.facts.len()
        invariant
            facts == j.facts@,
            facts_distinct(facts),
            st.covers(facts.len() as int),
            from <= f <= facts.len(),
            picked(facts, st, from as int, f as int, v@),
        decreases facts.len() - f,
    {
        let ghost v0 = v@;
        if st.is(f) {
            v.push(j.facts[f]);
        }
        proof {
            let x = facts[f as int];
            let n1 = f as int + 1;
            assert forall|k: int| 0 <= k < v@.len() implies #[trigger] picked_at(
                facts,
                st,
                from as int,
                n1,
                v@[k],
            ) by {
                if k < v0.len() {
                    assert(picked_at(facts, st, from as int, f as int, v0[k]));
                    let e = choose|e: int|
                        from <= e < f && #[trigger] facts[e] == v0[k] && st.holds(e);
                    assert(facts[e] == v@[k]);
                } else {
                    assert(facts[f as int] == v@[k]);
                }
            }
            assert forall|e: int| from <= e < n1 && #[trigger] st.holds(e) implies v@.contains(
                facts[e],
            ) by {
                if e < f {
                    assert(v0.contains(facts[e]));
                    let k = choose|k: int| 0 <= k < v0.len() && v0[k] == facts[e];
                    assert(v@[k] == facts[e]);
                } else {
                    assert(v@[v0.len() as int] == x);
                }
            }
            assert forall|k: int, l: int|
                0 <= k < v@.len() && 0 <= l < v@.len() && #[trigger] v@[k]
                    == #[trigger] v@[l] implies k == l by {
                if k < v0.len() {
                    assert(picked_at(facts, st, from as int, f as int, v0[k]));
                    assert(v@[k] == v0[k]);
                }
                if l < v0.len() {
                    assert(picked_at(facts, st, from as int, f as int, v0[l]));
                    assert(v@[l] == v0[l]);
                }
            }
        }
        f += 1;
    }
    v
}

// --- their terms are the model ---
// ids = the nodes of the true facts, each once.
pub open spec fn model_ids(facts: Seq<usize>, st: &EState, ids: Seq<usize>) -> bool {
    &&& forall|x: usize| #[trigger]
        ids.contains(x) <==> picked_at(facts, st, 0, facts.len() as int, x)
    &&& ids.no_duplicates()
}

proof fn terms_are(s: &ETerms, facts: Seq<usize>, st: &EState, ids: Seq<usize>, t: Term)
    requires
        facts_ok(s.arena.nodes@, facts),
        model_ids(facts, st, ids),
    ensures
        terms_in(s.arena.nodes@, ids).contains(t) <==> passing(
            s.arena.nodes@,
            facts,
            st,
            EPass::True,
        ).contains(t),
{
    let nodes = s.arena.nodes@;
    let ts = terms_in(nodes, ids);
    let m = passing(nodes, facts, st, EPass::True);
    if ts.contains(t) {
        let k = choose|k: int| 0 <= k < ts.len() && ts[k] == t;
        assert(ids.contains(ids[k]));
        let f = choose|f: int| 0 <= f < facts.len() && #[trigger] facts[f] == ids[k] && st.holds(f);
        assert(term_of(nodes, facts[f]) == t);
    }
    if m.contains(t) {
        let f = choose|f: int|
            0 <= f < facts.len() && term_of(nodes, #[trigger] facts[f]) == t
                && crate::wf_eval::passes(st, EPass::True, f);
        assert(picked_at(facts, st, 0, facts.len() as int, facts[f]));
        assert(ids.contains(facts[f]));
        let k = choose|k: int| 0 <= k < ids.len() && ids[k] == facts[f];
        assert(ts[k] == t);
    }
}

// A sorted list of them prints the model.
pub proof fn rising_model(s: &ETerms, facts: Seq<usize>, st: &EState, ids: Seq<usize>)
    requires
        facts_ok(s.arena.nodes@, facts),
        rising(s.arena.nodes@, ids),
        model_ids(facts, st, ids),
    ensures
        canonical_model(
            terms_in(s.arena.nodes@, ids),
            passing(s.arena.nodes@, facts, st, EPass::True),
        ),
{
    let r = terms_in(s.arena.nodes@, ids);
    let m = passing(s.arena.nodes@, facts, st, EPass::True);
    assert forall|t: Term| #[trigger] r.to_iset().contains(t) <==> m.contains(t) by {
        iset_of_seq(r, t);
        terms_are(s, facts, st, ids, t);
    }
    assert(r.to_iset() =~= m);
}

proof fn strict_once(r: Seq<Term>)
    requires
        strict(r),
    ensures
        r.no_duplicates(),
{
    assert forall|i: int, j: int| 0 <= i < r.len() && 0 <= j < r.len() && i != j implies r[i]
        != r[j] by {
        if i < j {
            assert(below(r[i], r[j]));
            term_lt_irreflexive(r[i]);
        } else {
            assert(below(r[j], r[i]));
            term_lt_irreflexive(r[i]);
        }
    }
}

// The true facts in any order: some list prints the model, as long as they are.
pub proof fn some_model(s: &ETerms, facts: Seq<usize>, st: &EState, ids: Seq<usize>) -> (r: Seq<
    Term,
>)
    requires
        terms_ok(s),
        facts_ok(s.arena.nodes@, facts),
        model_ids(facts, st, ids),
    ensures
        canonical_model(r, passing(s.arena.nodes@, facts, st, EPass::True)),
        r.len() == ids.len(),
{
    let nodes = s.arena.nodes@;
    let ts = terms_in(nodes, ids);
    let m = passing(nodes, facts, st, EPass::True);
    let r = sort_unique(ts);
    sort_unique_canonical(ts);
    assert forall|t: Term| #[trigger] r.to_iset().contains(t) <==> m.contains(t) by {
        iset_of_seq(r, t);
        terms_are(s, facts, st, ids, t);
    }
    assert(r.to_iset() =~= m);
    strict_once(r);
    assert(ts.no_duplicates()) by {
        assert forall|i: int, j: int| 0 <= i < ts.len() && 0 <= j < ts.len() && i != j implies ts[i]
            != ts[j] by {
            if ts[i] == ts[j] {
                assert(ids.contains(ids[i]) && ids.contains(ids[j]));
                same_node(s, ids[i] as int, ids[j] as int);
                assert(ids[i] == ids[j]);
            }
        }
    }
    r.to_set_ensures();
    ts.to_set_ensures();
    assert(r.to_set() =~= ts.to_set());
    r.unique_seq_to_set();
    ts.unique_seq_to_set();
    r
}

// The base + the true entries past it.
pub proof fn ids_join(
    facts: Seq<usize>,
    st: &EState,
    base: Seq<usize>,
    from: int,
    v: Seq<usize>,
    ids: Seq<usize>,
)
    requires
        0 <= from <= facts.len(),
        facts_distinct(facts),
        base_ids(facts, from, base),
        forall|f: int| 0 <= f < from ==> #[trigger] st.holds(f),
        picked(facts, st, from, facts.len() as int, v),
        forall|x: usize| #[trigger] ids.contains(x) <==> base.contains(x) || v.contains(x),
        ids.no_duplicates(),
    ensures
        model_ids(facts, st, ids),
{
    let n = facts.len() as int;
    assert forall|x: usize| #[trigger] ids.contains(x) <==> picked_at(facts, st, 0, n, x) by {
        if base.contains(x) {
            let f = choose|f: int| 0 <= f < from && #[trigger] facts[f] == x;
            assert(st.holds(f));
        }
        if v.contains(x) {
            let k = choose|k: int| 0 <= k < v.len() && v[k] == x;
            assert(picked_at(facts, st, from, n, v[k]));
            let f = choose|f: int| from <= f < n && #[trigger] facts[f] == x && st.holds(f);
            assert(facts[f] == x);
        }
        if picked_at(facts, st, 0, n, x) {
            let f = choose|f: int| 0 <= f < n && #[trigger] facts[f] == x && st.holds(f);
            if f < from {
                assert(base.contains(x));
            } else {
                assert(v.contains(facts[f]));
            }
        }
    }
}

// base = the first `from` facts' nodes, in some order.
pub open spec fn base_ids(facts: Seq<usize>, from: int, base: Seq<usize>) -> bool {
    forall|x: usize| #[trigger]
        base.contains(x) <==> exists|f: int| 0 <= f < from && #[trigger] facts[f] == x
}

// --- printing ---
proof fn lines_push(r: Seq<Term>, x: Term)
    ensures
        lines_bytes(r.push(x)) == lines_bytes(r) + ckc_spec::v1text::term_line(x),
    decreases r.len(),
{
    let p = r.push(x);
    if r.len() == 0 {
        assert(p.drop_first() =~= Seq::empty());
        assert(p[0] == x);
        assert(lines_bytes(p.drop_first()) =~= Seq::empty());
        assert(lines_bytes(p) =~= lines_bytes(r) + ckc_spec::v1text::term_line(x));
    } else {
        assert(p.drop_first() =~= r.drop_first().push(x));
        lines_push(r.drop_first(), x);
        assert(p[0] == r[0]);
        assert(lines_bytes(p) =~= lines_bytes(r) + ckc_spec::v1text::term_line(x));
    }
}

// Entry f's line, kept from the load.
pub open spec fn lines_ok(nodes: Seq<ENode>, facts: Seq<usize>, lines: Seq<Vec<u8>>) -> bool {
    &&& lines.len() <= facts.len()
    &&& forall|f: int|
        0 <= f < lines.len() ==> (#[trigger] lines[f])@ == ckc_spec::v1text::term_line(
            term_of(nodes, facts[f]),
        )
}

pub fn fact_lines(s: &ETerms, facts: &Vec<usize>) -> (lines: Vec<Vec<u8>>)
    requires
        terms_ok(s),
        facts_ok(s.arena.nodes@, facts@),
    ensures
        lines_ok(s.arena.nodes@, facts@, lines@),
        lines@.len() == facts@.len(),
{
    let mut lines: Vec<Vec<u8>> = Vec::with_capacity(facts.len());
    while lines.len() < facts.len()
        invariant
            terms_ok(s),
            facts_ok(s.arena.nodes@, facts@),
            lines_ok(s.arena.nodes@, facts@, lines@),
        decreases facts@.len() - lines@.len(),
    {
        let f = lines.len();
        proof {
            terms_arena(s);
            assert(facts@[f as int] < s.arena.nodes@.len());
            assert(s.arena@[facts@[f as int] as int] == term_of(s.arena.nodes@, facts@[f as int]));
        }
        let line = term_line(&s.arena, facts[f]);
        lines.push(line);
    }
    lines
}

proof fn lines_split(r: Seq<Term>, k: int)
    requires
        0 <= k < r.len(),
    ensures
        lines_bytes(r) == lines_bytes(r.take(k)) + ckc_spec::v1text::term_line(r[k]) + lines_bytes(
            r.skip(k + 1),
        ),
    decreases k,
{
    let first = ckc_spec::v1text::term_line(r[0]);
    let rest = r.drop_first();
    assert(lines_bytes(r) == first + lines_bytes(rest));
    if k == 0 {
        assert(lines_bytes(r.take(0)) =~= Seq::empty());
        assert(r.skip(1) =~= rest);
        assert(lines_bytes(r) =~= lines_bytes(r.take(0)) + first + lines_bytes(r.skip(1)));
    } else {
        lines_split(rest, k - 1);
        assert(r.take(k).drop_first() =~= rest.take(k - 1));
        assert(rest.skip(k) =~= r.skip(k + 1));
        assert(lines_bytes(r.take(k)) == first + lines_bytes(rest.take(k - 1)));
        assert(lines_bytes(r) =~= lines_bytes(r.take(k)) + ckc_spec::v1text::term_line(r[k])
            + lines_bytes(r.skip(k + 1)));
    }
}

// The line read in the text from `at` on: its end, or the byte where the text leaves it.
fn passes_line(list: &Vec<u8>, at: usize, line: &Vec<u8>) -> (r: Result<usize, usize>)
    requires
        at <= list@.len(),
    ensures
        r matches Ok(b) ==> at <= b <= list@.len() && list@.take(b as int) == list@.take(at as int)
            + line@,
        r matches Err(b) ==> {
            &&& at <= b <= list@.len()
            &&& b - at < line@.len()
            &&& list@.take(b as int) == (list@.take(at as int) + line@).take(b as int)
            &&& b < list@.len() ==> list@[b as int] != line@[b - at]
        },
{
    let n = list.len();
    let mut k = 0usize;
    while k < line.len()
        invariant
            n == list@.len(),
            at + k <= n,
            k <= line@.len(),
            forall|q: int| 0 <= q < k ==> list@[at + q] == #[trigger] line@[q],
        decreases line@.len() - k,
    {
        if k == n - at || list[at + k] != line[k] {
            proof {
                same_to(list@, at as int, line@, k as int);
            }
            return Err(at + k);
        }
        k += 1;
    }
    proof {
        same_to(list@, at as int, line@, k as int);
        assert((list@.take(at as int) + line@).take(at + k) =~= list@.take(at as int) + line@);
    }
    Ok(at + k)
}

proof fn same_to(list: Seq<u8>, at: int, line: Seq<u8>, k: int)
    requires
        0 <= at,
        0 <= k <= line.len(),
        at + k <= list.len(),
        forall|q: int| 0 <= q < k ==> list[at + q] == #[trigger] line[q],
    ensures
        list.take(at + k) == (list.take(at) + line).take(at + k),
{
    let b = at + k;
    let w = list.take(at) + line;
    assert forall|q: int| 0 <= q < b implies list.take(b)[q] == w.take(b)[q] by {
        if q >= at {
            assert(list[at + (q - at)] == line[q - at]);
        }
    }
    assert(list.take(b) =~= w.take(b));
}

// How far two texts agree; None = to their common end.
pub fn parting(a: &Vec<u8>, b: &Vec<u8>) -> (r: Option<usize>)
    ensures
        r is None ==> a@ == b@,
        r matches Some(k) ==> a@ != b@ && part_at(a@, b@, k as int),
{
    let mut k = 0usize;
    while k < a.len() && k < b.len() && a[k] == b[k]
        invariant
            k <= a@.len(),
            k <= b@.len(),
            forall|q: int| 0 <= q < k ==> a@[q] == #[trigger] b@[q],
        decreases a@.len() - k,
    {
        k += 1;
    }
    proof {
        assert(a@.take(k as int) =~= b@.take(k as int));
    }
    if k == a.len() && k == b.len() {
        proof {
            assert(a@ =~= b@);
        }
        None
    } else {
        Some(k)
    }
}

// The line that holds byte k (1-based); None = past what a usize counts.
pub fn line_at(a: &Vec<u8>, k: usize) -> (r: Option<usize>)
    requires
        k <= a@.len(),
    ensures
        r matches Some(n) ==> n == 1 + line_feeds(a@.take(k as int)),
{
    let (mut i, mut n) = (0usize, 0usize);
    proof {
        assert(a@.take(0) =~= Seq::empty());
    }
    while i < k
        invariant
            i <= k <= a@.len(),
            n <= i,
            n == line_feeds(a@.take(i as int)),
        decreases k - i,
    {
        proof {
            let t = a@.take(i + 1);
            assert(t.drop_last() =~= a@.take(i as int));
            assert(t.last() == a@[i as int]);
        }
        if a[i] == 10 {
            n += 1;
        }
        i += 1;
    }
    if n == usize::MAX {
        return None;
    }
    Some(n + 1)
}

// Err = how far the list agrees with the printed facts.
pub fn compare(
    s: &ETerms,
    j: &EJoin,
    lines: &Vec<Vec<u8>>,
    order: &Vec<usize>,
    list: &Vec<u8>,
) -> (r: Result<(), usize>)
    requires
        terms_ok(s),
        at_ok(j.facts@, j.at@),
        lines_ok(s.arena.nodes@, j.facts@, lines@),
        rising(s.arena.nodes@, order@),
    ensures
        r is Ok ==> lines_bytes(terms_in(s.arena.nodes@, order@)) == list@,
        r matches Err(b) ==> {
            let right = lines_bytes(terms_in(s.arena.nodes@, order@));
            list@ != right && part_at(list@, right, b as int)
        },
{
    let ghost nodes = s.arena.nodes@;
    let ghost ts = terms_in(nodes, order@);
    let ghost right = lines_bytes(ts);
    let (mut at, mut k) = (0usize, 0usize);
    proof {
        terms_arena(s);
        assert(ts.take(0) =~= Seq::empty());
        assert(list@.take(0) =~= Seq::empty());
        assert(lines_bytes(ts.take(0)) =~= Seq::empty());
    }
    while k < order.len()
        invariant
            terms_ok(s),
            arena_ok(&s.arena),
            nodes == s.arena.nodes@,
            ts == terms_in(nodes, order@),
            at_ok(j.facts@, j.at@),
            lines_ok(nodes, j.facts@, lines@),
            rising(nodes, order@),
            right == lines_bytes(ts),
            k <= order@.len(),
            at <= list@.len(),
            list@.take(at as int) == lines_bytes(ts.take(k as int)),
        decreases order@.len() - k,
    {
        let x = order[k];
        let ghost t = term_of(nodes, x);
        let e = j.entry(x);
        let next = if e >= 1 && e - 1 < lines.len() {
            proof {
                assert(lines@[e - 1]@ == ckc_spec::v1text::term_line(t));
            }
            passes_line(list, at, &lines[e - 1])
        } else {
            proof {
                assert(s.arena@[x as int] == t);
            }
            let line = term_line(&s.arena, x);
            passes_line(list, at, &line)
        };
        match next {
            Err(b) => {
                proof {
                    let line = ckc_spec::v1text::term_line(t);
                    let w = list@.take(at as int) + line;
                    assert(ts[k as int] == t);
                    lines_split(ts, k as int);
                    assert(right == w + lines_bytes(ts.skip(k + 1)));
                    assert(right.take(b as int) =~= w.take(b as int));
                    assert(right[b as int] == w[b as int]);
                    assert(w[b as int] == line[b - at]);
                }
                return Err(b);
            },
            Ok(b) => {
                proof {
                    assert(ts[k as int] == t);
                    assert(ts.take(k + 1) =~= ts.take(k as int).push(t));
                    lines_push(ts.take(k as int), t);
                }
                at = b;
            },
        }
        k += 1;
    }
    proof {
        assert(ts.take(k as int) =~= ts);
        assert(right.take(at as int) =~= right);
        assert(list@.take(list@.len() as int) =~= list@);
    }
    if at != list.len() {
        return Err(at);
    }
    Ok(())
}

} // verus!
