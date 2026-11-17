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
        r@ == ckc_spec::replay::recursion_output(
            mpath@,
            m@,
            ckc_spec::replay::srcs(pls@),
            ckc_spec::replay::srcs(pys@),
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

// M5.2b K3: trace mode + trace-check (contract m5u2b). The shell hashes: it
// asks the kernel which lines (one canonical clause line per loaded clause,
// in `db_of` order), hashes each with the vendored sha2, and hands the
// lowercase-hex digests back; qsha/asha = hex sha256 of the raw query/answers
// bytes (R3). A mode's result = the exact triple of its spec fn.
pub fn v1_trace_lines(
    mpath: &[u8],
    m: &ckc_spec::replay::ESrc,
    pls: &Vec<ckc_spec::replay::ESrc>,
    pys: &Vec<ckc_spec::replay::ESrc>,
    query: &ckc_spec::replay::ESrc,
    qsha: &[u8],
    answers: &ckc_spec::replay::ESrc,
) -> (r: Result<Vec<Vec<u8>>, ckc_spec::replay::EOut>)
    requires
        ckc_spec::replay::cells_ok(m@, ckc_spec::replay::srcs(pls@), ckc_spec::replay::srcs(pys@)),
    ensures
        ckc_spec::trace::lines_view(r) == ckc_spec::trace::trace_lines(
            mpath@,
            m@,
            ckc_spec::replay::srcs(pls@),
            ckc_spec::replay::srcs(pys@),
            query@,
            qsha@,
            answers@,
        ),
{
    crate::k3_impl::v1_trace_lines_impl(mpath, m, pls, pys, query, qsha, answers)
}

pub fn v1_trace(
    mpath: &[u8],
    m: &ckc_spec::replay::ESrc,
    pls: &Vec<ckc_spec::replay::ESrc>,
    pys: &Vec<ckc_spec::replay::ESrc>,
    query: &ckc_spec::replay::ESrc,
    qsha: &[u8],
    answers: &ckc_spec::replay::ESrc,
    asha: &[u8],
    digests: &Vec<Vec<u8>>,
) -> (r: ckc_spec::replay::EOut)
    requires
        ckc_spec::replay::cells_ok(m@, ckc_spec::replay::srcs(pls@), ckc_spec::replay::srcs(pys@)),
    ensures
        r@ == ckc_spec::trace::trace_output(
            mpath@,
            m@,
            ckc_spec::replay::srcs(pls@),
            ckc_spec::replay::srcs(pys@),
            query@,
            qsha@,
            answers@,
            asha@,
            ckc_spec::trace::digests_view(digests@),
        ),
{
    crate::k3_impl::v1_trace_impl(mpath, m, pls, pys, query, qsha, answers, asha, digests)
}

pub fn v1_trace_check(
    mpath: &[u8],
    m: &ckc_spec::replay::ESrc,
    pls: &Vec<ckc_spec::replay::ESrc>,
    pys: &Vec<ckc_spec::replay::ESrc>,
    query: &ckc_spec::replay::ESrc,
    qsha: &[u8],
    answers: &ckc_spec::replay::ESrc,
    asha: &[u8],
    trace: &ckc_spec::replay::ESrc,
    digests: &Vec<Vec<u8>>,
) -> (r: ckc_spec::replay::EOut)
    requires
        ckc_spec::replay::cells_ok(m@, ckc_spec::replay::srcs(pls@), ckc_spec::replay::srcs(pys@)),
    ensures
        r@ == ckc_spec::trace::trace_check_output(
            mpath@,
            m@,
            ckc_spec::replay::srcs(pls@),
            ckc_spec::replay::srcs(pys@),
            query@,
            qsha@,
            answers@,
            asha@,
            trace@,
            ckc_spec::trace::digests_view(digests@),
        ),
{
    crate::k3_impl::v1_trace_check_impl(
        mpath,
        m,
        pls,
        pys,
        query,
        qsha,
        answers,
        asha,
        trace,
        digests,
    )
}

// K3 soundness (proved ⇒ derivable): every forest the trace derivation
// produces is a valid proof tree over the loaded program — each clause node
// resolves its goal through its clause, each naf leaf certifies a bounded
// finite failure of the site goal exactly as called (a call that fails
// `naf_safe` never becomes a leaf).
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
pub fn ui_render_index(c: &ckc_spec::ui::ECorpus) -> (out: Vec<u8>)
    ensures
        out@ == ckc_spec::ui::render_index(c@),
{
    crate::k5_impl::ui_render_index_impl(c)
}

pub fn ui_render_guideline(g: &ckc_spec::ui::EGuideline) -> (out: Vec<u8>)
    ensures
        out@ == ckc_spec::ui::render_guideline(g@),
{
    crate::k5_impl::ui_render_guideline_impl(g)
}

pub fn ui_render_records(g: &ckc_spec::ui::EGuideline) -> (out: Vec<u8>)
    ensures
        out@ == ckc_spec::ui::render_records(g@),
{
    crate::k5_impl::ui_render_records_impl(g)
}

pub fn ui_render_document(
    g: &ckc_spec::ui::EGuideline,
    d: &ckc_spec::ui::EDocument,
    prev: &[u8],
    next: &[u8],
    token: &[u8],
    commit: &[u8],
) -> (out: Vec<u8>)
    ensures
        out@ == ckc_spec::ui::render_document(g@, d@, prev@, next@, token@, commit@),
{
    crate::k5_impl::ui_render_document_impl(g, d, prev, next, token, commit)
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

// Witness selection D6: an admitted tuple whose chain derives ⇒ the default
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

pub fn check_semantic_input(pl: &[u8], docid: &[u8]) -> (r: Result<Vec<u8>, Vec<u8>>)
    ensures
        ckc_spec::check::bytes_result(r) == ckc_spec::check::semantic_input(pl@, docid@),
{
    crate::k4_impl::check_semantic_input_impl(pl, docid)
}

pub fn check_bundle_block(b: &ckc_spec::check::EBundle) -> (r: Vec<u8>)
    ensures
        r@ == ckc_spec::check::bundle_block(b@.docid, b@.ace, b@.cov, b@.pay, b@.cl),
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

// Contract mc (staged core) D1 + D7, the test + bench surface: documents = v1 document bytes in
// load order (the patient suffix = the documents from `patient` on + `facts`, ground term texts a
// patient-fact API supplies), the model = one ground term text per fact, claims = (fact text,
// clause id = position in `replay::db_of` then the facts, (variable index, ground term text)
// pairs, level). Verified ⇒ the spec's admission + acceptance over the decoded values (MC-T2, core
// half); refusals, undecodable inputs + indeterminate outcomes follow contract mc D9, graded by
// tests.
pub fn mc_check_model(
    docs: &Vec<Vec<u8>>,
    facts: &Vec<Vec<u8>>,
    patient: usize,
    identity: &[u8],
    slice: &Option<Vec<usize>>,
    model: &Vec<Vec<u8>>,
    cert: &ckc_spec::model::EMcCertificate,
) -> (r: Result<ckc_spec::model::EMcOutcome, ckc_spec::model::EMcInput>)
    ensures
        r matches Result::Ok(ckc_spec::model::EMcOutcome::Verified)
            ==> ckc_spec::model::check_verified(
            ckc_spec::model::bytes_seq(docs@),
            ckc_spec::model::bytes_seq(facts@),
            patient as nat,
            identity@,
            ckc_spec::model::slice_view(*slice),
            ckc_spec::model::bytes_seq(model@),
            cert@,
        ),
{
    crate::mc_check::check_model_impl(docs, facts, patient, identity, slice, model, cert)
}

// mc D4 (spike): the composition identity's framed hash input over the bytes the checked program
// is built from (load order); the shell hashes each record's input + this frame. None = a digest
// count other than the document count.
pub fn mc_identity_frame(
    schema: &Vec<u8>,
    schema_digest: &Vec<u8>,
    docs: &Vec<Vec<u8>>,
    digests: &Vec<Vec<u8>>,
    facts: &Vec<Vec<u8>>,
    facts_digest: &Vec<u8>,
) -> (r: Option<Vec<u8>>)
    ensures
        r is None <==> digests@.len() != docs@.len(),
        r matches Some(f) ==> f@ == ckc_spec::model::identity_frame(
            schema@,
            schema_digest@,
            ckc_spec::model::bytes_seq(docs@),
            ckc_spec::model::bytes_seq(digests@),
            ckc_spec::model::bytes_seq(facts@),
            facts_digest@,
        ),
{
    crate::mc_identity::frame(schema, schema_digest, docs, digests, facts, facts_digest)
}

// mc D4 (spike): B, the direct facts' block the facts record's digest hashes.
pub fn mc_facts_block(facts: &Vec<Vec<u8>>) -> (out: Vec<u8>)
    ensures
        out@ == ckc_spec::model::facts_block(ckc_spec::model::bytes_seq(facts@)),
{
    crate::mc_identity::facts_text(facts)
}

// Spike (mc D9 envelope stage): why raw files did not reach the checker.
pub enum EEnvelopeFail {
    Input(ckc_spec::model::EMcInput),  // a document or fact undecodable (load)
    Envelope { certificate: bool, line: usize },  // the first failing item: file + 1-based line
    NumberSize,  // a natural past the implementation's range (mc D9: indeterminate(size))
}

// Spike (mc D5): the model file + certificate envelope v1 over the composition's documents +
// facts → the core's inputs (model texts, certificate, clause count); the model file = the
// canonical encoding of the texts (T2b).
pub fn mc_read_envelope(
    docs: &Vec<Vec<u8>>,
    facts: &Vec<Vec<u8>>,
    model: &Vec<u8>,
    cert: &Vec<u8>,
) -> (r: Result<(Vec<Vec<u8>>, ckc_spec::model::EMcCertificate, usize), EEnvelopeFail>)
    ensures
        r matches Ok((lines, c, n)) ==> model@ == ckc_spec::model::model_file(
            ckc_spec::model::bytes_seq(lines@),
        ),
{
    crate::mc_envelope::read_envelope(docs, facts, model, cert)
}

// Spike (MC-T2c at the MP surface): `model-check` over the raw files. Any certificate the core
// accepts witnesses M = WFM(P), so soundness needs the model file's T2b alone: rc 0 ⇒ the file =
// the canonical encoding of model texts verified with some certificate decoded from the envelope.
pub fn mp_model_check_raw(
    docs: &Vec<Vec<u8>>,
    facts: &Vec<Vec<u8>>,
    patient: usize,
    identity: &[u8],
    model: &Vec<u8>,
    cert: &Vec<u8>,
) -> (r: Result<ckc_spec::replay::EOut, EEnvelopeFail>)
    ensures
        r matches Result::Ok(o) ==> ckc_spec::mp::d2_row(o@) && (o.rc == 0 ==> exists|
            texts: Seq<Seq<u8>>,
            ct: ckc_spec::model::CertText,
        |
            #![trigger ckc_spec::model::model_file(texts), ckc_spec::mp::model_check_verified(ckc_spec::model::bytes_seq(docs@), ckc_spec::model::bytes_seq(facts@), patient as nat, identity@, texts, ct, o@)]
            model@ == ckc_spec::model::model_file(texts) && ckc_spec::mp::model_check_verified(
                ckc_spec::model::bytes_seq(docs@),
                ckc_spec::model::bytes_seq(facts@),
                patient as nat,
                identity@,
                texts,
                ct,
                o@,
            )),
{
    match crate::mc_envelope::read_envelope(docs, facts, model, cert) {
        Err(e) => Err(e),
        Ok((lines, c, _)) => match crate::mp_kernel::model_check_impl(
            docs,
            facts,
            patient,
            identity,
            &lines,
            &c,
        ) {
            Ok(o) => {
                proof {
                    if o.rc == 0 {
                        let texts = ckc_spec::model::bytes_seq(lines@);
                        assert(model@ == ckc_spec::model::model_file(texts));
                        assert(ckc_spec::mp::model_check_verified(
                            ckc_spec::model::bytes_seq(docs@),
                            ckc_spec::model::bytes_seq(facts@),
                            patient as nat,
                            identity@,
                            texts,
                            c@,
                            o@,
                        ));
                    }
                }
                Ok(o)
            },
            Err(e) => Err(EEnvelopeFail::Input(e)),
        },
    }
}

// Spike (MC-T2c at the MP surface): `ckc v1 model`'s check of the producer's raw files.
pub fn mp_model_raw(
    docs: &Vec<Vec<u8>>,
    facts: &Vec<Vec<u8>>,
    patient: usize,
    identity: &[u8],
    model: &Vec<u8>,
    cert: &Vec<u8>,
) -> (r: Result<ckc_spec::replay::EOut, EEnvelopeFail>)
    ensures
        r matches Result::Ok(o) ==> ckc_spec::mp::d2_row(o@) && (o.rc == 0 ==> exists|
            texts: Seq<Seq<u8>>,
            ct: ckc_spec::model::CertText,
        |
            #![trigger ckc_spec::model::model_file(texts), ckc_spec::mp::model_verified(ckc_spec::model::bytes_seq(docs@), ckc_spec::model::bytes_seq(facts@), patient as nat, identity@, texts, ct, o@)]
            model@ == ckc_spec::model::model_file(texts) && ckc_spec::mp::model_verified(
                ckc_spec::model::bytes_seq(docs@),
                ckc_spec::model::bytes_seq(facts@),
                patient as nat,
                identity@,
                texts,
                ct,
                o@,
            )),
{
    match crate::mc_envelope::read_envelope(docs, facts, model, cert) {
        Err(e) => Err(e),
        Ok((lines, c, _)) => match crate::mp_kernel::model_impl(
            docs,
            facts,
            patient,
            identity,
            &lines,
            &c,
        ) {
            Ok(o) => {
                proof {
                    if o.rc == 0 {
                        let texts = ckc_spec::model::bytes_seq(lines@);
                        assert(model@ == ckc_spec::model::model_file(texts));
                        assert(ckc_spec::mp::model_verified(
                            ckc_spec::model::bytes_seq(docs@),
                            ckc_spec::model::bytes_seq(facts@),
                            patient as nat,
                            identity@,
                            texts,
                            c@,
                            o@,
                        ));
                    }
                }
                Ok(o)
            },
            Err(e) => Err(EEnvelopeFail::Input(e)),
        },
    }
}

// MC-T3: a question (custody first: its rejects = its own Out) answered over the checked model of
// the slice; the result = the canonical bytes of yes | no(finite_failure) | solutions(L).
pub fn mc_answer(
    docs: &Vec<Vec<u8>>,
    facts: &Vec<Vec<u8>>,
    patient: usize,
    identity: &[u8],
    slice: &Vec<usize>,
    model: &Vec<Vec<u8>>,
    cert: &ckc_spec::model::EMcCertificate,
    query: &ckc_spec::replay::ESrc,
) -> (r: Result<ckc_spec::model::EMcOutcome, ckc_spec::model::EMcInput>)
    ensures
        r matches Result::Ok(ckc_spec::model::EMcOutcome::VerifiedResult(b))
            ==> ckc_spec::model::answer_verified(
            ckc_spec::model::bytes_seq(docs@),
            ckc_spec::model::bytes_seq(facts@),
            patient as nat,
            identity@,
            ckc_spec::model::slice_set(slice@),
            ckc_spec::model::bytes_seq(model@),
            cert@,
            query@,
            b@,
        ),
{
    crate::mc_check::answer_impl(docs, facts, patient, identity, slice, model, cert, query)
}

// MC-T1: an accepted model is stable (the least model of its reduct).
pub proof fn mc_t1(
    p: ckc_spec::model::Program,
    m: ISet<ckc_spec::term::Term>,
    c: ckc_spec::model::Certificate,
)
    requires
        ckc_spec::model::accepted(p, m, c),
    ensures
        ckc_spec::model::stable(p, m),
{
    crate::mc_proof::mc_t1_proof(p, m, c)
}

// MC-T1b: every stable model lies between the well-founded bounds.
pub proof fn mc_t1b(p: ckc_spec::model::Program, m: ISet<ckc_spec::term::Term>)
    requires
        ckc_spec::model::stable(p, m),
    ensures
        ckc_spec::model::lower(p).subset_of(m),
        m.subset_of(ckc_spec::model::upper(p)),
{
    crate::mc_proof::mc_t1b_proof(p, m)
}

// Under H1 (TA's two-valued well-founded model): an accepted model = the well-founded model.
pub proof fn mc_wfm(
    p: ckc_spec::model::Program,
    m: ISet<ckc_spec::term::Term>,
    c: ckc_spec::model::Certificate,
)
    requires
        ckc_spec::model::accepted(p, m, c),
        ckc_spec::model::two_valued(p),
    ensures
        m == ckc_spec::model::lower(p),
{
    crate::mc_proof::mc_wfm_proof(p, m, c)
}

// Under H2 (TA: the slice two-valued + its question answers = the whole program's): the answers
// over an accepted slice model = the answers over the well-founded model of the whole program.
pub proof fn mc_t3_wfm(
    p: ckc_spec::model::Program,
    s: ISet<nat>,
    m: ISet<ckc_spec::term::Term>,
    c: ckc_spec::model::Certificate,
    q: ckc_spec::model::Question,
)
    requires
        ckc_spec::model::accepted(ckc_spec::model::select(p, s), m, c),
        ckc_spec::model::two_valued(ckc_spec::model::select(p, s)),
        ckc_spec::model::answer_terms(ckc_spec::model::lower(ckc_spec::model::select(p, s)), q)
            == ckc_spec::model::answer_terms(ckc_spec::model::lower(p), q),
    ensures
        ckc_spec::model::answer_terms(m, q) == ckc_spec::model::answer_terms(
            ckc_spec::model::lower(p),
            q,
        ),
{
    crate::mc_proof::mc_t3_wfm_proof(p, s, m, c, q)
}

// --- contract ta core (.agent/contracts/ta.md D10 G rows): generic statements; each body = a red
// stub until MAIN ports the spike's proofs on wt/ta (Verus errors = open stubs, 0 at merge). ---
// TA-T0 / D9a: envelope pruning keeps the well-founded + stable models.
pub proof fn ta_t0(p: ckc_spec::ta::GProgram, l: Set<ckc_spec::term::Term>)
    requires
        ckc_spec::ta::wf(p),
        ckc_spec::ta::envelope(p, l),
    ensures
        ckc_spec::ta::lower(p) == ckc_spec::ta::lower(ckc_spec::ta::pruned(p, l)),
        ckc_spec::ta::upper(p) == ckc_spec::ta::upper(ckc_spec::ta::pruned(p, l)),
        forall|m: Set<ckc_spec::term::Term>| #[trigger]
            ckc_spec::ta::stable(p, m) == ckc_spec::ta::stable(ckc_spec::ta::pruned(p, l), m),
{
    crate::ta_proof::ta_t0(p, l);
}

// TA-T1 (D2's interface): F encloses the envelope, reads + produces are sound, the edges = those F
// induces ⇒ every signed dependency of P_L maps to an edge.
pub proof fn ta_t1<A>(
    p: ckc_spec::ta::GProgram,
    l: Set<ckc_spec::term::Term>,
    origin: Seq<int>,
    abs: spec_fn(ckc_spec::term::Term) -> A,
    f: ISet<A>,
    reads: spec_fn(int, bool, A) -> bool,
    produces: spec_fn(int, A) -> bool,
    g: ckc_spec::ta::Graph,
)
    requires
        ckc_spec::ta::wf(p),
        ckc_spec::ta::envelope(p, l),
        origin.len() == p.rules.len(),
        ckc_spec::ta::encloses(l, abs, f),
        ckc_spec::ta::reads_sound(p, l, origin, abs, reads),
        ckc_spec::ta::produces_sound(p, l, origin, abs, produces),
        ckc_spec::ta::induced(g, f, reads, produces),
        forall|i: int|
            0 <= i < p.rules.len() && ckc_spec::ta::live(#[trigger] p.rules[i], l)
                ==> g.nodes.contains(origin[i]),
    ensures
        ckc_spec::ta::clause_coverage(
            ckc_spec::ta::pruned(p, l),
            g,
            ckc_spec::ta::pruned_origin(p, l, origin),
        ),
{
    crate::ta_proof::ta_t1(p, l, origin, abs, f, reads, produces, g);
}

// TA-T1, growth: under a closed source hint every concrete growth dependency = a growth edge.
pub proof fn ta_t1_growth<T>(
    rules: Seq<ckc_spec::ta::Rule>,
    types: spec_fn(int, nat) -> Set<T>,
    binder: spec_fn(int, nat) -> (int, int),
    may: spec_fn(int, int, int) -> bool,
    ty: spec_fn(ckc_spec::ta::Value) -> T,
    ctor: spec_fn(int, Seq<T>) -> T,
    fits: spec_fn(int, nat, T) -> bool,
    i: int,
    val: Seq<ckc_spec::ta::Value>,
    depth: nat,
    k: int,
    sym: int,
    deps: Seq<nat>,
    e: int,
)
    requires
        ckc_spec::ta::compositional(ty, ctor),
        ckc_spec::ta::bound(rules, binder),
        ckc_spec::ta::may_sound(rules, may),
        ckc_spec::ta::fits_sound(rules, fits, ty),
        ckc_spec::ta::closed_hint(rules, types, binder, may, ty, ctor, fits),
        0 <= i < rules.len(),
        ckc_spec::ta::body_derived(rules, i, val, depth),
        0 <= k < rules[i].head.args.len(),
        rules[i].head.args[k] == ckc_spec::ta::FTerm::Construct(sym, deps),
        0 <= e < deps.len(),
    ensures
        ckc_spec::ta::growth_edge(
            rules,
            types,
            ctor,
            ty(ckc_spec::ta::value(rules[i].head.args[k], val)),
            ty(val[deps[e] as int]),
        ),
{
    crate::ta_proof::ta_t1_growth(
        rules,
        types,
        binder,
        may,
        ty,
        ctor,
        fits,
        i,
        val,
        depth,
        k,
        sym,
        deps,
        e,
    );
}

// TA-T2: a covered program whose clause graph carries a D5 rank ⇒ locally stratified ⇒ its unique
// stable model = its two-valued well-founded model.
pub proof fn ta_t2(
    q: ckc_spec::ta::GProgram,
    g: ckc_spec::ta::Graph,
    origin: Seq<int>,
    r: spec_fn(int) -> nat,
)
    requires
        ckc_spec::ta::wf(q),
        ckc_spec::ta::graph_wf(g),
        ckc_spec::ta::clause_coverage(q, g, origin),
        ckc_spec::ta::ranked(g, r),
    ensures
        ckc_spec::ta::lower(q) == ckc_spec::ta::upper(q),
        ckc_spec::ta::stable(q, ckc_spec::ta::lower(q)),
        forall|m: Set<ckc_spec::term::Term>| #[trigger]
            ckc_spec::ta::stable(q, m) ==> m == ckc_spec::ta::lower(q),
{
    crate::ta_proof::ta_t2(q, g, origin, r);
}

// TA-T3: no growth cycle ⇒ finite substitution-closed grounding.
pub proof fn ta_t3(
    s: ckc_spec::ta::Signature,
    clauses: Seq<ckc_spec::ta::GClause>,
    eval: spec_fn(int, Seq<ckc_spec::ta::Value>) -> ckc_spec::ta::Value,
)
    requires
        ckc_spec::ta::signature_wf(s),
        forall|i: int| 0 <= i < clauses.len() ==> ckc_spec::ta::clause_wf(s, #[trigger] clauses[i]),
    ensures
        ckc_spec::ta::all_legal_instances(s, clauses, eval).finite(),
        ckc_spec::ta::all_legal_instances(s, clauses, eval) == ckc_spec::ta::ground_instances(
            s,
            clauses,
            eval,
        ).to_iset(),
        forall|i: int, v: Seq<ckc_spec::ta::Value>, j: int|
            0 <= i < clauses.len() && ckc_spec::ta::valuation_ok(s, clauses[i], eval, v) && 0 <= j
                < clauses[i].terms.len() ==> ckc_spec::ta::global_values(s, eval).contains(
                #[trigger] ckc_spec::ta::instantiate(clauses[i], v, eval)[j],
            ),
{
    crate::ta_proof::ta_t3(s, clauses, eval);
}

// TA-T4: a forward-closed clause selection whose atom slice holds the operators + every goal's
// reads ⇒ both programs two-valued, equal operator enumerations + goal answers.
pub proof fn ta_t4(
    p: ckc_spec::ta::GProgram,
    l: Set<ckc_spec::term::Term>,
    g: ckc_spec::ta::Graph,
    origin: Seq<int>,
    r: spec_fn(int) -> nat,
    chosen: Set<int>,
    operators: Set<ckc_spec::term::Term>,
    valuations: Set<int>,
    goals: spec_fn(int) -> ckc_spec::ta::Instance,
)
    requires
        ckc_spec::ta::wf(p),
        ckc_spec::ta::envelope(p, l),
        origin.len() == p.rules.len(),
        ckc_spec::ta::graph_wf(g),
        ckc_spec::ta::clause_coverage(
            ckc_spec::ta::pruned(p, l),
            g,
            ckc_spec::ta::pruned_origin(p, l, origin),
        ),
        ckc_spec::ta::ranked(g, r),
        ckc_spec::ta::forward_closed(g, chosen),
        operators.subset_of(
            ckc_spec::ta::atom_slice(
                ckc_spec::ta::pruned(p, l),
                ckc_spec::ta::pruned_origin(p, l, origin),
                chosen,
            ),
        ),
        forall|id: int| #[trigger]
            valuations.contains(id) ==> ckc_spec::ta::reads_inside(
                goals(id),
                ckc_spec::ta::atom_slice(
                    ckc_spec::ta::pruned(p, l),
                    ckc_spec::ta::pruned_origin(p, l, origin),
                    chosen,
                ),
            ),
    ensures
        ckc_spec::ta::lower(p) == ckc_spec::ta::upper(p),
        ckc_spec::ta::lower(ckc_spec::ta::select(p, origin, chosen)) == ckc_spec::ta::upper(
            ckc_spec::ta::select(p, origin, chosen),
        ),
        ckc_spec::ta::enumerate(ckc_spec::ta::lower(p), operators) == ckc_spec::ta::enumerate(
            ckc_spec::ta::lower(ckc_spec::ta::select(p, origin, chosen)),
            operators,
        ),
        ckc_spec::ta::goal_answers(ckc_spec::ta::lower(p), valuations, goals)
            == ckc_spec::ta::goal_answers(
            ckc_spec::ta::lower(ckc_spec::ta::select(p, origin, chosen)),
            valuations,
            goals,
        ),
{
    crate::ta_proof::ta_t4(p, l, g, origin, r, chosen, operators, valuations, goals);
}

// Fixpoint soundness (D2): F closed under the abstract transfer ⇒ F encloses the least envelope.
pub proof fn ta_fix<A>(
    p: ckc_spec::ta::GProgram,
    abs: spec_fn(ckc_spec::term::Term) -> A,
    f: ISet<A>,
)
    requires
        ckc_spec::ta::wf(p),
        ckc_spec::ta::abs_closed(p, abs, f),
    ensures
        ckc_spec::ta::envelope(p, ckc_spec::ta::least_envelope(p)),
        ckc_spec::ta::encloses(ckc_spec::ta::least_envelope(p), abs, f),
{
    crate::ta_proof::ta_fix(p, abs, f);
}

// The patient extension: knowledge instances closed under F + patient facts abstracting into F
// (patient-top) + the edges F induces ⇒ those edges cover every such extension's P_L.
pub proof fn ta_patient<A>(
    k: ckc_spec::ta::GProgram,
    e: Seq<ckc_spec::term::Term>,
    origin: Seq<int>,
    abs: spec_fn(ckc_spec::term::Term) -> A,
    f: ISet<A>,
    reads: spec_fn(int, bool, A) -> bool,
    produces: spec_fn(int, A) -> bool,
    g: ckc_spec::ta::Graph,
)
    requires
        ckc_spec::ta::wf(k),
        ckc_spec::ta::abs_closed(k, abs, f),
        forall|j: int| 0 <= j < e.len() ==> f.contains(abs(#[trigger] e[j])),
        origin.len() == k.rules.len() + e.len(),
        ckc_spec::ta::reads_sound(
            ckc_spec::ta::extend(k, e),
            ckc_spec::ta::least_envelope(ckc_spec::ta::extend(k, e)),
            origin,
            abs,
            reads,
        ),
        ckc_spec::ta::produces_sound(
            ckc_spec::ta::extend(k, e),
            ckc_spec::ta::least_envelope(ckc_spec::ta::extend(k, e)),
            origin,
            abs,
            produces,
        ),
        ckc_spec::ta::induced(g, f, reads, produces),
        forall|i: int| 0 <= i < origin.len() ==> g.nodes.contains(#[trigger] origin[i]),
    ensures
        ckc_spec::ta::wf(ckc_spec::ta::extend(k, e)),
        ckc_spec::ta::encloses(ckc_spec::ta::least_envelope(ckc_spec::ta::extend(k, e)), abs, f),
        ckc_spec::ta::clause_coverage(
            ckc_spec::ta::pruned(
                ckc_spec::ta::extend(k, e),
                ckc_spec::ta::least_envelope(ckc_spec::ta::extend(k, e)),
            ),
            g,
            ckc_spec::ta::pruned_origin(
                ckc_spec::ta::extend(k, e),
                ckc_spec::ta::least_envelope(ckc_spec::ta::extend(k, e)),
                origin,
            ),
        ),
{
    crate::ta_proof::ta_patient(k, e, origin, abs, f, reads, produces, g);
}

// Valuations over the typed may-ground universe: each type's values lie in the global universe,
// its depth from the type-flow graph alone (no finiteness premise).
pub proof fn ta_valuations(
    s: ckc_spec::ta::Signature,
    eval: spec_fn(int, Seq<ckc_spec::ta::Value>) -> ckc_spec::ta::Value,
    ty: int,
)
    ensures
        ckc_spec::ta::type_values(s, eval, ty).subset_of(ckc_spec::ta::global_values(s, eval)),
{
    crate::ta_proof::ta_valuations(s, eval, ty);
}

// TA-MCBRIDGE: a grounding of p complete for its envelope ⇒ MC's alternating fixpoint over p = the
// ground program's.
pub proof fn ta_mcbridge(
    p: ckc_spec::model::Program,
    g: ckc_spec::ta::GProgram,
    origin: Seq<int>,
    vals: Seq<Map<nat, ckc_spec::term::Term>>,
)
    requires
        ckc_spec::ta::wf(g),
        ckc_spec::ta::grounds(p, g, origin, vals),
    ensures
        ckc_spec::model::lower(p) == ckc_spec::ta::lower(g).to_iset(),
        ckc_spec::model::upper(p) == ckc_spec::ta::upper(g).to_iset(),
{
    crate::ta_bridge::ta_mcbridge(p, g, origin, vals);
}

// TA-QBRIDGE: a question's complete indexed grounding over m ⇒ MC's answer terms = the projections
// of the goal answers.
pub proof fn ta_qbridge(
    q: ckc_spec::model::Question,
    m: Set<ckc_spec::term::Term>,
    domain: Set<int>,
    vals: spec_fn(int) -> Map<nat, ckc_spec::term::Term>,
    goals: spec_fn(int) -> ckc_spec::ta::Instance,
)
    requires
        ckc_spec::ta::grounds_question(q, m, domain, vals, goals),
    ensures
        ckc_spec::model::answer_terms(m.to_iset(), q) == ISet::new(
            |t: ckc_spec::term::Term|
                exists|id: int| #[trigger]
                    ckc_spec::ta::goal_answers(m, domain, goals).contains(id) && t
                        == ckc_spec::model::apply(
                        ckc_spec::model::question_clause(q).head,
                        vals(id),
                    ),
        ),
{
    crate::ta_bridge::ta_qbridge(q, m, domain, vals, goals);
}

// TA-SELIDS: MC's selection grounds as the ground selection, original ids, provenance + root
// identity kept.
pub proof fn ta_selids(
    p: ckc_spec::model::Program,
    g: ckc_spec::ta::GProgram,
    origin: Seq<int>,
    vals: Seq<Map<nat, ckc_spec::term::Term>>,
    chosen: Set<int>,
)
    requires
        ckc_spec::ta::wf(g),
        ckc_spec::ta::grounds(p, g, origin, vals),
    ensures
        ckc_spec::ta::grounds(
            ckc_spec::model::select(p, ckc_spec::ta::chosen_ids(chosen)),
            ckc_spec::ta::select(g, origin, chosen),
            origin.filter_index(|i: int| chosen.contains(origin[i])),
            vals.filter_index(|i: int| chosen.contains(origin[i])),
        ),
        ckc_spec::model::select(p, ckc_spec::ta::chosen_ids(chosen)).clauses == p.clauses,
        ckc_spec::model::select(p, ckc_spec::ta::chosen_ids(chosen)).doc == p.doc,
        ckc_spec::model::select(p, ckc_spec::ta::chosen_ids(chosen)).docids == p.docids,
        ckc_spec::model::select(p, ckc_spec::ta::chosen_ids(chosen)).patient == p.patient,
        ckc_spec::model::select(p, ckc_spec::ta::chosen_ids(chosen)).identity == p.identity,
{
    crate::ta_bridge::ta_selids(p, g, origin, vals, chosen);
}

// Contract mp (staged core) D2 + D3: the kernel rows of `ckc v1 model` + `ckc v1 model-check` over
// mc D1's decoded composition (the CLI's: every manifest document knowledge, no direct facts: R1;
// the whole program without a question). Every output = D2's rendering of an outcome; verified ⇒
// mc's acceptance + the printed bytes. Which refusal + item = mc D9 + mp D2, graded by tests (mc
// R3). Undecodable inputs keep their `EMcInput` (the load stage, the question's custody, the D11
// amendment's `envelope` stage).
pub fn mp_model_check(
    docs: &Vec<Vec<u8>>,
    facts: &Vec<Vec<u8>>,
    patient: usize,
    identity: &[u8],
    model: &Vec<Vec<u8>>,
    cert: &ckc_spec::model::EMcCertificate,
) -> (r: Result<ckc_spec::replay::EOut, ckc_spec::model::EMcInput>)
    ensures
        r matches Result::Ok(o) ==> ckc_spec::mp::d2_row(o@) && (o.rc == 0
            ==> ckc_spec::mp::model_check_verified(
            ckc_spec::model::bytes_seq(docs@),
            ckc_spec::model::bytes_seq(facts@),
            patient as nat,
            identity@,
            ckc_spec::model::bytes_seq(model@),
            cert@,
            o@,
        )),
{
    crate::mp_kernel::model_check_impl(docs, facts, patient, identity, model, cert)
}

pub fn mp_model(
    docs: &Vec<Vec<u8>>,
    facts: &Vec<Vec<u8>>,
    patient: usize,
    identity: &[u8],
    model: &Vec<Vec<u8>>,
    cert: &ckc_spec::model::EMcCertificate,
) -> (r: Result<ckc_spec::replay::EOut, ckc_spec::model::EMcInput>)
    ensures
        r matches Result::Ok(o) ==> ckc_spec::mp::d2_row(o@) && (o.rc == 0
            ==> ckc_spec::mp::model_verified(
            ckc_spec::model::bytes_seq(docs@),
            ckc_spec::model::bytes_seq(facts@),
            patient as nat,
            identity@,
            ckc_spec::model::bytes_seq(model@),
            cert@,
            o@,
        )),
{
    crate::mp_kernel::model_impl(docs, facts, patient, identity, model, cert)
}

// A question over its slice (custody first: its rejects = its own Out, as `EMcInput::Query`);
// qsha = sha256 of the raw question bytes, hashed by the shell (as `v1_answer`).
pub fn mp_answer(
    docs: &Vec<Vec<u8>>,
    facts: &Vec<Vec<u8>>,
    patient: usize,
    identity: &[u8],
    slice: &Vec<usize>,
    model: &Vec<Vec<u8>>,
    cert: &ckc_spec::model::EMcCertificate,
    query: &ckc_spec::replay::ESrc,
    qsha: &[u8],
) -> (r: Result<ckc_spec::replay::EOut, ckc_spec::model::EMcInput>)
    ensures
        r matches Result::Ok(o) ==> ckc_spec::mp::d2_row(o@) && (o.rc == 0
            ==> ckc_spec::mp::answers_verified(
            ckc_spec::model::bytes_seq(docs@),
            ckc_spec::model::bytes_seq(facts@),
            patient as nat,
            identity@,
            ckc_spec::model::slice_set(slice@),
            ckc_spec::model::bytes_seq(model@),
            cert@,
            query@,
            qsha@,
            o@,
        )),
{
    crate::mp_kernel::answer_impl(docs, facts, patient, identity, slice, model, cert, query, qsha)
}

// The rows the shell observes (its deadline; the producer's process), rendered by the kernel.
pub fn mp_indeterminate(k: &ckc_spec::mp::EResource) -> (o: ckc_spec::replay::EOut)
    ensures
        o@ == ckc_spec::mp::mp_out(ckc_spec::mp::MpOutcome::Indeterminate(k@)),
{
    crate::mp_kernel::indeterminate_impl(k)
}

pub fn mp_producer(k: &ckc_spec::mp::EProducerKind) -> (o: ckc_spec::replay::EOut)
    ensures
        o@ == ckc_spec::mp::mp_out(ckc_spec::mp::MpOutcome::Producer(k@)),
{
    crate::mp_kernel::producer_impl(k)
}

// Contract mp R8: the stages before the producer. `mp_load` = D1's load stage, exactly
// `mp::load_out` (a composition binding: `cells_ok`, as the six); `mp_admit` = custody (a
// question's: its own Out, as `EMcInput::Query`) → admission → the question stage over the
// documents the shell read once for every binding, a refusal = D2's bytes. The verdict bindings
// re-run every stage: this seam decides only what refuses before the producer.
pub fn mp_load(
    mpath: &[u8],
    m: &ckc_spec::replay::ESrc,
    pls: &Vec<ckc_spec::replay::ESrc>,
    pys: &Vec<ckc_spec::replay::ESrc>,
) -> (r: Option<ckc_spec::replay::EOut>)
    requires
        ckc_spec::replay::cells_ok(m@, ckc_spec::replay::srcs(pls@), ckc_spec::replay::srcs(pys@)),
    ensures
        r matches Option::Some(o) ==> ckc_spec::mp::load_out(
            mpath@,
            m@,
            ckc_spec::replay::srcs(pls@),
            ckc_spec::replay::srcs(pys@),
        ) == Option::Some(o@),
        r is None ==> ckc_spec::mp::load_out(
            mpath@,
            m@,
            ckc_spec::replay::srcs(pls@),
            ckc_spec::replay::srcs(pys@),
        ) is None,
{
    crate::mp_kernel::load_impl(mpath, m, pls, pys)
}

pub fn mp_admit(
    docs: &Vec<Vec<u8>>,
    facts: &Vec<Vec<u8>>,
    patient: usize,
    identity: &[u8],
    query: &Option<ckc_spec::replay::ESrc>,
) -> (r: Result<Option<ckc_spec::replay::EOut>, ckc_spec::model::EMcInput>)
    ensures
        r matches Result::Ok(Option::Some(o)) ==> ckc_spec::mp::d2_row(o@) && o.rc != 0,
{
    crate::mp_kernel::admit_impl(docs, facts, patient, identity, query)
}

} // verus!
