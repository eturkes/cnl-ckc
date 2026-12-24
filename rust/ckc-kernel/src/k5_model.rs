use crate::{
    k4_classify as classify, k4_ledger, k5_bytes as b, k5_highlight as bytes, k5_records as r,
};
use ckc_spec::check::{self as ck, EBundle, EDecision};
use ckc_spec::replay::ESrc;
use ckc_spec::ui::{self as u, EGuideline, ERecord};
use vstd::prelude::*;
use vstd::slice::slice_to_vec;
verus! {

pub struct Model {
    pub decisions: Vec<EDecision>,
    pub records: Vec<ERecord>,
    pub bundles: Vec<EBundle>,
}

pub open spec fn bound(m: &Model, g: u::Guideline) -> bool {
    ck::decisions(m.decisions@) == u::decisions(g) && r::records(m.records@) == u::records(g)
        && ck::bundles(m.bundles@) == u::bundles(g)
}

pub fn ledger_data(s: &ESrc) -> (out: Vec<u8>)
    ensures
        out@ == u::ledger_data(s@),
{
    match s {
        ESrc::Bytes(b) => slice_to_vec(b),
        _ => Vec::new(),
    }
}

pub fn docids(g: &EGuideline) -> (out: Vec<Vec<u8>>)
    ensures
        b::views(out@) == u::docids(g@),
{
    let mut out = Vec::new();
    let mut i = 0;
    while i < g.documents.len()
        invariant
            i <= g.documents.len(),
            b::views(out@) == u::docids(g@).take(i as int),
        decreases g.documents.len() - i,
    {
        out.push(slice_to_vec(&g.documents[i].bundle.docid));
        proof {
            assert(u::docids(g@).take(i as int + 1) =~= u::docids(g@).take(i as int).push(
                g@.documents[i as int].bundle.docid,
            ));
        }
        i += 1;
    }
    proof {
        assert(u::docids(g@).take(i as int) =~= u::docids(g@));
    }
    out
}

pub fn bundles(g: &EGuideline) -> (out: Vec<EBundle>)
    ensures
        ck::bundles(out@) == u::bundles(g@),
{
    let mut out = Vec::new();
    let mut i = 0;
    while i < g.documents.len()
        invariant
            i <= g.documents.len(),
            ck::bundles(out@) == u::bundles(g@).take(i as int),
        decreases g.documents.len() - i,
    {
        let d = &g.documents[i].bundle;
        out.push(
            EBundle {
                docid: slice_to_vec(&d.docid),
                ace: slice_to_vec(&d.ace),
                cov: slice_to_vec(&d.cov),
                pay: slice_to_vec(&d.pay),
                cl: slice_to_vec(&d.cl),
                review: slice_to_vec(&d.review),
            },
        );
        proof {
            assert(u::bundles(g@).take(i as int + 1) =~= u::bundles(g@).take(i as int).push(d@));
        }
        i += 1;
    }
    proof {
        assert(u::bundles(g@).take(i as int) =~= u::bundles(g@));
    }
    out
}

pub fn records(g: &EGuideline, ds: &Vec<EDecision>) -> (out: Vec<ERecord>)
    requires
        ck::decisions(ds@) == u::decisions(g@),
    ensures
        r::records(out@) == u::records(g@),
{
    hide(u::decisions);
    let data = ledger_data(&g.ledger);
    let rows = b::raw_rows(&data);
    let mut out = Vec::new();
    let mut i = 0;
    while i < ds.len()
        invariant
            i <= ds.len(),
            ck::decisions(ds@) == u::decisions(g@),
            b::views(rows@) == u::raw_rows(u::ledger_data(g@.ledger)),
            r::records(out@) == u::records(g@).take(i as int),
        decreases ds.len() - i,
    {
        let row = b::at(&rows, i);
        let fields = b::split(&row, 9);
        let d = &ds[i];
        let rec = ERecord {
            docid: slice_to_vec(&d.docid),
            digest: slice_to_vec(&d.digest),
            commit: slice_to_vec(&d.commit),
            approved: d.approved,
            reviewer: b::at(&fields, 4),
            date: slice_to_vec(&d.date),
            comment: b::at(&fields, 6),
        };
        let ghost rv = rec@;
        let ghost before = r::records(out@);
        out.push(rec);
        proof {
            assert(rv == u::records(g@)[i as int]);
            assert(r::records(out@) =~= before.push(rv));
            assert(u::records(g@).take(i as int + 1) =~= u::records(g@).take(i as int).push(rv));
        }
        i += 1;
    }
    proof {
        assert(u::records(g@).take(i as int) =~= u::records(g@));
    }
    out
}

// Each document's own_rows, the ledger split once.
pub fn own_rows(ledger: &ESrc, ids: &Vec<Vec<u8>>) -> (out: Vec<Vec<u8>>)
    ensures
        b::views(out@) == b::views(ids@).map_values(|id: Seq<u8>| u::own_rows(ledger@, id)),
{
    let data = ledger_data(ledger);
    let rows = b::raw_rows(&data);
    let ghost all = b::views(rows@);
    let mut firsts: Vec<Vec<u8>> = Vec::new();
    let mut i = 0;
    while i < rows.len()
        invariant
            i <= rows.len(),
            all == b::views(rows@),
            b::views(firsts@) == all.take(i as int).map_values(
                |r: Seq<u8>| u::at(ck::tab_fields(r), 0),
            ),
        decreases rows.len() - i,
    {
        let fields = b::split(&rows[i], 9);
        let first = b::at(&fields, 0);
        let ghost before = b::views(firsts@);
        firsts.push(first);
        proof {
            assert(first@ == u::at(ck::tab_fields(all[i as int]), 0));
            assert(b::views(firsts@) =~= before.push(first@));
            assert(b::views(firsts@) =~= all.take(i as int + 1).map_values(
                |r: Seq<u8>| u::at(ck::tab_fields(r), 0),
            ));
        }
        i += 1;
    }
    proof {
        assert(all.take(i as int) =~= all);
    }
    let mut out: Vec<Vec<u8>> = Vec::new();
    let mut k = 0;
    while k < ids.len()
        invariant
            k <= ids.len(),
            all == b::views(rows@),
            all == u::raw_rows(u::ledger_data(ledger@)),
            b::views(firsts@) == all.map_values(|r: Seq<u8>| u::at(ck::tab_fields(r), 0)),
            b::views(out@) == b::views(ids@).take(k as int).map_values(
                |id: Seq<u8>| u::own_rows(ledger@, id),
            ),
        decreases ids.len() - k,
    {
        let own = rows_of(&rows, &firsts, &ids[k]);
        let ghost before = b::views(out@);
        out.push(own);
        proof {
            assert(own@ == u::own_rows(ledger@, b::views(ids@)[k as int]));
            assert(b::views(out@) =~= before.push(own@));
            assert(b::views(out@) =~= b::views(ids@).take(k as int + 1).map_values(
                |id: Seq<u8>| u::own_rows(ledger@, id),
            ));
        }
        k += 1;
    }
    proof {
        assert(b::views(ids@).take(k as int) =~= b::views(ids@));
    }
    out
}

// firsts = the first field of each row.
fn rows_of(rows: &Vec<Vec<u8>>, firsts: &Vec<Vec<u8>>, id: &[u8]) -> (out: Vec<u8>)
    requires
        b::views(firsts@) == b::views(rows@).map_values(|r: Seq<u8>| u::at(ck::tab_fields(r), 0)),
    ensures
        out@ == u::rows_of(b::views(rows@), id@),
{
    let ghost all = b::views(rows@);
    let lf = b::literal("\n");
    let mut out: Vec<u8> = Vec::new();
    let mut i = 0;
    assert(firsts.len() == b::views(firsts@).len() == rows.len());
    while i < rows.len()
        invariant
            i <= rows.len(),
            firsts.len() == rows.len(),
            lf@ == u::newline(),
            all == b::views(rows@),
            b::views(firsts@) == all.map_values(|r: Seq<u8>| u::at(ck::tab_fields(r), 0)),
            out@ == u::rows_of(all.take(i as int), id@),
        decreases rows.len() - i,
    {
        let ghost before = out@;
        proof {
            let next = all.take(i as int + 1);
            assert(next.drop_last() =~= all.take(i as int));
            assert(next.last() == rows[i as int]@);
            assert(b::views(firsts@)[i as int] == firsts[i as int]@);
        }
        if b::equal(&firsts[i], id) {
            b::append(&mut out, &rows[i]);
            b::append(&mut out, &lf);
            proof {
                assert(out@ =~= before + (rows[i as int]@ + u::newline()));
            }
        } else {
            assert(out@ =~= before + u::empty());
        }
        i += 1;
    }
    proof {
        assert(all.take(i as int) =~= all);
    }
    out
}

pub fn prepare(g: &EGuideline) -> (out: Model)
    ensures
        bound(&out, g@),
{
    let known = docids(g);
    let (ds, _) = k4_ledger::validate(&g.ledger, &known);
    let rs = records(g, &ds);
    let bs = bundles(g);
    Model { decisions: ds, records: rs, bundles: bs }
}

pub fn state(g: &EGuideline, m: &Model, id: &[u8]) -> (out: u8)
    requires
        bound(m, g@),
    ensures
        out as int == u::state(g@, id@),
{
    let a = classify::current(&m.decisions, &m.bundles, id, true);
    let no = classify::current(&m.decisions, &m.bundles, id, false);
    if a {
        if no {
            2
        } else {
            0
        }
    } else if no {
        1
    } else {
        let reviewed = classify::reviewed_list(&m.decisions);
        if bytes::contains(&reviewed, id) {
            3
        } else {
            4
        }
    }
}

pub fn counts(g: &EGuideline, m: &Model) -> (out: Vec<usize>)
    requires
        bound(m, g@),
    ensures
        out@.map_values(|n: usize| n as nat) == u::class_counts(g@),
{
    let mut out = Vec::new();
    out.push(classify::count(&m.decisions, &m.bundles, 0));
    out.push(classify::count(&m.decisions, &m.bundles, 1));
    out.push(classify::count(&m.decisions, &m.bundles, 2));
    out.push(classify::count(&m.decisions, &m.bundles, 3));
    let seen = classify::reviewed_list(&m.decisions);
    out.push(
        if seen.len() <= m.bundles.len() {
            m.bundles.len() - seen.len()
        } else {
            0
        },
    );
    proof {
        assert(out@.map_values(|n: usize| n as nat) =~= u::class_counts(g@));
    }
    out
}

pub fn summary(g: &EGuideline, m: &Model) -> (out: Vec<u8>)
    requires
        bound(m, g@),
    ensures
        out@ == u::review_summary(g@),
{
    let n = m.decisions.len();
    let k = g.documents.len();
    if n == 0 {
        let noun = if k == 1 {
            b::literal(" document in this guideline.")
        } else {
            b::literal(" documents in this guideline.")
        };
        b::cat(
            b::cat(b::literal("No decisions are recorded for the "), &b::nat_bytes(k as u64)),
            &noun,
        )
    } else {
        let seen = classify::reviewed_list(&m.decisions);
        let mut out = b::literal("Reviewers recorded ");
        b::append(&mut out, &b::nat_bytes(n as u64));
        if n == 1 {
            b::append(&mut out, &b::literal(" decision on "));
        } else {
            b::append(&mut out, &b::literal(" decisions on "));
        }
        b::append(&mut out, &b::nat_bytes(seen.len() as u64));
        b::append(&mut out, &b::literal(" of "));
        b::append(&mut out, &b::nat_bytes(k as u64));
        if k == 1 {
            b::append(&mut out, &b::literal(" document."));
        } else {
            b::append(&mut out, &b::literal(" documents."));
        }
        out
    }
}

} // verus!
