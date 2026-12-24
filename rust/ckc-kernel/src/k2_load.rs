use crate::k2_buckets::*;
use crate::k2_engine::EClause;
#[cfg(verus_keep_ghost)]
use crate::k2_engine::{
    db_models_prefix, db_valid, db_view, root_terms, roots_models_prefix, roots_valid,
};
use crate::k2_manifest::v1_manifest_impl;
use crate::k2_output::{atom_root, manifest_unreadable_out};
#[cfg(verus_keep_ghost)]
use crate::k2_term::arena_ok;
use crate::k2_term::{ENode, ETermArena};
use crate::v1_term_impl::EParsedV1;
use ckc_spec::replay::*;
use ckc_spec::v1text::DocFile;
#[cfg(verus_keep_ghost)]
use vstd::assert_seqs_equal;
use vstd::prelude::*;

verus! {

pub open spec fn row_paths(rows: Seq<ERow>, payload: bool) -> Seq<Seq<u8>> {
    rows.map_values(
        |r: ERow|
            if payload {
                r.payload@
            } else {
                r.pl@
            },
    )
}

pub open spec fn missing_view(rows: Seq<ERow>, payload: bool, index: Option<usize>) -> Option<
    Seq<u8>,
> {
    match index {
        Some(i) => Some(row_paths(rows, payload)[i as int]),
        None => None,
    }
}

fn missing_index(rows: &Vec<ERow>, cells: &Vec<ESrc>, payload: bool) -> (out: Option<usize>)
    requires
        rows@.len() == cells@.len(),
    ensures
        out matches Some(i) ==> i < rows@.len(),
        missing_view(rows@, payload, out) == first_missing(
            row_paths(rows@, payload),
            srcs(cells@),
            0,
        ),
{
    let mut i = 0usize;
    while i < rows.len()
        invariant
            i <= rows@.len(),
            rows@.len() == cells@.len(),
            first_missing(row_paths(rows@, payload), srcs(cells@), 0) == first_missing(
                row_paths(rows@, payload),
                srcs(cells@),
                i as nat,
            ),
        decreases rows.len() - i,
    {
        if let ESrc::Missing = &cells[i] {
            return Some(i);
        }
        proof {
            reveal_with_fuel(first_missing, 1);
        }
        i += 1;
    }
    None
}

pub fn manifest_stage_exec(mpath: &[u8], m: &ESrc, pls: &Vec<ESrc>, pys: &Vec<ESrc>) -> (out:
    Result<Vec<ERow>, EOut>)
    requires
        cells_ok(m@, srcs(pls@), srcs(pys@)),
    ensures
        rows_view(out) == manifest_stage(mpath@, m@, srcs(pls@), srcs(pys@)),
        out matches Ok(rows) ==> rows.len() == pls.len() && rows.len() == pys.len(),
{
    let rows = match v1_manifest_impl(mpath, m) {
        Err(out) => return Err(out),
        Ok(rows) => rows,
    };
    proof {
        let models = rows@.map_values(|r: ERow| r@);
        assert(parse_manifest(src_bytes(m@)) == MOut::Rows(models));
        assert_seqs_equal!(row_paths(rows@, false) == models.map_values(|r: MRow| r.pl));
        assert_seqs_equal!(row_paths(rows@, true) == models.map_values(|r: MRow| r.payload));
    }
    if let Some(i) = missing_index(&rows, pls, false) {
        return Err(manifest_unreadable_out(mpath, &rows[i].pl));
    }
    if let Some(i) = missing_index(&rows, pys, true) {
        return Err(manifest_unreadable_out(mpath, &rows[i].payload));
    }
    Ok(rows)
}

// The paths of the given rows.
pub open spec fn picked(rows: Seq<ERow>, firsts: Seq<usize>) -> Seq<Seq<u8>> {
    firsts.map_values(|r: usize| rows[r as int].pl@)
}

pub open spec fn path_hash(path: Seq<u8>) -> u64 {
    crate::k2_index::fold_bytes(path, 0)
}

spec fn picked_hashes(rows: Seq<ERow>, firsts: Seq<usize>) -> Seq<u64> {
    picked(rows, firsts).map_values(|p: Seq<u8>| path_hash(p))
}

// Each distinct path once, by its first row.
pub open spec fn first_rows_ok(rows: Seq<ERow>, firsts: Seq<usize>) -> bool {
    let models = rows.map_values(|r: ERow| r@);
    forall|k: int|
        0 <= k < firsts.len() ==> (#[trigger] firsts[k] as int) < rows.len() && firsts[k] as nat
            == row_index(models, rows[firsts[k] as int].pl@, 0)
}

proof fn row_index_at(models: Seq<MRow>, i: int, from: nat)
    requires
        from <= i < models.len(),
        forall|j: int| from <= j < i ==> (#[trigger] models[j]).pl != models[i].pl,
    ensures
        row_index(models, models[i].pl, from) == i,
    decreases i - from,
{
    reveal_with_fuel(row_index, 2);
    if from < i {
        assert(models[from as int].pl != models[i].pl);
        row_index_at(models, i, from + 1);
    }
}

// Whether one of the picked rows has the path.
fn picked_has(
    rows: &Vec<ERow>,
    firsts: &Vec<usize>,
    seen: &EBuckets,
    path: &Vec<u8>,
    h: u64,
) -> (out: bool)
    requires
        first_rows_ok(rows@, firsts@),
        bucketed(*seen, picked_hashes(rows@, firsts@)),
        h == path_hash(path@),
    ensures
        out == picked(rows@, firsts@).contains(path@),
{
    let ghost paths = picked(rows@, firsts@);
    let ghost hs = picked_hashes(rows@, firsts@);
    let list = match listed(seen, h) {
        Some(list) => list,
        None => {
            proof {
                assert(exact(bucket(*seen, h), hs, h));
                assert forall|k: int| 0 <= k < paths.len() implies paths[k] != path@ by {
                    if paths[k] == path@ {
                        assert(hs[k] == h);
                    }
                }
            }
            return false;
        },
    };
    proof {
        assert(exact(bucket(*seen, h), hs, h));
    }
    let mut p = 0usize;
    while p < list.len()
        invariant
            first_rows_ok(rows@, firsts@),
            paths == picked(rows@, firsts@),
            hs == picked_hashes(rows@, firsts@),
            exact(list@, hs, h),
            p <= list.len(),
            forall|q: int| 0 <= q < p ==> paths[#[trigger] list@[q] as int] != path@,
        decreases list.len() - p,
    {
        let k = list[p];
        proof {
            assert((list@[p as int] as int) < hs.len());
            assert(paths[k as int] == rows@[firsts@[k as int] as int].pl@);
        }
        if crate::k2_engine::vec_equal(&rows[firsts[k]].pl, path) {
            return true;
        }
        p += 1;
    }
    proof {
        assert forall|k: int| 0 <= k < paths.len() implies paths[k] != path@ by {
            if paths[k] == path@ {
                assert(hs[k] == h);
                let q = choose|q: int| 0 <= q < list@.len() && list@[q] == k as usize;
                assert(paths[list@[q] as int] != path@);
            }
        }
    }
    false
}

// The manifest's distinct documents, each by its first row (contract kca D4).
pub fn first_rows(rows: &Vec<ERow>) -> (out: Vec<usize>)
    ensures
        first_rows_ok(rows@, out@),
        picked(rows@, out@) == unique_paths(rows@.map_values(|r: ERow| r@)),
{
    let ghost models = rows@.map_values(|r: ERow| r@);
    let mut out: Vec<usize> = Vec::new();
    let mut seen = no_buckets();
    proof {
        assert(picked(rows@, out@) =~= Seq::empty());
        assert(picked_hashes(rows@, out@) =~= Seq::empty());
    }
    let mut i = 0usize;
    while i < rows.len()
        invariant
            i <= rows.len(),
            out.len() <= i,
            models == rows@.map_values(|r: ERow| r@),
            first_rows_ok(rows@, out@),
            bucketed(seen, picked_hashes(rows@, out@)),
            unique_paths(models) == unique_from(models, i as nat, picked(rows@, out@)),
            forall|j: int| 0 <= j < i ==> picked(rows@, out@).contains((#[trigger] models[j]).pl),
        decreases rows.len() - i,
    {
        let ghost before = out@;
        let ghost paths = picked(rows@, before);
        let h = crate::k2_index::fold_exec(&rows[i].pl, 0);
        proof {
            assert(models[i as int].pl == rows@[i as int].pl@);
            reveal_with_fuel(unique_from, 1);
        }
        if !picked_has(rows, &out, &seen, &rows[i].pl, h) {
            put(&mut seen, h, out.len(), Ghost(picked_hashes(rows@, before)));
            out.push(i);
            proof {
                let path = models[i as int].pl;
                assert(picked(rows@, out@) =~= paths.push(path));
                assert(picked_hashes(rows@, out@) =~= picked_hashes(rows@, before).push(h));
                assert forall|j: int| 0 <= j < i implies (#[trigger] models[j]).pl != path by {
                    assert(paths.contains(models[j].pl));
                }
                row_index_at(models, i as int, 0);
                assert forall|k: int| 0 <= k < out@.len() implies (#[trigger] out@[k] as int)
                    < rows.len() && out@[k] as nat == row_index(
                    models,
                    rows@[out@[k] as int].pl@,
                    0,
                ) by {
                    if k < before.len() {
                        assert(out@[k] == before[k]);
                    }
                }
                assert forall|j: int| 0 <= j < i + 1 implies picked(rows@, out@).contains(
                    (#[trigger] models[j]).pl,
                ) by {
                    if j < i {
                        let k = choose|k: int| 0 <= k < paths.len() && paths[k] == models[j].pl;
                        assert(picked(rows@, out@)[k] == models[j].pl);
                    } else {
                        assert(picked(rows@, out@)[before.len() as int] == path);
                    }
                }
            }
        }
        i += 1;
    }
    proof {
        reveal_with_fuel(unique_from, 1);
    }
    out
}

pub struct ELoaded {
    pub db: Vec<EClause>,
    pub docids: Vec<usize>,
    pub coords: Vec<crate::k3_coords::ECoord>,
    pub cells: Vec<usize>,  // per document the cell that holds its text
    pub docs: Ghost<Seq<DocFile>>,
}

pub open spec fn cell_texts(cells: Seq<usize>, pls: Seq<ESrc>) -> Seq<Seq<u8>> {
    cells.map_values(|c: usize| src_bytes(pls[c as int]@))
}

pub open spec fn cells_in(cells: Seq<usize>, n: int) -> bool {
    forall|k: int| 0 <= k < cells.len() ==> #[trigger] cells[k] < n
}

pub open spec fn loaded_ok(nodes: Seq<ENode>, loaded: &ELoaded) -> bool {
    &&& db_valid(nodes, loaded.db@)
    &&& db_view(nodes, loaded.db@) == db_of(loaded.docs@)
    &&& crate::k3_coords::coords_ok(loaded.coords@)
    &&& crate::k3_coords::coords_view(loaded.coords@) == ckc_spec::trace::coords_of(loaded.docs@)
    &&& roots_valid(nodes, loaded.docids@)
    &&& loaded.docids@.len() == loaded.docs@.len()
    &&& root_terms(nodes, loaded.docids@) == loaded.docs@.map_values(
        |d: DocFile| ckc_spec::term::Term::Atom(d.docid),
    )
}

pub open spec fn loaded_view(out: Result<ELoaded, EOut>) -> Result<Seq<DocFile>, Out> {
    match out {
        Ok(loaded) => Ok(loaded.docs@),
        Err(out) => Err(out@),
    }
}

pub proof fn loaded_prefix(before: Seq<ENode>, after: Seq<ENode>, loaded: &ELoaded)
    requires
        before.is_prefix_of(after),
        loaded_ok(before, loaded),
    ensures
        loaded_ok(after, loaded),
{
    db_models_prefix(before, after, loaded.db@);
    roots_models_prefix(before, after, loaded.docids@);
}

fn empty_loaded(arena: &ETermArena) -> (out: ELoaded)
    ensures
        loaded_ok(arena.nodes@, &out),
        out.docs@ == Seq::<DocFile>::empty(),
        out.cells@ == Seq::<usize>::empty(),
{
    let out = ELoaded {
        db: Vec::new(),
        docids: Vec::new(),
        coords: Vec::new(),
        cells: Vec::new(),
        docs: Ghost(Seq::empty()),
    };
    proof {
        assert_seqs_equal!(db_view(arena.nodes@, out.db@) == Seq::empty());
        assert_seqs_equal!(out.docs@.map_values(|d: DocFile| doc_db(d)) == Seq::empty());
        assert_seqs_equal!(out.docs@.map_values(|d: DocFile| ckc_spec::trace::doc_coords(d)) == Seq::empty());
        assert_seqs_equal!(crate::k3_coords::coords_view(out.coords@) == Seq::empty());
        assert_seqs_equal!(root_terms(arena.nodes@, out.docids@)
            == out.docs@.map_values(|d: DocFile| ckc_spec::term::Term::Atom(d.docid)));
    }
    out
}

pub proof fn db_of_push(docs: Seq<DocFile>, doc: DocFile)
    ensures
        db_of(docs.push(doc)) == db_of(docs) + doc_db(doc),
{
    let parts = docs.map_values(|d: DocFile| doc_db(d));
    assert_seqs_equal!(docs.push(doc).map_values(|d: DocFile| doc_db(d)) == parts.push(doc_db(doc)));
    parts.lemma_flatten_push(doc_db(doc));
}

proof fn coords_of_push(docs: Seq<DocFile>, doc: DocFile)
    ensures
        ckc_spec::trace::coords_of(docs.push(doc)) == ckc_spec::trace::coords_of(docs)
            + ckc_spec::trace::doc_coords(doc),
{
    let parts = docs.map_values(|d: DocFile| ckc_spec::trace::doc_coords(d));
    assert_seqs_equal!(docs.push(doc).map_values(|d: DocFile| ckc_spec::trace::doc_coords(d)) == parts.push(ckc_spec::trace::doc_coords(doc)));
    parts.lemma_flatten_push(ckc_spec::trace::doc_coords(doc));
}

proof fn docs_of_push(members: Seq<ckc_spec::v1text::V1File>, member: ckc_spec::v1text::V1File)
    ensures
        docs_of(members.push(member)) == docs_of(members) + match member {
            ckc_spec::v1text::V1File::Doc(d) => seq![d],
            _ => Seq::empty(),
        },
    decreases members.len(),
{
    if members.len() > 0 {
        docs_of_push(members.drop_first(), member);
        assert_seqs_equal!(members.push(member).drop_first() == members.drop_first().push(member));
        reveal_with_fuel(docs_of, 2);
    } else {
        reveal_with_fuel(docs_of, 2);
    }
}

// Member i read: a document's cell joins the cells, + its text the texts.
proof fn texts_push(bs: Seq<Seq<u8>>, i: int, cells: Seq<usize>, pls: Seq<ESrc>, cell: usize)
    requires
        0 <= i < bs.len(),
        bs[i] == src_bytes(pls[cell as int]@),
        cell_texts(cells, pls) == bs.take(i).filter(|b: Seq<u8>| the_v1(b) is Doc),
    ensures
        bs.take(i + 1).filter(|b: Seq<u8>| the_v1(b) is Doc) == cell_texts(
            if the_v1(bs[i]) is Doc {
                cells.push(cell)
            } else {
                cells
            },
            pls,
        ),
{
    let part = bs.take(i + 1);
    assert_seqs_equal!(part.drop_last() == bs.take(i));
    assert(part.last() == bs[i]);
    reveal(Seq::filter);
    assert_seqs_equal!(cell_texts(cells.push(cell), pls)
        == cell_texts(cells, pls).push(src_bytes(pls[cell as int]@)));
}

fn append_document(
    arena: &mut ETermArena,
    loaded: &mut ELoaded,
    parsed: &EParsedV1,
    cell: usize,
    Ghost(doc): Ghost<DocFile>,
)
    requires
        arena_ok(old(arena)),
        loaded_ok(old(arena).nodes@, old(loaded)),
        crate::v1_term_impl::parsed_doc_roots_ok(old(arena).nodes@, parsed),
        crate::v1_term_impl::parsed_metadata_ok(parsed),
        parsed@ == ckc_spec::v1text::V1File::Doc(doc),
        ckc_spec::v1text::wf_doc(doc),
    ensures
        arena_ok(final(arena)),
        old(arena).nodes@.is_prefix_of(final(arena).nodes@),
        loaded_ok(final(arena).nodes@, final(loaded)),
        final(loaded).docs@ == old(loaded).docs@.push(doc),
        final(loaded).cells@ == old(loaded).cells@.push(cell),
{
    let ghost before = arena.nodes@;
    let ghost docs = loaded.docs@;
    let mut coords = crate::k3_coords::document_coords(parsed, Ghost(doc));
    let db = crate::k2_bridge::document_db(arena, parsed, Ghost(doc));
    let ghost after_db = arena.nodes@;
    let docid = atom_root(arena, &parsed.docid);
    proof {
        loaded_prefix(before, arena.nodes@, loaded);
        db_models_prefix(after_db, arena.nodes@, db@);
        db_of_push(docs, doc);
    }
    crate::k2_bridge::append_db(arena, &mut loaded.db, db);
    let ghost prior_ids = loaded.docids@;
    proof {
        assert(prior_ids.len() == docs.len());
        assert(root_terms(arena.nodes@, prior_ids) == docs.map_values(
            |d: DocFile| ckc_spec::term::Term::Atom(d.docid),
        ));
        assert(arena.nodes@[docid as int].term@ == ckc_spec::term::Term::Atom(doc.docid));
    }
    loaded.docids.push(docid);
    loaded.cells.push(cell);
    let ghost prior_coords = loaded.coords@;
    let ghost next_coords = coords@;
    loaded.coords.append(&mut coords);
    proof {
        crate::k3_coords::coords_concat(prior_coords, next_coords);
        coords_of_push(docs, doc);
    }
    loaded.docs = Ghost(docs.push(doc));
    proof {
        assert forall|i: int| 0 <= i < loaded.docids@.len() implies loaded.docids@[i]
            < arena.nodes@.len() by {
            if i < prior_ids.len() {
                assert(loaded.docids@[i] == prior_ids[i]);
            }
        }
        assert_seqs_equal!(root_terms(arena.nodes@, loaded.docids@)
            == loaded.docs@.map_values(|d: DocFile| ckc_spec::term::Term::Atom(d.docid)), i => {
            if i < prior_ids.len() {
                assert(loaded.docids@[i] == prior_ids[i]);
                assert(root_terms(arena.nodes@, prior_ids)[i] == ckc_spec::term::Term::Atom(docs[i].docid));
                assert(loaded.docs@[i] == docs[i]);
            } else {
                assert(i == prior_ids.len());
                assert(loaded.docids@[i] == docid);
                assert(loaded.docs@[i] == doc);
            }
        });
    }
}

pub proof fn prefix_chain(before: Seq<ENode>, middle: Seq<ENode>, after: Seq<ENode>)
    requires
        before.is_prefix_of(middle),
        middle.is_prefix_of(after),
    ensures
        before.is_prefix_of(after),
{
    assert_seqs_equal!(before == after.take(before.len() as int), i => {
        assert(before[i] == middle[i]);
        assert(middle[i] == after[i]);
    });
}

fn load_inner(input_arena: ETermArena, rows: &Vec<ERow>, pls: &Vec<ESrc>) -> (out: (
    Result<ELoaded, EOut>,
    ETermArena,
))
    requires
        arena_ok(&input_arena),
        rows.len() == pls.len(),
    ensures
        arena_ok(&out.1),
        input_arena.nodes@.is_prefix_of(out.1.nodes@),
        out.0 matches Ok(loaded) ==> {
            &&& loaded_ok(out.1.nodes@, &loaded)
            &&& cells_in(loaded.cells@, pls@.len() as int)
            &&& cell_texts(loaded.cells@, pls@) == doc_texts(
                rows@.map_values(|r: ERow| r@),
                srcs(pls@),
            )
        },
        loaded_view(out.0) == load_stage(rows@.map_values(|r: ERow| r@), srcs(pls@)),
{
    hide(loaded_ok);
    hide(db_of);
    hide(doc_db);
    hide(docs_of);
    hide(crate::v1_term_impl::parsed_metadata_ok);
    let name: &[u8] = b"noncanonical";
    proof {
        reveal_byteslit(b"noncanonical");
        reveal_strlit("noncanonical");
        reveal(ckc_spec::v1text::ascii);
        assert(name@ == ckc_spec::v1text::ascii("noncanonical"@));
    }
    let ghost origin = input_arena.nodes@;
    let mut arena = input_arena;
    let ghost models = rows@.map_values(|r: ERow| r@);
    let firsts = first_rows(rows);
    let ghost ms = members(models, srcs(pls@));
    let ghost bs = unique_paths(models).map_values(
        |p: Seq<u8>| src_bytes(src_of(models, srcs(pls@), p)),
    );
    let mut loaded = empty_loaded(&arena);
    let mut i = 0usize;
    proof {
        assert_seqs_equal!(bs.take(0).filter(|b: Seq<u8>| the_v1(b) is Doc)
            == cell_texts(loaded.cells@, pls@));
        assert(ms.len() == firsts@.len());
        assert_seqs_equal!(ms.take(0) == Seq::empty());
        reveal_with_fuel(docs_of, 1);
    }
    while i < firsts.len()
        invariant
            arena_ok(&arena),
            origin == input_arena.nodes@,
            origin.is_prefix_of(arena.nodes@),
            rows.len() == pls.len(),
            i <= firsts.len(),
            models == rows@.map_values(|r: ERow| r@),
            first_rows_ok(rows@, firsts@),
            picked(rows@, firsts@) == unique_paths(models),
            ms == members(models, srcs(pls@)),
            ms.len() == firsts@.len(),
            loaded_ok(arena.nodes@, &loaded),
            bs == unique_paths(models).map_values(
                |p: Seq<u8>| src_bytes(src_of(models, srcs(pls@), p)),
            ),
            cells_in(loaded.cells@, pls@.len() as int),
            cell_texts(loaded.cells@, pls@) == bs.take(i as int).filter(
                |b: Seq<u8>| the_v1(b) is Doc,
            ),
            loaded.docs@ == docs_of(ms.take(i as int)),
            first_bad_member(models, srcs(pls@), unique_paths(models), 0) == first_bad_member(
                models,
                srcs(pls@),
                unique_paths(models),
                i as nat,
            ),
            name@ == ckc_spec::v1text::ascii("noncanonical"@),
        decreases firsts.len() - i,
    {
        let index = firsts[i];
        let ghost source = src_of(models, srcs(pls@), rows@[index as int].pl@);
        proof {
            assert(picked(rows@, firsts@)[i as int] == rows@[index as int].pl@);
        }
        let ghost before_parse = arena.nodes@;
        proof {
            assert(source == pls@[index as int]@);
            assert(ms[i as int] == the_v1(src_bytes(source)));
            assert(bs[i as int] == src_bytes(source));
            texts_push(bs, i as int, loaded.cells@, pls@, index);
        }
        let parsed = match &pls[index] {
            ESrc::Bytes(bytes) => crate::v1_impl::v1_parse(bytes, &mut arena),
            _ => None,
        };
        proof {
            loaded_prefix(before_parse, arena.nodes@, &loaded);
            prefix_chain(origin, before_parse, arena.nodes@);
        }
        let parsed = match parsed {
            None => {
                proof {
                    assert(!(source is Bytes) || !ckc_spec::v1text::accepts(src_bytes(source)));
                    reveal_with_fuel(first_bad_member, 1);
                }
                let error = crate::k2_output::named_atom_error(name, &rows[index].pl, false);
                return (Err(error), arena);
            },
            Some(parsed) => parsed,
        };
        proof {
            assert(source is Bytes);
            assert(ckc_spec::v1text::accepts(src_bytes(source)));
            assert(parsed@ == ms[i as int]);
            assert(ckc_spec::v1text::wf_v1(parsed@));
            docs_of_push(ms.take(i as int), parsed@);
            assert_seqs_equal!(ms.take(i as int + 1) == ms.take(i as int).push(parsed@));
            reveal(crate::v1_term_impl::parsed_metadata_ok);
        }
        let ghost before_doc = arena.nodes@;
        match parsed.class {
            crate::v1_term_impl::EV1Class::Doc => {
                let ghost doc = choose|d: DocFile| parsed@ == ckc_spec::v1text::V1File::Doc(d);
                proof {
                    assert(parsed@ is Doc);
                }
                append_document(&mut arena, &mut loaded, &parsed, index, Ghost(doc));
                proof {
                    prefix_chain(origin, before_doc, arena.nodes@);
                    assert_seqs_equal!(loaded.docs@ == docs_of(ms.take(i as int)) + seq![doc]);
                    assert(loaded.docs@ == docs_of(ms.take(i as int + 1)));
                }
            },
            _ => {
                proof {
                    assert(!(parsed@ is Doc));
                    assert_seqs_equal!(loaded.docs@ == loaded.docs@ + Seq::empty());
                    assert(loaded.docs@ == docs_of(ms.take(i as int + 1)));
                }
            },
        }
        proof {
            reveal_with_fuel(first_bad_member, 1);
        }
        i += 1;
    }
    proof {
        assert_seqs_equal!(ms.take(i as int) == ms);
        assert_seqs_equal!(bs.take(i as int) == bs);
        reveal_with_fuel(first_bad_member, 1);
        reveal(loaded_ok);
        reveal(docs_of);
    }
    proof {
        assert(load_stage(models, srcs(pls@)) == Ok::<Seq<DocFile>, ckc_spec::replay::Out>(
            loaded.docs@,
        ));
    }
    (Ok(loaded), arena)
}

pub fn load_stage_exec(arena: &mut ETermArena, rows: &Vec<ERow>, pls: &Vec<ESrc>) -> (out: Result<
    ELoaded,
    EOut,
>)
    requires
        arena_ok(old(arena)),
        rows.len() == pls.len(),
    ensures
        arena_ok(final(arena)),
        old(arena).nodes@.is_prefix_of(final(arena).nodes@),
        out matches Ok(loaded) ==> {
            &&& loaded_ok(final(arena).nodes@, &loaded)
            &&& cells_in(loaded.cells@, pls@.len() as int)
            &&& cell_texts(loaded.cells@, pls@) == doc_texts(
                rows@.map_values(|r: ERow| r@),
                srcs(pls@),
            )
        },
        loaded_view(out) == load_stage(rows@.map_values(|r: ERow| r@), srcs(pls@)),
{
    let mut owned = crate::k2_reject::empty_arena();
    std::mem::swap(arena, &mut owned);
    let (out, mut owned) = load_inner(owned, rows, pls);
    std::mem::swap(arena, &mut owned);
    out
}

pub fn assertions_exec(arena: &ETermArena, rows: &Vec<ERow>, loaded: &ELoaded) -> (out: Option<
    EOut,
>)
    requires
        arena_ok(arena),
        loaded_ok(arena.nodes@, loaded),
    ensures
        crate::k2_output::option_out_view(out) == assertions(
            rows@.map_values(|r: ERow| r@),
            loaded.docs@,
        ),
{
    let name: &[u8] = b"document_records";
    proof {
        reveal_byteslit(b"document_records");
        reveal_strlit("document_records");
        reveal(ckc_spec::v1text::ascii);
        assert(name@ == ckc_spec::v1text::ascii("document_records"@));
    }
    if rows.len() != loaded.docids.len() {
        return Some(crate::k2_output::counts_error(name, rows.len(), loaded.docids.len()));
    }
    proof {
        assert_seqs_equal!(crate::k2_sort::root_terms(arena, loaded.docids@)
            == loaded.docs@.map_values(|d: DocFile| ckc_spec::term::Term::Atom(d.docid)));
        assert forall|i: int| 0 <= i < loaded.docids@.len() implies ckc_spec::term::ground(
            arena@[loaded.docids@[i] as int],
        ) by {
            assert(root_terms(arena.nodes@, loaded.docids@)[i] == ckc_spec::term::Term::Atom(
                loaded.docs@[i].docid,
            ));
        }
    }
    let distinct = crate::k2_sort::sort_unique(arena, &loaded.docids);
    if rows.len() != distinct.len() {
        Some(crate::k2_output::counts_error(name, rows.len(), distinct.len()))
    } else {
        None
    }
}

pub fn composition_exec(arena: &mut ETermArena, rows: &Vec<ERow>, pls: &Vec<ESrc>) -> (out: Result<
    ELoaded,
    EOut,
>)
    requires
        arena_ok(old(arena)),
        rows.len() == pls.len(),
    ensures
        arena_ok(final(arena)),
        old(arena).nodes@.is_prefix_of(final(arena).nodes@),
        out matches Ok(loaded) ==> loaded_ok(final(arena).nodes@, &loaded),
        loaded_view(out) == ckc_spec::answers::composition(
            rows@.map_values(|r: ERow| r@),
            srcs(pls@),
        ),
{
    if rows.len() == 0 {
        return Ok(empty_loaded(arena));
    }
    let loaded = match load_stage_exec(arena, rows, pls) {
        Err(out) => return Err(out),
        Ok(loaded) => loaded,
    };
    if let Some(out) = assertions_exec(arena, rows, &loaded) {
        return Err(out);
    }
    Ok(loaded)
}

} // verus!
