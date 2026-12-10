use crate::k2_engine::EClause;
use crate::k2_term::{ENode, ETermArena};
use crate::v1_term_impl::{EParsedV1, EV1Class};
use ckc_spec::model::EMcInput;
use ckc_spec::term::Term;
use ckc_spec::v1text::DocFile;
#[cfg(verus_keep_ghost)]
use vstd::assert_seqs_equal;
use vstd::prelude::*;

verus! {

// Contract mc D1: the checked composition = the documents in load order (each its two records +
// its clauses) + the direct facts (one more document); per clause its document index + ordinal.
pub struct EMcProgram {
    pub clauses: Vec<EClause>,
    pub doc: Vec<usize>,
    pub ordinal: Vec<usize>,
    // Per document its docid bytes (contract mp D2 renders a refusal's clause as its docid).
    pub docids: Vec<Vec<u8>>,
    pub ds: Ghost<Seq<DocFile>>,
    pub fs: Ghost<Seq<Term>>,
}

pub open spec fn nats(v: Seq<usize>) -> Seq<nat> {
    v.map_values(|x: usize| x as nat)
}

// The vectors hold `program_of`'s clause sequence + document index (neither reads the patient
// boundary or the identity).
pub open spec fn mc_program_ok(nodes: Seq<ENode>, p: &EMcProgram) -> bool {
    &&& crate::k2_engine::db_valid(nodes, p.clauses@)
    &&& crate::k2_engine::db_view(nodes, p.clauses@) == ckc_spec::model::program_of(
        p.ds@,
        p.fs@,
        0,
        Seq::empty(),
    ).clauses
    &&& nats(p.doc@) == ckc_spec::model::program_of(p.ds@, p.fs@, 0, Seq::empty()).doc
    &&& p.doc@.len() == p.clauses@.len()
    &&& p.ordinal@.len() == p.clauses@.len()
}

pub proof fn mc_program_ok_prefix(before: Seq<ENode>, after: Seq<ENode>, p: &EMcProgram)
    requires
        before.is_prefix_of(after),
        mc_program_ok(before, p),
    ensures
        mc_program_ok(after, p),
{
    crate::k2_engine::db_models_prefix(before, after, p.clauses@);
}

proof fn doc_index_push(ds: Seq<DocFile>, d: DocFile)
    ensures
        ckc_spec::model::doc_index(ds.push(d)) =~= ckc_spec::model::doc_index(ds) + Seq::new(
            ckc_spec::replay::doc_db(d).len(),
            |_k: int| ds.len(),
        ),
{
    let a = ds.push(d);
    assert(a.drop_last() =~= ds);
    assert(a.last() == d);
}

// The exec vectors of `b` extend `a`'s (S6: a caller truncates them back to `a`).
pub open spec fn grown(a: &EMcProgram, b: &EMcProgram) -> bool {
    &&& a.clauses@.is_prefix_of(b.clauses@)
    &&& a.doc@.is_prefix_of(b.doc@)
    &&& a.ordinal@.is_prefix_of(b.ordinal@)
    &&& a.docids@.is_prefix_of(b.docids@)
}

pub proof fn prefix_trans<T>(a: Seq<T>, b: Seq<T>, c: Seq<T>)
    requires
        a.is_prefix_of(b),
        b.is_prefix_of(c),
    ensures
        a.is_prefix_of(c),
{
    assert(c.subrange(0, a.len() as int) =~= b.subrange(0, a.len() as int));
}

pub proof fn grown_trans(a: &EMcProgram, b: &EMcProgram, c: &EMcProgram)
    requires
        grown(a, b),
        grown(b, c),
    ensures
        grown(a, c),
{
    prefix_trans(a.clauses@, b.clauses@, c.clauses@);
    prefix_trans(a.doc@, b.doc@, c.doc@);
    prefix_trans(a.ordinal@, b.ordinal@, c.ordinal@);
    prefix_trans(a.docids@, b.docids@, c.docids@);
}

pub proof fn grown_refl(a: &EMcProgram)
    ensures
        grown(a, a),
{
    assert(a.clauses@.subrange(0, a.clauses@.len() as int) =~= a.clauses@);
    assert(a.doc@.subrange(0, a.doc@.len() as int) =~= a.doc@);
    assert(a.ordinal@.subrange(0, a.ordinal@.len() as int) =~= a.ordinal@);
    assert(a.docids@.subrange(0, a.docids@.len() as int) =~= a.docids@);
}

// The program before any document: every vector + both ghost sequences empty.
pub open spec fn empty_program(p: &EMcProgram) -> bool {
    &&& p.clauses@.len() == 0
    &&& p.doc@.len() == 0
    &&& p.ordinal@.len() == 0
    &&& p.docids@.len() == 0
    &&& p.ds@ == Seq::<DocFile>::empty()
    &&& p.fs@ == Seq::<Term>::empty()
}

pub fn new_program() -> (p: EMcProgram)
    ensures
        empty_program(&p),
{
    EMcProgram {
        clauses: Vec::new(),
        doc: Vec::new(),
        ordinal: Vec::new(),
        docids: Vec::new(),
        ds: Ghost(Seq::empty()),
        fs: Ghost(Seq::empty()),
    }
}

pub proof fn empty_program_ok(nodes: Seq<ENode>, p: &EMcProgram)
    requires
        empty_program(p),
    ensures
        mc_program_ok(nodes, p),
{
    let prog = ckc_spec::model::program_of(p.ds@, p.fs@, 0, Seq::empty());
    assert(ckc_spec::replay::db_of(p.ds@) =~= Seq::empty()) by {
        assert(p.ds@.map_values(|d: DocFile| ckc_spec::replay::doc_db(d)) =~= Seq::empty());
    }
    assert_seqs_equal!(crate::k2_engine::db_view(nodes, p.clauses@) == prog.clauses);
    assert_seqs_equal!(nats(p.doc@) == prog.doc);
}

// One document's bytes → its parsed v1 document (decode_doc's reading), or None.
fn parse_doc(arena: &mut ETermArena, doc: &Vec<u8>) -> (r: Option<(EParsedV1, Ghost<DocFile>)>)
    requires
        crate::k2_term::arena_ok(old(arena)),
    ensures
        crate::k2_term::arena_ok(final(arena)),
        old(arena).nodes@.is_prefix_of(final(arena).nodes@),
        r matches Some((pp, d)) ==> {
            &&& crate::v1_term_impl::parsed_doc_roots_ok(final(arena).nodes@, &pp)
            &&& crate::v1_term_impl::parsed_metadata_ok(&pp)
            &&& pp@ == ckc_spec::v1text::V1File::Doc(d@)
            &&& ckc_spec::v1text::wf_doc(d@)
            &&& ckc_spec::model::decode_doc(doc@) == Some(d@)
        },
{
    let parsed = match crate::v1_impl::v1_parse(doc, arena) {
        Some(parsed) => parsed,
        None => return None,
    };
    proof {
        reveal(crate::v1_term_impl::parsed_metadata_ok);
        reveal(ckc_spec::v1text::accepts);
        reveal(ckc_spec::replay::the_v1);
        assert(ckc_spec::v1text::accepts(doc@));
        assert(ckc_spec::v1text::wf_v1(parsed@));
    }
    match parsed.class {
        EV1Class::Doc => {},
        _ => return None,
    }
    let ghost d = choose|d: DocFile| parsed@ == ckc_spec::v1text::V1File::Doc(d);
    proof {
        assert(parsed@ is Doc);
        assert(ckc_spec::v1text::wf_doc(d));
    }
    Some((parsed, Ghost(d)))
}

// A parsed document appended as p's next document: its docid, its clauses (document_db), per
// clause its document index + ordinal.
fn append_doc(
    arena: &mut ETermArena,
    p: &mut EMcProgram,
    parsed: &EParsedV1,
    Ghost(d): Ghost<DocFile>,
)
    requires
        crate::k2_term::arena_ok(old(arena)),
        mc_program_ok(old(arena).nodes@, old(p)),
        old(p).fs@ == Seq::<Term>::empty(),
        old(p).docids@.len() == old(p).ds@.len(),
        crate::v1_term_impl::parsed_doc_roots_ok(old(arena).nodes@, parsed),
        crate::v1_term_impl::parsed_metadata_ok(parsed),
        parsed@ == ckc_spec::v1text::V1File::Doc(d),
        ckc_spec::v1text::wf_doc(d),
    ensures
        crate::k2_term::arena_ok(final(arena)),
        old(arena).nodes@.is_prefix_of(final(arena).nodes@),
        grown(old(p), final(p)),
        mc_program_ok(final(arena).nodes@, final(p)),
        final(p).fs@ == Seq::<Term>::empty(),
        final(p).ds@ == old(p).ds@.push(d),
        final(p).docids@.len() == final(p).ds@.len(),
        forall|j: int|
            old(p).doc@.len() <= j < final(p).doc@.len() ==> final(p).doc@[j] == old(p).ds@.len(),
{
    let ghost origin = arena.nodes@;
    let ghost di0 = p.docids@;
    p.docids.push(parsed.docid.clone());
    let dix = p.docids.len() - 1;
    let part = crate::k2_bridge::document_db(arena, parsed, Ghost(d));
    proof {
        crate::k2_engine::db_models_prefix(origin, arena.nodes@, p.clauses@);
    }
    let n = part.len();
    let ghost ds0 = p.ds@;
    let ghost view0 = crate::k2_engine::db_view(arena.nodes@, p.clauses@);
    let ghost doc0 = p.doc@;
    let ghost ord0 = p.ordinal@;
    crate::k2_bridge::append_db(arena, &mut p.clauses, part);
    let mut k = 0usize;
    while k < n
        invariant
            k <= n,
            p.doc@.len() == doc0.len() + k,
            forall|j: int| 0 <= j < doc0.len() ==> p.doc@[j] == doc0[j],
            forall|j: int| doc0.len() <= j < p.doc@.len() ==> p.doc@[j] == dix,
            p.ordinal@.len() == ord0.len() + k,
            forall|j: int| 0 <= j < ord0.len() ==> p.ordinal@[j] == ord0[j],
        decreases n - k,
    {
        p.doc.push(dix);
        p.ordinal.push(k);
        k += 1;
    }
    proof {
        assert(dix == ds0.len());
        assert(p.docids@.subrange(0, di0.len() as int) =~= di0);
        crate::k2_load::db_of_push(ds0, d);
        doc_index_push(ds0, d);
        let prog0 = ckc_spec::model::program_of(ds0, Seq::empty(), 0, Seq::empty());
        let prog1 = ckc_spec::model::program_of(ds0.push(d), Seq::empty(), 0, Seq::empty());
        assert(view0 == prog0.clauses);
        assert(nats(doc0) == prog0.doc);
        assert(n == ckc_spec::replay::doc_db(d).len());
        assert_seqs_equal!(crate::k2_engine::db_view(arena.nodes@, p.clauses@) == prog1.clauses, j => {
            if j < view0.len() {
                assert(crate::k2_engine::db_view(arena.nodes@, p.clauses@)[j] == view0[j]);
            }
        });
        let di_0 = ckc_spec::model::doc_index(ds0);
        let di_1 = ckc_spec::model::doc_index(ds0.push(d));
        assert(prog0.doc.len() == di_0.len());
        assert(di_1.len() == di_0.len() + n);
        assert_seqs_equal!(nats(p.doc@) == prog1.doc, j => {
            assert(prog1.doc[j] == di_1[j]);
            if j < doc0.len() {
                assert(nats(p.doc@)[j] == nats(doc0)[j]);
                assert(nats(doc0)[j] == prog0.doc[j]);
                assert(prog0.doc[j] == di_0[j]);
            } else {
                assert(nats(p.doc@)[j] == dix as nat);
            }
        });
        assert(p.doc@.subrange(0, doc0.len() as int) =~= doc0);
        assert(p.ordinal@.subrange(0, ord0.len() as int) =~= ord0);
    }
    p.ds = Ghost(ds0.push(d));
}

// Contract mc D1 in two steps (S6 warm seam): appends documents to p, each its next document
// (its two records + its clauses); the direct facts stay empty. Every return path only grows the
// exec vectors (`grown`), so a caller can truncate them back; Document(i) indexes `docs`.
pub fn push_docs(arena: &mut ETermArena, p: &mut EMcProgram, docs: &Vec<Vec<u8>>) -> (r: Result<
    (),
    EMcInput,
>)
    requires
        crate::k2_term::arena_ok(old(arena)),
        mc_program_ok(old(arena).nodes@, old(p)),
        old(p).fs@ == Seq::<Term>::empty(),
        old(p).docids@.len() == old(p).ds@.len(),
    ensures
        crate::k2_term::arena_ok(final(arena)),
        old(arena).nodes@.is_prefix_of(final(arena).nodes@),
        grown(old(p), final(p)),
        r matches Err(e) ==> (e matches EMcInput::Document(i) && i < docs@.len()),
        r is Ok ==> {
            &&& mc_program_ok(final(arena).nodes@, final(p))
            &&& final(p).fs@ == Seq::<Term>::empty()
            &&& final(p).docids@.len() == final(p).ds@.len()
            &&& final(p).ds@.len() == old(p).ds@.len() + docs@.len()
            &&& old(p).ds@.is_prefix_of(final(p).ds@)
            &&& forall|k: int|
                0 <= k < docs@.len() ==> ckc_spec::model::decode_doc(#[trigger] docs@[k]@) == Some(
                    final(p).ds@[old(p).ds@.len() + k],
                )
            &&& forall|j: int|
                old(p).doc@.len() <= j < final(p).doc@.len() ==> old(p).ds@.len()
                    <= #[trigger] final(p).doc@[j] < final(p).ds@.len()
        },
{
    let ghost origin = arena.nodes@;
    let ghost d0 = p.ds@.len();
    let ghost ds_in = p.ds@;
    let ghost dl0 = p.doc@.len();
    proof {
        assert(origin.is_prefix_of(arena.nodes@)) by {
            assert(arena.nodes@.subrange(0, origin.len() as int) =~= origin);
        }
        assert(ds_in.subrange(0, ds_in.len() as int) =~= ds_in);
        grown_refl(p);
    }
    let mut i = 0usize;
    while i < docs.len()
        invariant
            crate::k2_term::arena_ok(arena),
            origin == old(arena).nodes@,
            origin.is_prefix_of(arena.nodes@),
            i <= docs@.len(),
            d0 == old(p).ds@.len(),
            ds_in == old(p).ds@,
            dl0 == old(p).doc@.len(),
            p.ds@.len() == d0 + i,
            ds_in.is_prefix_of(p.ds@),
            p.fs@ == Seq::<Term>::empty(),
            p.docids@.len() == p.ds@.len(),
            forall|k: int|
                0 <= k < i ==> ckc_spec::model::decode_doc(#[trigger] docs@[k]@) == Some(
                    p.ds@[d0 + k],
                ),
            forall|j: int| dl0 <= j < p.doc@.len() ==> d0 <= #[trigger] p.doc@[j] < p.ds@.len(),
            mc_program_ok(arena.nodes@, p),
            grown(old(p), p),
        decreases docs.len() - i,
    {
        let ghost before = arena.nodes@;
        let ghost pre = *p;
        let parsed = parse_doc(arena, &docs[i]);
        proof {
            crate::k2_load::prefix_chain(origin, before, arena.nodes@);
            mc_program_ok_prefix(before, arena.nodes@, p);
        }
        let (pp, gd) = match parsed {
            Some(x) => x,
            None => return Err(EMcInput::Document(i)),
        };
        let ghost mid = arena.nodes@;
        append_doc(arena, p, &pp, gd);
        proof {
            crate::k2_load::prefix_chain(origin, mid, arena.nodes@);
            grown_trans(old(p), &pre, p);
            let ds0 = pre.ds@;
            assert(p.ds@.subrange(0, ds0.len() as int) =~= ds0);
            prefix_trans(ds_in, ds0, p.ds@);
            assert forall|k2: int| 0 <= k2 < i + 1 implies ckc_spec::model::decode_doc(
                #[trigger] docs@[k2]@,
            ) == Some(p.ds@[d0 + k2]) by {
                if k2 < i {
                    assert(p.ds@[d0 + k2] == ds0[d0 + k2]);
                } else {
                    assert(p.ds@[d0 + k2] == gd@);
                }
            }
            assert(pre.doc@.is_prefix_of(p.doc@));
            assert forall|j: int| dl0 <= j < p.doc@.len() implies d0 <= #[trigger] p.doc@[j]
                < p.ds@.len() by {
                if j < pre.doc@.len() {
                    assert(p.doc@[j] == pre.doc@.subrange(0, pre.doc@.len() as int)[j]) by {
                        assert(pre.doc@ =~= p.doc@.subrange(0, pre.doc@.len() as int));
                    }
                }
            }
        }
        i += 1;
    }
    Ok(())
}

// The direct facts (S6): appended to p as its last pseudo-document (index = its document count);
// every return path only grows the exec vectors; Fact(j) indexes `facts`.
pub fn push_facts(arena: &mut ETermArena, p: &mut EMcProgram, facts: &Vec<Vec<u8>>) -> (r: Result<
    (),
    EMcInput,
>)
    requires
        crate::k2_term::arena_ok(old(arena)),
        mc_program_ok(old(arena).nodes@, old(p)),
        old(p).fs@ == Seq::<Term>::empty(),
        old(p).docids@.len() == old(p).ds@.len(),
    ensures
        crate::k2_term::arena_ok(final(arena)),
        old(arena).nodes@.is_prefix_of(final(arena).nodes@),
        grown(old(p), final(p)),
        final(p).ds@ == old(p).ds@,
        final(p).docids@ == old(p).docids@,
        forall|q: int|
            old(p).doc@.len() <= q < final(p).doc@.len() ==> #[trigger] final(p).doc@[q] == old(
                p,
            ).ds@.len(),
        r matches Err(e) ==> (e matches EMcInput::Fact(j) && j < facts@.len()),
        r is Ok ==> {
            &&& mc_program_ok(final(arena).nodes@, final(p))
            &&& ckc_spec::model::terms_decode(ckc_spec::model::bytes_seq(facts@), final(p).fs@)
        },
{
    let ghost origin = arena.nodes@;
    let nd = p.docids.len();
    proof {
        assert(origin.is_prefix_of(arena.nodes@)) by {
            assert(arena.nodes@.subrange(0, origin.len() as int) =~= origin);
        }
        grown_refl(p);
    }
    let mut j = 0usize;
    while j < facts.len()
        invariant
            crate::k2_term::arena_ok(arena),
            origin == old(arena).nodes@,
            origin.is_prefix_of(arena.nodes@),
            j <= facts@.len(),
            p.ds@ == old(p).ds@,
            p.docids@ == old(p).docids@,
            nd == p.ds@.len(),
            forall|q: int| old(p).doc@.len() <= q < p.doc@.len() ==> #[trigger] p.doc@[q] == nd,
            p.fs@.len() == j,
            forall|k: int|
                0 <= k < j ==> ckc_spec::model::term_decodes(#[trigger] facts@[k]@, p.fs@[k]),
            mc_program_ok(arena.nodes@, p),
            grown(old(p), p),
        decreases facts.len() - j,
    {
        let ghost before = arena.nodes@;
        let ghost c_it = p.clauses@;
        let ghost dd_it = p.doc@;
        let ghost o_it = p.ordinal@;
        let root = crate::mc_term::decode_term(arena, &facts[j]);
        proof {
            crate::k2_load::prefix_chain(origin, before, arena.nodes@);
            crate::k2_engine::db_models_prefix(before, arena.nodes@, p.clauses@);
        }
        let root = match root {
            Some(root) => root,
            None => return Err(EMcInput::Fact(j)),
        };
        let ghost t = arena@[root as int];
        let ghost fs0 = p.fs@;
        let ghost view0 = crate::k2_engine::db_view(arena.nodes@, p.clauses@);
        let ghost doc0 = p.doc@;
        p.clauses.push(EClause { head: root, body: Vec::new() });
        p.doc.push(nd);
        p.ordinal.push(j);
        proof {
            assert forall|q: int| old(p).doc@.len() <= q < p.doc@.len() implies #[trigger] p.doc@[q]
                == nd by {
                if q < doc0.len() {
                    assert(p.doc@[q] == doc0[q]);
                }
            }
            let prog0 = ckc_spec::model::program_of(p.ds@, fs0, 0, Seq::empty());
            let prog1 = ckc_spec::model::program_of(p.ds@, fs0.push(t), 0, Seq::empty());
            let last = p.clauses@.len() - 1;
            assert(crate::k2_engine::body_items_view(arena.nodes@, p.clauses@[last].body@)
                =~= Seq::<ckc_spec::v1text::BodyItem>::empty());
            assert(crate::k2_engine::clause_valid(arena.nodes@, &p.clauses@[last]));
            assert(crate::k2_engine::db_valid(arena.nodes@, p.clauses@)) by {
                assert forall|q: int|
                    0 <= q < p.clauses@.len() implies #[trigger] crate::k2_engine::clause_valid(
                    arena.nodes@,
                    &p.clauses@[q],
                ) by {
                    if q < last {
                        assert(crate::k2_engine::clause_valid(arena.nodes@, &p.clauses@[q]));
                    }
                }
            }
            assert(view0 == prog0.clauses);
            assert(nats(doc0) == prog0.doc);
            assert_seqs_equal!(crate::k2_engine::db_view(arena.nodes@, p.clauses@) == prog1.clauses, q => {
                if q < view0.len() {
                    assert(crate::k2_engine::db_view(arena.nodes@, p.clauses@)[q] == view0[q]);
                }
            });
            let di = ckc_spec::model::doc_index(p.ds@);
            assert(prog0.doc.len() == di.len() + fs0.len());
            assert(prog1.doc.len() == di.len() + fs0.len() + 1);
            assert_seqs_equal!(nats(p.doc@) == prog1.doc, q => {
                if q < doc0.len() {
                    assert(nats(p.doc@)[q] == nats(doc0)[q]);
                    assert(nats(doc0)[q] == prog0.doc[q]);
                    if q < di.len() {
                        assert(prog0.doc[q] == di[q]);
                        assert(prog1.doc[q] == di[q]);
                    } else {
                        assert(prog0.doc[q] == p.ds@.len());
                        assert(prog1.doc[q] == p.ds@.len());
                    }
                } else {
                    assert(q == doc0.len());
                    assert(nats(p.doc@)[q] == nd);
                    assert(prog1.doc[q] == p.ds@.len());
                }
            });
            assert(p.clauses@.subrange(0, c_it.len() as int) =~= c_it);
            assert(p.doc@.subrange(0, dd_it.len() as int) =~= dd_it);
            assert(p.ordinal@.subrange(0, o_it.len() as int) =~= o_it);
            prefix_trans(old(p).clauses@, c_it, p.clauses@);
            prefix_trans(old(p).doc@, dd_it, p.doc@);
            prefix_trans(old(p).ordinal@, o_it, p.ordinal@);
        }
        p.fs = Ghost(fs0.push(t));
        proof {
            assert forall|k: int| 0 <= k < j + 1 implies ckc_spec::model::term_decodes(
                #[trigger] facts@[k]@,
                p.fs@[k],
            ) by {
                if k < j {
                    assert(p.fs@[k] == fs0[k]);
                }
            }
        }
        j += 1;
    }
    proof {
        assert forall|k: int| 0 <= k < facts@.len() implies ckc_spec::model::term_decodes(
            #[trigger] ckc_spec::model::bytes_seq(facts@)[k],
            p.fs@[k],
        ) by {
            assert(ckc_spec::model::bytes_seq(facts@)[k] == facts@[k]@);
        }
    }
    Ok(())
}

