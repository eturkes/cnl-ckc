use crate::k2_engine::EClause;
#[cfg(verus_keep_ghost)]
use crate::k2_engine::{clause_valid, clause_view, db_models_prefix, db_valid, db_view};
use crate::k2_term::*;
#[cfg(verus_keep_ghost)]
use crate::mc_patient::clause_names;
#[cfg(verus_keep_ghost)]
use crate::v1_term_impl::parsed_metadata_ok;
use crate::v1_term_impl::{EParsedV1, EV1Class};
use crate::wf_compile::*;
use crate::wf_names::*;
use crate::wf_pairs::EPairs;
#[cfg(verus_keep_ghost)]
use crate::wf_pairs::{clause_shaped, pairs_ok};
#[cfg(verus_keep_ghost)]
use crate::wf_rename::*;
use crate::wf_sorts::{ESorts, shape_ok};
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
    &&& x.docid@ == x.d@.docid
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
    proof {
        reveal(parsed_metadata_ok);
    }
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
    sorts: &ESorts,
    code: &mut ECode,
    flag: &mut Vec<bool>,
    arena: &ETermArena,
    clause: &EClause,
    ci: usize,
    Ghost(k): Ghost<Known>,
) -> (r: Result<Ghost<Known>, ETake>)
    requires
        sorts.ok(),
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
            &&& clause_shaped(clause_view(arena.nodes@, clause))
        },
{
    let ghost c = clause_view(arena.nodes@, clause);
    let items = clause.body.len();
    assert(c.body.len() == items);
    let n = match crate::mc_safe::clause_bound(arena, clause) {
        Some(n) => n,
        None => {
            return Err(ETake::Stop(EStop::Unsettled));
        },
    };
    if !crate::mc_admit::g1_clause_exec(arena, clause) || !shape_ok(sorts, arena, clause, n) {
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
    pub count: usize,  // clauses
    pub starts: Vec<usize>,  // per document its first clause: where a refusal of the gate reads it again
    pub names: Vec<Vec<u8>>,  // per document its own name
    pub known: Ghost<Known>,
    pub ds: Ghost<Seq<DocFile>>,
}

pub open spec fn loaded(x: &ELoad, docs: Seq<Vec<u8>>, i: int) -> bool {
    &&& x.code.ok()
    &&& known_ok(x.code.s.arena.nodes@, x.code.groups@, x.flag@, x.known@)
    &&& x.known@.p == db_of(x.ds@)
    &&& x.count == x.known@.p.len()
    &&& x.ds@.len() == i
    &&& forall|k: int| 0 <= k < i ==> decode_doc(#[trigger] docs[k]@) == Some(x.ds@[k])
    &&& x.names@.len() == i
    &&& forall|k: int| 0 <= k < i ==> (#[trigger] x.names@[k])@ == x.ds@[k].docid
}

// A failure whose row a load + a call can both end in.
pub open spec fn halts(o: EWfOutcome) -> bool {
    load_ends(o) && call_ends(o, false)
}

pub fn stop_outcome(e: EStop) -> (o: EWfOutcome)
    ensures
        halts(o),
        o is Indeterminate,
{
    match e {
        EStop::Bound(k) => {
            let o = EWfOutcome::Indeterminate(crate::wf_out::bound_row(&k));
            assert(carries(o, Row::Bound(k@)));
            o
        },
        EStop::Unsettled => {
            let o = EWfOutcome::Indeterminate(crate::wf_out::unsettled_row());
            assert(carries(o, Row::Unsettled));
            o
        },
    }
}

pub fn admission_outcome(shape: bool, docid: &Vec<u8>, ordinal: usize) -> (o: EWfOutcome)
    ensures
        halts(o),
{
    let o = EWfOutcome::Refused(crate::wf_out::admission_row(shape, docid, ordinal));
    proof {
        let r = Refusal::Admission(shape, ClauseRef { docid: docid@, ordinal: ordinal as nat });
        assert(carries(o, Row::Refused(r)));
    }
    o
}

// A failure of document i stands once every later document decodes (contract wfc D9: decoding comes
// before admission).
fn settle_failure(docs: &Vec<Vec<u8>>, i: usize, o: EWfOutcome) -> (r: EWfOutcome)
    requires
        halts(o),
        decoded_to(docs@, i as int),
    ensures
        load_failed(r, bytes_seq(docs@)),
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

// The documents' own names, one a text.
pub open spec fn named(docs: Seq<Seq<u8>>, names: Seq<Vec<u8>>) -> bool {
    &&& names.len() == docs.len()
    &&& forall|k: int|
        0 <= k < docs.len() ==> {
            &&& decode_doc(#[trigger] docs[k]) is Some
            &&& names[k]@ == decode_doc(docs[k])->Some_0.docid
        }
}

// `gate` → beside the clauses their pairs, the static gate's program (contract wfc D7).
pub fn load_docs(docs: &Vec<Vec<u8>>, gate: bool) -> (r: Result<(ELoad, EPairs), EWfOutcome>)
    ensures
        r matches Ok((x, y)) ==> {
            &&& loaded(&x, docs@, docs@.len() as int)
            &&& gate ==> pairs_ok(&y, x.known@.p)
        },
        r matches Err(o) ==> load_failed(o, bytes_seq(docs@)),
{
    let sorts = ESorts::new();
    let mut pairs = EPairs::new();
    let mut x = ELoad {
        code: ECode::new(MAX_SIZE),
        flag: Vec::new(),
        count: 0,
        starts: Vec::new(),
        names: Vec::new(),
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
    while i < docs.len()
        invariant
            sorts.ok(),
            i <= docs@.len(),
            loaded(&x, docs@, i as int),
            gate ==> pairs_ok(&pairs, x.known@.p),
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
        x.starts.push(x.count);
        let ghost p0 = x.known@.p;
        let ghost ds0 = x.ds@;
        let ghost names0 = x.names@;
        let EDoc { arena, clauses, docid, d } = doc;
        let mut arena = arena;
        let ghost part = db_view(arena.nodes@, clauses@);
        let mut c = 0usize;
        proof {
            assert(part.take(0) =~= Seq::empty());
            assert(p0 + part.take(0) =~= p0);
            assert(decoded_to(docs@, i as int));
        }
        while c < clauses.len()
            invariant
                sorts.ok(),
                i < docs@.len() <= usize::MAX,
                decoded_to(docs@, i as int),
                arena_ok(&arena),
                db_valid(arena.nodes@, clauses@),
                part == db_view(arena.nodes@, clauses@),
                c <= clauses@.len(),
                x.code.ok(),
                known_ok(x.code.s.arena.nodes@, x.code.groups@, x.flag@, x.known@),
                x.known@.p == p0 + part.take(c as int),
                x.ds@ == ds0,
                x.names@ == names0,
                x.count == x.known@.p.len(),
                gate ==> pairs_ok(&pairs, x.known@.p),
            decreases clauses@.len() - c,
        {
            let ghost a = arena.nodes@;
            let ghost p1 = x.known@.p;
            proof {
                assert(clause_valid(a, &clauses@[c as int]));
                assert(part[c as int] == clause_view(a, &clauses@[c as int]));
            }
            match take_clause(
                &sorts,
                &mut x.code,
                &mut x.flag,
                &arena,
                &clauses[c],
                x.count,
                x.known,
            ) {
                Ok(k2) => {
                    x.known = k2;
                    proof {
                        assert(part.take(c + 1) =~= part.take(c as int).push(part[c as int]));
                        assert(x.known@.p =~= p0 + part.take(c + 1));
                    }
                },
                Err(e) => {
                    let o = match e {
                        ETake::Shape => admission_outcome(true, &docid, c),
                        ETake::Safety => admission_outcome(false, &docid, c),
                        ETake::Stop(e) => stop_outcome(e),
                    };
                    return Err(settle_failure(docs, i, o));
                },
            }
            if gate {
                if let Err(e) = pairs.take(&sorts, &mut arena, &clauses[c], x.count, Ghost(p1)) {
                    return Err(settle_failure(docs, i, stop_outcome(e)));
                }
                proof {
                    db_models_prefix(a, arena.nodes@, clauses@);
                }
            }
            if x.count >= usize::MAX - 1 {
                let o = stop_outcome(EStop::Bound(EResource::Work));
                return Err(settle_failure(docs, i, o));
            }
            x.count += 1;
            c += 1;
        }
        proof {
            assert(part.take(c as int) =~= part);
            crate::k2_load::db_of_push(ds0, d@);
        }
        x.ds = Ghost(ds0.push(d@));
        x.names.push(docid);
        proof {
            assert forall|k: int| 0 <= k < i + 1 implies (#[trigger] x.names@[k])@
                == x.ds@[k].docid by {
                if k < i {
                    assert(x.names@[k] == names0[k]);
                }
            }
        }
        i += 1;
    }
    Ok((x, pairs))
}

} // verus!
