#[cfg(verus_keep_ghost)]
use crate::k2_term::arena_ok;
use crate::wf_warm::EWarm;
#[cfg(verus_keep_ghost)]
use ckc_spec::answers::composition;
use ckc_spec::model::EMcInput;
#[cfg(verus_keep_ghost)]
use ckc_spec::model::bytes_seq;
use ckc_spec::replay::*;
use ckc_spec::wfm::*;
use vstd::prelude::*;

verus! {

// The front of `model` + `model-check` (contract wfc D10): a manifest's documents, the library's
// load of them, one call as the bytes the command prints.
pub open spec fn documents_view(r: Result<Vec<Vec<u8>>, EOut>) -> Result<Seq<Seq<u8>>, Out> {
    match r {
        Result::Ok(d) => Result::Ok(bytes_seq(d@)),
        Result::Err(o) => Result::Err(o@),
    }
}

// The composition's own stages: a whole one at the cost of its text, a refusal by the exact path.
fn composition_refusal(rows: &Vec<ERow>, pls: &Vec<ESrc>) -> (r: Option<EOut>)
    requires
        rows.len() == pls.len(),
    ensures
        r matches Some(o) ==> composition(rows@.map_values(|r: ERow| r@), srcs(pls@)) == Result::<
            Seq<ckc_spec::v1text::DocFile>,
            Out,
        >::Err(o@),
        r is None ==> composition(rows@.map_values(|r: ERow| r@), srcs(pls@)) is Ok,
{
    if crate::wf_rows::composes(rows, pls) {
        return None;
    }
    let mut arena = crate::k2_reject::empty_arena();
    if let Err(o) = crate::k2_load::composition_exec(&mut arena, rows, pls) {
        return Some(o);
    }
    None
}

fn texts(pls: &Vec<ESrc>) -> (out: Vec<Vec<u8>>)
    ensures
        bytes_seq(out@) == srcs(pls@).map_values(|s: Src| src_bytes(s)),
{
    let mut out: Vec<Vec<u8>> = Vec::with_capacity(pls.len());
    let mut i = 0usize;
    while i < pls.len()
        invariant
            i <= pls@.len(),
            out@.len() == i,
            forall|k: int| 0 <= k < i ==> (#[trigger] out@[k])@ == src_bytes(pls@[k]@),
        decreases pls@.len() - i,
    {
        out.push(
            match &pls[i] {
                ESrc::Bytes(b) => crate::k4_bytes::copy(b.as_slice()),
                _ => Vec::new(),
            },
        );
        proof {
            assert(out@[i as int]@ =~= src_bytes(pls@[i as int]@));
        }
        i += 1;
    }
    assert(bytes_seq(out@) =~= srcs(pls@).map_values(|s: Src| src_bytes(s)));
    out
}

// Total, because the unproven shell reads the cells: another count of them than of rows = its defect.
pub fn documents(mpath: &[u8], m: &ESrc, pls: &Vec<ESrc>, pys: &Vec<ESrc>) -> (r: Result<
    Vec<Vec<u8>>,
    EOut,
>)
    ensures
        cells_ok(m@, srcs(pls@), srcs(pys@)) ==> documents_view(r) == ckc_spec::wfm::documents(
            mpath@,
            m@,
            srcs(pls@),
            srcs(pys@),
        ),
        cells_ok(m@, srcs(pls@), srcs(pys@)) || r is Err,
{
    hide(composition);
    let rows = match stage(mpath, m, pls, pys) {
        Err(o) => return Err(o),
        Ok(rows) => rows,
    };
    if let Some(o) = composition_refusal(&rows, pls) {
        return Err(o);
    }
    Ok(texts(pls))
}

// The manifest's rows past their own stage.
fn stage(mpath: &[u8], m: &ESrc, pls: &Vec<ESrc>, pys: &Vec<ESrc>) -> (r: Result<Vec<ERow>, EOut>)
    ensures
        cells_ok(m@, srcs(pls@), srcs(pys@)) ==> match r {
            Ok(rows) => manifest_stage(mpath@, m@, srcs(pls@), srcs(pys@)) == Result::<
                Seq<MRow>,
                Out,
            >::Ok(rows@.map_values(|r: ERow| r@)),
            Err(o) => manifest_stage(mpath@, m@, srcs(pls@), srcs(pys@)) == Result::<
                Seq<MRow>,
                Out,
            >::Err(o@),
        },
        r matches Ok(rows) ==> cells_ok(m@, srcs(pls@), srcs(pys@)) && rows.len() == pls.len(),
{
    let n = match crate::k2_manifest::v1_manifest_impl(mpath, m) {
        Err(o) => return Err(o),
        Ok(rows) => {
            proof {
                let models = rows@.map_values(|r: ERow| r@);
                assert(parse_manifest(src_bytes(m@)) == MOut::Rows(models));
            }
            rows.len()
        },
    };
    if pls.len() != n || pys.len() != n {
        return Err(crate::wf_out::unsettled_row());
    }
    crate::k2_load::manifest_stage_exec(mpath, m, pls, pys)
}

pub open spec fn query_view(query: Option<ESrc>) -> Option<Src> {
    match query {
        Option::Some(q) => Option::Some(q@),
        Option::None => Option::None,
    }
}

// The same at the payload cells' only reader: their bytes go before the load starts.
fn last_stage(mpath: &[u8], m: &ESrc, pls: &Vec<ESrc>, pys: Vec<ESrc>) -> (r: Result<
    Vec<ERow>,
    EOut,
>)
    ensures
        cells_ok(m@, srcs(pls@), srcs(pys@)) ==> match r {
            Ok(rows) => manifest_stage(mpath@, m@, srcs(pls@), srcs(pys@)) == Result::<
                Seq<MRow>,
                Out,
            >::Ok(rows@.map_values(|r: ERow| r@)),
            Err(o) => manifest_stage(mpath@, m@, srcs(pls@), srcs(pys@)) == Result::<
                Seq<MRow>,
                Out,
            >::Err(o@),
        },
        r matches Ok(rows) ==> cells_ok(m@, srcs(pls@), srcs(pys@)) && rows.len() == pls.len(),
{
    stage(mpath, m, pls, &pys)
}

// The cells' own bytes, moved, or the cells as they came: one of them is no bytes.
fn moved(pls: Vec<ESrc>) -> (r: Result<Vec<Vec<u8>>, Vec<ESrc>>)
    ensures
        r matches Ok(docs) ==> {
            &&& docs@.len() == pls@.len()
            &&& forall|k: int|
                0 <= k < pls@.len() ==> (#[trigger] pls@[k])@ == Src::Bytes(docs@[k]@)
        },
        r matches Err(back) ==> back@ == pls@,
{
    let mut i = 0usize;
    while i < pls.len()
        invariant
            i <= pls@.len(),
            forall|k: int| 0 <= k < i ==> (#[trigger] pls@[k]) is Bytes,
        decreases pls@.len() - i,
    {
        if !matches!(&pls[i], ESrc::Bytes(_)) {
            return Err(pls);
        }
        i += 1;
    }
    let ghost all = pls@;
    let mut left = pls;
    let mut turned: Vec<Vec<u8>> = Vec::with_capacity(left.len());
    while left.len() > 0
        invariant
            forall|k: int| 0 <= k < all.len() ==> (#[trigger] all[k]) is Bytes,
            left@ == all.take(left@.len() as int),
            left@.len() + turned@.len() == all.len(),
            forall|k: int|
                0 <= k < turned@.len() ==> all[all.len() - 1 - k]@ == Src::Bytes(
                    (#[trigger] turned@[k])@,
                ),
        decreases left@.len(),
    {
        let ghost n = left@.len();
        if let Some(ESrc::Bytes(b)) = left.pop() {
            proof {
                assert(all[n - 1] == all.take(n as int)[n - 1]);
                assert(left@ =~= all.take(n - 1));
            }
            turned.push(b);
        }
    }
    let docs = reversed(turned);
    proof {
        assert forall|k: int| 0 <= k < all.len() implies (#[trigger] all[k])@ == Src::Bytes(
            docs@[k]@,
        ) by {
            assert(docs@[k] == turned@[all.len() - 1 - k]);
        }
    }
    Ok(docs)
}

fn reversed<T>(given: Vec<T>) -> (out: Vec<T>)
    ensures
        out@ == given@.reverse(),
{
    let ghost all = given@;
    let mut left = given;
    let mut out: Vec<T> = Vec::with_capacity(left.len());
    while left.len() > 0
        invariant
            left@.len() + out@.len() == all.len(),
            left@ == all.take(left@.len() as int),
            forall|k: int| 0 <= k < out@.len() ==> #[trigger] out@[k] == all[all.len() - 1 - k],
        decreases left@.len(),
    {
        let ghost n = left@.len();
        if let Some(x) = left.pop() {
            proof {
                assert(all[n - 1] == all.take(n as int)[n - 1]);
                assert(left@ =~= all.take(n - 1));
            }
            out.push(x);
        }
    }
    assert(out@ =~= all.reverse());
    out
}

// Back: each text a cell.
fn cells(docs: Vec<Vec<u8>>) -> (pls: Vec<ESrc>)
    ensures
        pls@.len() == docs@.len(),
        forall|k: int| 0 <= k < docs@.len() ==> (#[trigger] pls@[k])@ == Src::Bytes(docs@[k]@),
{
    let ghost all = docs@;
    let mut left = reversed(docs);
    let mut pls: Vec<ESrc> = Vec::with_capacity(left.len());
    while left.len() > 0
        invariant
            left@.len() + pls@.len() == all.len(),
            left@ == all.reverse().take(left@.len() as int),
            forall|k: int| 0 <= k < pls@.len() ==> (#[trigger] pls@[k])@ == Src::Bytes(all[k]@),
        decreases left@.len(),
    {
        let ghost n = left@.len();
        if let Some(b) = left.pop() {
            proof {
                assert(all.reverse()[n - 1] == all.reverse().take(n as int)[n - 1]);
                assert(left@ =~= all.reverse().take(n - 1));
            }
            pls.push(ESrc::Bytes(b));
        }
    }
    pls
}

// The row of a load that failed.
fn load_out(o: EWfOutcome, Ghost(docs): Ghost<Seq<Seq<u8>>>) -> (r: EOut)
    requires
        load_failed(o, docs),
    ensures
        exists|r0: Row| load_row(r0) && r@ == #[trigger] row_out(r0),
{
    match o {
        EWfOutcome::Refused(o) => o,
        EWfOutcome::Indeterminate(o) => o,
        _ => {
            // `documents` decoded every text this load reads.
            let o = crate::wf_out::unsettled_row();
            proof {
                let r = Row::Unsettled;
                assert(row_out(r) == o@);
            }
            o
        },
    }
}

// The whole opening (contract kcm D1): `documents`, then `open`, each document parsed once. The load
// reads every text; what the manifest's own stages would add is that no path + no name stands
// twice. Anything else → those stages by their own path, whose refusal comes first.
pub fn start(mpath: &[u8], m: &ESrc, pls: Vec<ESrc>, pys: Vec<ESrc>, query: &Option<ESrc>) -> (r:
    Result<EWarm, EOut>)
    ensures
        cells_ok(m@, srcs(pls@), srcs(pys@)) ==> match ckc_spec::wfm::documents(
            mpath@,
            m@,
            srcs(pls@),
            srcs(pys@),
        ) {
            Result::Err(o) => r matches Err(e) && e@ == o,
            Result::Ok(docs) => match r {
                Ok(k) => {
                    &&& rejected(query_view(*query)) is None
                    &&& k.src() == docs
                    &&& knowledge_loads(k.src())
                    &&& gated(k.src())
                },
                Err(o) => opening_failed(o@, query_view(*query)),
            },
        },
        cells_ok(m@, srcs(pls@), srcs(pys@)) || r is Err,
{
    hide(composition);
    hide(manifest_stage);
    let rows = match last_stage(mpath, m, &pls, pys) {
        Err(o) => return Err(o),
        Ok(rows) => rows,
    };
    let ghost given = srcs(pls@);
    let ghost texts0 = given.map_values(|s: Src| src_bytes(s));
    if let Some(q) = query {
        if let Some(o) = crate::wf_warm::custody(q) {
            return match composition_refusal(&rows, &pls) {
                Some(e) => Err(e),
                None => Err(o),
            };
        }
    }
    let docs = match moved(pls) {
        Ok(docs) => docs,
        Err(pls) => {
            if let Some(e) = composition_refusal(&rows, &pls) {
                return Err(e);
            }
            return open(&texts(&pls), query);
        },
    };
    proof {
        assert forall|k: int| 0 <= k < given.len() implies (#[trigger] given[k]) is Bytes by {
            assert(given[k] == pls@[k]@);
        }
        assert(bytes_seq(docs@) =~= texts0) by {
            assert forall|k: int| 0 <= k < docs@.len() implies bytes_seq(docs@)[k] == texts0[k] by {
                assert(pls@[k]@ == Src::Bytes(docs@[k]@));
            }
        }
    }
    let r = match crate::wf_warm::load_named(&docs) {
        Ok((k, names)) => {
            if crate::wf_rows::distinct(&rows, &names, Ghost(given)) {
                return Ok(k);
            }
            Ok(k)
        },
        Err(o) => Err(load_out(o, Ghost(bytes_seq(docs@)))),
    };
    let pls = cells(docs);
    proof {
        assert(srcs(pls@) =~= given) by {
            assert forall|k: int| 0 <= k < given.len() implies srcs(pls@)[k] == given[k] by {
                assert(pls@[k]@ == Src::Bytes(docs@[k]@));
            }
        }
    }
    match composition_refusal(&rows, &pls) {
        Some(e) => Err(e),
        None => r,
    }
}

// The question's custody, then the library's load.
fn open(docs: &Vec<Vec<u8>>, query: &Option<ESrc>) -> (r: Result<EWarm, EOut>)
    ensures
        r matches Ok(k) ==> {
            &&& rejected(query_view(*query)) is None
            &&& k.src() == bytes_seq(docs@)
            &&& knowledge_loads(k.src())
            &&& gated(k.src())
        },
        r matches Err(o) ==> opening_failed(o@, query_view(*query)),
{
    if let Some(q) = query {
        if let Some(o) = crate::wf_warm::custody(q) {
            return Err(o);
        }
    }
    match crate::wf_warm::load(docs) {
        Ok(k) => Ok(k),
        Err(o) => Err(load_out(o, Ghost(bytes_seq(docs@)))),
    }
}

// One call over the documents alone: no patient suffix, no direct fact.
pub fn report(k: EWarm, ask: &EAsk, meter: bool) -> (r: (EWarm, EOut))
    ensures
        r.0.src() == k.src(),
        reported(*ask, meter, k.src(), r.1@),
{
    let rows = if meter {
        Some(k.documents())
    } else {
        None
    };
    let none: Vec<Vec<u8>> = Vec::new();
    let ghost docs = k.src();
    let (k, x) = crate::wf_warm::call(k, &none, &none, ask);
    proof {
        assert(bytes_seq(none@) =~= Seq::empty());
        assert(docs + bytes_seq(none@) =~= docs);
        assert(call_ok(*ask, docs, Seq::empty(), docs.len(), x));
    }
    let o = match &x {
        EWfOutcome::Verified(n) => printed(ask, rows, *n),
        EWfOutcome::Admitted => nothing(),
        EWfOutcome::Refused(o) => copy_out(o),
        EWfOutcome::Indeterminate(o) => copy_out(o),
        EWfOutcome::Input(EMcInput::Query(o)) => copy_out(o),
        EWfOutcome::Input(_) => crate::wf_out::unsettled_row(),
    };
    (k, o)
}

fn printed(ask: &EAsk, rows: Option<usize>, n: usize) -> (o: EOut)
    ensures
        o@ == shown(
            *ask,
            match rows {
                Some(k) => Some(k as nat),
                None => None,
            },
            EWfOutcome::Verified(n),
        ),
{
    let out = match rows {
        Some(k) => crate::wf_out::meter_line_of(k, n),
        None => match ask {
            EAsk::Model(list) => crate::k4_bytes::copy(list.as_slice()),
            EAsk::Answers(_, _, given) => crate::k4_bytes::copy(given.as_slice()),
            EAsk::Admit(_) => Vec::new(),
        },
    };
    let o = EOut { rc: 0, out, err: Vec::new() };
    assert(o@.err =~= Seq::empty());
    assert(ask is Admit && rows is None ==> o@.out =~= Seq::empty());
    o
}

fn nothing() -> (o: EOut)
    ensures
        o@ == ok(Seq::empty()),
{
    let o = EOut { rc: 0, out: Vec::new(), err: Vec::new() };
    assert(o@.out =~= Seq::empty());
    assert(o@.err =~= Seq::empty());
    o
}

fn copy_out(o: &EOut) -> (r: EOut)
    ensures
        r@ == o@,
{
    let r = EOut {
        rc: o.rc,
        out: crate::k4_bytes::copy(o.out.as_slice()),
        err: crate::k4_bytes::copy(o.err.as_slice()),
    };
    assert(r@.out =~= o@.out);
    assert(r@.err =~= o@.err);
    r
}

} // verus!
