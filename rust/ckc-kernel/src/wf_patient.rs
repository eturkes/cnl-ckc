use crate::k2_engine::EClause;
#[cfg(verus_keep_ghost)]
use crate::k2_engine::{body_items_view, clause_valid, clause_view, db_valid, db_view};
use crate::k2_term::*;
use crate::mc_g1::{indicator_named, name_is};
#[cfg(verus_keep_ghost)]
use crate::mc_patient::clause_names;
#[cfg(verus_keep_ghost)]
use crate::mc_subst::apply_of_ground;
#[cfg(verus_keep_ghost)]
use crate::wf_abs::letters;
use crate::wf_compile::EStop;
use crate::wf_load::*;
use crate::wf_names::*;
#[cfg(verus_keep_ghost)]
use crate::wf_rename::*;
use crate::wf_sorts::sorts_of;
use crate::wf_terms::*;
#[cfg(verus_keep_ghost)]
use crate::wf_verdict::owns;
#[cfg(verus_keep_ghost)]
use ckc_spec::engine::{fact_clause, occurs};
use ckc_spec::model::*;
#[cfg(verus_keep_ghost)]
use ckc_spec::replay::{db_of, doc_db};
use ckc_spec::term::Term;
#[cfg(verus_keep_ghost)]
use ckc_spec::term::ground;
use ckc_spec::v1text::{DocClause, DocFile};
#[cfg(verus_keep_ghost)]
use ckc_spec::v1text::{indicator, indicator_count};
use ckc_spec::wfm::*;
use vstd::prelude::*;

