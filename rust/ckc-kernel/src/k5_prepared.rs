// One guideline prepared for its pages (contract rsm D1, D2): what every page reads through a scan of
// the coverage rows or of all documents stands here by position, derived once.
#[cfg(verus_keep_ghost)]
use crate::{
    k2_index::increasing,
    k5_keys::{keyed, positions},
};
use crate::{
    k5_bytes as b, k5_html as h, k5_index, k5_keys as keys, k5_model as model,
    k5_payload as payload, k5_titles as titles,
};
use ckc_spec::check as ck;
use ckc_spec::check::{ECoverageRow, EStatus};
use ckc_spec::ui::{self as u, EGuideline, EPage};
use vstd::prelude::*;
use vstd::slice::slice_to_vec;

verus! {

// The ACE rows (positions `at`, rising) with the docids they carry.
spec fn ace_rows(rows: Seq<ck::Row>, n: int, ids: Seq<Seq<u8>>, at: Seq<usize>) -> bool {
    &&& ids.len() == at.len()
    &&& increasing(at)
    &&& forall|k: int|
        0 <= k < at.len() ==> (#[trigger] at[k] as int) < n && ck::ace_docid(rows[at[k] as int])
            == Some(ids[k])
    &&& forall|j: int|
        0 <= j < n && (#[trigger] ck::ace_docid(rows[j])) is Some ==> at.contains(j as usize)
}

struct EAce {
    ids: keys::EKeys,
    at: Vec<usize>,
}

spec fn ace_indexed(ix: EAce, rows: Seq<ck::Row>) -> bool {
    &&& keyed(ix.ids)
    &&& ace_rows(rows, rows.len() as int, b::views(ix.ids.keys@), ix.at@)
}

fn ace_index(g: &EGuideline) -> (out: EAce)
    ensures
        ace_indexed(out, payload::rows(g.coverage.rows@)),
{
    let ghost rows = payload::rows(g.coverage.rows@);
    let mut ids: Vec<Vec<u8>> = Vec::new();
    let mut at: Vec<usize> = Vec::new();
    let mut i = 0usize;
    while i < g.coverage.rows.len()
        invariant
            i <= g.coverage.rows.len(),
            rows == payload::rows(g.coverage.rows@),
            ace_rows(rows, i as int, b::views(ids@), at@),
        decreases g.coverage.rows.len() - i,
    {
        let ghost was = at@;
        let ghost had = b::views(ids@);
        assert(rows[i as int] == g.coverage.rows@[i as int]@);
        if let EStatus::Ace(d) = &g.coverage.rows[i].status {
            ids.push(slice_to_vec(d));
            at.push(i);
            proof {
                assert(b::views(ids@) =~= had.push(d@));
                assert(at@ =~= was.push(i));
                assert(ck::ace_docid(rows[i as int]) == Some(d@));
                assert forall|j: int|
                    0 <= j < i + 1 && (#[trigger] ck::ace_docid(
                        rows[j],
                    )) is Some implies at@.contains(j as usize) by {
                    if j < i {
                        let k = choose|k: int| 0 <= k < was.len() && was[k] == j as usize;
                        assert(at@[k] == j as usize);
                    } else {
                        assert(at@[was.len() as int] == i);
                    }
                }
            }
        }
        i += 1;
    }
    EAce { ids: keys::keys(ids), at }
}

proof fn first_row(rows: Seq<ck::Row>, d: Seq<u8>, j: int)
    requires
        0 <= j < rows.len(),
        ck::ace_docid(rows[j]) == Some(d),
        forall|i: int| 0 <= i < j ==> #[trigger] ck::ace_docid(rows[i]) != Some(d),
    ensures
        ck::first_ace_row(rows, d) == Some(rows[j]),
    decreases rows.len(),
{
    if j > 0 {
        assert(ck::ace_docid(rows[0]) != Some(d));
        let rest = rows.drop_first();
        assert forall|i: int| 0 <= i < j - 1 implies #[trigger] ck::ace_docid(rest[i]) != Some(
            d,
        ) by {
            assert(rest[i] == rows[i + 1]);
        }
        first_row(rest, d, j - 1);
    }
}

proof fn no_row(rows: Seq<ck::Row>, d: Seq<u8>)
    requires
        forall|i: int| 0 <= i < rows.len() ==> #[trigger] ck::ace_docid(rows[i]) != Some(d),
    ensures
        ck::first_ace_row(rows, d) is None,
    decreases rows.len(),
{
    if rows.len() > 0 {
        assert(ck::ace_docid(rows[0]) != Some(d));
        let rest = rows.drop_first();
        assert forall|i: int| 0 <= i < rest.len() implies #[trigger] ck::ace_docid(rest[i]) != Some(
            d,
        ) by {
            assert(rest[i] == rows[i + 1]);
        }
        no_row(rest, d);
    }
}

