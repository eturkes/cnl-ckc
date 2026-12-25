use vstd::prelude::*;

verus! {

// The page + request functions that contract.rs binds, each composed from the k5 modules.
pub fn ui_render_index_impl(rows: &Vec<&crate::IndexRow>) -> (out: Vec<u8>)
    ensures
        out@ == ckc_spec::ui::render_index(
            ckc_spec::ui::Corpus {
                guidelines: rows@.map_values(|r: &crate::IndexRow| r@),
                token: Seq::empty(),
            },
        ),
{
    crate::k5_render::page(&crate::k5_index::page(rows))
}

pub fn ui_render_guideline_impl(p: &crate::Prepared) -> (out: Vec<u8>)
    ensures
        out@ == ckc_spec::ui::render_guideline(p@),
{
    crate::k5_render::page(&crate::k5_guideline::page(p))
}

pub fn ui_render_records_impl(p: &crate::Prepared) -> (out: Vec<u8>)
    ensures
        out@ == ckc_spec::ui::render_records(p@),
{
    crate::k5_render::page(&crate::k5_records_page::page(p))
}

pub fn ui_render_document_impl(
    p: &crate::Prepared,
    d: &ckc_spec::ui::EDocument,
    prev: &[u8],
    next: &[u8],
    token: &[u8],
    commit: &[u8],
) -> (out: Vec<u8>)
    ensures
        out@ == ckc_spec::ui::render_document(p@, d@, prev@, next@, token@, commit@),
{
    crate::k5_render::page(&crate::k5_document::page(p, d, prev, next, token, commit))
}

pub fn ui_posted_commit_impl(body: &[u8]) -> (out: Option<Vec<u8>>)
    ensures
        match out {
            Option::Some(x) => ckc_spec::ui::posted_commit(body@) == Option::Some(x@),
            Option::None => ckc_spec::ui::posted_commit(body@) is None,
        },
{
    match crate::k5_form::parse(body) {
        Ok(f) => Some(f.commit),
        Err(_) => None,
    }
}

pub fn ui_gate_impl(req: &ckc_spec::ui::ERequest, port: u16, session: &[u8]) -> (o: Option<
    ckc_spec::ui::EPostOutcome,
>)
    ensures
        match o {
            Option::Some(x) => ckc_spec::ui::gate(req@, port as nat, session@) == Option::Some(x@),
            Option::None => ckc_spec::ui::gate(req@, port as nat, session@) is None,
        },
{
    crate::k5_post::gate(req, port, session)
}

pub fn ui_signin_page_impl(port: u16, session: &[u8]) -> (out: Vec<u8>)
    ensures
        out@ == ckc_spec::ui::render_page(ckc_spec::ui::signin_page(port as nat, session@)),
{
    crate::k5_render::page(&crate::k5_response::signin_page(port, session))
}

pub fn ui_post_outcome_impl(req: &ckc_spec::ui::ERequest, s: &ckc_spec::ui::EPostState) -> (o:
    ckc_spec::ui::EPostOutcome)
    ensures
        o@ == ckc_spec::ui::post_outcome(req@, s@),
{
    crate::k5_post::outcome(req, s)
}

pub fn ui_own_rows_impl(ledger: &ckc_spec::replay::ESrc, ids: &Vec<Vec<u8>>) -> (out: Vec<Vec<u8>>)
    ensures
        crate::k5_bytes::views(out@) == crate::k5_bytes::views(ids@).map_values(
            |id: Seq<u8>| ckc_spec::ui::own_rows(ledger@, id),
        ),
{
    crate::k5_model::own_rows(ledger, ids)
}

pub fn ui_ledger_candidate_impl(old: &[u8], r: &ckc_spec::ui::ERecord) -> (out: Vec<u8>)
    ensures
        out@ == ckc_spec::ui::ledger_candidate(old@, r@),
{
    crate::k5_ledger::candidate(old, r)
}

pub fn ui_copy_violation_impl(b: &[u8]) -> (v: Option<Vec<u8>>)
    ensures
        match v {
            Option::Some(x) => ckc_spec::ui::copy_violation(b@) == Option::Some(x@),
            Option::None => ckc_spec::ui::copy_violation(b@) is None,
        },
{
    crate::k5_copy::violation(b)
}

} // verus!
