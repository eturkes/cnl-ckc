#[cfg(verus_keep_ghost)]
use crate::k2_load::{cell_texts, cells_in};
use ckc_spec::answers::*;
#[cfg(verus_keep_ghost)]
use ckc_spec::model::bytes_seq;
use ckc_spec::replay::*;
use ckc_spec::wfm::*;
use vstd::prelude::*;

verus! {

pub fn v1_manifest_impl(mpath: &[u8], m: &ESrc) -> (r: Result<Vec<ERow>, EOut>)
    ensures
        rows_view(r) == manifest_rows(mpath@, m@),
{
    crate::k2_manifest::v1_manifest_impl(mpath, m)
}

pub fn v1_aggregate_check_impl(mpath: &[u8], m: &ESrc, pls: &Vec<ESrc>, pys: &Vec<ESrc>) -> (r:
    EOut)
    requires
        cells_ok(m@, srcs(pls@), srcs(pys@)),
    ensures
        r@ == agg_output(mpath@, m@, srcs(pls@), srcs(pys@)),
{
    hide(payload_stage);
    hide(key_check);
    hide(coverage_check);
    hide(first_unproved);
    let rows = match crate::k2_load::manifest_stage_exec(mpath, m, pls, pys) {
        Err(out) => return out,
        Ok(rows) => rows,
    };
    if rows.len() == 0 {
        return crate::k2_output::meter_out(0, 0, false);
    }
    let mut arena = crate::k2_reject::empty_arena();
    let loaded = match crate::k2_load::load_stage_exec(&mut arena, &rows, pls) {
        Err(out) => return out,
        Ok(loaded) => loaded,
    };
    if let Some(out) = crate::k2_load::assertions_exec(&arena, &rows, &loaded) {
        return out;
    }
    let ghost before_payload = arena.nodes@;
    let obs = match crate::k2_payload::payload_stage_exec(&mut arena, &rows, pys) {
        Err(out) => return out,
        Ok(obs) => obs,
    };
    proof {
        crate::k2_load::loaded_prefix(before_payload, arena.nodes@, &loaded);
    }
    let ghost before_key = arena.nodes@;
    let (failed, pairs) = crate::k2_aggregate::key_check_exec(&mut arena, &obs);
    if let Some(out) = failed {
        return out;
    }
    proof {
        crate::k2_load::loaded_prefix(before_key, arena.nodes@, &loaded);
        crate::k2_payload::obs_prefix(before_key, arena.nodes@, obs@);
    }
    let ghost before_coverage = arena.nodes@;
    let ghost models = crate::k2_payload::obs_view(before_coverage, obs@);
    if let Some(out) = crate::k2_aggregate::coverage_check_exec(
        &mut arena,
        &loaded.db,
        &pairs,
        Ghost(models),
    ) {
        return out;
    }
    proof {
        crate::k2_load::loaded_prefix(before_coverage, arena.nodes@, &loaded);
        crate::k2_payload::obs_prefix(before_coverage, arena.nodes@, obs@);
    }
    let ghost before_replay = arena.nodes@;
    if let Some(index) = crate::k2_aggregate::first_unproved_exec(&mut arena, &loaded.db, &obs) {
        proof {
            crate::k2_payload::obs_prefix(before_replay, arena.nodes@, obs@);
            assert(crate::k2_payload::ob_valid(arena.nodes@, &obs@[index as int]));
        }
        let name: &[u8] = b"obligation_failed";
        proof {
            reveal_byteslit(b"obligation_failed");
            reveal_strlit("obligation_failed");
            reveal(ckc_spec::v1text::ascii);
            assert(name@ == ckc_spec::v1text::ascii("obligation_failed"@));
        }
        return crate::k2_payload::obligation_error(&mut arena, &obs[index], name);
    }
    crate::k2_output::meter_out(rows.len(), obs.len(), false)
}

// The rows, the documents' cells + how many rule clauses they hold.
type EStage = (Vec<ERow>, Vec<usize>, usize);

pub open spec fn stage_view(r: Result<EStage, EOut>) -> Result<(Seq<MRow>, nat), Out> {
    match r {
        Ok((rows, _, rules)) => Result::Ok((rows@.map_values(|r: ERow| r@), rules as nat)),
        Err(o) => Result::Err(o@),
    }
}

fn recursion_stage_exec(mpath: &[u8], m: &ESrc, pls: &Vec<ESrc>, pys: &Vec<ESrc>) -> (r: Result<
    EStage,
    EOut,
>)
    requires
        cells_ok(m@, srcs(pls@), srcs(pys@)),
    ensures
        stage_view(r) == recursion_stage(mpath@, m@, srcs(pls@), srcs(pys@)),
        r matches Ok((rows, cells, _)) ==> {
            &&& cells_in(cells@, pls@.len() as int)
            &&& cell_texts(cells@, pls@) == doc_texts(rows@.map_values(|r: ERow| r@), srcs(pls@))
        },
{
    let rows = match crate::k2_load::manifest_stage_exec(mpath, m, pls, pys) {
        Err(out) => return Err(out),
        Ok(rows) => rows,
    };
    let mut arena = crate::k2_reject::empty_arena();
    let loaded = match crate::k2_load::load_stage_exec(&mut arena, &rows, pls) {
        Err(out) => return Err(out),
        Ok(loaded) => loaded,
    };
    let indices = crate::k2_recursion::rule_census(&arena, &loaded.db);
    if let Some(index) = crate::k2_recursion::first_recursive(&mut arena, &loaded.db, &indices) {
        proof {
            assert(crate::k2_engine::clause_valid(arena.nodes@, &loaded.db@[index as int]));
        }
        if let Some(out) = crate::k2_recursion::left_recursive_error(
            &mut arena,
            &loaded.db[index],
        ) {
            return Err(out);
        }
    }
    Ok((rows, loaded.cells, indices.len()))
}

fn cells_read(pls: &Vec<ESrc>, cells: &Vec<usize>) -> (out: Vec<Vec<u8>>)
    requires
        cells_in(cells@, pls@.len() as int),
    ensures
        bytes_seq(out@) == cell_texts(cells@, pls@),
{
    let mut out: Vec<Vec<u8>> = Vec::with_capacity(cells.len());
    let mut i = 0usize;
    while i < cells.len()
        invariant
            i <= cells@.len(),
            cells_in(cells@, pls@.len() as int),
            out@.len() == i,
            forall|k: int|
                0 <= k < i ==> (#[trigger] out@[k])@ == src_bytes(pls@[cells@[k] as int]@),
        decreases cells@.len() - i,
    {
        let c = cells[i];
        out.push(
            match &pls[c] {
                ESrc::Bytes(b) => crate::k4_bytes::copy(b.as_slice()),
                _ => Vec::new(),
            },
        );
        proof {
            assert(out@[i as int]@ =~= src_bytes(pls@[c as int]@));
        }
        i += 1;
    }
    assert(bytes_seq(out@) =~= cell_texts(cells@, pls@));
    out
}

pub fn v1_recursion_check_impl(mpath: &[u8], m: &ESrc, pls: &Vec<ESrc>, pys: &Vec<ESrc>) -> (r:
    EOut)
    requires
        cells_ok(m@, srcs(pls@), srcs(pys@)),
    ensures
        recursion_ok(mpath@, m@, srcs(pls@), srcs(pys@), r@),
{
    let (rows, cells, rules) = match recursion_stage_exec(mpath, m, pls, pys) {
        Err(out) => return out,
        Ok(v) => v,
    };
    let docs = cells_read(pls, &cells);
    match crate::wf_warm::admit(&docs) {
        Ok(_) => crate::k2_output::meter_out(rows.len(), rules, true),
        Err(EWfOutcome::Refused(x)) => x,
        Err(EWfOutcome::Indeterminate(x)) => x,
        Err(_) => {
            // The stages before the gate decoded every document.
            let x = crate::wf_out::unsettled_row();
            proof {
                let r = Row::Unsettled;
                assert(row_out(r) == x@);
            }
            x
        },
    }
}

pub fn v1_answer_impl(
    mpath: &[u8],
    m: &ESrc,
    pls: &Vec<ESrc>,
    pys: &Vec<ESrc>,
    query: &ESrc,
    qsha: &[u8],
) -> (r: EOut)
    requires
        cells_ok(m@, srcs(pls@), srcs(pys@)),
    ensures
        r@ == answer_output(mpath@, m@, srcs(pls@), srcs(pys@), query@, qsha@),
{
    hide(custody);
    hide(composition);
    hide(answer_result);
    let rows = match crate::k2_load::manifest_stage_exec(mpath, m, pls, pys) {
        Err(out) => return out,
        Ok(rows) => rows,
    };
    let mut arena = crate::k2_reject::empty_arena();
    let query = match crate::k2_answers::custody_exec(&mut arena, query) {
        Err(out) => return out,
        Ok(query) => query,
    };
    let ghost before_composition = arena.nodes@;
    let loaded = match crate::k2_load::composition_exec(&mut arena, &rows, pls) {
        Err(out) => return out,
        Ok(loaded) => loaded,
    };
    proof {
        crate::k2_answers::query_prefix(before_composition, arena.nodes@, &query);
    }
    let result = match crate::k2_answers::answer_result_exec(&mut arena, &loaded.db, &query) {
        Err(out) => return out,
        Ok(root) => root,
    };
    crate::k2_answers::print_answers_exec(&mut arena, query.qid.as_slice(), qsha, result)
}

} // verus!