verus! {

// The patient suffix of a call (contract wfc D1, D9): every document, then every direct fact
// decodes; then clause by clause admission; then each fact's node in the store.
pub struct EParts {
    pub docs: Vec<EDoc>,
    pub arena: ETermArena,
    pub roots: Vec<usize>,  // the direct facts
}

pub open spec fn docs_of(docs: Seq<EDoc>) -> Seq<DocFile> {
    docs.map_values(|x: EDoc| x.d@)
}

pub open spec fn facts_of(arena: &ETermArena, roots: Seq<usize>) -> Seq<Term> {
    roots.map_values(|r: usize| arena@[r as int])
}

pub open spec fn parts_ok(p: &EParts, docs: Seq<Vec<u8>>, facts: Seq<Vec<u8>>) -> bool {
    &&& p.docs@.len() == docs.len()
    &&& forall|i: int|
        0 <= i < docs.len() ==> doc_ok(#[trigger] &p.docs@[i]) && decode_doc(docs[i]@) == Some(
            p.docs@[i].d@,
        )
    &&& arena_ok(&p.arena)
    &&& p.roots@.len() == facts.len()
    &&& forall|i: int|
        0 <= i < facts.len() ==> (#[trigger] p.roots@[i]) < p.arena.nodes@.len() && term_decodes(
            facts[i]@,
            p.arena@[p.roots@[i] as int],
        )
}

pub fn read_patient(docs: &Vec<Vec<u8>>, facts: &Vec<Vec<u8>>) -> (r: Result<EParts, EWfOutcome>)
    ensures
        r matches Ok(p) ==> parts_ok(&p, docs@, facts@),
        r matches Err(o) ==> call_failed(o, bytes_seq(docs@), bytes_seq(facts@), None),
{
    let mut out: Vec<EDoc> = Vec::with_capacity(docs.len());
    while out.len() < docs.len()
        invariant
            out@.len() <= docs@.len(),
            forall|i: int|
                0 <= i < out@.len() ==> doc_ok(#[trigger] &out@[i]) && decode_doc(docs@[i]@)
                    == Some(out@[i].d@),
        decreases docs@.len() - out@.len(),
    {
        let i = out.len();
        match read_doc(&docs[i]) {
            Some(d) => {
                out.push(d);
            },
            None => {
                proof {
                    assert forall|k: int| 0 <= k < i implies decode_doc(
                        #[trigger] docs@[k]@,
                    ) is Some by {
                        assert(doc_ok(&out@[k]));
                    }
                    first_undecoded(docs@, i as int);
                }
                return Err(EWfOutcome::Input(EMcInput::Document(i)));
            },
        }
    }
    let mut arena = ETermArena { nodes: Vec::new() };
    let mut roots: Vec<usize> = Vec::with_capacity(facts.len());
    while roots.len() < facts.len()
        invariant
            arena_ok(&arena),
            roots@.len() <= facts@.len(),
            forall|i: int|
                0 <= i < roots@.len() ==> (#[trigger] roots@[i]) < arena.nodes@.len()
                    && term_decodes(facts@[i]@, arena@[roots@[i] as int]),
        decreases facts@.len() - roots@.len(),
    {
        let i = roots.len();
        let ghost (a, r0) = (arena.nodes@, roots@);
        match crate::mc_term::decode_term(&mut arena, &facts[i]) {
            Some(root) => {
                roots.push(root);
                proof {
                    assert forall|q: int| 0 <= q < roots@.len() implies (#[trigger] roots@[q])
                        < arena.nodes@.len() && term_decodes(
                        facts@[q]@,
                        arena@[roots@[q] as int],
                    ) by {
                        if q < r0.len() {
                            assert(roots@[q] == r0[q]);
                            assert(arena.nodes@[r0[q] as int] == a[r0[q] as int]);
                        }
                    }
                }
            },
            None => {
                proof {
                    let ts = bytes_seq(facts@);
                    assert forall|k: int| 0 <= k < i implies reads_fact(#[trigger] ts[k]) by {
                        assert(r0[k] < a.len());
                        assert(term_decodes(facts@[k]@, a[r0[k] as int].term@));
                        assert(ts[k] == facts@[k]@);
                    }
                    assert(ts[i as int] == facts@[i as int]@);
                }
                return Err(EWfOutcome::Input(EMcInput::Fact(i)));
            },
        }
    }
    Ok(EParts { docs: out, arena, roots })
}

// --- one patient clause ---
// What admission asks of a patient clause, the knowledge base's namespaces read as flags.
pub open spec fn patient_clear(nodes: Seq<ENode>, flag: Seq<bool>, c: DocClause) -> bool {
    &&& g1_clause(c)
    &&& safe_clause(c)
    &&& c.body.len() == 0
    &&& ground(c.head)
    &&& individuals_ok(c.head)
    &&& forall|x: Term| #[trigger] subterms(c.head).contains(x) ==> !flagged(nodes, flag, x)
}

// The individual positions of the specification = the I letters of the one sort table.
fn individual_at(i: usize, k: usize) -> (r: bool)
    ensures
        r == individual_positions(i as int).contains(k as int),
{
    let sorts = sorts_of(i);
    proof {
        let (ps, ls) = (individual_positions(i as int), letters(i as int));
        if ps.len() > 0 {
            assert(ps.contains(ps[0]));
        }
        if ps.len() > 1 {
            assert(ps.contains(ps[1]));
        }
        if ps.len() > 2 {
            assert(ps.contains(ps[2]));
        }
        if ps.len() > 3 {
            assert(ps.contains(ps[3]));
        }
        assert(ps.contains(k as int) <==> k < ls.len() && ls[k as int] == 73);
    }
    k < sorts.len() && sorts[k] == 73
}

fn is_actual(arena: &ETermArena, root: usize) -> (r: bool)
    requires
        root_ok(arena, root),
    ensures
        r == (arena@[root as int] == Term::Atom(ckc_spec::v1text::ascii("actual"@))),
{
    proof {
        reveal(node_ok);
        assert(node_ok(arena.nodes@, root as int));
        reveal_strlit("actual");
        reveal_byteslit(b"actual");
        assert(b"actual"@ =~= ckc_spec::v1text::ascii("actual"@));
        reveal(ckc_spec::v1text::ascii);
    }
    match &arena.nodes[root].kind {
        ENodeKind::Atom { name } => name_is(name, b"actual", Ghost("actual"@)),
        _ => false,
    }
}

fn individuals_exec(arena: &ETermArena, root: usize) -> (r: bool)
    requires
        root_ok(arena, root),
    ensures
        r ==> individuals_ok(arena@[root as int]),
{
    let ghost t = arena@[root as int];
    let ghost actual = Term::Atom(ckc_spec::v1text::ascii("actual"@));
    proof {
        reveal(node_ok);
        assert(node_ok(arena.nodes@, root as int));
    }
    match &arena.nodes[root].kind {
        ENodeKind::Comp { name, child_roots, .. } => {
            let ghost args = t->Comp_1;
            let mut i = 0usize;
            while i < 24
                invariant
                    i <= 24,
                    arena_ok(arena),
                    t is Comp,
                    t->Comp_0 == name@,
                    args == t->Comp_1,
                    args == child_terms(arena.nodes@, child_roots@),
                    child_roots_valid(arena.nodes@, child_roots@),
                    actual == Term::Atom(ckc_spec::v1text::ascii("actual"@)),
                    forall|q: int, k: int|
                        0 <= q < i && 0 <= k < args.len() && t->Comp_0 == indicator(q).0
                            && #[trigger] individual_positions(q).contains(k) ==> args[k] != actual,
                decreases 24 - i,
            {
                if indicator_named(name, i) {
                    let mut k = 0usize;
                    while k < child_roots.len()
                        invariant
                            i < 24,
                            arena_ok(arena),
                            args == child_terms(arena.nodes@, child_roots@),
                            child_roots_valid(arena.nodes@, child_roots@),
                            actual == Term::Atom(ckc_spec::v1text::ascii("actual"@)),
                            k <= child_roots@.len(),
                            forall|x: int|
                                0 <= x < k && #[trigger] individual_positions(i as int).contains(x)
                                    ==> args[x] != actual,
                        decreases child_roots@.len() - k,
                    {
                        assert(args[k as int] == arena@[child_roots@[k as int] as int]);
                        if individual_at(i, k) && is_actual(arena, child_roots[k]) {
                            return false;
                        }
                        k += 1;
                    }
                }
                i += 1;
            }
            proof {
                assert forall|q: int, k: int|
                    0 <= q < indicator_count() && #[trigger] indicator(q) == (t->Comp_0, args.len())
                        && #[trigger] individual_positions(q).contains(k) implies args[k]
                    != actual by {
                    positions_in(q, k);
                }
            }
            true
        },
        _ => false,
    }
}

// Every individual position is an argument of its indicator.
proof fn positions_in(i: int, k: int)
    requires
        0 <= i < 24,
        individual_positions(i).contains(k),
    ensures
        0 <= k < indicator(i).1,
{
    let ps = individual_positions(i);
    let j = choose|j: int| 0 <= j < ps.len() && ps[j] == k;
}

fn is_header(arena: &ETermArena, root: usize) -> (r: bool)
    requires
        root_ok(arena, root),
    ensures
        r == header_row(arena@[root as int]),
{
    proof {
        reveal(node_ok);
        assert(node_ok(arena.nodes@, root as int));
    }
    match &arena.nodes[root].kind {
        ENodeKind::Comp { name, child_roots, .. } => (child_roots.len() == 1 && indicator_named(
            name,
            0,
        )) || (child_roots.len() == 4 && indicator_named(name, 1)),
        _ => false,
    }
}

pub fn collision_outcome(docid: &Vec<u8>, ordinal: usize) -> (o: EWfOutcome)
    ensures
        call_ends(o, false),
{
    let o = EWfOutcome::Refused(crate::wf_out::collision_row(docid, ordinal));
    proof {
        let r = Refusal::NamespaceCollision(ClauseRef { docid: docid@, ordinal: ordinal as nat });
        assert(carries(o, Row::Refused(r)));
    }
    o
}

// Admits a patient clause + brings its fact into the store.
fn take_fact(
    s: &mut ETerms,
    flag: &Vec<bool>,
    arena: &ETermArena,
    clause: &EClause,
    docid: &Vec<u8>,
    ordinal: usize,
    none: &Vec<Option<usize>>,
) -> (r: Result<usize, EWfOutcome>)
    requires
        terms_ok(old(s)),
        flag@.len() <= old(s).arena.nodes@.len(),
        arena_ok(arena),
        clause_valid(arena.nodes@, clause),
        none@.len() == 0,
    ensures
        grown(old(s), final(s)),
        r matches Ok(i) ==> {
            &&& holds_at(final(s), i, clause_view(arena.nodes@, clause).head)
            &&& patient_clear(final(s).arena.nodes@, flag@, clause_view(arena.nodes@, clause))
        },
        r matches Err(o) ==> call_ends(o, false),
{
    let ghost c = clause_view(arena.nodes@, clause);
    let ghost s0 = *s;
    proof {
        grown_refl(s);
    }
    if !crate::mc_admit::g1_clause_exec(arena, clause) {
        return Err(admission_outcome(true, docid, ordinal));
    }
    match crate::mc_safe::safe_clause_exec(arena, clause) {
        Some(true) => {},
        Some(false) => {
            return Err(admission_outcome(false, docid, ordinal));
        },
        None => {
            return Err(stop_outcome(EStop::Unsettled));
        },
    }
    if clause.body.len() != 0 || !crate::k2_walk::ground_root(arena, clause.head)
        || !individuals_exec(arena, clause.head) {
        return Err(collision_outcome(docid, ordinal));
    }
    let ghost th = Map::<nat, Term>::empty();
    proof {
        crate::wf_eval::no_vars(c.head);
        apply_of_ground(c.head, th);
    }
    let node = match s.import(arena, clause.head, none, Ghost(th), MAX_HEIGHT) {
        Ok(i) => i,
        Err(e) => {
            return Err(stop_outcome(EStop::Bound(e)));
        },
    };
    if !clear(s, node, flag) {
        return Err(collision_outcome(docid, ordinal));
    }
    Ok(node)
}

// The clauses of the patient suffix, in program order.
pub open spec fn suffix(pds: Seq<DocFile>, fs: Seq<Term>) -> Seq<DocClause> {
    db_of(pds) + fs.map_values(|t: Term| fact_clause(t))
}

pub open spec fn suffix_ok(
    nodes: Seq<ENode>,
    flag: Seq<bool>,
    own: Seq<usize>,
    pc: Seq<DocClause>,
) -> bool {
    &&& own.len() == pc.len()
    &&& forall|k: int|
        0 <= k < pc.len() ==> {
            &&& (#[trigger] own[k]) < nodes.len()
            &&& nodes[own[k] as int].term@ == pc[k].head
            &&& patient_clear(nodes, flag, pc[k])
        }
}

pub proof fn suffix_grow(
    a: Seq<ENode>,
    b: Seq<ENode>,
    flag: Seq<bool>,
    own: Seq<usize>,
    pc: Seq<DocClause>,
)
    requires
        a.is_prefix_of(b),
        flag.len() <= a.len(),
        suffix_ok(a, flag, own, pc),
    ensures
        suffix_ok(b, flag, own, pc),
{
    assert forall|k: int| 0 <= k < pc.len() implies {
        &&& (#[trigger] own[k]) < b.len()
        &&& b[own[k] as int].term@ == pc[k].head
        &&& patient_clear(b, flag, pc[k])
    } by {
        clear_grow(a, b, flag, pc[k]);
    }
}

proof fn clear_grow(a: Seq<ENode>, b: Seq<ENode>, flag: Seq<bool>, c: DocClause)
    requires
        a.is_prefix_of(b),
        flag.len() <= a.len(),
        patient_clear(a, flag, c),
    ensures
        patient_clear(b, flag, c),
{
    assert forall|x: Term| #[trigger] subterms(c.head).contains(x) implies !flagged(b, flag, x) by {
        if flagged(b, flag, x) {
            let i = choose|i: int|
                0 <= i < flag.len() && i < b.len() && #[trigger] flag[i] && b[i].term@ == x;
            assert(a[i] == b[i]);
            assert(flagged(a, flag, x));
        }
    }
}

// Admission of the whole suffix, in program order.
pub fn admit_patient(
    s: &mut ETerms,
    flag: &Vec<bool>,
    p: &EParts,
    Ghost(docs): Ghost<Seq<Vec<u8>>>,
    Ghost(facts): Ghost<Seq<Vec<u8>>>,
) -> (r: Result<Vec<usize>, EWfOutcome>)
    requires
        terms_ok(old(s)),
        flag@.len() <= old(s).arena.nodes@.len(),
        parts_ok(p, docs, facts),
    ensures
        grown(old(s), final(s)),
        r matches Ok(own) ==> {
            let fs = facts_of(&p.arena, p.roots@);
            &&& suffix_ok(final(s).arena.nodes@, flag@, own@, suffix(docs_of(p.docs@), fs))
            &&& forall|i: int| 0 <= i < fs.len() ==> !header_row(#[trigger] fs[i])
        },
        r matches Err(o) ==> call_ends(o, false),
{
    let ghost s0 = *s;
    let none: Vec<Option<usize>> = Vec::new();
    let mut own: Vec<usize> = Vec::new();
    let ghost ds = docs_of(p.docs@);
    proof {
        grown_refl(s);
        assert(db_of(ds.take(0)) =~= Seq::empty()) by {
            assert(ds.take(0).map_values(|d: DocFile| doc_db(d)) =~= Seq::empty());
        }
    }
    let mut i = 0usize;
    while i < p.docs.len()
        invariant
            s0 == *old(s),
            grown(&s0, s),
            terms_ok(s),
            flag@.len() <= s0.arena.nodes@.len(),
            none@.len() == 0,
            parts_ok(p, docs, facts),
            ds == docs_of(p.docs@),
            i <= p.docs@.len(),
            suffix_ok(s.arena.nodes@, flag@, own@, db_of(ds.take(i as int))),
        decreases p.docs@.len() - i,
    {
        let doc = &p.docs[i];
        assert(doc_ok(&p.docs@[i as int]));
        let ghost before = db_of(ds.take(i as int));
        let ghost part = db_view(doc.arena.nodes@, doc.clauses@);
        let mut c = 0usize;
        proof {
            assert(before + part.take(0) =~= before);
        }
        while c < doc.clauses.len()
            invariant
                s0 == *old(s),
                grown(&s0, s),
                terms_ok(s),
                flag@.len() <= s0.arena.nodes@.len(),
                none@.len() == 0,
                doc_ok(doc),
                part == db_view(doc.arena.nodes@, doc.clauses@),
                c <= doc.clauses@.len(),
                suffix_ok(s.arena.nodes@, flag@, own@, before + part.take(c as int)),
            decreases doc.clauses@.len() - c,
        {
            let ghost (s1, own1) = (*s, own@);
            proof {
                assert(clause_valid(doc.arena.nodes@, &doc.clauses@[c as int]));
                assert(part[c as int] == clause_view(doc.arena.nodes@, &doc.clauses@[c as int]));
            }
            let got = take_fact(s, flag, &doc.arena, &doc.clauses[c], &doc.docid, c, &none);
            proof {
                grown_trans(&s0, &s1, s);
            }
            match got {
                Ok(node) => {
                    own.push(node);
                },
                Err(o) => {
                    return Err(o);
                },
            }
            proof {
                let a = before + part.take(c as int);
                suffix_grow(s1.arena.nodes@, s.arena.nodes@, flag@, own1, a);
                suffix_push(s.arena.nodes@, flag@, own1, a, own@.last(), part[c as int]);
                assert(own1.push(own@.last()) =~= own@);
                assert(a.push(part[c as int]) =~= before + part.take(c + 1));
            }
            c += 1;
        }
        proof {
            assert(part.take(c as int) =~= part);
            assert(ds.take(i + 1) =~= ds.take(i as int).push(ds[i as int]));
            crate::k2_load::db_of_push(ds.take(i as int), ds[i as int]);
        }
        i += 1;
    }
    proof {
        assert(ds.take(i as int) =~= ds);
    }
    let ghost fs = facts_of(&p.arena, p.roots@);
    let ghost before = db_of(ds);
    let empty: Vec<u8> = Vec::new();
    let mut f = 0usize;
    proof {
        assert(before + suffix(ds, fs.take(0)).skip(before.len() as int) =~= before);
        assert(suffix(ds, fs.take(0)) =~= before);
    }
    while f < p.roots.len()
        invariant
            s0 == *old(s),
            grown(&s0, s),
            terms_ok(s),
            flag@.len() <= s0.arena.nodes@.len(),
            none@.len() == 0,
            parts_ok(p, docs, facts),
            fs == facts_of(&p.arena, p.roots@),
            f <= p.roots@.len(),
            suffix_ok(s.arena.nodes@, flag@, own@, suffix(ds, fs.take(f as int))),
            forall|i: int| 0 <= i < f ==> !header_row(#[trigger] fs[i]),
        decreases p.roots@.len() - f,
    {
        let ghost (s1, own1) = (*s, own@);
        let root = p.roots[f];
        assert(p.roots@[f as int] < p.arena.nodes@.len());
        assert(fs[f as int] == p.arena@[root as int]);
        if is_header(&p.arena, root) {
            return Err(admission_outcome(true, &empty, f));
        }
        let clause = EClause { head: root, body: Vec::new() };
        proof {
            assert(body_items_view(p.arena.nodes@, clause.body@) =~= Seq::empty());
            assert(clause_view(p.arena.nodes@, &clause) == fact_clause(fs[f as int]));
        }
        let got = take_fact(s, flag, &p.arena, &clause, &empty, f, &none);
        proof {
            grown_trans(&s0, &s1, s);
        }
        match got {
            Ok(node) => {
                own.push(node);
            },
            Err(o) => {
                return Err(o);
            },
        }
        proof {
            let a = suffix(ds, fs.take(f as int));
            let c = fact_clause(fs[f as int]);
            suffix_grow(s1.arena.nodes@, s.arena.nodes@, flag@, own1, a);
            suffix_push(s.arena.nodes@, flag@, own1, a, own@.last(), c);
            assert(own1.push(own@.last()) =~= own@);
            assert(a.push(c) =~= suffix(ds, fs.take(f + 1)));
        }
        f += 1;
    }
    proof {
        assert(fs.take(f as int) =~= fs);
    }
    Ok(own)
}

proof fn suffix_push(
    nodes: Seq<ENode>,
    flag: Seq<bool>,
    own: Seq<usize>,
    pc: Seq<DocClause>,
    node: usize,
    c: DocClause,
)
    requires
        suffix_ok(nodes, flag, own, pc),
        node < nodes.len(),
        nodes[node as int].term@ == c.head,
        patient_clear(nodes, flag, c),
    ensures
        suffix_ok(nodes, flag, own.push(node), pc.push(c)),
{
    assert forall|k: int| 0 <= k < pc.push(c).len() implies {
        &&& (#[trigger] own.push(node)[k]) < nodes.len()
        &&& nodes[own.push(node)[k] as int].term@ == pc.push(c)[k].head
        &&& patient_clear(nodes, flag, pc.push(c)[k])
    } by {
        if k < pc.len() {
            assert(own[k] < nodes.len());
        }
    }
}

// --- the program of a call ---
proof fn db_of_concat(a: Seq<DocFile>, b: Seq<DocFile>)
    ensures
        db_of(a + b) == db_of(a) + db_of(b),
    decreases b.len(),
{
    if b.len() == 0 {
        assert(a + b =~= a);
        assert(b.map_values(|d: DocFile| doc_db(d)) =~= Seq::empty());
        assert(db_of(b) =~= Seq::empty());
        assert(db_of(a) + db_of(b) =~= db_of(a));
    } else {
        let b0 = b.drop_last();
        db_of_concat(a, b0);
        assert(a + b =~= (a + b0).push(b.last()));
        assert(b =~= b0.push(b.last()));
        crate::k2_load::db_of_push(a + b0, b.last());
        crate::k2_load::db_of_push(b0, b.last());
        assert(db_of(a + b) =~= db_of(a) + db_of(b));
    }
}

// Which side of the boundary a clause of a + b stands on.
proof fn doc_sides(a: Seq<DocFile>, b: Seq<DocFile>)
    ensures
        doc_index(a + b).len() == db_of(a + b).len(),
        forall|ci: int|
            0 <= ci < doc_index(a + b).len() ==> {
                &&& #[trigger] doc_index(a + b)[ci] < (a + b).len()
                &&& doc_index(a + b)[ci] < a.len() <==> ci < db_of(a).len()
            },
    decreases b.len(),
{
    if b.len() == 0 {
        assert(a + b =~= a);
        doc_below(a);
    } else {
        let b0 = b.drop_last();
        doc_sides(a, b0);
        let ds = (a + b).drop_last();
        assert(ds =~= a + b0);
        assert((a + b).last() == b.last());
        assert(a + b =~= (a + b0).push(b.last()));
        crate::k2_load::db_of_push(a + b0, b.last());
        db_of_concat(a, b0);
    }
}

proof fn doc_below(a: Seq<DocFile>)
    ensures
        doc_index(a).len() == db_of(a).len(),
        forall|ci: int| 0 <= ci < doc_index(a).len() ==> #[trigger] doc_index(a)[ci] < a.len(),
    decreases a.len(),
{
    if a.len() == 0 {
        assert(a.map_values(|d: DocFile| doc_db(d)) =~= Seq::empty());
        assert(db_of(a) =~= Seq::empty());
    } else {
        doc_below(a.drop_last());
        assert(a =~= a.drop_last().push(a.last()));
        crate::k2_load::db_of_push(a.drop_last(), a.last());
    }
}

pub open spec fn whole(ds: Seq<DocFile>, pds: Seq<DocFile>, fs: Seq<Term>) -> Program {
    program_of(ds + pds, fs, ds.len())
}

pub proof fn whole_clauses(ds: Seq<DocFile>, pds: Seq<DocFile>, fs: Seq<Term>)
    ensures
        whole(ds, pds, fs).clauses == db_of(ds) + suffix(pds, fs),
{
    db_of_concat(ds, pds);
    assert(whole(ds, pds, fs).clauses =~= db_of(ds) + suffix(pds, fs));
}

// The knowledge clauses of a composition = its first ones.
pub proof fn whole_sides(ds: Seq<DocFile>, pds: Seq<DocFile>, fs: Seq<Term>)
    ensures
        whole(ds, pds, fs).doc.len() == whole(ds, pds, fs).clauses.len(),
        db_of(ds).len() <= whole(ds, pds, fs).clauses.len(),
        forall|ci: int|
            0 <= ci < whole(ds, pds, fs).clauses.len() ==> (#[trigger] whole(ds, pds, fs).doc[ci]
                < whole(ds, pds, fs).patient <==> ci < db_of(ds).len()),
        forall|ci: int|
            0 <= ci < db_of(ds).len() ==> #[trigger] whole(ds, pds, fs).clauses[ci] == db_of(
                ds,
            )[ci],
{
    let p = whole(ds, pds, fs);
    whole_clauses(ds, pds, fs);
    doc_sides(ds, pds);
    db_of_concat(ds, pds);
    let di = doc_index(ds + pds);
    assert forall|ci: int| 0 <= ci < p.clauses.len() implies (#[trigger] p.doc[ci] < p.patient
        <==> ci < db_of(ds).len()) by {
        if ci < di.len() {
            assert(p.doc[ci] == di[ci]);
        }
    }
}

// Knowledge cleared + the suffix cleared → the composition is admitted.
pub proof fn whole_admitted(
    nodes: Seq<ENode>,
    flag: Seq<bool>,
    ds: Seq<DocFile>,
    pds: Seq<DocFile>,
    fs: Seq<Term>,
    own: Seq<usize>,
)
    requires
        forall|ci: int|
            0 <= ci < db_of(ds).len() ==> cleared(nodes, flag, #[trigger] db_of(ds)[ci]),
        suffix_ok(nodes, flag, own, suffix(pds, fs)),
        forall|i: int| 0 <= i < fs.len() ==> !header_row(#[trigger] fs[i]),
    ensures
        admitted(whole(ds, pds, fs)),
{
    let p = whole(ds, pds, fs);
    let k = db_of(ds);
    let pc = suffix(pds, fs);
    whole_clauses(ds, pds, fs);
    doc_sides(ds, pds);
    db_of_concat(ds, pds);
    let di = doc_index(ds + pds);
    assert forall|ci: int| 0 <= ci < p.clauses.len() implies (#[trigger] p.doc[ci] < p.patient
        <==> ci < k.len()) && (p.doc[ci] + 1 == p.docids.len() ==> ci >= di.len()) by {
        if ci < di.len() {
            assert(p.doc[ci] == di[ci]);
        }
    }
    assert forall|n: Term| #[trigger] kb_namespaces(p).contains(n) implies flagged(
        nodes,
        flag,
        n,
    ) by {
        let ci = choose|ci: int| #[trigger] knowledge(p, ci) && clause_names(p.clauses[ci], n);
        assert(p.doc[ci] < p.patient);
        assert(p.clauses[ci] == k[ci]);
        assert(cleared(nodes, flag, k[ci]));
    }
    assert forall|ci: int| 0 <= ci < p.clauses.len() implies #[trigger] admitted_clause(p, ci) by {
        assert(p.doc[ci] < p.patient <==> ci < k.len());
        if ci < k.len() {
            assert(p.clauses[ci] == k[ci]);
            assert(cleared(nodes, flag, k[ci]));
        } else {
            let i = ci - k.len();
            assert(p.clauses[ci] == pc[i]);
            assert(own[i] < nodes.len());
            assert(patient_clear(nodes, flag, pc[i]));
            assert(patient_ok(p, ci));
            if p.doc[ci] + 1 == p.docids.len() {
                let f = ci - di.len();
                assert(pc[i] == fact_clause(fs[f]));
            }
        }
    }
}

// The clauses the kernel ran = the composition's, their variables renamed.
pub proof fn whole_renamed(
    nodes: Seq<ENode>,
    flag: Seq<bool>,
    k: Known,
    ds: Seq<DocFile>,
    pds: Seq<DocFile>,
    fs: Seq<Term>,
    own: Seq<usize>,
    q: Program,
) -> (r: (Seq<Map<nat, Term>>, Seq<nat>))
    requires
        k.p == db_of(ds),
        k.q.len() == k.p.len(),
        k.rs.len() == k.p.len(),
        k.ns.len() == k.p.len(),
        forall|ci: int| 0 <= ci < k.p.len() ==> #[trigger] translated(k, ci),
        suffix_ok(nodes, flag, own, suffix(pds, fs)),
        q.clauses == k.q + owns(nodes, own),
    ensures
        renamed(whole(ds, pds, fs), q, r.0, r.1),
{
    let p = whole(ds, pds, fs);
    let pc = suffix(pds, fs);
    whole_clauses(ds, pds, fs);
    let none = Map::<nat, Term>::empty();
    let rs = k.rs + Seq::new(pc.len(), |i: int| none);
    let ns = k.ns + Seq::new(pc.len(), |i: int| 0nat);
    assert forall|ci: int| 0 <= ci < p.clauses.len() implies {
        &&& renames(#[trigger] rs[ci], ns[ci])
        &&& clause_below(p.clauses[ci], ns[ci])
        &&& q.clauses[ci] == rename_clause(p.clauses[ci], rs[ci])
    } by {
        if ci < k.p.len() {
            assert(translated(k, ci));
            assert(rs[ci] == k.rs[ci] && ns[ci] == k.ns[ci]);
        } else {
            let i = ci - k.p.len();
            let c = pc[i];
            assert(p.clauses[ci] == c);
            assert(own[i] < nodes.len());
            assert(patient_clear(nodes, flag, c));
            crate::wf_eval::no_vars(c.head);
            apply_of_ground(c.head, none);
            assert(owns(nodes, own)[i] == fact_clause(c.head));
            assert(rename_clause(c, none).body =~= Seq::empty());
            assert(c.body =~= Seq::empty());
        }
    }
    (rs, ns)
}

} // verus!
