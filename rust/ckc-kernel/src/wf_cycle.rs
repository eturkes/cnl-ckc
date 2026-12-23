use crate::k2_engine::{EBodyItem, EClause};
#[cfg(verus_keep_ghost)]
use crate::k2_engine::{body_item_valid, clause_valid, root_terms, roots_valid};
use crate::k2_term::{ENodeKind, EOrder, ETermArena};
#[cfg(verus_keep_ghost)]
use crate::k2_term::{arena_ok, child_roots_valid, node_ok};
use crate::wf_compile::EStop;
use crate::wf_growth::some_plain;
#[cfg(verus_keep_ghost)]
use crate::wf_load::doc_ok;
use crate::wf_load::{EDoc, read_doc, stop_outcome};
use crate::wf_out::{EPosition, cycle_row, put_edge, put_step};
#[cfg(verus_keep_ghost)]
use crate::wf_out::{cycle_of, entry_shown};
use crate::wf_pair::built_in;
use crate::wf_pairs::{EBuilt, EFault, ERead};
use crate::wf_sorts::{ESorts, sorts_of};
use ckc_spec::wfm::*;
use vstd::prelude::*;

verus! {

// A refusal of the static gate → its row (contract wfc D9): clause ids + positions in the pairs'
// bodies → the ordinals + positions of the documents as written, each document read again. The
// refusal rests on the levels alone; what is proven here is the row's form.
struct ESpot {
    docid: Vec<u8>,
    ordinal: usize,
    item: usize,
    goal: Option<usize>,  // inside a negation
    sources: Vec<usize>,
}

struct EPlace {
    d: usize,
    doc: EDoc,
    at: usize,
}

spec fn placed(x: &EPlace) -> bool {
    &&& doc_ok(&x.doc)
    &&& x.at < x.doc.clauses@.len()
}

// A clause by its id: the last document that starts at or before it, read again unless the spot
// before it stands in the same one.
fn place(docs: &Vec<Vec<u8>>, starts: &Vec<usize>, clause: usize, last: Option<EPlace>) -> (r:
    Option<EPlace>)
    requires
        last matches Some(x) ==> placed(&x),
    ensures
        r matches Some(x) ==> placed(&x),
{
    let mut d = starts.len();
    let mut found = false;
    while d > 0 && !found
        invariant
            d <= starts@.len(),
            found ==> d < starts@.len() && starts@[d as int] <= clause,
        decreases d, !found as int,
    {
        d -= 1;
        found = starts[d] <= clause;
    }
    if !found || d >= docs.len() {
        return None;
    }
    let at = clause - starts[d];
    let held = match last {
        Some(x) => if x.d == d {
            Some(x.doc)
        } else {
            None
        },
        None => None,
    };
    let doc = match held {
        Some(doc) => doc,
        None => match read_doc(&docs[d]) {
            Some(doc) => doc,
            None => {
                return None;
            },
        },
    };
    if at < doc.clauses.len() {
        Some(EPlace { d, doc, at })
    } else {
        None
    }
}

// The body item behind item `at` of the pair: a pair keeps no built-in + no negation of built-ins.
fn item_written(arena: &ETermArena, clause: &EClause, at: usize) -> (r: Option<usize>)
    requires
        arena_ok(arena),
        clause_valid(arena.nodes@, clause),
    ensures
        r matches Some(i) ==> i < clause.body@.len(),
{
    let mut left = at;
    let mut i = 0usize;
    while i < clause.body.len()
        invariant
            arena_ok(arena),
            clause_valid(arena.nodes@, clause),
            i <= clause.body@.len(),
        decreases clause.body@.len() - i,
    {
        assert(body_item_valid(arena.nodes@, &clause.body@[i as int]));
        let kept = match &clause.body[i] {
            EBodyItem::Pos { root } => !built_in(arena, *root),
            EBodyItem::Naf { roots } => some_plain(arena, roots),
        };
        if kept {
            if left == 0 {
                return Some(i);
            }
            left -= 1;
        }
        i += 1;
    }
    None
}

fn goal_written(arena: &ETermArena, roots: &Vec<usize>, at: usize) -> (r: Option<usize>)
    requires
        arena_ok(arena),
        roots_valid(arena.nodes@, roots@),
{
    let mut left = at;
    let mut i = 0usize;
    while i < roots.len()
        invariant
            arena_ok(arena),
            roots_valid(arena.nodes@, roots@),
            i <= roots@.len(),
        decreases roots@.len() - i,
    {
        if !built_in(arena, roots[i]) {
            if left == 0 {
                return Some(i);
            }
            left -= 1;
        }
        i += 1;
    }
    None
}

// The variables at the number positions of a literal, by first occurrence.
fn numbers_of(t: &ESorts, arena: &ETermArena, root: usize) -> (out: Vec<usize>)
    requires
        t.ok(),
        arena_ok(arena),
        root < arena.nodes@.len(),
{
    let mut out: Vec<usize> = Vec::new();
    proof {
        reveal(node_ok);
        assert(node_ok(arena.nodes@, root as int));
    }
    if let ENodeKind::Comp { name, child_roots, .. } = &arena.nodes[root].kind {
        let sorts = sorts_of(t.slot(name, child_roots.len()));
        let mut k = 0usize;
        while k < child_roots.len() && k < sorts.len()
            invariant
                arena_ok(arena),
                child_roots_valid(arena.nodes@, child_roots@),
            decreases child_roots@.len() - k,
        {
            if sorts[k] == 78 {
                if let ENodeKind::Var { key, .. } = &arena.nodes[child_roots[k]].kind {
                    if !listed_in(&out, *key) {
                        out.push(*key);
                    }
                }
            }
            k += 1;
        }
    }
    out
}

fn listed_in(v: &Vec<usize>, x: usize) -> bool {
    let mut k = 0usize;
    while k < v.len()
        decreases v@.len() - k,
    {
        if v[k] == x {
            return true;
        }
        k += 1;
    }
    false
}

fn read_spot(t: &ESorts, p: &EPlace, x: &ERead, number: bool) -> Option<ESpot>
    requires
        t.ok(),
        placed(p),
{
    let clause = &p.doc.clauses[p.at];
    assert(clause_valid(p.doc.arena.nodes@, clause));
    let item = match item_written(&p.doc.arena, clause, x.item) {
        Some(i) => i,
        None => {
            return None;
        },
    };
    assert(body_item_valid(p.doc.arena.nodes@, &clause.body@[item as int]));
    let (goal, sources) = match (&clause.body[item], x.goal) {
        (EBodyItem::Pos { root }, None) => {
            let sources = if number {
                numbers_of(t, &p.doc.arena, *root)
            } else {
                Vec::new()
            };
            (None, sources)
        },
        (EBodyItem::Naf { roots }, Some(g)) => {
            match goal_written(&p.doc.arena, roots, g) {
                Some(g) => (Some(g), Vec::new()),
                None => {
                    return None;
                },
            }
        },
        _ => {
            return None;
        },
    };
    Some(ESpot { docid: p.doc.docid.clone(), ordinal: p.at, item, goal, sources })
}

// The variable a built identity takes, + the first schema goal that binds it.
fn built_spot(p: &EPlace, x: &EBuilt) -> Option<ESpot>
    requires
        placed(p),
{
    let arena = &p.doc.arena;
    let clause = &p.doc.clauses[p.at];
    assert(clause_valid(arena.nodes@, clause));
    let item = match item_written(arena, clause, x.item) {
        Some(i) => i,
        None => {
            return None;
        },
    };
    assert(body_item_valid(arena.nodes@, &clause.body@[item as int]));
    let root = match &clause.body[item] {
        EBodyItem::Pos { root } => *root,
        _ => {
            return None;
        },
    };
    proof {
        reveal(node_ok);
        assert(node_ok(arena.nodes@, root as int));
    }
    // A pair holds each argument twice.
    let at = x.at / 2;
    let kid = match &arena.nodes[root].kind {
        ENodeKind::Comp { child_roots, .. } if at < child_roots.len() => child_roots[at],
        _ => {
            return None;
        },
    };
    match &arena.nodes[kid].kind {
        ENodeKind::Var { key, .. } => {
            let mut sources: Vec<usize> = Vec::new();
            sources.push(*key);
            Some(ESpot { docid: p.doc.docid.clone(), ordinal: p.at, item, goal: None, sources })
        },
        _ => None,
    }
}

// --- the row ---
// A spot's place in the standard order: clause(docid, ordinal), then item(I) before naf(I, J), then
// the sources. An edge's producer = the next spot's clause, so the spots alone order the entries.
fn key_of(x: &ESpot) -> Vec<usize> {
    let mut v: Vec<usize> = Vec::new();
    v.push(x.ordinal);
    match x.goal {
        None => {
            v.push(0);
            v.push(x.item);
        },
        Some(g) => {
            v.push(1);
            v.push(x.item);
            v.push(g);
        },
    }
    let mut k = 0usize;
    while k < x.sources.len()
        decreases x.sources@.len() - k,
    {
        v.push(x.sources[k]);
        k += 1;
    }
    v
}

fn spot_order(x: &ESpot, y: &ESpot) -> EOrder {
    if crate::k4_bytes::less(x.docid.as_slice(), y.docid.as_slice()) {
        return EOrder::Less;
    }
    if crate::k4_bytes::less(y.docid.as_slice(), x.docid.as_slice()) {
        return EOrder::Greater;
    }
    let (a, b) = (key_of(x), key_of(y));
    let mut k = 0usize;
    while k < a.len() && k < b.len()
        decreases a@.len() - k,
    {
        if a[k] < b[k] {
            return EOrder::Less;
        }
        if a[k] > b[k] {
            return EOrder::Greater;
        }
        k += 1;
    }
    if a.len() < b.len() {
        EOrder::Less
    } else if a.len() == b.len() {
        EOrder::Equal
    } else {
        EOrder::Greater
    }
}

// The cycle read from a on comes before the one read from b on.
fn turn_before(v: &Vec<ESpot>, a: usize, b: usize) -> bool {
    let n = v.len();
    let (mut i, mut j) = (a, b);
    let mut k = 0usize;
    while k < n && i < n && j < n
        invariant
            n == v@.len(),
        decreases n - k,
    {
        match spot_order(&v[i], &v[j]) {
            EOrder::Less => {
                return true;
            },
            EOrder::Greater => {
                return false;
            },
            EOrder::Equal => {},
        }
        i = after(i, n);
        j = after(j, n);
        k += 1;
    }
    false
}

fn after(i: usize, n: usize) -> (r: usize)
    requires
        i < n,
    ensures
        r < n,
{
    if i + 1 < n {
        i + 1
    } else {
        0
    }
}

fn row_of(negative: bool, v: &Vec<ESpot>) -> (o: EWfOutcome)
    requires
        v@.len() > 0,
    ensures
        load_ends(o),
{
    let n = v.len();
    let mut i = 0usize;
    let mut a = 1usize;
    while a < n
        invariant
            n == v@.len(),
            i < n,
        decreases n - a,
    {
        if turn_before(v, a, i) {
            i = a;
        }
        a += 1;
    }
    let mut arena = crate::k2_reject::empty_arena();
    let mut es: Vec<usize> = Vec::new();
    let mut k = 0usize;
    while k < n
        invariant
            n == v@.len(),
            i < n,
            arena_ok(&arena),
            roots_valid(arena.nodes@, es@),
            forall|q: int|
                0 <= q < es@.len() ==> entry_shown(
                    negative,
                    arena.nodes@[#[trigger] es@[q] as int].term@,
                ),
        decreases n - k,
    {
        let x = &v[i];
        let y = &v[after(i, n)];
        let ghost b = arena.nodes@;
        let ghost e0 = es@;
        let e = if negative {
            let at = match x.goal {
                Some(g) => EPosition::Naf(x.item, g),
                None => EPosition::Item(x.item),
            };
            put_edge(&mut arena, &x.docid, x.ordinal, &at, &y.docid, y.ordinal)
        } else {
            put_step(&mut arena, &x.docid, x.ordinal, x.item, &x.sources)
        };
        proof {
            assert forall|q: int| 0 <= q < e0.len() implies entry_shown(
                negative,
                arena.nodes@[#[trigger] e0[q] as int].term@,
            ) by {
                assert(arena.nodes@[e0[q] as int] == b[e0[q] as int]);
            }
        }
        es.push(e);
        i = after(i, n);
        k += 1;
    }
    let ghost ts = root_terms(arena.nodes@, es@);
    let o = EWfOutcome::Refused(cycle_row(arena, negative, &es));
    proof {
        let r = Row::Refused(cycle_of(negative, ts));
        assert(load_row(r));
        assert(carries(o, r));
    }
    o
}

fn read_spots(
    t: &ESorts,
    docs: &Vec<Vec<u8>>,
    starts: &Vec<usize>,
    v: &Vec<ERead>,
    number: bool,
) -> Option<Vec<ESpot>>
    requires
        t.ok(),
{
    let mut out: Vec<ESpot> = Vec::new();
    let mut last: Option<EPlace> = None;
    let mut k = 0usize;
    while k < v.len()
        invariant
            t.ok(),
            last matches Some(x) ==> placed(&x),
        decreases v@.len() - k,
    {
        let p = match place(docs, starts, v[k].clause, last) {
            Some(p) => p,
            None => {
                return None;
            },
        };
        match read_spot(t, &p, &v[k], number) {
            Some(x) => {
                out.push(x);
            },
            None => {
                return None;
            },
        }
        last = Some(p);
        k += 1;
    }
    Some(out)
}

fn built_spots(docs: &Vec<Vec<u8>>, starts: &Vec<usize>, v: &Vec<EBuilt>) -> Option<Vec<ESpot>> {
    let mut out: Vec<ESpot> = Vec::new();
    let mut last: Option<EPlace> = None;
    let mut k = 0usize;
    while k < v.len()
        invariant
            last matches Some(x) ==> placed(&x),
        decreases v@.len() - k,
    {
        let p = match place(docs, starts, v[k].clause, last) {
            Some(p) => p,
            None => {
                return None;
            },
        };
        match built_spot(&p, &v[k]) {
            Some(x) => {
                out.push(x);
            },
            None => {
                return None;
            },
        }
        last = Some(p);
        k += 1;
    }
    Some(out)
}

pub fn gate_outcome(t: &ESorts, docs: &Vec<Vec<u8>>, starts: &Vec<usize>, e: EFault) -> (o:
    EWfOutcome)
    requires
        t.ok(),
    ensures
        load_ends(o),
{
    let (negative, spots) = match e {
        EFault::Stop(e) => {
            return stop_outcome(e);
        },
        EFault::Negative(v) => (true, read_spots(t, docs, starts, &v, false)),
        EFault::Number(v) => (false, read_spots(t, docs, starts, &v, true)),
        EFault::Identity(v) => (false, built_spots(docs, starts, &v)),
    };
    if let Some(v) = spots {
        if v.len() > 0 {
            return row_of(negative, &v);
        }
    }
    stop_outcome(EStop::Unsettled)
}

} // verus!
