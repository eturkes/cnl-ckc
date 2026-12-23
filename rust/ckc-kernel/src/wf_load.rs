use crate::k2_engine::EClause;
#[cfg(verus_keep_ghost)]
use crate::k2_engine::{clause_valid, clause_view, db_valid, db_view};
use crate::k2_term::*;
#[cfg(verus_keep_ghost)]
use crate::mc_patient::clause_names;
#[cfg(verus_keep_ghost)]
use crate::v1_term_impl::parsed_metadata_ok;
use crate::v1_term_impl::{EParsedV1, EV1Class};
use crate::wf_compile::*;
use crate::wf_names::*;
#[cfg(verus_keep_ghost)]
use crate::wf_rename::*;
use crate::wf_terms::*;
use ckc_spec::model::*;
#[cfg(verus_keep_ghost)]
use ckc_spec::replay::{db_of, doc_db, the_v1};
use ckc_spec::term::Term;
#[cfg(verus_keep_ghost)]
use ckc_spec::v1text::accepts;
use ckc_spec::v1text::{DocClause, DocFile, V1File};
use ckc_spec::wfm::*;
use vstd::prelude::*;

verus! {

// The knowledge documents → compiled clauses (contract wfc D1, D3, D9): each document is parsed into
// its own arena, admitted + compiled clause by clause, then its arena goes.
pub struct EDoc {
    pub arena: ETermArena,
    pub clauses: Vec<EClause>,
    pub docid: Vec<u8>,
    pub d: Ghost<DocFile>,
}

pub open spec fn doc_ok(x: &EDoc) -> bool {
    &&& arena_ok(&x.arena)
    &&& db_valid(x.arena.nodes@, x.clauses@)
    &&& db_view(x.arena.nodes@, x.clauses@) == doc_db(x.d@)
}

// A text the reader takes for a document decodes to one.
proof fn is_doc(text: Seq<u8>, parsed: &EParsedV1) -> (d: DocFile)
    requires
        accepts(text),
        parsed@ == the_v1(text),
        parsed_metadata_ok(parsed),
        parsed.class is Doc,
    ensures
        parsed@ == V1File::Doc(d),
        ckc_spec::v1text::wf_doc(d),
        decode_doc(text) == Some(d),
{
    reveal(parsed_metadata_ok);
    assert(parsed@ is Doc);
    assert(ckc_spec::v1text::wf_v1(parsed@)) by {
        reveal(accepts);
        reveal(the_v1);
    }
    parsed@->Doc_0
}

pub fn read_doc(text: &Vec<u8>) -> (r: Option<EDoc>)
    ensures
        r matches Some(x) ==> doc_ok(&x) && decode_doc(text@) == Some(x.d@),
        r is None ==> decode_doc(text@) is None,
{
    let mut arena = ETermArena { nodes: Vec::new() };
    let parsed = match crate::v1_impl::v1_parse(text, &mut arena) {
        Some(p) => p,
        None => {
            return None;
        },
    };
    match parsed.class {
        EV1Class::Doc => {},
        _ => {
            proof {
                reveal(parsed_metadata_ok);
            }
            return None;
        },
    }
    let ghost mut d: DocFile = arbitrary();
    proof {
        d = is_doc(text@, &parsed);
    }
    let clauses = crate::k2_bridge::document_db(&mut arena, &parsed, Ghost(d));
    Some(EDoc { arena, clauses, docid: parsed.docid, d: Ghost(d) })
}

// What is known of the clauses p compiled so far: q = them renamed, clause by clause.
pub ghost struct Known {
    pub p: Seq<DocClause>,
    pub q: Seq<DocClause>,
    pub at: Seq<(int, int)>,
    pub rs: Seq<Map<nat, Term>>,
    pub ns: Seq<nat>,
}

pub open spec fn translated(k: Known, ci: int) -> bool {
    &&& renames(k.rs[ci], k.ns[ci])
    &&& clause_below(k.p[ci], k.ns[ci])
    &&& k.q[ci] == rename_clause(k.p[ci], k.rs[ci])
}

pub open spec fn cleared(nodes: Seq<ENode>, flag: Seq<bool>, c: DocClause) -> bool {
    &&& g1_clause(c)
    &&& safe_clause(c)
    &&& forall|n: Term| #[trigger] clause_names(c, n) ==> flagged(nodes, flag, n)
}

pub open spec fn known_ok(
    nodes: Seq<ENode>,
    groups: Seq<EGroup>,
    flag: Seq<bool>,
    k: Known,
) -> bool {
    &&& flag.len() <= nodes.len()
    &&& seated(nodes, groups, k.q, k.at)
    &&& k.q.len() == k.p.len()
    &&& k.rs.len() == k.p.len()
    &&& k.ns.len() == k.p.len()
    &&& forall|ci: int| 0 <= ci < k.p.len() ==> #[trigger] translated(k, ci)
    &&& forall|ci: int| 0 <= ci < k.p.len() ==> cleared(nodes, flag, #[trigger] k.p[ci])
}

pub enum ETake {
    Shape,
    Safety,
    Stop(EStop),
}

pub open spec fn extended_by(
    k: Known,
    c: DocClause,
    r: Map<nat, Term>,
    n: nat,
    at: Seq<(int, int)>,
) -> Known {
    Known {
        p: k.p.push(c),
        q: k.q.push(rename_clause(c, r)),
        at,
        rs: k.rs.push(r),
        ns: k.ns.push(n),
    }
}

// One knowledge clause: its shape, its safety, its namespaces, its rule.
fn take_clause(
    code: &mut ECode,
    flag: &mut Vec<bool>,
    arena: &ETermArena,
    clause: &EClause,
    ci: usize,
    Ghost(k): Ghost<Known>,
) -> (r: Result<Ghost<Known>, ETake>)
    requires
        old(code).ok(),
        known_ok(old(code).s.arena.nodes@, old(code).groups@, old(flag)@, k),
        ci == k.p.len(),
        arena_ok(arena),
        clause_valid(arena.nodes@, clause),
    ensures
        r matches Ok(k2) ==> {
            &&& final(code).ok()
            &&& known_ok(final(code).s.arena.nodes@, final(code).groups@, final(flag)@, k2@)
            &&& k2@.p == k.p.push(clause_view(arena.nodes@, clause))
        },
{
    let ghost c = clause_view(arena.nodes@, clause);
    let n = match crate::mc_safe::clause_bound(arena, clause) {
        Some(n) => n,
        None => {
            return Err(ETake::Stop(EStop::Unsettled));
        },
    };
    if !crate::mc_admit::g1_clause_exec(arena, clause) || !crate::wf_sorts::shape_ok(
        arena,
        clause,
        n,
    ) {
        return Err(ETake::Shape);
    }
    match crate::mc_safe::safe_clause_exec(arena, clause) {
        Some(true) => {},
        Some(false) => {
            return Err(ETake::Safety);
        },
        None => {
            return Err(ETake::Stop(EStop::Unsettled));
        },
    }
    let ghost (a, f0, s0) = (code.s.arena.nodes@, flag@, code.s);
    if let Err(e) = clause_flags(&mut code.s, flag, arena, clause) {
        return Err(ETake::Stop(e));
    }
    let ghost (b, f1) = (code.s.arena.nodes@, flag@);
    proof {
        groups_grow(a, b, code.groups@, k.q, k.at);
    }
    let r = match code.add(arena, clause, ci, Ghost(k.q), Ghost(k.at)) {
        Ok(r) => r,
        Err(e) => {
            return Err(ETake::Stop(e));
        },
    };
    let ghost d = code.s.arena.nodes@;
    let ghost k2 = extended_by(k, c, r.0@, r.1@, r.2@);
    proof {
        flags_wait(b, f1, d);
        assert forall|i: int| 0 <= i < k2.p.len() implies #[trigger] translated(k2, i) by {
            if i < k.p.len() {
                assert(translated(k, i));
            }
        }
        assert forall|i: int| 0 <= i < k2.p.len() implies cleared(d, f1, #[trigger] k2.p[i]) by {
            assert forall|n: Term| #[trigger] clause_names(k2.p[i], n) implies flagged(
                d,
                f1,
                n,
            ) by {
                if i < k.p.len() {
                    assert(cleared(a, f0, k.p[i]));
                    flags_keep(a, f0, b, f1, n);
                }
                flags_keep(b, f1, d, f1, n);
            }
        }
    }
    Ok(Ghost(k2))
}