pub fn load_program(arena: &mut ETermArena, docs: &Vec<Vec<u8>>, facts: &Vec<Vec<u8>>) -> (r:
    Result<EMcProgram, EMcInput>)
    requires
        crate::k2_term::arena_ok(old(arena)),
    ensures
        crate::k2_term::arena_ok(final(arena)),
        old(arena).nodes@.is_prefix_of(final(arena).nodes@),
        r matches Ok(p) ==> {
            &&& mc_program_ok(final(arena).nodes@, &p)
            &&& ckc_spec::model::docs_decode(ckc_spec::model::bytes_seq(docs@), p.ds@)
            &&& ckc_spec::model::terms_decode(ckc_spec::model::bytes_seq(facts@), p.fs@)
        },
{
    let ghost origin = arena.nodes@;
    let mut p = new_program();
    proof {
        empty_program_ok(arena.nodes@, &p);
    }
    if let Err(e) = push_docs(arena, &mut p, docs) {
        return Err(e);
    }
    let ghost mid = arena.nodes@;
    if let Err(e) = push_facts(arena, &mut p, facts) {
        proof {
            crate::k2_load::prefix_chain(origin, mid, arena.nodes@);
        }
        return Err(e);
    }
    proof {
        crate::k2_load::prefix_chain(origin, mid, arena.nodes@);
        assert forall|k: int| 0 <= k < docs@.len() implies ckc_spec::model::decode_doc(
            #[trigger] ckc_spec::model::bytes_seq(docs@)[k],
        ) == Some(p.ds@[k]) by {
            assert(ckc_spec::model::bytes_seq(docs@)[k] == docs@[k]@);
        }
    }
    Ok(p)
}

} // verus!
