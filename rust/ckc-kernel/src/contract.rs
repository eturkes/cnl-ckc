use vstd::prelude::*;

verus! {

// TRUSTED binding surface (spec-manifest-pinned): the kernel's public API
// with ensures binding every exec result to ckc-spec. Bodies delegate to
// uninspected impl modules; `cargo verus verify` enforces the binding.
pub fn align_check(align: &[char], src: &[char], ace: &[char]) -> (r: ckc_spec::align::ECheck)
    ensures
        r@ == ckc_spec::align::align_outcome(align@, src@, ace@),
{
    crate::align_impl::align_check_impl(align, src, ace)
}

// M5.2 K1: v1 clause-file acceptance (contract m5u2 R9/R10). The Reject
// offset = deterministic diagnostic (first divergence), pinned by fixtures,
// outside the theorem beyond its bound.
pub fn v1_check(bytes: &[u8]) -> (r: ckc_spec::v1text::EV1Verdict)
    ensures
        r.is_accept() <==> ckc_spec::v1text::accepts(bytes@),
        r matches ckc_spec::v1text::EV1Verdict::Reject { at } ==> at <= bytes@.len(),
{
    crate::v1_impl::v1_check_impl(bytes)
}

// The canonical law alone, over bytes already read: `v1_check(b)` = this over `v1_read(b)`.
// Kani checks this stage on symbolic bytes: CBMC cannot bound the read output's length, so a
// symbolic `v1_check` unrolls the parser on a symbolic one.
pub fn v1_check_read(text: &[u8]) -> (r: ckc_spec::v1text::EV1Verdict)
    ensures
        r.is_accept() <==> ckc_spec::v1text::canonical_v1(text@),
        r matches ckc_spec::v1text::EV1Verdict::Reject { at } ==> at <= text@.len(),
{
    crate::v1_impl::v1_check_read_impl(text)
}

// Contract sgw: the reading of a v1 file (each `_` → the letter of the next new variable of
// its line), the bytes the canonical law then judges.
pub fn v1_read(bytes: &[u8]) -> (r: Vec<u8>)
    ensures
        r@ == ckc_spec::v1text::read_v1(bytes@),
{
    crate::v1_read::read_bytes(bytes).text
}

// M5.2 K2: composition modes (contract m5u2 R24). Every file the shell read
// arrives as an `ESrc`; a mode's result = the exact (rc, stdout, stderr)
// triple of its spec fn over those sources.
pub fn v1_manifest(mpath: &[u8], m: &ckc_spec::replay::ESrc) -> (r: Result<
    Vec<ckc_spec::replay::ERow>,
    ckc_spec::replay::EOut,
>)
    ensures
        ckc_spec::replay::rows_view(r) == ckc_spec::replay::manifest_rows(mpath@, m@),
{
    crate::k2_impl::v1_manifest_impl(mpath, m)
}

pub fn v1_aggregate_check(
    mpath: &[u8],
    m: &ckc_spec::replay::ESrc,
    pls: &Vec<ckc_spec::replay::ESrc>,
    pys: &Vec<ckc_spec::replay::ESrc>,
) -> (r: ckc_spec::replay::EOut)
    requires
        ckc_spec::replay::cells_ok(m@, ckc_spec::replay::srcs(pls@), ckc_spec::replay::srcs(pys@)),
    ensures
        r@ == ckc_spec::replay::agg_output(
            mpath@,
            m@,
            ckc_spec::replay::srcs(pls@),
            ckc_spec::replay::srcs(pys@),
        ),
{
    crate::k2_impl::v1_aggregate_check_impl(mpath, m, pls, pys)
}

pub fn v1_recursion_check(
    mpath: &[u8],
    m: &ckc_spec::replay::ESrc,
    pls: &Vec<ckc_spec::replay::ESrc>,
    pys: &Vec<ckc_spec::replay::ESrc>,
) -> (r: ckc_spec::replay::EOut)
    requires
        ckc_spec::replay::cells_ok(m@, ckc_spec::replay::srcs(pls@), ckc_spec::replay::srcs(pys@)),
    ensures
        ckc_spec::wfm::recursion_ok(
            mpath@,
            m@,
            ckc_spec::replay::srcs(pls@),
            ckc_spec::replay::srcs(pys@),
            r@,
        ),
{
    crate::k2_impl::v1_recursion_check_impl(mpath, m, pls, pys)
}

// qsha = lowercase hex sha256 of the raw query bytes, computed by the shell (R3).
pub fn v1_answer(
    mpath: &[u8],
    m: &ckc_spec::replay::ESrc,
    pls: &Vec<ckc_spec::replay::ESrc>,
    pys: &Vec<ckc_spec::replay::ESrc>,
    query: &ckc_spec::replay::ESrc,
    qsha: &[u8],
) -> (r: ckc_spec::replay::EOut)
    requires
        ckc_spec::replay::cells_ok(m@, ckc_spec::replay::srcs(pls@), ckc_spec::replay::srcs(pys@)),
    ensures
        r@ == ckc_spec::answers::answer_output(
            mpath@,
            m@,
            ckc_spec::replay::srcs(pls@),
            ckc_spec::replay::srcs(pys@),
            query@,
            qsha@,
        ),
{
    crate::k2_impl::v1_answer_impl(mpath, m, pls, pys, query, qsha)
}

// M5.2b K3: trace mode + trace-check (contracts m5u2b, kca D8). A command opens its sources once
// (`v1_trace_open`), asks which lines to hash (`v1_trace_lines`: one canonical clause line per loaded
// clause, in `db_of` order), hashes each with the vendored sha2 and hands the lowercase-hex digests
// back; qsha/asha = hex sha256 of the raw query/answers bytes (R3). A mode's result = the exact
// triple of its spec fn over the run's own sources; an opener's refusal = the result of both modes.
pub ghost struct TraceSrc {
    pub mpath: Seq<u8>,
    pub m: ckc_spec::replay::Src,
    pub pls: Seq<ckc_spec::replay::Src>,
    pub pys: Seq<ckc_spec::replay::Src>,
    pub query: ckc_spec::replay::Src,
    pub qsha: Seq<u8>,
    pub answers: ckc_spec::replay::Src,
}

pub fn v1_trace_open(
    mpath: &[u8],
    m: &ckc_spec::replay::ESrc,
    pls: &Vec<ckc_spec::replay::ESrc>,
    pys: &Vec<ckc_spec::replay::ESrc>,
    query: &ckc_spec::replay::ESrc,
    qsha: &[u8],
    answers: &ckc_spec::replay::ESrc,
) -> (r: Result<crate::k3_impl::ETraceRun, ckc_spec::replay::EOut>)
    requires
        ckc_spec::replay::cells_ok(m@, ckc_spec::replay::srcs(pls@), ckc_spec::replay::srcs(pys@)),
    ensures
        r matches Ok(run) ==> run.src() == (TraceSrc {
            mpath: mpath@,
            m: m@,
            pls: ckc_spec::replay::srcs(pls@),
            pys: ckc_spec::replay::srcs(pys@),
            query: query@,
            qsha: qsha@,
            answers: answers@,
        }),
        r matches Err(o) ==> ckc_spec::trace::trace_lines(
            mpath@,
            m@,
            ckc_spec::replay::srcs(pls@),
            ckc_spec::replay::srcs(pys@),
            query@,
            qsha@,
            answers@,
        ) == Err::<Seq<Seq<u8>>, ckc_spec::replay::Out>(o@),
{
    crate::k3_impl::v1_trace_open_impl(mpath, m, pls, pys, query, qsha, answers)
}

pub fn v1_trace_lines(run: &crate::k3_impl::ETraceRun) -> (r: Vec<Vec<u8>>)
    ensures
        ckc_spec::trace::lines_view(Ok(r)) == ckc_spec::trace::trace_lines(
            run.src().mpath,
            run.src().m,
            run.src().pls,
            run.src().pys,
            run.src().query,
            run.src().qsha,
            run.src().answers,
        ),
{
    crate::k3_impl::v1_trace_lines_impl(run)
}

pub fn v1_trace(run: crate::k3_impl::ETraceRun, asha: &[u8], digests: &Vec<Vec<u8>>) -> (r:
    ckc_spec::replay::EOut)
    ensures
        r@ == ckc_spec::trace::trace_output(
            run.src().mpath,
            run.src().m,
            run.src().pls,
            run.src().pys,
            run.src().query,
            run.src().qsha,
            run.src().answers,
            asha@,
            ckc_spec::trace::digests_view(digests@),
        ),
{
    crate::k3_impl::v1_trace_impl(run, asha, digests)
}

pub fn v1_trace_check(
    run: crate::k3_impl::ETraceRun,
    asha: &[u8],
    trace: &ckc_spec::replay::ESrc,
    digests: &Vec<Vec<u8>>,
) -> (r: ckc_spec::replay::EOut)
    ensures
        r@ == ckc_spec::trace::trace_check_output(
            run.src().mpath,
            run.src().m,
            run.src().pls,
            run.src().pys,
            run.src().query,
            run.src().qsha,
            run.src().answers,
            asha@,
            trace@,
            ckc_spec::trace::digests_view(digests@),
        ),
{
    crate::k3_impl::v1_trace_check_impl(run, asha, trace, digests)
}

// K3 soundness: every forest the trace derivation produces resolves its goal
// over the loaded program under one substitution — each clause node through its
// clause, each naf leaf by a bounded finite failure of its site's instance. The
// derivation freezes the site goal exactly as called (a call that fails
// `naf_safe` never becomes a leaf); `forest_valid` alone does not say so.
pub proof fn k3_sound(db: Seq<ckc_spec::v1text::DocClause>, goal: ckc_spec::term::Term)
    requires
        ckc_spec::trace::bodies_wf(db),
        ckc_spec::answers::goal_walk(goal) is None,
        ckc_spec::trace::derived_forest(db, goal) is Some,
    ensures
        ckc_spec::trace::forest_valid(db, goal, ckc_spec::trace::derived_forest(db, goal).unwrap()),
{
    crate::k3_sound::k3_sound_proof(db, goal)
}

// R-14 regression probe (contract q7 P4): evaluates the naf-leaf certificate
// on the counterexample's concrete terms; `true` = the forest is rejected.
pub fn k3_naf_counterexample() -> (rejected: bool)
    ensures
        rejected ==> !ckc_spec::trace::forest_valid(
            ckc_spec::trace::cx_db(),
            ckc_spec::trace::cx_lit(ckc_spec::replay::atom("c"@), "r"@),
            ckc_spec::trace::cx_forest(),
        ),
{
    crate::k3_probe::naf_counterexample_impl()
}

// M5.5 K5: reviewer interface (contract m5u5 P1, R84). Pages = the exact bytes
// of the spec's render fns; every page passes the escaping automaton
// (`well_escaped`) and the fidelity predicate (`visible_bytes_from`: text slots
// = copied corpus spans | registry literals | canonical decimals); POST = the
// ordered first-refusal law; the ledger candidate = byte-exact row insertion;
// the copy registry passes the copy law. Pure spec fns ⇒ determinism.
// Pages read a guideline prepared once (contract rsm): the handle's view = the guideline.
pub fn ui_prepare(g: ckc_spec::ui::EGuideline) -> (p: crate::Prepared)
    ensures
        p@ == g@,
{
    crate::Prepared::new(g)
}

pub fn ui_guideline(p: &crate::Prepared) -> (g: &ckc_spec::ui::EGuideline)
    ensures
        g@ == p@,
{
    p.guideline()
}

pub fn ui_index_row(p: &crate::Prepared) -> (r: crate::IndexRow)
    ensures
        r@ == p@,
{
    crate::IndexRow::new(p)
}

// The index page reads no token.
pub fn ui_render_index(rows: &Vec<&crate::IndexRow>) -> (out: Vec<u8>)
    ensures
        out@ == ckc_spec::ui::render_index(
            ckc_spec::ui::Corpus {
                guidelines: rows@.map_values(|r: &crate::IndexRow| r@),
                token: Seq::empty(),
            },
        ),
{
    crate::k5_impl::ui_render_index_impl(rows)
}

pub fn ui_render_guideline(p: &crate::Prepared) -> (out: Vec<u8>)
    ensures
        out@ == ckc_spec::ui::render_guideline(p@),
{
    crate::k5_impl::ui_render_guideline_impl(p)
}

pub fn ui_render_records(p: &crate::Prepared) -> (out: Vec<u8>)
    ensures
        out@ == ckc_spec::ui::render_records(p@),
{
    crate::k5_impl::ui_render_records_impl(p)
}

pub fn ui_render_document(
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
    crate::k5_impl::ui_render_document_impl(p, d, prev, next, token, commit)
}

pub fn ui_post_outcome(req: &ckc_spec::ui::ERequest, s: &ckc_spec::ui::EPostState) -> (o:
    ckc_spec::ui::EPostOutcome)
    ensures
        o@ == ckc_spec::ui::post_outcome(req@, s@),
{
    crate::k5_impl::ui_post_outcome_impl(req, s)
}

pub fn ui_gate(req: &ckc_spec::ui::ERequest, port: u16, session: &[u8]) -> (o: Option<
    ckc_spec::ui::EPostOutcome,
>)
    ensures
        match o {
            Option::Some(x) => ckc_spec::ui::gate(req@, port as nat, session@) == Option::Some(x@),
            Option::None => ckc_spec::ui::gate(req@, port as nat, session@) is None,
        },
{
    crate::k5_impl::ui_gate_impl(req, port, session)
}

pub fn ui_signin_page(port: u16, session: &[u8]) -> (out: Vec<u8>)
    ensures
        out@ == ckc_spec::ui::render_page(ckc_spec::ui::signin_page(port as nat, session@)),
{
    crate::k5_impl::ui_signin_page_impl(port, session)
}

pub fn ui_posted_commit(body: &[u8]) -> (out: Option<Vec<u8>>)
    ensures
        match out {
            Option::Some(x) => ckc_spec::ui::posted_commit(body@) == Option::Some(x@),
            Option::None => ckc_spec::ui::posted_commit(body@) is None,
        },
{
    crate::k5_impl::ui_posted_commit_impl(body)
}

// The decisions of each named document: what a page's hidden digest + a posted one stand for.
pub fn ui_own_rows(ledger: &ckc_spec::replay::ESrc, ids: &Vec<Vec<u8>>) -> (out: Vec<Vec<u8>>)
    ensures
        out@.map_values(|x: Vec<u8>| x@) == ids@.map_values(|x: Vec<u8>| x@).map_values(
            |id: Seq<u8>| ckc_spec::ui::own_rows(ledger@, id),
        ),
{
    crate::k5_impl::ui_own_rows_impl(ledger, ids)
}

pub fn ui_ledger_candidate(old: &[u8], r: &ckc_spec::ui::ERecord) -> (out: Vec<u8>)
    ensures
        out@ == ckc_spec::ui::ledger_candidate(old@, r@),
{
    crate::k5_impl::ui_ledger_candidate_impl(old, r)
}

pub fn ui_copy_violation(b: &[u8]) -> (v: Option<Vec<u8>>)
    ensures
        match v {
            Option::Some(x) => ckc_spec::ui::copy_violation(b@) == Option::Some(x@),
            Option::None => ckc_spec::ui::copy_violation(b@) is None,
        },
{
    crate::k5_impl::ui_copy_violation_impl(b)
}

// A response body is a rendered page that passes both page theorems; the
// refusal/confirmation pages draw no corpus text, so the empty corpus suffices.
pub open spec fn response_sound(r: ckc_spec::ui::Response) -> bool {
    exists|h: ckc_spec::ui::Html| #[trigger]
        ckc_spec::ui::render_page(h) == r.body && ckc_spec::ui::well_escaped(h)
            && ckc_spec::ui::visible_bytes_from(
            h,
            ckc_spec::ui::Corpus { guidelines: Seq::empty(), token: Seq::empty() },
            ckc_spec::ui::copy_registry(),
        )
}

pub proof fn ui_copy_ok()
    ensures
        ckc_spec::ui::copy_ok(ckc_spec::ui::copy_registry()),
{
    crate::k5_sound::copy_ok_proof()
}

pub proof fn ui_index_sound(c: ckc_spec::ui::Corpus)
    ensures
        ckc_spec::ui::well_escaped(ckc_spec::ui::index_html(c)),
        ckc_spec::ui::visible_bytes_from(
            ckc_spec::ui::index_html(c),
            c,
            ckc_spec::ui::copy_registry(),
        ),
{
    crate::k5_sound::index_sound_proof(c)
}

pub proof fn ui_guideline_sound(c: ckc_spec::ui::Corpus, i: int)
    requires
        0 <= i < c.guidelines.len(),
    ensures
        ckc_spec::ui::well_escaped(ckc_spec::ui::guideline_html(c.guidelines[i])),
        ckc_spec::ui::visible_bytes_from(
            ckc_spec::ui::guideline_html(c.guidelines[i]),
            c,
            ckc_spec::ui::copy_registry(),
        ),
{
    crate::k5_sound::guideline_sound_proof(c, i)
}

pub proof fn ui_records_sound(c: ckc_spec::ui::Corpus, i: int)
    requires
        0 <= i < c.guidelines.len(),
    ensures
        ckc_spec::ui::well_escaped(ckc_spec::ui::records_html(c.guidelines[i])),
        ckc_spec::ui::visible_bytes_from(
            ckc_spec::ui::records_html(c.guidelines[i]),
            c,
            ckc_spec::ui::copy_registry(),
        ),
{
    crate::k5_sound::records_sound_proof(c, i)
}

pub proof fn ui_document_sound(
    c: ckc_spec::ui::Corpus,
    i: int,
    j: int,
    prev: ckc_spec::ui::Bytes,
    next: ckc_spec::ui::Bytes,
    token: ckc_spec::ui::Bytes,
    commit: ckc_spec::ui::Bytes,
)
    requires
        0 <= i < c.guidelines.len(),
        0 <= j < c.guidelines[i].documents.len(),
    ensures
        ckc_spec::ui::well_escaped(
            ckc_spec::ui::document_html(
                c.guidelines[i],
                c.guidelines[i].documents[j],
                prev,
                next,
                token,
                commit,
            ),
        ),
        ckc_spec::ui::visible_bytes_from(
            ckc_spec::ui::document_html(
                c.guidelines[i],
                c.guidelines[i].documents[j],
                prev,
                next,
                token,
                commit,
            ),
            c,
            ckc_spec::ui::copy_registry(),
        ),
{
    crate::k5_sound::document_sound_proof(c, i, j, prev, next, token, commit)
}

pub proof fn ui_post_sound(req: ckc_spec::ui::Request, s: ckc_spec::ui::PostState)
    ensures
        match ckc_spec::ui::post_outcome(req, s) {
            ckc_spec::ui::PostOutcome::Read => true,
            ckc_spec::ui::PostOutcome::Refused(r) => response_sound(r),
            ckc_spec::ui::PostOutcome::Prepared { response, .. } => response_sound(response),
        },
{
    crate::k5_sound::post_sound_proof(req, s)
}

// The redirect page `ckc ui serve` writes for the browser (contract sec7).
pub proof fn ui_signin_page_sound(port: nat, session: ckc_spec::ui::Bytes)
    ensures
        ckc_spec::ui::well_escaped(ckc_spec::ui::signin_page(port, session)),
        ckc_spec::ui::visible_bytes_from(
            ckc_spec::ui::signin_page(port, session),
            ckc_spec::ui::Corpus { guidelines: Seq::empty(), token: Seq::empty() },
            ckc_spec::ui::copy_registry(),
        ),
{
    crate::k5_sound::signin_page_sound_proof(port, session)
}

// M6 emission certification (contract m6, R40–R43). The shell stages APE,
// runs the trusted driver (twice, byte-equal), hashes the raw ACE/ulex
// bytes (R3) and hands everything to the kernel; the result = the exact
// triple of the spec fn. usha = None when the document declares ulex(none);
// traw/tsha = the guideline's vocabulary.tsv bytes + digest, else None (contract c1 D8).
pub fn certify_doc(
    ace: &[u8],
    asha: &[u8],
    usha: Option<&Vec<u8>>,
    docid: &[u8],
    dump: &[u8],
    pl: &[u8],
    traw: Option<&Vec<u8>>,
    tsha: Option<&Vec<u8>>,
) -> (r: ckc_spec::replay::EOut)
    ensures
        r@ == ckc_spec::emit::certify_doc_output(
            ace@,
            asha@,
            ckc_spec::emit::opt_view(usha),
            docid@,
            dump@,
            pl@,
            ckc_spec::emit::opt_view(traw),
            ckc_spec::emit::opt_view(tsha),
        ),
{
    crate::m6_impl::certify_doc_impl(ace, asha, usha, docid, dump, pl, traw, tsha)
}

// Witness selection (contract ws P6): the walk report of every formula
// variant of a certified document — candidates per operand, the winner's
// digits or `none`, fragment membership; a refusal = `certify_doc`'s.
pub fn certify_walks(
    ace: &[u8],
    asha: &[u8],
    usha: Option<&Vec<u8>>,
    docid: &[u8],
    dump: &[u8],
    pl: &[u8],
    traw: Option<&Vec<u8>>,
    tsha: Option<&Vec<u8>>,
) -> (r: ckc_spec::replay::EOut)
    ensures
        r@ == ckc_spec::witness::certify_walks_output(
            ace@,
            asha@,
            ckc_spec::emit::opt_view(usha),
            docid@,
            dump@,
            pl@,
            ckc_spec::emit::opt_view(traw),
            ckc_spec::emit::opt_view(tsha),
        ),
{
    crate::m6_witness::certify_walks_impl(ace, asha, usha, docid, dump, pl, traw, tsha)
}

// Witness selection D7 (contract ws): inside the fragment, tuples whose
// coordinates share their cells replay alike — every head's replay outcome,
// fuel-outs included, hence the verdict.
pub proof fn ws_cell_invariance(
    p: Seq<ckc_spec::v1text::DocClause>,
    g: ckc_spec::emit::Group,
    sel: ckc_spec::witness::Sel,
    t: Seq<ckc_spec::term::Term>,
    u: Seq<ckc_spec::term::Term>,
)
    requires
        ckc_spec::witness::in_fragment(p, g, sel),
        t.len() == sel.ops.len(),
        u.len() == sel.ops.len(),
        forall|i: int|
            0 <= i < sel.ops.len() ==> ckc_spec::witness::same_cell(
                ckc_spec::witness::boundaries(g, sel, i),
                #[trigger] t[i],
                u[i],
            ),
    ensures
        forall|h: int|
            0 <= h < g.clauses.len() ==> #[trigger] ckc_spec::witness::replay_of(p, g, sel, t, h)
                == ckc_spec::witness::replay_of(p, g, sel, u, h),
        ckc_spec::witness::win(p, g, sel, t) == ckc_spec::witness::win(p, g, sel, u),
{
    crate::m6_witness::cell_invariance(p, g, sel, t, u)
}

// … so a winner exists whenever some admitted rational tuple wins.
pub proof fn ws_complete(
    p: Seq<ckc_spec::v1text::DocClause>,
    g: ckc_spec::emit::Group,
    sel: ckc_spec::witness::Sel,
    t: Seq<ckc_spec::term::Term>,
)
    requires
        ckc_spec::witness::in_fragment(p, g, sel),
        t.len() == sel.ops.len(),
        forall|i: int|
            0 <= i < t.len() ==> ckc_spec::witness::admits(sel.ops[i].cond, #[trigger] t[i]),
        ckc_spec::witness::win(p, g, sel, t),
    ensures
        ckc_spec::witness::first_win(p, g, sel, 0) is Some,
{
    crate::m6_witness::complete(p, g, sel, t)
}

// Witness selection D6: an admitted tuple whose chain derives → the default
// tuple's chain derives (so an underivable default chain = no tuple's).
pub proof fn ws_default_chain(
    g: ckc_spec::emit::Group,
    sel: ckc_spec::witness::Sel,
    t: Seq<ckc_spec::term::Term>,
)
    requires
        ckc_spec::witness::chain_shape(sel),
        t.len() == sel.ops.len(),
        forall|i: int|
            0 <= i < t.len() ==> ckc_spec::witness::admits(sel.ops[i].cond, #[trigger] t[i]),
        ckc_spec::witness::tuple_pairs(g, sel, t) is Some,
    ensures
        ckc_spec::witness::tuple_pairs(g, sel, ckc_spec::witness::defaults(sel)) is Some,
{
    crate::m6_witness::default_chain(g, sel, t)
}

pub fn certify_query(
    ace: &[u8],
    asha: &[u8],
    usha: Option<&Vec<u8>>,
    qid: &[u8],
    dump: &[u8],
    pl: &[u8],
    traw: Option<&Vec<u8>>,
    tsha: Option<&Vec<u8>>,
) -> (r: ckc_spec::replay::EOut)
    ensures
        r@ == ckc_spec::emit::certify_query_output(
            ace@,
            asha@,
            ckc_spec::emit::opt_view(usha),
            qid@,
            dump@,
            pl@,
            ckc_spec::emit::opt_view(traw),
            ckc_spec::emit::opt_view(tsha),
        ),
{
    crate::m6_impl::certify_query_impl(ace, asha, usha, qid, dump, pl, traw, tsha)
}

// M5.3 K4: custody sections; shell owns source reads and digest computation.
pub fn check_render(v: &ckc_spec::check::EVerdict) -> (r: ckc_spec::check::ERendered)
    ensures
        r@ == ckc_spec::check::render(v@),
{
    crate::k4_impl::check_render_impl(v)
}

pub fn check_coverage(
    bytes: &[u8],
    docids: &Vec<Vec<u8>>,
    files: &Vec<(Vec<u8>, ckc_spec::check::EFileSrc)>,
    root: &[u8],
) -> (r: Result<ckc_spec::check::ECoverage, ckc_spec::check::EVerdict>)
    ensures
        ckc_spec::check::coverage_result(r) == ckc_spec::check::coverage(
            bytes@,
            ckc_spec::check::byte_rows(docids@),
            |f: Seq<u8>|
                ckc_spec::check::source_lookup(ckc_spec::check::source_pairs(files@), f, 0),
            root@,
        ),
{
    crate::k4_impl::check_coverage_impl(bytes, docids, files, root)
}

pub fn check_coverage_meter(gid: &[u8], c: &ckc_spec::check::ECoverage) -> (r: Vec<u8>)
    ensures
        r@ == ckc_spec::check::coverage_meter(gid@, c@.rows),
{
    crate::k4_impl::check_coverage_meter_impl(gid, c)
}

pub fn check_payload(c: &ckc_spec::check::ECoverage, docid: &[u8]) -> (r: (
    Option<Vec<u8>>,
    Option<Vec<u8>>,
))
    ensures
        ckc_spec::check::optional_bytes(r.0) == (match ckc_spec::check::ace_row(c@, docid@) {
            Option::Some(row) => Option::Some(row.line),
            Option::None => Option::None,
        }),
        ckc_spec::check::optional_bytes(r.1) == ckc_spec::check::payload(c@, docid@),
{
    crate::k4_impl::check_payload_impl(c, docid)
}

pub fn check_word_rows(table: &[u8], docid: &[u8], ace: &[u8]) -> (r: Vec<u8>)
    ensures
        r@ == ckc_spec::vocabulary::word_rows(table@, docid@, ace@),
{
    crate::k4_impl::check_word_rows_impl(table, docid, ace)
}

pub fn check_bundle_block(b: &ckc_spec::check::EBundle) -> (r: Vec<u8>)
    ensures
        r@ == ckc_spec::check::bundle_block(b@.docid, b@.ace, b@.cov, b@.pay, b@.voc),
{
    crate::k4_impl::check_bundle_block_impl(b)
}

pub fn check_print_manifest(bs: &Vec<ckc_spec::check::EBundle>) -> (r: Vec<u8>)
    ensures
        r@ == ckc_spec::check::print_manifest(ckc_spec::check::bundles(bs@)),
{
    crate::k4_impl::check_print_manifest_impl(bs)
}

pub fn check_parse_manifest(src: &ckc_spec::replay::ESrc, path: &[u8]) -> (r: (
    Vec<ckc_spec::check::EBundle>,
    Option<Vec<u8>>,
))
    ensures
        (ckc_spec::check::bundles(r.0@), ckc_spec::check::optional_bytes(r.1))
            == ckc_spec::check::parse_manifest(src@, path@),
{
    crate::k4_impl::check_parse_manifest_impl(src, path)
}

pub fn check_ledger(src: &ckc_spec::replay::ESrc, known: &Vec<Vec<u8>>) -> (r: (
    Vec<ckc_spec::check::EDecision>,
    Option<ckc_spec::check::EVerdict>,
))
    ensures
        ckc_spec::check::ledger_result(r) == ckc_spec::check::ledger(
            src@,
            ckc_spec::check::byte_rows(known@),
        ),
{
    crate::k4_impl::check_ledger_impl(src, known)
}

pub fn check_adjudication_meter(
    gid: &[u8],
    ds: &Vec<ckc_spec::check::EDecision>,
    bs: &Vec<ckc_spec::check::EBundle>,
) -> (r: Vec<u8>)
    ensures
        r@ == ckc_spec::check::adjudication_meter(
            gid@,
            ckc_spec::check::decisions(ds@),
            ckc_spec::check::bundles(bs@),
        ),
{
    crate::k4_impl::check_adjudication_meter_impl(gid, ds, bs)
}

pub fn check_lexicon(
    path: &[u8],
    ulex: &[u8],
    clex: &[u8],
    ace: &Vec<Vec<u8>>,
    rulings: &Vec<(Vec<u8>, Vec<u8>)>,
) -> (r: ckc_spec::check::EVerdict)
    ensures
        r@ == ckc_spec::check::lexicon(
            path@,
            ulex@,
            clex@,
            ckc_spec::check::byte_rows(ace@),
            ckc_spec::check::byte_pairs(rulings@),
        ),
{
    crate::k4_impl::check_lexicon_impl(path, ulex, clex, ace, rulings)
}

// c1 D4: the vocabulary.tsv grammar (`ckc check` section; compile + certify read the same bytes).
pub fn check_vocabulary(path: &[u8], bytes: &[u8]) -> (r: ckc_spec::check::EVerdict)
    ensures
        r@ == ckc_spec::vocabulary::vocabulary_check(path@, bytes@),
{
    crate::m7_temporal::check_vocabulary_impl(path, bytes)
}

// sup1 D1: the supersession rows' corpus law (`ckc check` section after the coverage ledger).
pub fn check_supersession(path: &[u8], bytes: &[u8], c: &ckc_spec::check::ECoverage) -> (r:
    ckc_spec::check::EVerdict)
    ensures
        r@ == ckc_spec::vocabulary::supersession_check(path@, bytes@, c@.rows),
{
    crate::m7_temporal::check_supersession_impl(path, bytes, c)
}

// M5.4 pipeline (contract m5u4 P1): the alignment resolver (occurrence-form
// input → committed align table, or the exact fail message) and the release
// manifest (meta block + sorted member/source/label rows) as pure functions of
// their spec; the shell reads files, hashes members and stages the bag.
pub fn align_resolve(input: &[char], src: &[char], ace: &[char]) -> (r: ckc_spec::align::EResolve)
    ensures
        r@ == ckc_spec::align::resolve(input@, src@, ace@),
{
    crate::release_impl::align_resolve_impl(input, src, ace)
}

pub fn release_manifest(
    compiler: &[u8],
    lexicon: &[u8],
    staged: &Vec<ckc_spec::release::EMember>,
    profiles: &Vec<(Vec<u8>, Vec<u8>)>,
    urls: &Vec<(Vec<u8>, Vec<u8>)>,
    labels: &Vec<(Vec<u8>, Vec<u8>)>,
    tags: &Vec<ckc_spec::release::EMember>,
) -> (r: Vec<u8>)
    ensures
        r@ == ckc_spec::release::release_manifest(
            compiler@,
            lexicon@,
            ckc_spec::release::members(staged@),
            ckc_spec::check::byte_pairs(profiles@),
            ckc_spec::check::byte_pairs(urls@),
            ckc_spec::check::byte_pairs(labels@),
            ckc_spec::release::members(tags@),
        ),
{
    crate::release_impl::release_manifest_impl(
        compiler,
        lexicon,
        staged,
        profiles,
        urls,
        labels,
        tags,
    )
}

// M5.6 dist (contract m5u6, shell tier over a pinned gzip dep): the two BagIt
// digest manifests are pure functions of the member list; tar/gzip bytes, member
// digests and publish semantics are shell code graded by the `tests/dist/cases.tsv` battery.
pub fn dist_digest_lines(ms: &Vec<ckc_spec::release::EMember>) -> (r: Vec<u8>)
    ensures
        r@ == ckc_spec::release::digest_lines(ckc_spec::release::members(ms@)),
{
    crate::release_impl::dist_digest_lines_impl(ms)
}

pub fn dist_tagmanifest_lines(tags: &Vec<ckc_spec::release::EMember>) -> (r: Vec<u8>)
    ensures
        r@ == ckc_spec::release::tagmanifest_lines(ckc_spec::release::members(tags@)),
{
    crate::release_impl::dist_tagmanifest_lines_impl(tags)
}

// nt1 D10: `guidelines/schema.pl` = the comparison built-ins for standard Prolog
// engines, byte for byte the spec's printer over the relation's own rows.
pub fn schema_file() -> (r: Vec<u8>)
    ensures
        r@ == ckc_spec::compare::schema_bytes(),
{
    crate::compare_impl::schema_file_impl()
}

// Contract wfc D3: the verified model check. `wf_custody` = a question's custody reject alone.
pub fn wf_custody(query: &ckc_spec::replay::ESrc) -> (r: Option<ckc_spec::replay::EOut>)
    ensures
        r matches Some(o) ==> ckc_spec::answers::custody(query@) == Result::<
            (ckc_spec::v1text::QueryFile, Seq<ckc_spec::term::Term>),
            ckc_spec::replay::Out,
        >::Err(o@),
        r is None ==> ckc_spec::answers::custody(query@) is Ok,
{
    crate::wf_warm::custody(query)
}

// The knowledge documents (v1 bytes, load order) decoded, admitted, past the static gate + settled
// as far as they hold for every patient: everything read from the knowledge base alone happens
// here, once.
pub fn wf_load(docs: &Vec<Vec<u8>>) -> (r: Result<crate::wf_warm::EWarm, ckc_spec::wfm::EWfOutcome>)
    ensures
        r matches Ok(k) ==> {
            &&& k.src() == ckc_spec::model::bytes_seq(docs@)
            &&& ckc_spec::wfm::knowledge_loads(k.src())
            &&& ckc_spec::wfm::gated(k.src())
        },
        r matches Err(o) ==> ckc_spec::wfm::load_failed(o, ckc_spec::model::bytes_seq(docs@)),
{
    crate::wf_warm::load(docs)
}

// One patient over the loaded knowledge base: the patient's documents, the direct facts (one
// ground term's canonical bytes each) + what to check. The handle comes back as loaded; a
// verified outcome = the claim over the whole composition, a refusal by its line = the line where
// the given text leaves the one that claim holds for (`wfm::call_ok`).
pub fn wf_call(
    k: crate::wf_warm::EWarm,
    patient_docs: &Vec<Vec<u8>>,
    facts: &Vec<Vec<u8>>,
    ask: &ckc_spec::wfm::EAsk,
) -> (r: (crate::wf_warm::EWarm, ckc_spec::wfm::EWfOutcome))
    ensures
        r.0.src() == k.src(),
        ckc_spec::wfm::call_ok(
            *ask,
            k.src() + ckc_spec::model::bytes_seq(patient_docs@),
            ckc_spec::model::bytes_seq(facts@),
            k.src().len(),
            r.1,
        ),
{
    crate::wf_warm::call(k, patient_docs, facts, ask)
}

// Contract wfc D10: the commands `model` + `model-check`, three steps over these bindings.
// `wf_documents` = the manifest's documents past the stages `answer` shares; `wf_start` = them, then
// the question's custody, then `wf_load`, each document parsed once; `wf_report` = one `wf_call` over them alone, as the bytes the
// command prints (`meter` = `model-check`'s line over those documents, one a row).
pub fn wf_documents(
    mpath: &[u8],
    m: &ckc_spec::replay::ESrc,
    pls: &Vec<ckc_spec::replay::ESrc>,
    pys: &Vec<ckc_spec::replay::ESrc>,
) -> (r: Result<Vec<Vec<u8>>, ckc_spec::replay::EOut>)
    ensures
        ckc_spec::replay::cells_ok(m@, ckc_spec::replay::srcs(pls@), ckc_spec::replay::srcs(pys@))
            ==> crate::wf_command::documents_view(r) == ckc_spec::wfm::documents(
            mpath@,
            m@,
            ckc_spec::replay::srcs(pls@),
            ckc_spec::replay::srcs(pys@),
        ),
        ckc_spec::replay::cells_ok(m@, ckc_spec::replay::srcs(pls@), ckc_spec::replay::srcs(pys@))
            || r is Err,
{
    crate::wf_command::documents(mpath, m, pls, pys)
}

pub fn wf_start(
    mpath: &[u8],
    m: &ckc_spec::replay::ESrc,
    pls: Vec<ckc_spec::replay::ESrc>,
    pys: Vec<ckc_spec::replay::ESrc>,
    query: &Option<ckc_spec::replay::ESrc>,
) -> (r: Result<crate::wf_warm::EWarm, ckc_spec::replay::EOut>)
    ensures
        ckc_spec::replay::cells_ok(m@, ckc_spec::replay::srcs(pls@), ckc_spec::replay::srcs(pys@))
            ==> match ckc_spec::wfm::documents(
            mpath@,
            m@,
            ckc_spec::replay::srcs(pls@),
            ckc_spec::replay::srcs(pys@),
        ) {
            Result::Err(o) => r matches Err(e) && e@ == o,
            Result::Ok(docs) => match r {
                Ok(k) => {
                    &&& ckc_spec::wfm::rejected(crate::wf_command::query_view(*query)) is None
                    &&& k.src() == docs
                    &&& ckc_spec::wfm::knowledge_loads(k.src())
                    &&& ckc_spec::wfm::gated(k.src())
                },
                Err(o) => ckc_spec::wfm::opening_failed(o@, crate::wf_command::query_view(*query)),
            },
        },
        ckc_spec::replay::cells_ok(m@, ckc_spec::replay::srcs(pls@), ckc_spec::replay::srcs(pys@))
            || r is Err,
{
    crate::wf_command::start(mpath, m, pls, pys, query)
}

pub fn wf_report(k: crate::wf_warm::EWarm, ask: &ckc_spec::wfm::EAsk, meter: bool) -> (r: (
    crate::wf_warm::EWarm,
    ckc_spec::replay::EOut,
))
    ensures
        r.0.src() == k.src(),
        ckc_spec::wfm::reported(*ask, meter, k.src(), r.1@),
{
    crate::wf_command::report(k, ask, meter)
}

// The rows the commands' shell sees by itself: its deadline + its caps, a producer without a list.
pub fn wf_bound(k: &ckc_spec::wfm::EResource) -> (o: ckc_spec::replay::EOut)
    ensures
        o@ == ckc_spec::wfm::row_out(ckc_spec::wfm::Row::Bound(k@)),
{
    crate::wf_out::bound_row(k)
}

pub fn wf_producer(k: &ckc_spec::wfm::EProducerKind) -> (o: ckc_spec::replay::EOut)
    ensures
        o@ == ckc_spec::wfm::row_out(ckc_spec::wfm::Row::Producer(k@)),
{
    crate::wf_out::producer_row(k)
}

// The gate's theorem: a locally stratified composition leaves no fact undefined.
pub proof fn wf_stratified(p: ckc_spec::model::Program)
    requires
        ckc_spec::wfm::locally_stratified(p),
    ensures
        ckc_spec::model::two_valued(p),
{
    crate::wf_order::stratified_two_valued(p)
}

// A condition on a denied box whose goals all hold meets every record of the stated box (contract
// den D5): nothing that the record denies is left out of the condition. `items` = one flattened
// scope of the rule's antecedent, `pre` + `post` = its others (a disjunction's shared part or arm).
pub proof fn whole_denial(
    items: Seq<ckc_spec::emit::Item>,
    out: Seq<ckc_spec::emit::Item>,
    pre: Seq<ckc_spec::emit::Item>,
    post: Seq<ckc_spec::emit::Item>,
    b: ckc_spec::term::Term,
    cb: nat,
    map: Seq<(ckc_spec::term::Term, ckc_spec::term::Term)>,
    sko: Seq<(ckc_spec::term::Term, ckc_spec::term::Term)>,
    goals: Seq<ckc_spec::v1text::BodyItem>,
    th: Map<nat, ckc_spec::term::Term>,
    i: ISet<ckc_spec::term::Term>,
    rs: Set<ckc_spec::term::Term>,
    units: ISet<ckc_spec::term::Term>,
)
    requires
        ckc_spec::emit::extents(ckc_spec::emit::Where::Antecedent, items) == Result::<
            _,
            ckc_spec::term::Term,
        >::Ok(out),
        ckc_spec::denial::denied_condition(
            items,
            b,
            ckc_spec::emit::time_refs(pre + out + post),
            units,
        ),
        ckc_spec::emit::expand(ckc_spec::emit::compared(pre + out + post, cb), map, sko)
            == Result::<_, ckc_spec::term::Term>::Ok(goals),
        forall|j: int|
            0 <= j < goals.len() && #[trigger] goals[j] is Pos ==> ckc_spec::model::holds(
                i,
                ckc_spec::model::apply(goals[j]->Pos_0, th),
            ),
        ckc_spec::denial::stated_box(i, ckc_spec::model::apply(b, th), rs, units),
    ensures
        forall|r: ckc_spec::term::Term| #[trigger]
            rs.contains(r) ==> ckc_spec::denial::met(goals, b, th, units, r),
{
    crate::m6_whole::whole(items, out, pre, post, b, cb, map, sko, goals, th, i, rs, units)
}

} // verus!
