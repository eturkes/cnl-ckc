use crate::k2_reject::empty_arena;
use crate::v1_term_impl::EV1Class;
use crate::wf_terms::{EProbe, ETerms, MAX_SIZE};
#[cfg(verus_keep_ghost)]
use crate::wf_terms::{grown, holds_at, terms_ok};
#[cfg(verus_keep_ghost)]
use ckc_spec::answers::composition;
#[cfg(verus_keep_ghost)]
use ckc_spec::engine::{sort_unique, term_lt};
use ckc_spec::replay::*;
#[cfg(verus_keep_ghost)]
use ckc_spec::term::Term;
#[cfg(verus_keep_ghost)]
use ckc_spec::v1text::{DocFile, V1File, accepts};
use vstd::prelude::*;

verus! {

// A manifest whose every row has a path, a canonical document + a document name of its own passes
// `composition` (contract wfc D10). This check holds one parsed document at a time and looks each
// name up once, so a whole corpus costs its own text; a manifest it turns down goes to
// `k2_load::composition_exec`, which owns the exact refusal.
pub open spec fn atoms(names: Seq<Seq<u8>>) -> Seq<Term> {
    names.map_values(|n: Seq<u8>| Term::Atom(n))
}

pub open spec fn paths_of(rows: Seq<MRow>) -> Seq<Seq<u8>> {
    rows.map_values(|r: MRow| r.pl)
}

pub open spec fn ids_of(docs: Seq<DocFile>) -> Seq<Seq<u8>> {
    docs.map_values(|d: DocFile| d.docid)
}

pub open spec fn no_two(names: Seq<Seq<u8>>) -> bool {
    forall|i: int, j: int| 0 <= i < j < names.len() ==> #[trigger] names[i] != #[trigger] names[j]
}

pub open spec fn apart(rows: Seq<MRow>) -> bool {
    forall|i: int, j: int|
        0 <= i < j < rows.len() ==> (#[trigger] rows[i]).pl != (#[trigger] rows[j]).pl
}

// The first cells, read: each its own document.
pub open spec fn read_to(pls: Seq<Src>, docs: Seq<DocFile>) -> bool {
    &&& docs.len() <= pls.len()
    &&& forall|k: int|
        0 <= k < docs.len() ==> {
            &&& (#[trigger] pls[k]) is Bytes
            &&& accepts(src_bytes(pls[k]))
            &&& the_v1(src_bytes(pls[k])) == V1File::Doc(docs[k])
        }
}

proof fn all_kept(names: Seq<Seq<u8>>)
    requires
        no_two(names),
    ensures
        sort_unique(atoms(names)).len() == names.len(),
{
    let s = atoms(names);
    let u = sort_unique(s);
    crate::mc_order::sort_unique_canonical(s);
    assert forall|i: int, j: int| 0 <= i < u.len() && 0 <= j < u.len() && i != j implies u[i]
        != u[j] by {
        crate::k2_term::term_lt_irreflexive(u[i]);
        if i < j {
            assert(term_lt(u[i], u[j]));
        } else {
            assert(term_lt(u[j], u[i]));
        }
    }
    assert forall|i: int, j: int| 0 <= i < s.len() && 0 <= j < s.len() && i != j implies s[i]
        != s[j] by {
        if i < j {
            assert(names[i] != names[j]);
        } else {
            assert(names[j] != names[i]);
        }
    }
    u.unique_seq_to_set();
    s.unique_seq_to_set();
    s.to_set_ensures();
    u.to_set_ensures();
    assert forall|t: Term| s.to_set().contains(t) == u.to_set().contains(t) by {
        assert(u.contains(t) == s.contains(t));
    }
    assert(s.to_set() =~= u.to_set());
}

proof fn paths_unique(rows: Seq<MRow>, i: nat)
    requires
        i <= rows.len(),
        apart(rows),
    ensures
        unique_from(rows, i, paths_of(rows).take(i as int)) == paths_of(rows),
    decreases rows.len() - i,
{
    reveal_with_fuel(unique_from, 1);
    let all = paths_of(rows);
    let acc = all.take(i as int);
    if i < rows.len() {
        let p = rows[i as int].pl;
        if acc.contains(p) {
            let a = choose|a: int| 0 <= a < acc.len() && acc[a] == p;
            assert(rows[a].pl == p);
            assert(rows[a].pl != rows[i as int].pl);
        }
        assert(acc.push(p) =~= all.take(i as int + 1));
        paths_unique(rows, i + 1);
    } else {
        assert(acc =~= all);
    }
}

proof fn row_found(rows: Seq<MRow>, k: int, i: nat)
    requires
        i <= k < rows.len(),
        apart(rows),
    ensures
        row_index(rows, rows[k].pl, i) == k,
    decreases k - i,
{
    reveal_with_fuel(row_index, 1);
    if i < k {
        assert(rows[i as int].pl != rows[k].pl);
        row_found(rows, k, i + 1);
    }
}

proof fn none_bad(rows: Seq<MRow>, pls: Seq<Src>, docs: Seq<DocFile>, i: nat)
    requires
        apart(rows),
        read_to(pls, docs),
        rows.len() == pls.len(),
        docs.len() == pls.len(),
        i <= rows.len(),
    ensures
        first_bad_member(rows, pls, paths_of(rows), i) is None,
    decreases rows.len() - i,
{
    reveal_with_fuel(first_bad_member, 1);
    if i < rows.len() {
        row_found(rows, i as int, 0);
        assert(paths_of(rows)[i as int] == rows[i as int].pl);
        assert(pls[i as int] is Bytes);
        none_bad(rows, pls, docs, i + 1);
    }
}

proof fn all_docs(ms: Seq<V1File>, docs: Seq<DocFile>)
    requires
        ms.len() == docs.len(),
        forall|k: int| 0 <= k < ms.len() ==> #[trigger] ms[k] == V1File::Doc(docs[k]),
    ensures
        docs_of(ms) == docs,
    decreases ms.len(),
{
    reveal_with_fuel(docs_of, 1);
    if ms.len() > 0 {
        let rest = ms.drop_first();
        assert forall|k: int| 0 <= k < rest.len() implies #[trigger] rest[k] == V1File::Doc(
            docs.drop_first()[k],
        ) by {
            assert(rest[k] == ms[k + 1]);
        }
        all_docs(rest, docs.drop_first());
        assert(ms[0] == V1File::Doc(docs[0]));
        assert(seq![docs[0]] + docs.drop_first() =~= docs);
    } else {
        assert(docs =~= Seq::empty());
    }
}

proof fn composed(rows: Seq<MRow>, pls: Seq<Src>, docs: Seq<DocFile>)
    requires
        apart(rows),
        read_to(pls, docs),
        rows.len() == pls.len(),
        docs.len() == pls.len(),
        no_two(ids_of(docs)),
    ensures
        composition(rows, pls) == Result::<Seq<DocFile>, Out>::Ok(docs),
{
    if rows.len() == 0 {
        assert(docs =~= Seq::empty());
        return;
    }
    assert(paths_of(rows).take(0) =~= Seq::empty());
    paths_unique(rows, 0);
    assert(unique_paths(rows) == paths_of(rows));
    none_bad(rows, pls, docs, 0);
    let ms = members(rows, pls);
    assert forall|k: int| 0 <= k < ms.len() implies #[trigger] ms[k] == V1File::Doc(docs[k]) by {
        row_found(rows, k, 0);
        assert(paths_of(rows)[k] == rows[k].pl);
        assert(pls[k] is Bytes);
    }
    all_docs(ms, docs);
    assert(load_stage(rows, pls) == Result::<Seq<DocFile>, Out>::Ok(docs));
    assert(docs.map_values(|d: DocFile| Term::Atom(d.docid)) =~= atoms(ids_of(docs)));
    all_kept(ids_of(docs));
}

// The names met so far, each a node of the store, no two alike.
pub open spec fn has(s: &ETerms, t: Term) -> bool {
    exists|i: int| 0 <= i < s.arena.nodes@.len() && (#[trigger] s.arena.nodes@[i]).term@ == t
}

pub open spec fn met(s: &ETerms, names: Seq<Seq<u8>>) -> bool {
    &&& terms_ok(s)
    &&& no_two(names)
    &&& forall|k: int| 0 <= k < names.len() ==> has(s, Term::Atom(#[trigger] names[k]))
}

fn meets(s: &mut ETerms, name: &Vec<u8>, Ghost(names): Ghost<Seq<Seq<u8>>>) -> (new: bool)
    requires
        met(old(s), names),
    ensures
        new ==> met(final(s), names.push(name@)),
{
    let ghost s0 = *s;
    if s.find(&EProbe::Atom(name)).is_some() {
        return false;
    }
    match s.atom(name) {
        Err(_) => false,
        Ok(_at) => {
            proof {
                let next = names.push(name@);
                assert(holds_at(s, _at, Term::Atom(name@)));
                assert forall|k: int| 0 <= k < next.len() implies has(
                    s,
                    Term::Atom(#[trigger] next[k]),
                ) by {
                    if k < names.len() {
                        assert(next[k] == names[k]);
                        let i = choose|i: int|
                            0 <= i < s0.arena.nodes@.len() && (#[trigger] s0.arena.nodes@[i]).term@
                                == Term::Atom(names[k]);
                        assert(s.arena.nodes@[i] == s0.arena.nodes@[i]);
                    } else {
                        assert(s.arena.nodes@[_at as int].term@ == Term::Atom(name@));
                    }
                }
                assert forall|i: int, j: int| 0 <= i < j < next.len() implies #[trigger] next[i]
                    != #[trigger] next[j] by {
                    assert(next[i] == names[i]);
                    if j < names.len() {
                        assert(next[j] == names[j]);
                    } else {
                        let at = choose|at: int|
                            0 <= at < s0.arena.nodes@.len() && (
                            #[trigger] s0.arena.nodes@[at]).term@ == Term::Atom(names[i]);
                        assert(s0.arena.nodes@[at].term@ != Term::Atom(name@));
                    }
                }
            }
            true
        },
    }
}

// No path twice.
fn paths_apart(rows: &Vec<ERow>) -> (ok: bool)
    ensures
        ok ==> apart(rows@.map_values(|r: ERow| r@)),
{
    let ghost models = rows@.map_values(|r: ERow| r@);
    let mut paths = ETerms::new(MAX_SIZE);
    let mut i = 0usize;
    proof {
        assert(paths_of(models).take(0) =~= Seq::empty());
    }
    while i < rows.len()
        invariant
            i <= rows.len(),
            models == rows@.map_values(|r: ERow| r@),
            met(&paths, paths_of(models).take(i as int)),
        decreases rows.len() - i,
    {
        if !meets(&mut paths, &rows[i].pl, Ghost(paths_of(models).take(i as int))) {
            return false;
        }
        proof {
            assert(paths_of(models).take(i as int).push(rows@[i as int].pl@) =~= paths_of(
                models,
            ).take(i as int + 1));
        }
        i += 1;
    }
    proof {
        assert(paths_of(models).take(i as int) =~= paths_of(models));
        assert forall|a: int, b: int| 0 <= a < b < models.len() implies (#[trigger] models[a]).pl
            != (#[trigger] models[b]).pl by {
            assert(paths_of(models)[a] != paths_of(models)[b]);
        }
    }
    true
}

// The same verdict for documents a load has read, by their names alone: nothing is parsed again.
pub fn distinct(rows: &Vec<ERow>, names: &Vec<Vec<u8>>, Ghost(pls): Ghost<Seq<Src>>) -> (ok: bool)
    requires
        rows.len() == pls.len(),
        forall|k: int| 0 <= k < pls.len() ==> (#[trigger] pls[k]) is Bytes,
        crate::wf_load::named(pls.map_values(|s: Src| src_bytes(s)), names@),
    ensures
        ok ==> composition(rows@.map_values(|r: ERow| r@), pls) is Ok,
{
    let ghost models = rows@.map_values(|r: ERow| r@);
    let ghost texts = pls.map_values(|s: Src| src_bytes(s));
    let ghost docs = Seq::new(pls.len(), |k: int| ckc_spec::model::decode_doc(texts[k])->Some_0);
    if !paths_apart(rows) {
        return false;
    }
    let mut ids = ETerms::new(MAX_SIZE);
    let mut i = 0usize;
    proof {
        assert(ids_of(docs).take(0) =~= Seq::empty());
    }
    while i < names.len()
        invariant
            i <= names@.len(),
            names@.len() == docs.len(),
            forall|k: int| 0 <= k < docs.len() ==> (#[trigger] names@[k])@ == docs[k].docid,
            met(&ids, ids_of(docs).take(i as int)),
        decreases names@.len() - i,
    {
        if !meets(&mut ids, &names[i], Ghost(ids_of(docs).take(i as int))) {
            return false;
        }
        proof {
            assert(ids_of(docs).take(i as int).push(names@[i as int]@) =~= ids_of(docs).take(
                i as int + 1,
            ));
        }
        i += 1;
    }
    proof {
        assert(ids_of(docs).take(i as int) =~= ids_of(docs));
        assert forall|k: int| 0 <= k < docs.len() implies {
            &&& (#[trigger] pls[k]) is Bytes
            &&& accepts(src_bytes(pls[k]))
            &&& the_v1(src_bytes(pls[k])) == V1File::Doc(docs[k])
        } by {
            assert(texts[k] == src_bytes(pls[k]));
        }
        composed(models, pls, docs);
    }
    true
}

pub fn composes(rows: &Vec<ERow>, pls: &Vec<ESrc>) -> (ok: bool)
    requires
        rows.len() == pls.len(),
    ensures
        ok ==> composition(rows@.map_values(|r: ERow| r@), srcs(pls@)) is Ok,
{
    let ghost models = rows@.map_values(|r: ERow| r@);
    if !paths_apart(rows) {
        return false;
    }
    let mut ids = ETerms::new(MAX_SIZE);
    let ghost mut docs: Seq<DocFile> = Seq::empty();
    let mut i = 0usize;
    proof {
        assert(ids_of(docs) =~= Seq::empty());
    }
    while i < pls.len()
        invariant
            i <= pls.len(),
            docs.len() == i,
            read_to(srcs(pls@), docs),
            met(&ids, ids_of(docs)),
        decreases pls.len() - i,
    {
        let bytes = match &pls[i] {
            ESrc::Bytes(b) => b,
            _ => {
                return false;
            },
        };
        let mut one = empty_arena();
        let parsed = match crate::v1_impl::v1_parse(bytes.as_slice(), &mut one) {
            None => {
                return false;
            },
            Some(p) => p,
        };
        match parsed.class {
            EV1Class::Doc => {},
            _ => {
                return false;
            },
        }
        let ghost d = parsed@->Doc_0;
        proof {
            reveal(crate::v1_term_impl::parsed_metadata_ok);
            assert(parsed@ is Doc);
            assert(srcs(pls@)[i as int] == pls@[i as int]@);
            assert(src_bytes(srcs(pls@)[i as int]) == bytes@);
        }
        if !meets(&mut ids, &parsed.docid, Ghost(ids_of(docs))) {
            return false;
        }
        proof {
            assert(ids_of(docs).push(parsed.docid@) =~= ids_of(docs.push(d)));
            let before = docs;
            docs = docs.push(d);
            assert forall|k: int| 0 <= k < docs.len() implies {
                &&& (#[trigger] srcs(pls@)[k]) is Bytes
                &&& accepts(src_bytes(srcs(pls@)[k]))
                &&& the_v1(src_bytes(srcs(pls@)[k])) == V1File::Doc(docs[k])
            } by {
                if k < before.len() {
                    assert(docs[k] == before[k]);
                }
            }
        }
        i += 1;
    }
    proof {
        composed(models, srcs(pls@), docs);
    }
    true
}

} // verus!
