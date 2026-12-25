#[cfg(verus_keep_ghost)]
pub use crate::k4_payload::rows;
use crate::{k4_payload, k5_bytes as b};
use ckc_spec::check::ECoverageRow;
use ckc_spec::ui::{self as u, EGuideline};
use vstd::prelude::*;
use vstd::slice::slice_to_vec;
verus! {

pub fn unprefix(s: &[u8], p: &[u8]) -> (out: Vec<u8>)
    ensures
        out@ == u::unprefix(s@, p@),
{
    if b::starts(s, p) {
        slice_to_vec(&s[p.len()..s.len()])
    } else {
        slice_to_vec(s)
    }
}

pub fn unsuffix(s: &[u8], p: &[u8]) -> (out: Vec<u8>)
    ensures
        out@ == u::unsuffix(s@, p@),
{
    if b::ends(s, p) {
        slice_to_vec(&s[0..s.len() - p.len()])
    } else {
        slice_to_vec(s)
    }
}

pub fn field(r: &ECoverageRow, n: usize) -> (out: Vec<u8>)
    ensures
        out@ == u::field(r@, n as int),
{
    let newline = b::literal("\n");
    let line = unsuffix(&r.line, &newline);
    let fields = b::split(&line, 9);
    b::at(&fields, n)
}

pub fn coverage_field(g: &EGuideline, id: &[u8], n: usize) -> (out: Vec<u8>)
    ensures
        out@ == u::coverage_field(g@, id@, n as int),
{
    let i = k4_payload::ace_index(&g.coverage.rows, id);
    proof {
        assert(rows(g.coverage.rows@) =~= g.coverage@.rows);
    }
    if i < g.coverage.rows.len() {
        field(&g.coverage.rows[i], n)
    } else {
        Vec::new()
    }
}

pub fn payload(g: &EGuideline, id: &[u8]) -> (out: Vec<u8>)
    ensures
        out@ == u::payload(g@, id@),
{
    match k4_payload::select(&g.coverage, id).1 {
        Some(p) => p,
        None => Vec::new(),
    }
}

} // verus!
