use crate::{
    k5_bytes as b, k5_frame as frame, k5_html as h, k5_model as model, k5_prepared::IndexRow,
    k5_titles as titles, k5_url as url,
};
use ckc_spec::ui::{self as u, EGuideline, EPage};
use vstd::prelude::*;
verus! {

pub open spec fn row_spec(g: u::Guideline) -> u::Html {
    u::row(
        seq![
            u::cell(
                u::link(
                    u::guideline_dir() + u::url_seg(g.gid) + u::index_page_path(),
                    u::text(u::title(g)),
                ),
            ),
            u::cell(u::number(g.documents.len())),
            u::cell(u::number(g.coverage.rows.len())),
        ] + u::class_counts(g).map_values(|n: nat| u::cell(u::number(n))),
    )
}

pub fn row(g: &EGuideline, m: &model::Model) -> (out: EPage)
    requires
        model::bound(m, g@),
    ensures
        out@ == row_spec(g@),
{
    hide(u::title);
    hide(u::class_counts);
    hide(u::lit);
    let counts = model::counts(g, m);
    let href = b::cat(b::cat(b::literal("g/"), &url::segment(&g.gid)), &b::literal("/index.html"));
    let mut cells = Vec::new();
    cells.push(h::cell(h::link(&href, h::text(&titles::title(g)))));
    cells.push(h::cell(h::number(g.documents.len())));
    cells.push(h::cell(h::number(g.coverage.rows.len())));
    let ghost head = h::pages(cells@);
    let mut i = 0;
    proof {
        assert(head =~= seq![
            u::cell(
                u::link(
                    u::guideline_dir() + u::url_seg(g@.gid) + u::index_page_path(),
                    u::text(u::title(g@)),
                ),
            ),
            u::cell(u::number(g@.documents.len())),
            u::cell(u::number(g@.coverage.rows.len())),
        ]);
    }
    while i < counts.len()
        invariant
            i <= counts.len(),
            counts@.map_values(|n: usize| n as nat) == u::class_counts(g@),
            h::pages(cells@) == head + u::class_counts(g@).take(i as int).map_values(
                |n: nat| u::cell(u::number(n)),
            ),
        decreases counts.len() - i,
    {
        let ghost before = h::pages(cells@);
        cells.push(h::cell(h::number(counts[i])));
        proof {
            assert(h::pages(cells@) =~= before.push(u::cell(u::number(counts@[i as int] as nat))));
            assert(u::class_counts(g@).take(i as int + 1).map_values(|n: nat| u::cell(u::number(n)))
                =~= u::class_counts(g@).take(i as int).map_values(
                |n: nat| u::cell(u::number(n)),
            ).push(u::cell(u::number(counts@[i as int] as nat))));
        }
        i += 1;
    }
    proof {
        assert(u::class_counts(g@).take(i as int) =~= u::class_counts(g@));
    }
    h::row(&cells)
}

// The guidelines the rows stand for, in their order.
pub open spec fn listed(rows: Seq<&IndexRow>) -> Seq<u::Guideline> {
    rows.map_values(|r: &IndexRow| r@)
}

pub fn page(xs: &Vec<&IndexRow>) -> (out: EPage)
    ensures
        out@ == u::index_html(u::Corpus { guidelines: listed(xs@), token: u::empty() }),
{
    hide(u::lit);
    hide(u::title);
    hide(u::class_counts);
    let ghost gs = listed(xs@);
    let mut rows = Vec::new();
    let mut i = 0;
    while i < xs.len()
        invariant
            i <= xs.len(),
            gs == listed(xs@),
            h::pages(rows@) == gs.take(i as int).map_values(|g: u::Guideline| row_spec(g)),
        decreases xs.len() - i,
    {
        rows.push(xs[i].html());
        proof {
            assert(gs.take(i as int + 1).map_values(|g: u::Guideline| row_spec(g)) =~= gs.take(
                i as int,
            ).map_values(|g: u::Guideline| row_spec(g)).push(row_spec(gs[i as int])));
        }
        i += 1;
    }
    proof {
        assert(gs.take(i as int) =~= gs);
    }
    let mut body = Vec::new();
    body.push(h::fixed("<h1>Guidelines</h1>"));
    body.push(h::fixed("<section>"));
    body.push(h::fixed("<table>"));
    body.push(
        h::fixed(
            "<thead><tr><th>Guideline</th><th>Documents</th><th>Passages</th><th>Approved</th><th>Rejected</th><th>Contested</th><th>Outdated</th><th>Unreviewed</th></tr></thead>",
        ),
    );
    body.push(h::cat(h::cat(h::fixed("<tbody>"), h::lines(&rows)), h::fixed("</tbody>")));
    body.push(h::fixed("</table>"));
    body.push(h::fixed("</section>"));
    proof {
        assert(h::pages(body@) =~= seq![
            u::fixed_bytes(u::h1_open_guidelines_h1_close()),
            u::fixed_bytes(u::section_open()),
            u::fixed_bytes(u::table_open()),
            u::fixed_bytes(u::thead_open_tr_open_th_open_guideline_th_close_th_open()),
            u::fixed_bytes(u::tbody_open()) + u::lines(h::pages(rows@)) + u::fixed_bytes(
                u::tbody_close(),
            ),
            u::fixed_bytes(u::table_close()),
            u::fixed_bytes(u::section_close()),
        ]);
        assert(gs.map_values(|g: u::Guideline| row_spec(g)) =~= gs.map_values(
            |g: u::Guideline|
                u::row(
                    seq![
                        u::cell(
                            u::link(
                                u::guideline_dir() + u::url_seg(g.gid) + u::index_page_path(),
                                u::text(u::title(g)),
                            ),
                        ),
                        u::cell(u::number(g.documents.len())),
                        u::cell(u::number(g.coverage.rows.len())),
                    ] + u::class_counts(g).map_values(|n: nat| u::cell(u::number(n))),
                ),
        ));
    }
    frame::frame(&b::literal("Guidelines"), h::fixed("cnl-ckc reviewer"), h::lines(&body))
}

} // verus!