pub struct ELoad {
    pub code: ECode,
    pub flag: Vec<bool>,
    pub known: Ghost<Known>,
    pub ds: Ghost<Seq<DocFile>>,
}

pub open spec fn loaded(x: &ELoad, docs: Seq<Vec<u8>>, i: int) -> bool {
    &&& x.code.ok()
    &&& known_ok(x.code.s.arena.nodes@, x.code.groups@, x.flag@, x.known@)
    &&& x.known@.p == db_of(x.ds@)
    &&& x.ds@.len() == i
    &&& forall|k: int| 0 <= k < i ==> decode_doc(#[trigger] docs[k]@) == Some(x.ds@[k])
}

// A failure whose row names no input + no line.
pub open spec fn halts(o: EWfOutcome) -> bool {
    !(o is Input) && failure_ok(o, Seq::empty(), Seq::empty(), None)
}

pub fn stop_outcome(e: EStop) -> (o: EWfOutcome)
    ensures
        halts(o),
        o is Indeterminate,
{
    match e {
        EStop::Bound(k) => {
            let x = crate::wf_out::bound_row(&k);
            proof {
                let r = Row::Bound(k@);
                assert(row_out(r) == x@);
            }
            EWfOutcome::Indeterminate(x)
        },
        EStop::Unsettled => {
            let x = crate::wf_out::unsettled_row();
            proof {
                let r = Row::Unsettled;
                assert(row_out(r) == x@);
            }
            EWfOutcome::Indeterminate(x)
        },
    }
}

pub fn admission_outcome(shape: bool, docid: &Vec<u8>, ordinal: usize) -> (o: EWfOutcome)
    ensures
        halts(o),
{
    let x = crate::wf_out::admission_row(shape, docid, ordinal);
    proof {
        let r = Refusal::Admission(shape, ClauseRef { docid: docid@, ordinal: ordinal as nat });
        assert(row_out(Row::Refused(r)) == x@);
    }
    EWfOutcome::Refused(x)
}

// A failure of document i stands once every later document decodes (contract wfc D9: decoding comes
// before admission).
fn settle_failure(docs: &Vec<Vec<u8>>, i: usize, o: EWfOutcome) -> (r: EWfOutcome)
    requires
        halts(o),
        decoded_to(docs@, i as int),
    ensures
        failure_ok(r, bytes_seq(docs@), Seq::empty(), None),
{
    let mut k = i;
    while k < docs.len()
        invariant
            decoded_to(docs@, k as int),
        decreases docs@.len() - k,
    {
        if read_doc(&docs[k]).is_none() {
            proof {
                first_undecoded(docs@, k as int);
            }
            return EWfOutcome::Input(EMcInput::Document(k));
        }
        k += 1;
    }
    o
}

pub open spec fn decoded_to(docs: Seq<Vec<u8>>, i: int) -> bool {
    forall|k: int| 0 <= k < i && k < docs.len() ==> decode_doc(#[trigger] docs[k]@) is Some
}

pub proof fn first_undecoded(docs: Seq<Vec<u8>>, i: int)
    requires
        0 <= i < docs.len() <= usize::MAX,
        decoded_to(docs, i),
        decode_doc(docs[i]@) is None,
    ensures
        input_ok(EMcInput::Document(i as usize), bytes_seq(docs), Seq::empty(), None),
{
    let b = bytes_seq(docs);
    assert forall|k: int| 0 <= k < i implies decode_doc(#[trigger] b[k]) is Some by {
        assert(b[k] == docs[k]@);
    }
    assert(b[i] == docs[i]@);
}

pub fn load_docs(docs: &Vec<Vec<u8>>) -> (r: Result<ELoad, EWfOutcome>)
    ensures
        r matches Ok(x) ==> loaded(&x, docs@, docs@.len() as int),
        r matches Err(o) ==> failure_ok(o, bytes_seq(docs@), Seq::empty(), None),
{
    let mut x = ELoad {
        code: ECode::new(),
        flag: Vec::new(),
        known: Ghost(
            Known {
                p: Seq::empty(),
                q: Seq::empty(),
                at: Seq::empty(),
                rs: Seq::empty(),
                ns: Seq::empty(),
            },
        ),
        ds: Ghost(Seq::empty()),
    };
    proof {
        assert(db_of(x.ds@) =~= Seq::empty()) by {
            assert(x.ds@.map_values(|d: DocFile| doc_db(d)) =~= Seq::empty());
        }
    }
    let mut i = 0usize;
    let mut ci = 0usize;
    while i < docs.len()
        invariant
            i <= docs@.len(),
            loaded(&x, docs@, i as int),
            ci == x.known@.p.len(),
        decreases docs@.len() - i,
    {
        let doc = match read_doc(&docs[i]) {
            Some(d) => d,
            None => {
                proof {
                    first_undecoded(docs@, i as int);
                }
                return Err(EWfOutcome::Input(EMcInput::Document(i)));
            },
        };
        let ghost p0 = x.known@.p;
        let ghost ds0 = x.ds@;
        let ghost part = db_view(doc.arena.nodes@, doc.clauses@);
        let mut c = 0usize;
        proof {
            assert(part.take(0) =~= Seq::empty());
            assert(p0 + part.take(0) =~= p0);
            assert(decoded_to(docs@, i as int));
        }
        while c < doc.clauses.len()
            invariant
                i < docs@.len() <= usize::MAX,
                decoded_to(docs@, i as int),
                doc_ok(&doc),
                part == db_view(doc.arena.nodes@, doc.clauses@),
                c <= doc.clauses@.len(),
                x.code.ok(),
                known_ok(x.code.s.arena.nodes@, x.code.groups@, x.flag@, x.known@),
                x.known@.p == p0 + part.take(c as int),
                x.ds@ == ds0,
                ci == x.known@.p.len(),
            decreases doc.clauses@.len() - c,
        {
            proof {
                assert(clause_valid(doc.arena.nodes@, &doc.clauses@[c as int]));
                assert(part[c as int] == clause_view(doc.arena.nodes@, &doc.clauses@[c as int]));
            }
            match take_clause(&mut x.code, &mut x.flag, &doc.arena, &doc.clauses[c], ci, x.known) {
                Ok(k2) => {
                    x.known = k2;
                    proof {
                        assert(part.take(c + 1) =~= part.take(c as int).push(part[c as int]));
                        assert(x.known@.p =~= p0 + part.take(c + 1));
                    }
                },
                Err(e) => {
                    let o = match e {
                        ETake::Shape => admission_outcome(true, &doc.docid, c),
                        ETake::Safety => admission_outcome(false, &doc.docid, c),
                        ETake::Stop(e) => stop_outcome(e),
                    };
                    return Err(settle_failure(docs, i, o));
                },
            }
            if ci >= usize::MAX - 1 {
                let o = stop_outcome(EStop::Bound(EResource::Work));
                return Err(settle_failure(docs, i, o));
            }
            ci += 1;
            c += 1;
        }
        proof {
            assert(part.take(c as int) =~= part);
            crate::k2_load::db_of_push(ds0, doc.d@);
        }
        x.ds = Ghost(ds0.push(doc.d@));
        i += 1;
    }
    Ok(x)
}

} // verus!
