use crate::{
    k5_bytes as b, k5_chrome as chrome, k5_document_data as data, k5_frame as frame,
    k5_highlight as bytes, k5_html as h, k5_meanings as meanings, k5_model as model,
    k5_payload as payload, k5_prepared::Prepared, k5_records as records,
    k5_superseded as superseded, k5_titles as titles, k5_url as url,
};
use ckc_spec::check as ck;
use ckc_spec::ui::{self as u, EDocument, EGuideline, EPage};
use vstd::prelude::*;
use vstd::slice::slice_to_vec;
verus! {

pub fn pdfs(g: &EGuideline) -> (out: Vec<Vec<u8>>)
    ensures
        b::views(out@) == g@.source_names.filter(|n: u::Bytes| ck::ends(n, u::pdf_ext())),
{
    let suffix = b::literal(".pdf");
    let mut out = Vec::new();
    let mut i = 0;
    while i < g.source_names.len()
        invariant
            i <= g.source_names.len(),
            suffix@ == u::pdf_ext(),
            b::views(out@) == g@.source_names.take(i as int).filter(
                |n: u::Bytes| ck::ends(n, u::pdf_ext()),
            ),
        decreases g.source_names.len() - i,
    {
        let name = &g.source_names[i];
        if b::ends(name, &suffix) {
            let ghost before = b::views(out@);
            out.push(slice_to_vec(name));
            proof {
                assert(b::views(out@) =~= before.push(name@));
            }
        }
        proof {
            let before = g@.source_names.take(i as int);
            assert(g@.source_names.take(i as int + 1) =~= before.push(name@));
            before.lemma_filter_push(name@, |n: u::Bytes| ck::ends(n, u::pdf_ext()));
        }
        i += 1;
    }
    proof {
        assert(g@.source_names.take(i as int) =~= g@.source_names);
    }
    out
}

pub open spec fn heading_spec(g: u::Guideline) -> u::Html {
    let pdfs = g.source_names.filter(|n: u::Bytes| ck::ends(n, u::pdf_ext()));
    u::text(u::title(g)) + (if pdfs.len() == 1 {
        u::fixed_bytes(u::sp_a_class_source_href_source()) + u::attr(u::url_seg(pdfs[0]))
            + u::fixed_bytes(u::pdf_a_close_cap())
    } else {
        Seq::empty()
    })
}

pub fn heading(g: &EGuideline) -> (out: EPage)
    ensures
        out@ == heading_spec(g@),
{
    let ps = pdfs(g);
    let title = titles::title(g);
    let mut out = h::text(&title);
    if ps.len() == 1 {
        h::append(
            &mut out,
            h::cat(
                h::cat(
                    h::fixed(" <a class=\"source\" href=\"../source/"),
                    h::attr(&url::segment(&ps[0])),
                ),
                h::fixed("\">PDF</a>"),
            ),
        );
    }
    out
}

pub open spec fn provenance_spec(g: u::Guideline, id: u::Bytes) -> Seq<u::Html> {
    let region = u::coverage_field(g, id, 0);
    let source = u::unprefix(u::coverage_field(g, id, 1), u::source_dir());
    (if region.len() > 0 {
        seq![
            u::fixed_bytes(u::span_plain_open()) + u::fixed_bytes(u::passage_cap_sp()) + u::text(
                region,
            ) + u::fixed_bytes(u::span_close()),
        ]
    } else {
        Seq::empty()
    }) + (if g.source_names.contains(source) {
        seq![u::link(u::source_2() + u::url_seg(source), u::fixed_bytes(u::source_text_cap()))]
    } else {
        Seq::empty()
    })
}

pub fn provenance(g: &EGuideline, id: &[u8]) -> (out: Vec<EPage>)
    ensures
        h::pages(out@) == provenance_spec(g@, id@),
{
    let region = payload::coverage_field(g, id, 0);
    let file = payload::coverage_field(g, id, 1);
    let source = payload::unprefix(&file, &b::literal("source/"));
    let mut out = Vec::new();
    if region.len() > 0 {
        out.push(
            h::cat(
                h::cat(h::cat(h::fixed("<span>"), h::fixed("Passage ")), h::text(&region)),
                h::fixed("</span>"),
            ),
        );
    }
    if bytes::contains(&g.source_names, &source) {
        let href = b::cat(b::literal("../source/"), &url::segment(&source));
        out.push(h::link(&href, h::fixed("Source text")));
    }
    proof {
        assert(h::pages(out@) =~= provenance_spec(g@, id@));
    }
    out
}

pub open spec fn navigation_spec(prev: u::Bytes, next: u::Bytes) -> Seq<u::Html> {
    (if prev.len() > 0 {
        seq![u::link(u::url_seg(prev) + u::html_ext(), u::fixed_bytes(u::previous_document_cap()))]
    } else {
        Seq::empty()
    }) + seq![u::fixed_bytes(u::a_open_guideline_index_a_close())] + (if next.len() > 0 {
        seq![u::link(u::url_seg(next) + u::html_ext(), u::fixed_bytes(u::next_document_cap()))]
    } else {
        Seq::empty()
    })
}

pub fn navigation(prev: &[u8], next: &[u8]) -> (out: Vec<EPage>)
    ensures
        h::pages(out@) == navigation_spec(prev@, next@),
{
    let mut out = Vec::new();
    if prev.len() > 0 {
        out.push(
            h::link(
                &b::cat(url::segment(prev), &b::literal(".html")),
                h::fixed("Previous document"),
            ),
        );
    }
    out.push(h::fixed("<a href=\"../index.html\">Guideline index</a>"));
    if next.len() > 0 {
        out.push(
            h::link(&b::cat(url::segment(next), &b::literal(".html")), h::fixed("Next document")),
        );
    }
    proof {
        assert(h::pages(out@) =~= navigation_spec(prev@, next@));
    }
    out
}

pub open spec fn form_spec(
    g: u::Guideline,
    d: u::Document,
    token: u::Bytes,
    commit: u::Bytes,
) -> Seq<u::Html> {
    seq![
        u::fixed_bytes(u::section_open_3()),
        u::fixed_bytes(u::h3_open_record_a_decision_h3_close()),
        u::fixed_bytes(u::p_open_does_the_ace_representation_appropriately()),
        u::fixed_bytes(u::form_open()),
        u::fixed_bytes(u::fieldset_open()),
        u::fixed_bytes(u::legend_open_decision_legend_close()),
        u::fixed_bytes(u::label_open_input_open_approved_label_close()),
        u::fixed_bytes(u::label_open_input_open_rejected_label_close()),
        u::fixed_bytes(u::fieldset_close()),
        u::fixed_bytes(u::p_open_your_name_and_comment_are_published()),
        u::fixed_bytes(u::label_open_reviewer_name_label_close()),
        u::fixed_bytes(u::input_type_text_id_reviewer_name()) + u::attr(
            u::latest_name(u::records(g), u::empty(), u::empty()),
        ) + u::fixed_bytes(u::required_2()),
        u::roster(g),
        u::fixed_bytes(u::label_open_comment_optional_label_close()),
        u::fixed_bytes(u::textarea_open_textarea_close()),
        u::fixed_bytes(u::input_type_hidden_name_review_sha256_value()) + u::attr(d.bundle.review)
            + u::fixed_bytes(u::attr_end()),
        u::fixed_bytes(u::input_type_hidden_name_ledger_sha256_value()) + u::attr(d.decided)
            + u::fixed_bytes(u::attr_end()),
        u::fixed_bytes(u::input_type_hidden_name_commit_value()) + u::attr(commit) + u::fixed_bytes(
            u::attr_end(),
        ),
        u::fixed_bytes(u::input_type_hidden_name_csrf_value()) + u::attr(token) + u::fixed_bytes(
            u::attr_end(),
        ),
        u::fixed_bytes(u::button_open_record_decision_button_close()),
        u::fixed_bytes(u::form_close()),
        u::fixed_bytes(u::section_close()),
    ]
}

pub fn form(g: &EGuideline, d: &EDocument, m: &model::Model, token: &[u8], commit: &[u8]) -> (out:
    Vec<EPage>)
    requires
        model::bound(m, g@),
    ensures
        h::pages(out@) == form_spec(g@, d@, token@, commit@),
{
    hide(u::roster);
    hide(u::latest_name);
    hide(u::lit);
    let mut out = Vec::new();
    out.push(h::fixed("<section class=\"verdict-entry\">"));
    out.push(h::fixed("<h3>Record a decision</h3>"));
    out.push(
        h::fixed("<p>Does the ACE representation appropriately reflect the original passage?</p>"),
    );
    out.push(h::fixed("<form method=\"post\">"));
    out.push(h::fixed("<fieldset>"));
    out.push(h::fixed("<legend>Decision</legend>"));
    out.push(
        h::fixed(
            "<label><input type=\"radio\" name=\"verdict\" value=\"approved\" required> Approved</label>",
        ),
    );
    out.push(
        h::fixed(
            "<label><input type=\"radio\" name=\"verdict\" value=\"rejected\" required> Rejected</label>",
        ),
    );
    out.push(h::fixed("</fieldset>"));
    out.push(
        h::fixed(
            "<p>Your name and comment are published with your decision in the knowledge base and its public repository.</p>",
        ),
    );
    out.push(h::fixed("<label for=\"reviewer\">Reviewer name</label>"));
    out.push(
        h::cat(
            h::cat(
                h::fixed(
                    "<input type=\"text\" id=\"reviewer\" name=\"reviewer\" list=\"reviewer-names\" value=\"",
                ),
                h::attr(&data::latest(&m.records)),
            ),
            h::fixed("\" required>"),
        ),
    );
    out.push(data::roster(g, m));
    out.push(h::fixed("<label for=\"comment\">Comment (optional)</label>"));
    out.push(h::fixed("<textarea id=\"comment\" name=\"comment\"></textarea>"));
    out.push(
        h::cat(
            h::cat(
                h::fixed("<input type=\"hidden\" name=\"review_sha256\" value=\""),
                h::attr(&d.bundle.review),
            ),
            h::fixed("\">"),
        ),
    );
    out.push(
        h::cat(
            h::cat(
                h::fixed("<input type=\"hidden\" name=\"ledger_sha256\" value=\""),
                h::attr(&d.decided),
            ),
            h::fixed("\">"),
        ),
    );
    out.push(
        h::cat(
            h::cat(h::fixed("<input type=\"hidden\" name=\"commit\" value=\""), h::attr(commit)),
            h::fixed("\">"),
        ),
    );
    out.push(
        h::cat(
            h::cat(h::fixed("<input type=\"hidden\" name=\"csrf\" value=\""), h::attr(token)),
            h::fixed("\">"),
        ),
    );
    out.push(h::fixed("<button>Record decision</button>"));
    out.push(h::fixed("</form>"));
    out.push(h::fixed("</section>"));
    proof {
        assert(h::pages(out@) =~= form_spec(g@, d@, token@, commit@));
    }
    out
}

pub open spec fn body_spec(
    g: u::Guideline,
    d: u::Document,
    prev: u::Bytes,
    next: u::Bytes,
    token: u::Bytes,
    commit: u::Bytes,
) -> Seq<u::Html> {
    let id = d.bundle.docid;
    let k = u::state(g, id);
    let prov = provenance_spec(g, id);
    let nav = navigation_spec(prev, next);
    let records_href = u::records_html_2() + (if u::history(g, id).len() > 0 {
        u::copy_2() + u::url_seg(id)
    } else {
        u::empty()
    });
    let shown = match u::alignment(g, d) {
        Some(m) => m.count > 0,
        _ => false,
    };
    seq![
        u::fixed_bytes(u::h1_open()) + heading_spec(g) + u::fixed_bytes(u::h1_close()),
        u::fixed_bytes(u::h2_open()) + u::text(u::document_title(g, id)) + u::fixed_bytes(
            u::space_2(),
        ) + u::chip(k) + u::fixed_bytes(u::h2_close()),
    ] + (if prov.len() > 0 {
        seq![
            u::fixed_bytes(u::p_class_provenance_open()) + u::hjoin(
                prov,
                u::fixed_bytes(u::space_2()),
            ) + u::fixed_bytes(u::p_close()),
        ]
    } else {
        Seq::empty()
    }) + seq![
        u::fixed_bytes(u::p_open()) + u::text(u::tally_text(u::tally(g, id))) + u::fixed_bytes(
            u::space_2(),
        ) + u::link(records_href, u::fixed_bytes(u::all_decision_records_cap())) + u::fixed_bytes(
            u::p_close(),
        ),
    ] + (if k == 3 {
        seq![
            u::fixed_bytes(u::section_open_2()),
            u::fixed_bytes(u::p_open_the_document_or_its_source()),
            u::fixed_bytes(u::section_close()),
        ]
    } else {
        Seq::empty()
    }) + u::superseded_notice(g, id) + (if shown {
        seq![
            u::fixed_bytes(u::p_open_label_open_input_open_highlighting_label_close_try()),
            u::fixed_bytes(u::script_html()),
        ]
    } else if u::reading_words(g, d).len() > 0 {
        seq![u::fixed_bytes(u::script_html())]
    } else {
        Seq::empty()
    }) + seq![
        u::fixed_bytes(u::section_open()),
        u::fixed_bytes(u::h3_open_original_passage_h3_close()),
        u::fixed_bytes(u::pre_open()) + u::aligned_text(g, d, false) + u::fixed_bytes(
            u::pre_close(),
        ),
        u::fixed_bytes(u::section_close()),
        u::fixed_bytes(u::section_open()),
        u::fixed_bytes(u::h3_open_attempto_controlled_english_ace_h3_close()),
        u::fixed_bytes(u::pre_open()) + u::ace_html(g, d) + u::fixed_bytes(u::pre_close()),
    ] + u::reading_line(g, d) + seq![u::fixed_bytes(u::section_close())] + form_spec(
        g,
        d,
        token,
        commit,
    ) + seq![
        u::fixed_bytes(u::section_open()),
        u::fixed_bytes(u::details_open()),
        u::fixed_bytes(u::summary_open_compiled_prolog()) + u::number(
            u::splitline_count(u::chars(d.pl), false),
        ) + u::fixed_bytes(
            if u::splitline_count(u::chars(d.pl), false) == 1 {
                u::sp_line_summary_close()
            } else {
                u::sp_lines_summary_close()
            },
        ),
        u::fixed_bytes(u::pre_open_2()) + u::text(d.pl) + u::fixed_bytes(u::pre_close()),
        u::fixed_bytes(u::details_close()),
        u::fixed_bytes(u::section_close()),
        u::fixed_bytes(u::nav_open_2()) + u::hjoin(nav, u::fixed_bytes(u::space_2()))
            + u::fixed_bytes(u::nav_close()),
    ]
}

pub proof fn decomposition(
    g: u::Guideline,
    d: u::Document,
    prev: u::Bytes,
    next: u::Bytes,
    token: u::Bytes,
    commit: u::Bytes,
)
    ensures
        u::document_html(g, d, prev, next, token, commit) == u::frame(
            u::document_title(g, d.bundle.docid),
            u::fixed_bytes(u::a_open_guidelines_a_close_a_open_2()) + u::text(u::title(g))
                + u::fixed_bytes(u::a_close_sp()) + u::text(
                u::coverage_field(g, d.bundle.docid, 0),
            ),
            u::lines(body_spec(g, d, prev, next, token, commit)),
        ),
{
    hide(u::frame);
    hide(u::lit);
    hide(u::title);
    hide(u::document_title);
    hide(u::alignment);
    hide(u::aligned_text);
    hide(u::ace_html);
    hide(u::reading_line);
    hide(u::superseded_notice);
    hide(u::tally);
    hide(u::tally_text);
    hide(u::state);
    hide(u::roster);
    hide(u::latest_name);
    hide(u::splitline_count);
    let id = d.bundle.docid;
    let k = u::state(g, id);
    let region = u::coverage_field(g, id, 0);
    let pdfs = g.source_names.filter(|n: u::Bytes| ck::ends(n, u::pdf_ext()));
    let heading = u::text(u::title(g)) + (if pdfs.len() == 1 {
        u::fixed_bytes(u::sp_a_class_source_href_source()) + u::attr(u::url_seg(pdfs[0]))
            + u::fixed_bytes(u::pdf_a_close_cap())
    } else {
        Seq::empty()
    });
    let source = u::unprefix(u::coverage_field(g, id, 1), u::source_dir());
    let prov = (if region.len() > 0 {
        seq![
            u::fixed_bytes(u::span_plain_open()) + u::fixed_bytes(u::passage_cap_sp()) + u::text(
                region,
            ) + u::fixed_bytes(u::span_close()),
        ]
    } else {
        Seq::empty()
    }) + (if g.source_names.contains(source) {
        seq![u::link(u::source_2() + u::url_seg(source), u::fixed_bytes(u::source_text_cap()))]
    } else {
        Seq::empty()
    });
    let records_href = u::records_html_2() + (if u::history(g, id).len() > 0 {
        u::copy_2() + u::url_seg(id)
    } else {
        u::empty()
    });
    let shown = match u::alignment(g, d) {
        Option::Some(m) => m.count > 0,
        _ => false,
    };
    let nav = (if prev.len() > 0 {
        seq![u::link(u::url_seg(prev) + u::html_ext(), u::fixed_bytes(u::previous_document_cap()))]
    } else {
        Seq::empty()
    }) + seq![u::fixed_bytes(u::a_open_guideline_index_a_close())] + (if next.len() > 0 {
        seq![u::link(u::url_seg(next) + u::html_ext(), u::fixed_bytes(u::next_document_cap()))]
    } else {
        Seq::empty()
    });
    let original = seq![
        u::fixed_bytes(u::h1_open()) + heading + u::fixed_bytes(u::h1_close()),
        u::fixed_bytes(u::h2_open()) + u::text(u::document_title(g, id)) + u::fixed_bytes(
            u::space_2(),
        ) + u::chip(k) + u::fixed_bytes(u::h2_close()),
    ] + (if prov.len() > 0 {
        seq![
            u::fixed_bytes(u::p_class_provenance_open()) + u::hjoin(
                prov,
                u::fixed_bytes(u::space_2()),
            ) + u::fixed_bytes(u::p_close()),
        ]
    } else {
        Seq::empty()
    }) + seq![
        u::fixed_bytes(u::p_open()) + u::text(u::tally_text(u::tally(g, id))) + u::fixed_bytes(
            u::space_2(),
        ) + u::link(records_href, u::fixed_bytes(u::all_decision_records_cap())) + u::fixed_bytes(
            u::p_close(),
        ),
    ] + (if k == 3 {
        seq![
            u::fixed_bytes(u::section_open_2()),
            u::fixed_bytes(u::p_open_the_document_or_its_source()),
            u::fixed_bytes(u::section_close()),
        ]
    } else {
        Seq::empty()
    }) + u::superseded_notice(g, id) + (if shown {
        seq![
            u::fixed_bytes(u::p_open_label_open_input_open_highlighting_label_close_try()),
            u::fixed_bytes(u::script_html()),
        ]
    } else if u::reading_words(g, d).len() > 0 {
        seq![u::fixed_bytes(u::script_html())]
    } else {
        Seq::empty()
    }) + seq![
        u::fixed_bytes(u::section_open()),
        u::fixed_bytes(u::h3_open_original_passage_h3_close()),
        u::fixed_bytes(u::pre_open()) + u::aligned_text(g, d, false) + u::fixed_bytes(
            u::pre_close(),
        ),
        u::fixed_bytes(u::section_close()),
        u::fixed_bytes(u::section_open()),
        u::fixed_bytes(u::h3_open_attempto_controlled_english_ace_h3_close()),
        u::fixed_bytes(u::pre_open()) + u::ace_html(g, d) + u::fixed_bytes(u::pre_close()),
    ] + u::reading_line(g, d) + seq![
        u::fixed_bytes(u::section_close()),
        u::fixed_bytes(u::section_open_3()),
        u::fixed_bytes(u::h3_open_record_a_decision_h3_close()),
        u::fixed_bytes(u::p_open_does_the_ace_representation_appropriately()),
        u::fixed_bytes(u::form_open()),
        u::fixed_bytes(u::fieldset_open()),
        u::fixed_bytes(u::legend_open_decision_legend_close()),
        u::fixed_bytes(u::label_open_input_open_approved_label_close()),
        u::fixed_bytes(u::label_open_input_open_rejected_label_close()),
        u::fixed_bytes(u::fieldset_close()),
        u::fixed_bytes(u::p_open_your_name_and_comment_are_published()),
        u::fixed_bytes(u::label_open_reviewer_name_label_close()),
        u::fixed_bytes(u::input_type_text_id_reviewer_name()) + u::attr(
            u::latest_name(u::records(g), u::empty(), u::empty()),
        ) + u::fixed_bytes(u::required_2()),
        u::roster(g),
        u::fixed_bytes(u::label_open_comment_optional_label_close()),
        u::fixed_bytes(u::textarea_open_textarea_close()),
        u::fixed_bytes(u::input_type_hidden_name_review_sha256_value()) + u::attr(d.bundle.review)
            + u::fixed_bytes(u::attr_end()),
        u::fixed_bytes(u::input_type_hidden_name_ledger_sha256_value()) + u::attr(d.decided)
            + u::fixed_bytes(u::attr_end()),
        u::fixed_bytes(u::input_type_hidden_name_commit_value()) + u::attr(commit) + u::fixed_bytes(
            u::attr_end(),
        ),
        u::fixed_bytes(u::input_type_hidden_name_csrf_value()) + u::attr(token) + u::fixed_bytes(
            u::attr_end(),
        ),
        u::fixed_bytes(u::button_open_record_decision_button_close()),
        u::fixed_bytes(u::form_close()),
        u::fixed_bytes(u::section_close()),
        u::fixed_bytes(u::section_open()),
        u::fixed_bytes(u::details_open()),
        u::fixed_bytes(u::summary_open_compiled_prolog()) + u::number(
            u::splitline_count(u::chars(d.pl), false),
        ) + u::fixed_bytes(
            if u::splitline_count(u::chars(d.pl), false) == 1 {
                u::sp_line_summary_close()
            } else {
                u::sp_lines_summary_close()
            },
        ),
        u::fixed_bytes(u::pre_open_2()) + u::text(d.pl) + u::fixed_bytes(u::pre_close()),
        u::fixed_bytes(u::details_close()),
        u::fixed_bytes(u::section_close()),
        u::fixed_bytes(u::nav_open_2()) + u::hjoin(nav, u::fixed_bytes(u::space_2()))
            + u::fixed_bytes(u::nav_close()),
    ];
    assert(body_spec(g, d, prev, next, token, commit) =~= original);
}

pub open spec fn leading_spec(g: u::Guideline, d: u::Document, shown: bool) -> Seq<u::Html> {
    let id = d.bundle.docid;
    let k = u::state(g, id);
    let prov = provenance_spec(g, id);
    let href = u::records_html_2() + (if u::history(g, id).len() > 0 {
        u::copy_2() + u::url_seg(id)
    } else {
        u::empty()
    });
    seq![
        u::fixed_bytes(u::h1_open()) + heading_spec(g) + u::fixed_bytes(u::h1_close()),
        u::fixed_bytes(u::h2_open()) + u::text(u::document_title(g, id)) + u::fixed_bytes(
            u::space_2(),
        ) + u::chip(k) + u::fixed_bytes(u::h2_close()),
    ] + (if prov.len() > 0 {
        seq![
            u::fixed_bytes(u::p_class_provenance_open()) + u::hjoin(
                prov,
                u::fixed_bytes(u::space_2()),
            ) + u::fixed_bytes(u::p_close()),
        ]
    } else {
        Seq::empty()
    }) + seq![
        u::fixed_bytes(u::p_open()) + u::text(u::tally_text(u::tally(g, id))) + u::fixed_bytes(
            u::space_2(),
        ) + u::link(href, u::fixed_bytes(u::all_decision_records_cap())) + u::fixed_bytes(
            u::p_close(),
        ),
    ] + (if k == 3 {
        seq![
            u::fixed_bytes(u::section_open_2()),
            u::fixed_bytes(u::p_open_the_document_or_its_source()),
            u::fixed_bytes(u::section_close()),
        ]
    } else {
        Seq::empty()
    }) + u::superseded_notice(g, id) + (if shown {
        seq![
            u::fixed_bytes(u::p_open_label_open_input_open_highlighting_label_close_try()),
            u::fixed_bytes(u::script_html()),
        ]
    } else if u::reading_words(g, d).len() > 0 {
        seq![u::fixed_bytes(u::script_html())]
    } else {
        Seq::empty()
    })
}

pub open spec fn passages_spec(g: u::Guideline, d: u::Document) -> Seq<u::Html> {
    seq![
        u::fixed_bytes(u::section_open()),
        u::fixed_bytes(u::h3_open_original_passage_h3_close()),
        u::fixed_bytes(u::pre_open()) + u::aligned_text(g, d, false) + u::fixed_bytes(
            u::pre_close(),
        ),
        u::fixed_bytes(u::section_close()),
        u::fixed_bytes(u::section_open()),
        u::fixed_bytes(u::h3_open_attempto_controlled_english_ace_h3_close()),
        u::fixed_bytes(u::pre_open()) + u::ace_html(g, d) + u::fixed_bytes(u::pre_close()),
    ] + u::reading_line(g, d) + seq![u::fixed_bytes(u::section_close())]
}

pub open spec fn compiled_spec(d: u::Document, prev: u::Bytes, next: u::Bytes) -> Seq<u::Html> {
    seq![
        u::fixed_bytes(u::section_open()),
        u::fixed_bytes(u::details_open()),
        u::fixed_bytes(u::summary_open_compiled_prolog()) + u::number(
            u::splitline_count(u::chars(d.pl), false),
        ) + u::fixed_bytes(
            if u::splitline_count(u::chars(d.pl), false) == 1 {
                u::sp_line_summary_close()
            } else {
                u::sp_lines_summary_close()
            },
        ),
        u::fixed_bytes(u::pre_open_2()) + u::text(d.pl) + u::fixed_bytes(u::pre_close()),
        u::fixed_bytes(u::details_close()),
        u::fixed_bytes(u::section_close()),
        u::fixed_bytes(u::nav_open_2()) + u::hjoin(
            navigation_spec(prev, next),
            u::fixed_bytes(u::space_2()),
        ) + u::fixed_bytes(u::nav_close()),
    ]
}

pub proof fn body_groups(
    g: u::Guideline,
    d: u::Document,
    prev: u::Bytes,
    next: u::Bytes,
    token: u::Bytes,
    commit: u::Bytes,
    shown: bool,
)
    requires
        shown == match u::alignment(g, d) {
            Some(m) => m.count > 0,
            _ => false,
        },
    ensures
        body_spec(g, d, prev, next, token, commit) == leading_spec(g, d, shown) + passages_spec(
            g,
            d,
        ) + form_spec(g, d, token, commit) + compiled_spec(d, prev, next),
{
    hide(u::lit);
    hide(u::title);
    hide(u::document_title);
    hide(u::alignment);
    hide(u::aligned_text);
    hide(u::ace_html);
    hide(u::reading_line);
    hide(u::superseded_notice);
    hide(u::tally);
    hide(u::tally_text);
    hide(u::state);
    hide(u::roster);
    hide(u::latest_name);
    hide(u::splitline_count);
    assert(body_spec(g, d, prev, next, token, commit) =~= leading_spec(g, d, shown) + passages_spec(
        g,
        d,
    ) + form_spec(g, d, token, commit) + compiled_spec(d, prev, next));
}

pub fn leading(
    g: &EGuideline,
    d: &EDocument,
    m: &model::Model,
    title: &[u8],
    shown: bool,
    words: bool,
) -> (out: Vec<EPage>)
    requires
        model::bound(m, g@),
        title@ == u::document_title(g@, d@.bundle.docid),
        words == (u::reading_words(g@, d@).len() > 0),
    ensures
        h::pages(out@) == leading_spec(g@, d@, shown),
{
    hide(u::lit);
    hide(u::title);
    hide(u::document_title);
    hide(u::state);
    hide(u::tally);
    hide(u::tally_text);
    hide(u::records);
    hide(u::decisions);
    hide(u::superseded_notice);
    let id = &d.bundle.docid;
    let k = model::state(g, m, id);
    let prov = provenance(g, id);
    let mut records_href = b::literal("../records.html");
    let history = records::history(&m.records, id);
    proof {
        assert(records::refs(history@) == u::history(g@, id@));
    }
    if history.len() > 0 {
        b::append(&mut records_href, &b::literal("#record-"));
        b::append(&mut records_href, &url::segment(id));
    }
    proof {
        assert(records_href@ == u::records_html_2() + (if u::history(g@, id@).len() > 0 {
            u::copy_2() + u::url_seg(id@)
        } else {
            u::empty()
        }));
    }
    let mut body = Vec::new();
    body.push(h::cat(h::cat(h::fixed("<h1>"), heading(g)), h::fixed("</h1>")));
    body.push(
        h::cat(
            h::cat(h::cat(h::cat(h::fixed("<h2>"), h::text(title)), h::fixed(" ")), frame::chip(k)),
            h::fixed("</h2>"),
        ),
    );
    if prov.len() > 0 {
        body.push(
            h::cat(
                h::cat(h::fixed("<p class=\"provenance\">"), h::hjoin(&prov, &h::fixed(" "))),
                h::fixed("</p>"),
            ),
        );
    }
    body.push(
        h::cat(
            h::cat(
                h::cat(
                    h::cat(
                        h::fixed("<p>"),
                        h::text(&records::tally_text(records::tally(g, &m.records, id))),
                    ),
                    h::fixed(" "),
                ),
                h::link(&records_href, h::fixed("All decision records")),
            ),
            h::fixed("</p>"),
        ),
    );
    if k == 3 {
        body.push(h::fixed("<section class=\"stale\">"));
        body.push(
            h::fixed(
                "<p>The document, its source or the meaning of one of its words changed after the last decision. No recorded decision applies to the version shown here.</p>",
            ),
        );
        body.push(h::fixed("</section>"));
    }
    let ghost before = h::pages(body@);
    let mut notice = superseded::notice(g, id);
    let ghost added = h::pages(notice@);
    body.append(&mut notice);
    proof {
        assert(h::pages(body@) =~= before + added);
    }
    if shown {
        body.push(
            h::fixed(
                "<p class=\"hl-note\"><label><input type=\"checkbox\" class=\"hl-toggle\" checked> Highlighting</label> Try hovering and clicking on highlighted terms for different levels of emphasis.</p>",
            ),
        );
        body.push(h::fixed_bytes(&chrome::script_html()));
    } else if words {
        body.push(h::fixed_bytes(&chrome::script_html()));
    }
    proof {
        assert(h::pages(body@) =~= leading_spec(g@, d@, shown));
    }
    body
}

pub fn passages(
    g: &EGuideline,
    d: &EDocument,
    source: &[u8],
    alignment: &Option<ckc_spec::align::EModel>,
    words: &Vec<meanings::EReading>,
) -> (out: Vec<EPage>)
    requires
        source@ == u::payload(g@, d@.bundle.docid),
        data::alignment_view(*alignment) == u::alignment(g@, d@),
        meanings::readings(words@) == u::reading_words(g@, d@),
    ensures
        h::pages(out@) == passages_spec(g@, d@),
{
    hide(u::aligned_text);
    hide(u::ace_html);
    hide(u::reading_line);
    hide(u::lit);
    let mut body = Vec::new();
    body.push(h::fixed("<section>"));
    body.push(h::fixed("<h3>Original passage</h3>"));
    body.push(
        h::cat(
            h::cat(
                h::fixed("<pre class=\"prose\">"),
                data::aligned(g, d, source, alignment, false),
            ),
            h::fixed("</pre>"),
        ),
    );
    body.push(h::fixed("</section>"));
    body.push(h::fixed("<section>"));
    body.push(h::fixed("<h3>Attempto Controlled English (ACE)</h3>"));
    body.push(
        h::cat(
            h::cat(
                h::fixed("<pre class=\"prose\">"),
                meanings::ace_exec(g, d, source, alignment, words),
            ),
            h::fixed("</pre>"),
        ),
    );
    let ghost first = h::pages(body@);
    let mut line = meanings::reading_line_exec(g, d, words);
    let ghost second = h::pages(line@);
    body.append(&mut line);
    body.push(h::fixed("</section>"));
    proof {
        assert(h::pages(body@) =~= passages_spec(g@, d@));
    }
    body
}

pub fn compiled(d: &EDocument, prev: &[u8], next: &[u8]) -> (out: Vec<EPage>)
    ensures
        h::pages(out@) == compiled_spec(d@, prev@, next@),
{
    hide(u::lit);
    hide(u::splitline_count);
    let nav = navigation(prev, next);
    let mut body = Vec::new();
    body.push(h::fixed("<section>"));
    body.push(h::fixed("<details>"));
    let lines = data::lines(&d.pl);
    let close = if lines == 1 {
        h::fixed(" line)</summary>")
    } else {
        h::fixed(" lines)</summary>")
    };
    body.push(h::cat(h::cat(h::fixed("<summary>Compiled Prolog ("), h::number(lines)), close));
    body.push(h::cat(h::cat(h::fixed("<pre>"), h::text(&d.pl)), h::fixed("</pre>")));
    body.push(h::fixed("</details>"));
    body.push(h::fixed("</section>"));
    body.push(
        h::cat(
            h::cat(h::fixed("<nav class=\"docnav\">"), h::hjoin(&nav, &h::fixed(" "))),
            h::fixed("</nav>"),
        ),
    );
    proof {
        assert(h::pages(body@) =~= compiled_spec(d@, prev@, next@));
    }
    body
}

pub fn page(
    p: &Prepared,
    d: &EDocument,
    prev: &[u8],
    next: &[u8],
    token: &[u8],
    commit: &[u8],
) -> (out: EPage)
    ensures
        out@ == u::document_html(p@, d@, prev@, next@, token@, commit@),
{
    hide(u::frame);
    hide(u::lit);
    hide(u::document_html);
    hide(u::superseded_notice);
    hide(body_spec);
    hide(leading_spec);
    hide(passages_spec);
    hide(form_spec);
    hide(compiled_spec);
    let (g, m) = (p.guideline(), p.model());
    let title = p.title(&d.bundle.docid);
    let source = payload::payload(g, &d.bundle.docid);
    let alignment = data::alignment(g, d, &source);
    let shown = match &alignment {
        Some(a) => a.count > 0,
        None => false,
    };
    let words = meanings::reading_words_exec(g, d);
    let any = words.len() > 0;
    proof {
        assert(any == (u::reading_words(g@, d@).len() > 0));
    }
    let mut body = leading(g, d, m, &title, shown, any);
    let mut part = passages(g, d, &source, &alignment, &words);
    let ghost first = h::pages(body@);
    let ghost second = h::pages(part@);
    body.append(&mut part);
    proof {
        assert(h::pages(body@) =~= first + second);
    }
    let mut form = form(g, d, m, token, commit);
    let ghost first = h::pages(body@);
    let ghost second = h::pages(form@);
    body.append(&mut form);
    proof {
        assert(h::pages(body@) =~= first + second);
    }
    let mut tail = compiled(d, prev, next);
    let ghost first = h::pages(body@);
    let ghost second = h::pages(tail@);
    body.append(&mut tail);
    proof {
        assert(h::pages(body@) =~= first + second);
        body_groups(g@, d@, prev@, next@, token@, commit@, shown);
        decomposition(g@, d@, prev@, next@, token@, commit@);
    }
    let region = p.region(&d.bundle.docid);
    let crumbs = h::cat(
        h::cat(
            h::cat(
                h::fixed(
                    "<a href=\"../../../index.html\">guidelines</a> / <a href=\"../index.html\">",
                ),
                h::text(&titles::title(g)),
            ),
            h::fixed("</a> / "),
        ),
        h::text(&region),
    );
    frame::frame(&title, crumbs, h::lines(&body))
}

} // verus!