fn ace_row<'a>(g: &'a EGuideline, ix: &EAce, id: &Vec<u8>) -> (out: Option<&'a ECoverageRow>)
    requires
        ace_indexed(*ix, payload::rows(g.coverage.rows@)),
    ensures
        match out {
            Some(r) => ck::ace_row(g.coverage@, id@) == Some(r@),
            None => ck::ace_row(g.coverage@, id@) is None,
        },
{
    let ghost rows = payload::rows(g.coverage.rows@);
    let ghost ids = b::views(ix.ids.keys@);
    let (first, _) = keys::find(&ix.ids, id);
    let n = g.coverage.rows.len();
    proof {
        assert(g.coverage@.rows == rows && rows.len() == n);
        assert forall|j: int|
            0 <= j < rows.len() && ck::ace_docid(#[trigger] rows[j]) == Some(id@) implies exists|
            k: int,
        |
            0 <= k < ids.len() && ix.at@[k] == j as usize && ids[k] == id@ by {
            assert(ck::ace_docid(rows[j]) is Some);
            let k = choose|k: int| 0 <= k < ix.at@.len() && ix.at@[k] == j as usize;
            assert(ck::ace_docid(rows[ix.at@[k] as int]) == Some(ids[k]));
        }
    }
    match first {
        Some(k) => {
            let at = ix.at[k];
            proof {
                assert(ck::ace_docid(rows[at as int]) == Some(ids[k as int]));
                assert forall|i: int| 0 <= i < at implies #[trigger] ck::ace_docid(rows[i]) != Some(
                    id@,
                ) by {
                    if ck::ace_docid(rows[i]) == Some(id@) {
                        let q = choose|q: int|
                            0 <= q < ids.len() && ix.at@[q] == i as usize && ids[q] == id@;
                        if q >= k {
                            assert(ix.at@[k as int] <= ix.at@[q]);
                        }
                        assert(q < k);
                    }
                }
                first_row(rows, id@, at as int);
                assert(rows[at as int] == g.coverage.rows@[at as int]@);
            }
            Some(&g.coverage.rows[at])
        },
        None => {
            proof {
                assert forall|i: int| 0 <= i < rows.len() implies #[trigger] ck::ace_docid(rows[i])
                    != Some(id@) by {
                    if ck::ace_docid(rows[i]) == Some(id@) {
                        let q = choose|q: int|
                            0 <= q < ids.len() && ix.at@[q] == i as usize && ids[q] == id@;
                        assert(ids[q] == id@);
                    }
                }
                no_row(rows, id@);
            }
            None
        },
    }
}

// Field n of each document's row.
pub open spec fn fields(g: u::Guideline, n: int) -> Seq<Seq<u8>> {
    g.documents.map_values(|d: u::Document| u::coverage_field(g, d.bundle.docid, n))
}

pub open spec fn title_list(g: u::Guideline) -> Seq<Seq<u8>> {
    g.documents.map_values(|d: u::Document| u::document_title(g, d.bundle.docid))
}

fn field_or_empty(r: &Option<&ECoverageRow>, n: usize) -> (out: Vec<u8>)
    ensures
        out@ == (match r {
            Some(x) => u::field(x@, n as int),
            None => u::empty(),
        }),
{
    match r {
        Some(x) => payload::field(x, n),
        None => Vec::new(),
    }
}

// Regions, pages + sections of the documents, in their order.
fn document_fields(g: &EGuideline) -> (out: (Vec<Vec<u8>>, Vec<Vec<u8>>, Vec<Vec<u8>>))
    ensures
        b::views(out.0@) == fields(g@, 0),
        b::views(out.1@) == fields(g@, 2),
        b::views(out.2@) == fields(g@, 3),
{
    hide(u::field);
    let ix = ace_index(g);
    let mut regions = Vec::new();
    let mut pages = Vec::new();
    let mut sections = Vec::new();
    let mut i = 0usize;
    while i < g.documents.len()
        invariant
            i <= g.documents.len(),
            ace_indexed(ix, payload::rows(g.coverage.rows@)),
            b::views(regions@) == fields(g@, 0).take(i as int),
            b::views(pages@) == fields(g@, 2).take(i as int),
            b::views(sections@) == fields(g@, 3).take(i as int),
        decreases g.documents.len() - i,
    {
        let r = ace_row(g, &ix, &g.documents[i].bundle.docid);
        let region = field_or_empty(&r, 0);
        let page = field_or_empty(&r, 2);
        let section = field_or_empty(&r, 3);
        proof {
            let id = g@.documents[i as int].bundle.docid;
            assert(region@ == u::coverage_field(g@, id, 0));
            assert(page@ == u::coverage_field(g@, id, 2));
            assert(section@ == u::coverage_field(g@, id, 3));
            assert(fields(g@, 0).take(i as int + 1) =~= fields(g@, 0).take(i as int).push(region@));
            assert(fields(g@, 2).take(i as int + 1) =~= fields(g@, 2).take(i as int).push(page@));
            assert(fields(g@, 3).take(i as int + 1) =~= fields(g@, 3).take(i as int).push(
                section@,
            ));
        }
        let ghost had = (b::views(regions@), b::views(pages@), b::views(sections@));
        let ghost new = (region@, page@, section@);
        regions.push(region);
        pages.push(page);
        sections.push(section);
        proof {
            assert(b::views(regions@) =~= had.0.push(new.0));
            assert(b::views(pages@) =~= had.1.push(new.1));
            assert(b::views(sections@) =~= had.2.push(new.2));
        }
        i += 1;
    }
    proof {
        assert(fields(g@, 0).take(i as int) =~= fields(g@, 0));
        assert(fields(g@, 2).take(i as int) =~= fields(g@, 2));
        assert(fields(g@, 3).take(i as int) =~= fields(g@, 3));
    }
    (regions, pages, sections)
}

proof fn counted<A>(xs: Seq<A>, p: spec_fn(A) -> bool)
    ensures
        xs.filter(p).len() >= 1 <==> exists|i: int| 0 <= i < xs.len() && p(#[trigger] xs[i]),
        xs.filter(p).len() >= 2 <==> exists|i: int, j: int|
            0 <= i < j < xs.len() && p(#[trigger] xs[i]) && p(#[trigger] xs[j]),
    decreases xs.len(),
{
    reveal(Seq::filter);
    if xs.len() > 0 {
        let ys = xs.drop_last();
        counted(ys, p);
        let last = xs.len() - 1;
        assert(xs[last] == xs.last());
        if exists|i: int| 0 <= i < xs.len() && p(#[trigger] xs[i]) {
            let i = choose|i: int| 0 <= i < xs.len() && p(#[trigger] xs[i]);
            if i < last {
                assert(p(ys[i]));
            }
        }
        if exists|i: int| 0 <= i < ys.len() && p(#[trigger] ys[i]) {
            let i = choose|i: int| 0 <= i < ys.len() && p(#[trigger] ys[i]);
            assert(p(xs[i]));
        }
        if exists|i: int, j: int|
            0 <= i < j < xs.len() && p(#[trigger] xs[i]) && p(#[trigger] xs[j]) {
            let (i, j) = choose|i: int, j: int|
                0 <= i < j < xs.len() && p(#[trigger] xs[i]) && p(#[trigger] xs[j]);
            assert(p(ys[i]));
            if j < last {
                assert(p(ys[j]));
            }
        }
        if exists|i: int, j: int|
            0 <= i < j < ys.len() && p(#[trigger] ys[i]) && p(#[trigger] ys[j]) {
            let (i, j) = choose|i: int, j: int|
                0 <= i < j < ys.len() && p(#[trigger] ys[i]) && p(#[trigger] ys[j]);
            assert(p(xs[i]) && p(xs[j]));
        }
    }
}

proof fn shared_by_position(g: u::Guideline, i: int, r: (Option<usize>, bool))
    requires
        0 <= i < g.documents.len(),
        positions(fields(g, 3), fields(g, 3)[i], r),
    ensures
        r.1 == titles::shared(g, fields(g, 3)[i]),
{
    let xs = fields(g, 3);
    let s = xs[i];
    let p = |d: u::Document| u::coverage_field(g, d.bundle.docid, 3) == s;
    counted(g.documents, p);
    assert forall|k: int| 0 <= k < xs.len() implies (#[trigger] xs[k] == s) == p(
        g.documents[k],
    ) by {}
    if r.1 {
        let f = r.0->0 as int;
        let j = choose|j: int| f < j < xs.len() && xs[j] == s;
        assert(p(g.documents[f]) && p(g.documents[j]));
    } else if g.documents.filter(p).len() >= 2 {
        let (a, c) = choose|a: int, c: int|
            0 <= a < c < g.documents.len() && p(#[trigger] g.documents[a]) && p(
                #[trigger] g.documents[c],
            );
        assert(xs[a] == s && xs[c] == s);
        assert(r.0 is Some);
        assert(r.0->0 <= a);
        assert(false);
    }
}

fn document_titles(
    g: &EGuideline,
    regions: &Vec<Vec<u8>>,
    pages: &Vec<Vec<u8>>,
    sections: Vec<Vec<u8>>,
) -> (out: Vec<Vec<u8>>)
    requires
        b::views(regions@) == fields(g@, 0),
        b::views(pages@) == fields(g@, 2),
        b::views(sections@) == fields(g@, 3),
    ensures
        b::views(out@) == title_list(g@),
{
    hide(u::document_title);
    hide(titles::titled);
    let ks = keys::keys(sections);
    let mut out: Vec<Vec<u8>> = Vec::new();
    let mut i = 0usize;
    proof {
        assert(fields(g@, 0).len() == g@.documents.len());
        assert(b::views(regions@).len() == regions.len());
        assert(b::views(pages@).len() == pages.len());
        assert(b::views(ks.keys@).len() == ks.keys.len());
    }
    while i < g.documents.len()
        invariant
            i <= g.documents.len(),
            keyed(ks),
            b::views(regions@) == fields(g@, 0),
            b::views(pages@) == fields(g@, 2),
            b::views(ks.keys@) == fields(g@, 3),
            regions.len() == g.documents.len(),
            pages.len() == g.documents.len(),
            ks.keys.len() == g.documents.len(),
            b::views(out@) == title_list(g@).take(i as int),
        decreases g.documents.len() - i,
    {
        let found = keys::find(&ks, &ks.keys[i]);
        let id = &g.documents[i].bundle.docid;
        proof {
            assert(ks.keys@[i as int]@ == b::views(ks.keys@)[i as int]);
            assert(regions@[i as int]@ == b::views(regions@)[i as int]);
            assert(pages@[i as int]@ == b::views(pages@)[i as int]);
            shared_by_position(g@, i as int, found);
            titles::title_parts(g@, id@);
        }
        let title = titles::compose(id, &ks.keys[i], &regions[i], &pages[i], found.1);
        let ghost had = b::views(out@);
        let ghost new = title@;
        out.push(title);
        proof {
            assert(new == title_list(g@)[i as int]);
            assert(b::views(out@) =~= had.push(new));
            assert(title_list(g@).take(i as int + 1) =~= title_list(g@).take(i as int).push(new));
        }
        i += 1;
    }
    proof {
        assert(title_list(g@).take(i as int) =~= title_list(g@));
    }
    out
}

pub struct Prepared {
    g: EGuideline,
    m: model::Model,
    titles: Vec<Vec<u8>>,
    regions: Vec<Vec<u8>>,
}

impl View for Prepared {
    type V = u::Guideline;

    closed spec fn view(&self) -> u::Guideline {
        self.g@
    }
}

impl Prepared {
    #[verifier::type_invariant]
    spec fn inv(self) -> bool {
        &&& model::bound(&self.m, self.g@)
        &&& b::views(self.titles@) == title_list(self.g@)
        &&& b::views(self.regions@) == fields(self.g@, 0)
    }

    pub fn new(g: EGuideline) -> (p: Self)
        ensures
            p@ == g@,
    {
        let m = model::prepare(&g);
        let (regions, pages, sections) = document_fields(&g);
        let titles = document_titles(&g, &regions, &pages, sections);
        Prepared { g, m, titles, regions }
    }

    pub fn guideline(&self) -> (out: &EGuideline)
        ensures
            out@ == self@,
    {
        &self.g
    }

    pub(crate) fn model(&self) -> (out: &model::Model)
        ensures
            model::bound(out, self@),
    {
        proof {
            use_type_invariant(self);
        }
        &self.m
    }

    pub(crate) fn title_at(&self, i: usize) -> (out: &Vec<u8>)
        requires
            i < self@.documents.len(),
        ensures
            out@ == u::document_title(self@, self@.documents[i as int].bundle.docid),
    {
        proof {
            use_type_invariant(self);
            assert(b::views(self.titles@).len() == title_list(self.g@).len());
            assert(b::views(self.titles@)[i as int] == title_list(self.g@)[i as int]);
        }
        &self.titles[i]
    }

    pub(crate) fn region_at(&self, i: usize) -> (out: &Vec<u8>)
        requires
            i < self@.documents.len(),
        ensures
            out@ == u::coverage_field(self@, self@.documents[i as int].bundle.docid, 0),
    {
        proof {
            use_type_invariant(self);
            assert(b::views(self.regions@).len() == fields(self.g@, 0).len());
            assert(b::views(self.regions@)[i as int] == fields(self.g@, 0)[i as int]);
        }
        &self.regions[i]
    }

    fn position(&self, id: &[u8]) -> (out: Option<usize>)
        ensures
            match out {
                Some(i) => i < self@.documents.len() && self@.documents[i as int].bundle.docid
                    == id@,
                None => true,
            },
    {
        let mut i = 0usize;
        while i < self.g.documents.len()
            invariant
                i <= self.g.documents.len(),
            decreases self.g.documents.len() - i,
        {
            if b::equal(&self.g.documents[i].bundle.docid, id) {
                return Some(i);
            }
            i += 1;
        }
        None
    }

    // Any docid: one that no document has takes the scan.
    pub(crate) fn title(&self, id: &[u8]) -> (out: Vec<u8>)
        ensures
            out@ == u::document_title(self@, id@),
    {
        match self.position(id) {
            Some(i) => slice_to_vec(self.title_at(i)),
            None => titles::document_title(&self.g, id),
        }
    }

    pub(crate) fn region(&self, id: &[u8]) -> (out: Vec<u8>)
        ensures
            out@ == u::coverage_field(self@, id@, 0),
    {
        match self.position(id) {
            Some(i) => slice_to_vec(self.region_at(i)),
            None => payload::coverage_field(&self.g, id, 0),
        }
    }
}

// A guideline's row of the index page.
pub struct IndexRow {
    html: EPage,
    g: Ghost<u::Guideline>,
}

impl View for IndexRow {
    type V = u::Guideline;

    closed spec fn view(&self) -> u::Guideline {
        self.g@
    }
}

impl IndexRow {
    #[verifier::type_invariant]
    spec fn inv(self) -> bool {
        self.html@ == k5_index::row_spec(self.g@)
    }

    pub fn new(p: &Prepared) -> (r: Self)
        ensures
            r@ == p@,
    {
        IndexRow { html: k5_index::row(p.guideline(), p.model()), g: Ghost(p@) }
    }

    pub(crate) fn html(&self) -> (out: EPage)
        ensures
            out@ == k5_index::row_spec(self@),
    {
        proof {
            use_type_invariant(self);
        }
        h::copy(&self.html)
    }
}

} // verus!
