use crate::contract::EEnvelopeFail;
use crate::k2_term::{ENode, ETermArena};
use crate::mc_admit::{EAdmit, EAdmitKind};
use crate::mc_check::{EMcDecoded, EMcFail};
use crate::mc_envelope::EClauseMaps;
use crate::mc_index::ERootTable;
use crate::mc_load::EMcProgram;
use ckc_spec::model::{EMcCertificate, EMcInput, EMcOutcome, Program};
use ckc_spec::replay::ESrc;
use ckc_spec::term::Term;
use ckc_spec::v1text::{DocClause, DocFile};
use vstd::prelude::*;

verus! {

// S6 warm seam (contract mc D8 amendment, A′; spike, never merged): the knowledge documents
// loaded + admitted once; a call appends its patient suffix (documents, then direct facts), decodes
// its model + certificate, admits the suffix against the base's namespace table, checks, renders
// its outcome to owned bytes, then truncates every grown vector back. Owned + taken by value:
// Verus refuses a mutable-reference field call on a type-invariant struct (probe hinva) and
// accepts destructure + rebuild (hinvb). maps = the knowledge clauses' coordinates (mc D5;
// untrusted data, outside the invariant); src = the knowledge documents' bytes (ghost custody).
pub struct EMcBase {
    arena: ETermArena,
    prog: EMcProgram,
    ns: Vec<usize>,
    nt: ERootTable,
    verdict: EAdmit,
    maps: EClauseMaps,
    src: Ghost<Seq<Seq<u8>>>,
}

// A call's question: the certificate check over a slice (None = every clause) | a question's
// answers over its slice.
pub enum EAsk {
    Check(Option<Vec<usize>>),
    Answer(Vec<usize>, ESrc),
}

// A call's model + certificate: decoded texts (the library form) | the producer's two files (the
// CLI form: the envelope read inside the epoch, over the call's own composition).
pub enum EEnv {
    Texts(Vec<Vec<u8>>, EMcCertificate),
    Files(Vec<u8>, Vec<u8>),
}

// The texts + certificate a claim may cite for env: Texts = its own; Files = any texts whose
// canonical file is the model file (T2b) + any certificate (an accepted one witnesses the WFM,
// whatever its source: mp_model_check_raw's claim).
pub open spec fn env_claim(env: EEnv, texts: Seq<Seq<u8>>, ct: ckc_spec::model::CertText) -> bool {
    match env {
        EEnv::Texts(l, c) => texts == ckc_spec::model::bytes_seq(l@) && ct == c@,
        EEnv::Files(m, _) => m@ == ckc_spec::model::model_file(texts),
    }
}

pub open spec fn check_claim(
    docs: Seq<Seq<u8>>,
    facts: Seq<Seq<u8>>,
    patient: nat,
    identity: Seq<u8>,
    slice: Option<Vec<usize>>,
    env: EEnv,
) -> bool {
    exists|texts: Seq<Seq<u8>>, ct: ckc_spec::model::CertText|
        #![trigger env_claim(env, texts, ct)]
        env_claim(env, texts, ct) && ckc_spec::model::check_verified(
            docs,
            facts,
            patient,
            identity,
            ckc_spec::model::slice_view(slice),
            texts,
            ct,
        )
}

pub open spec fn answer_claim(
    docs: Seq<Seq<u8>>,
    facts: Seq<Seq<u8>>,
    patient: nat,
    identity: Seq<u8>,
    slice: Seq<usize>,
    env: EEnv,
    query: ESrc,
    b: Seq<u8>,
) -> bool {
    exists|texts: Seq<Seq<u8>>, ct: ckc_spec::model::CertText|
        #![trigger env_claim(env, texts, ct)]
        env_claim(env, texts, ct) && ckc_spec::model::answer_verified(
            docs,
            facts,
            patient,
            identity,
            ckc_spec::model::slice_set(slice),
            texts,
            ct,
            query@,
            b,
        )
}

// The cold bindings' own claims (mc_check_model | mc_answer) over the call's whole composition.
pub open spec fn call_ok(
    ask: EAsk,
    docs: Seq<Seq<u8>>,
    facts: Seq<Seq<u8>>,
    patient: nat,
    identity: Seq<u8>,
    env: EEnv,
    out: Result<EMcOutcome, EEnvelopeFail>,
) -> bool {
    match ask {
        EAsk::Check(slice) => out matches Ok(EMcOutcome::Verified) ==> check_claim(
            docs,
            facts,
            patient,
            identity,
            slice,
            env,
        ),
        EAsk::Answer(slice, query) => out matches Ok(EMcOutcome::VerifiedResult(b))
            ==> answer_claim(docs, facts, patient, identity, slice@, env, query, b@),
    }
}

// The knowledge base alone: every document = knowledge (patient boundary = its document count).
pub open spec fn base_program(ds: Seq<DocFile>) -> Program {
    ckc_spec::model::program_of(ds, Seq::empty(), ds.len() as nat, Seq::empty())
}

// Admission's knowledge half (contract mc D3): G1 shapes + left-to-right safety.
pub open spec fn knowledge_clause_ok(c: DocClause) -> bool {
    ckc_spec::model::g1_clause(c) && ckc_spec::model::safe_clause(c)
}

pub open spec fn knowledge_ok(ds: Seq<DocFile>) -> bool {
    forall|ci: int|
        0 <= ci < base_program(ds).clauses.len() ==> #[trigger] knowledge_clause_ok(
            base_program(ds).clauses[ci],
        )
}

// The base's components: the knowledge program over its arena (no direct facts), every clause's
// document index below the document count, the KB namespaces + their table (G3), the verdict.
pub open spec fn base_ok(
    arena: &ETermArena,
    prog: &EMcProgram,
    ns: Seq<usize>,
    nt: &ERootTable,
    verdict: EAdmit,
) -> bool {
    &&& crate::k2_term::arena_ok(arena)
    &&& crate::mc_load::mc_program_ok(arena.nodes@, prog)
    &&& prog.fs@ == Seq::<Term>::empty()
    &&& prog.docids@.len() == prog.ds@.len()
    &&& forall|j: int| 0 <= j < prog.doc@.len() ==> #[trigger] prog.doc@[j] < prog.ds@.len()
    &&& crate::k2_engine::roots_valid(arena.nodes@, ns)
    &&& crate::mc_index::rtab_ok(crate::k2_engine::root_terms(arena.nodes@, ns), nt)
    &&& crate::mc_patient::held(arena.nodes@, ns) == ckc_spec::model::kb_namespaces(
        base_program(prog.ds@),
    )
    &&& (verdict is Admitted ==> knowledge_ok(prog.ds@))
}

impl EMcBase {
    #[verifier::type_invariant]
    spec fn inv(self) -> bool {
        &&& base_ok(&self.arena, &self.prog, self.ns@, &self.nt, self.verdict)
        &&& ckc_spec::model::docs_decode(self.src@, self.prog.ds@)
    }

    // The knowledge documents, in load order.
    pub closed spec fn kb(self) -> Seq<DocFile> {
        self.prog.ds@
    }

    // Their bytes (the base_load argument).
    pub closed spec fn src(self) -> Seq<Seq<u8>> {
        self.src@
    }

    // One call (S6 step 4): run_check | run_answer over the grown arena + program, the outcome
    // rendered to owned bytes inside them; then the one A′ rewind — every vector the call grew
    // truncated to its base length (the clause maps included), the ghost documents + facts
    // restored; ns, nt, the verdict + src never move. Document(i) indexes the call's patient
    // documents.
    pub fn epoch(
        self,
        pdocs: &Vec<Vec<u8>>,
        facts: &Vec<Vec<u8>>,
        identity: &[u8],
        env: EEnv,
        ask: &EAsk,
    ) -> (r: (EMcBase, Result<EMcOutcome, EEnvelopeFail>))
        ensures
            r.0.kb() == self.kb(),
            r.0.src() == self.src(),
            r.1 matches Err(EEnvelopeFail::Input(EMcInput::Document(i))) ==> i < pdocs@.len(),
            call_ok(
                *ask,
                self.src() + ckc_spec::model::bytes_seq(pdocs@),
                ckc_spec::model::bytes_seq(facts@),
                self.kb().len() as nat,
                identity@,
                env,
                r.1,
            ),
    {
        proof {
            use_type_invariant(&self);
        }
        let EMcBase { mut arena, prog, ns, nt, verdict, mut maps, src } = self;
        let ghost a0 = arena;
        let ghost b0 = prog;
        let n0 = arena.nodes.len();
        let c0 = prog.clauses.len();
        let dl0 = prog.doc.len();
        let o0 = prog.ordinal.len();
        let i0 = prog.docids.len();
        let mo = maps.offs.len();
        let mc = maps.counts.len();
        let mn = maps.nonlocal.len();
        let (mut prog, out) = match ask {
            EAsk::Check(slice) => run_check(
                &mut arena,
                prog,
                &ns,
                &nt,
                &verdict,
                &mut maps,
                pdocs,
                facts,
                identity,
                env,
                slice,
                Ghost(src@),
            ),
            EAsk::Answer(slice, query) => run_answer(
                &mut arena,
                prog,
                &ns,
                &nt,
                &verdict,
                &mut maps,
                pdocs,
                facts,
                identity,
                env,
                slice,
                query,
                Ghost(src@),
            ),
        };
        arena.nodes.truncate(n0);
        prog.clauses.truncate(c0);
        prog.doc.truncate(dl0);
        prog.ordinal.truncate(o0);
        prog.docids.truncate(i0);
        prog.ds = Ghost(b0.ds@);
        prog.fs = Ghost(b0.fs@);
        maps.offs.truncate(mo);
        maps.counts.truncate(mc);
        maps.nonlocal.truncate(mn);
        proof {
            assert(arena.nodes@ =~= a0.nodes@);
            assert(prog.clauses@ =~= b0.clauses@);
            assert(prog.doc@ =~= b0.doc@);
            assert(prog.ordinal@ =~= b0.ordinal@);
            assert(prog.docids@ =~= b0.docids@);
        }
        (EMcBase { arena, prog, ns, nt, verdict, maps, src }, out)
    }
}

fn admit_copy(a: &EAdmit) -> (r: EAdmit)
    ensures
        r == *a,
{
    match a {
        EAdmit::Admitted => EAdmit::Admitted,
        EAdmit::TermSize => EAdmit::TermSize,
        EAdmit::Refused(d, o, k) => EAdmit::Refused(
            *d,
            *o,
            match k {
                EAdmitKind::Shape => EAdmitKind::Shape,
                EAdmitKind::Safety => EAdmitKind::Safety,
                EAdmitKind::Patient => EAdmitKind::Patient,
            },
        ),
    }
}

// An admission refusal as mc's failing-stage record.
fn fail_of(a: EAdmit) -> (f: EMcFail)
    requires
        !(a is Admitted),
    ensures
        f is Admission || f is TermSize,
{
    match a {
        EAdmit::Refused(doc, ordinal, kind) => EMcFail::Admission { doc, ordinal, kind },
        _ => EMcFail::TermSize,
    }
}

// Knowledge admission (S6 step 2): per clause G1, then safety; the first failing clause's
// (document, ordinal, kind).
fn admit_knowledge(arena: &ETermArena, prog: &EMcProgram) -> (out: EAdmit)
    requires
        crate::k2_term::arena_ok(arena),
        crate::mc_load::mc_program_ok(arena.nodes@, prog),
        prog.fs@ == Seq::<Term>::empty(),
    ensures
        out is Admitted ==> knowledge_ok(prog.ds@),
{
    let ghost p = base_program(prog.ds@);
    let mut ci = 0usize;
    while ci < prog.clauses.len()
        invariant
            crate::k2_term::arena_ok(arena),
            crate::mc_load::mc_program_ok(arena.nodes@, prog),
            prog.fs@ == Seq::<Term>::empty(),
            p == base_program(prog.ds@),
            p.clauses == crate::k2_engine::db_view(arena.nodes@, prog.clauses@),
            ci <= prog.clauses@.len(),
            forall|q: int| 0 <= q < ci ==> #[trigger] knowledge_clause_ok(p.clauses[q]),
        decreases prog.clauses.len() - ci,
    {
        let clause = &prog.clauses[ci];
        proof {
            assert(crate::k2_engine::clause_valid(arena.nodes@, &prog.clauses@[ci as int]));
            assert(p.clauses[ci as int] == crate::k2_engine::clause_view(
                arena.nodes@,
                &prog.clauses@[ci as int],
            ));
        }
        if !crate::mc_admit::g1_clause_exec(arena, clause) {
            return EAdmit::Refused(prog.doc[ci], prog.ordinal[ci], EAdmitKind::Shape);
        }
        match crate::mc_safe::safe_clause_exec(arena, clause) {
            None => return EAdmit::TermSize,
            Some(false) => return EAdmit::Refused(
                prog.doc[ci],
                prog.ordinal[ci],
                EAdmitKind::Safety,
            ),
            Some(true) => {},
        }
        ci += 1;
    }
    EAdmit::Admitted
}

// The base (S6 step 2): the knowledge documents decoded in order (Document(i) = the first that
// fails), the KB namespaces + their table (G3), knowledge admission (its first failing clause =
// the base's verdict, which each call reports after its own decoding: D9 order).
pub fn base_load(docs: &Vec<Vec<u8>>) -> (r: Result<EMcBase, EMcInput>)
    ensures
        r matches Ok(b) ==> {
            &&& b.src() == ckc_spec::model::bytes_seq(docs@)
            &&& ckc_spec::model::docs_decode(b.src(), b.kb())
        },
        r matches Err(e) ==> (e matches EMcInput::Document(i) && i < docs@.len()),
{
    let mut arena = ETermArena { nodes: Vec::new() };
    let mut prog = crate::mc_load::new_program();
    proof {
        crate::mc_load::empty_program_ok(arena.nodes@, &prog);
    }
    if let Err(e) = crate::mc_load::push_docs(&mut arena, &mut prog, docs) {
        return Err(e);
    }
    let pb = prog.docids.len();
    let ns = crate::mc_patient::kb_names(&arena, &prog, pb);
    let ghost nts = crate::k2_engine::root_terms(arena.nodes@, ns@);
    proof {
        assert(crate::mc_index::roots_hold(arena.nodes@, ns@, nts));
    }
    let nt = crate::mc_index::build_rtab(&arena, &ns, Ghost(nts));
    let verdict = admit_knowledge(&arena, &prog);
    let maps = crate::mc_envelope::clause_maps(&arena, &prog);
    proof {
        assert(ckc_spec::model::program_of(prog.ds@, prog.fs@, pb as nat, Seq::empty())
            == base_program(prog.ds@));
        assert forall|k: int| 0 <= k < docs@.len() implies ckc_spec::model::decode_doc(
            #[trigger] ckc_spec::model::bytes_seq(docs@)[k],
        ) == Some(prog.ds@[k]) by {
            assert(ckc_spec::model::bytes_seq(docs@)[k] == docs@[k]@);
        }
    }
    Ok(
        EMcBase {
            arena,
            prog,
            ns,
            nt,
            verdict,
            maps,
            src: Ghost(ckc_spec::model::bytes_seq(docs@)),
        },
    )
}

// The KB namespace roots keep their terms in a grown arena.
proof fn held_prefix(n0: Seq<ENode>, n1: Seq<ENode>, ns: Seq<usize>)
    requires
        n0.is_prefix_of(n1),
        crate::k2_engine::roots_valid(n0, ns),
    ensures
        crate::k2_engine::roots_valid(n1, ns),
        crate::k2_engine::root_terms(n1, ns) == crate::k2_engine::root_terms(n0, ns),
        crate::mc_patient::held(n1, ns) == crate::mc_patient::held(n0, ns),
{
    crate::k2_engine::roots_models_prefix(n0, n1, ns);
    assert(crate::mc_patient::held(n1, ns) =~= crate::mc_patient::held(n0, ns)) by {
        assert forall|t: Term| #[trigger]
            crate::mc_patient::held(n1, ns).contains(t) == crate::mc_patient::held(n0, ns).contains(
                t,
            ) by {
            if crate::mc_patient::held(n1, ns).contains(t) {
                let i = choose|i: int| 0 <= i < ns.len() && #[trigger] n1[ns[i] as int].term@ == t;
                assert(n0[ns[i] as int].term@ == t);
            }
            if crate::mc_patient::held(n0, ns).contains(t) {
                let i = choose|i: int| 0 <= i < ns.len() && #[trigger] n0[ns[i] as int].term@ == t;
                assert(n1[ns[i] as int].term@ == t);
            }
        }
    }
}

// base_ok survives arena growth (a question's roots built before the call's decoding).
proof fn base_ok_grow(
    a0: &ETermArena,
    a1: &ETermArena,
    prog: &EMcProgram,
    ns: Seq<usize>,
    nt: &ERootTable,
    verdict: EAdmit,
)
    requires
        base_ok(a0, prog, ns, nt, verdict),
        crate::k2_term::arena_ok(a1),
        a0.nodes@.is_prefix_of(a1.nodes@),
    ensures
        base_ok(a1, prog, ns, nt, verdict),
{
    crate::mc_load::mc_program_ok_prefix(a0.nodes@, a1.nodes@, prog);
    held_prefix(a0.nodes@, a1.nodes@, ns);
}

proof fn docs_decode_concat(a: Seq<Seq<u8>>, x: Seq<DocFile>, b: Seq<Seq<u8>>, y: Seq<DocFile>)
    requires
        ckc_spec::model::docs_decode(a, x),
        ckc_spec::model::docs_decode(b, y),
    ensures
        ckc_spec::model::docs_decode(a + b, x + y),
{
    assert forall|i: int| 0 <= i < (a + b).len() implies ckc_spec::model::decode_doc(
        #[trigger] (a + b)[i],
    ) == Some((x + y)[i]) by {
        if i < a.len() {
            assert((a + b)[i] == a[i]);
            assert((x + y)[i] == x[i]);
        } else {
            assert((a + b)[i] == b[i - a.len()]);
            assert((x + y)[i] == y[i - x.len()]);
        }
    }
}

// The call suffix keeps the base's clauses, their document indices + the KB namespaces (patient
// boundary = the base's document count): every suffix clause is a patient clause.
proof fn suffix_frame(
    n0: Seq<ENode>,
    n1: Seq<ENode>,
    b: &EMcProgram,
    f: &EMcProgram,
    ns: Seq<usize>,
    identity: Seq<u8>,
    p: Program,
    q: Program,
)
    requires
        n0.is_prefix_of(n1),
        crate::mc_load::mc_program_ok(n0, b),
        crate::mc_load::mc_program_ok(n1, f),
        crate::mc_load::grown(b, f),
        b.fs@ == Seq::<Term>::empty(),
        b.ds@.is_prefix_of(f.ds@),
        forall|j: int| 0 <= j < b.doc@.len() ==> #[trigger] b.doc@[j] < b.ds@.len(),
        forall|j: int| b.doc@.len() <= j < f.doc@.len() ==> #[trigger] f.doc@[j] >= b.ds@.len(),
        crate::k2_engine::roots_valid(n0, ns),
        crate::mc_patient::held(n0, ns) == ckc_spec::model::kb_namespaces(q),
        p == ckc_spec::model::program_of(f.ds@, f.fs@, b.ds@.len() as nat, identity),
        q == base_program(b.ds@),
    ensures
        crate::k2_engine::roots_valid(n1, ns),
        crate::k2_engine::root_terms(n1, ns) == crate::k2_engine::root_terms(n0, ns),
        crate::mc_patient::held(n1, ns) == ckc_spec::model::kb_namespaces(p),
        p.doc.len() == p.clauses.len(),
        p.clauses.len() == f.clauses@.len(),
        q.clauses.len() == b.clauses@.len(),
        p.patient == b.ds@.len(),
        forall|ci: int| 0 <= ci < b.clauses@.len() ==> #[trigger] p.clauses[ci] == q.clauses[ci],
        forall|ci: int| 0 <= ci < b.clauses@.len() ==> #[trigger] p.doc[ci] < p.patient,
{
    crate::k2_engine::db_models_prefix(n0, n1, b.clauses@);
    let p0 = ckc_spec::model::program_of(f.ds@, f.fs@, 0, Seq::empty());
    let q0 = ckc_spec::model::program_of(b.ds@, b.fs@, 0, Seq::empty());
    assert(p.clauses == p0.clauses && p.doc == p0.doc);
    assert(q.clauses == q0.clauses && q.doc == q0.doc);
    let m = b.clauses@.len();
    assert(b.clauses@ =~= f.clauses@.subrange(0, m as int));
    assert(b.doc@ =~= f.doc@.subrange(0, b.doc@.len() as int));
    assert forall|ci: int| 0 <= ci < m implies #[trigger] p.clauses[ci] == q.clauses[ci] by {
        assert(f.clauses@[ci] == b.clauses@[ci]);
        assert(p.clauses[ci] == crate::k2_engine::db_view(n1, f.clauses@)[ci]);
        assert(q.clauses[ci] == crate::k2_engine::db_view(n0, b.clauses@)[ci]);
        assert(crate::k2_engine::db_view(n1, b.clauses@)[ci] == crate::k2_engine::db_view(
            n0,
            b.clauses@,
        )[ci]);
    }
    assert forall|ci: int| 0 <= ci < m implies #[trigger] p.doc[ci] < p.patient by {
        assert(f.doc@[ci] == b.doc@[ci]);
        assert(p.doc[ci] == crate::mc_load::nats(f.doc@)[ci]);
    }
    held_prefix(n0, n1, ns);
    assert(ckc_spec::model::kb_namespaces(p) =~= ckc_spec::model::kb_namespaces(q)) by {
        assert forall|n: Term| #[trigger]
            ckc_spec::model::kb_namespaces(p).contains(n) == ckc_spec::model::kb_namespaces(
                q,
            ).contains(n) by {
            if ckc_spec::model::kb_namespaces(p).contains(n) {
                let ci = choose|ci: int| #[trigger]
                    ckc_spec::model::knowledge(p, ci) && crate::mc_patient::clause_names(
                        p.clauses[ci],
                        n,
                    );
                if ci >= m {
                    assert(p.doc[ci] == crate::mc_load::nats(f.doc@)[ci]);
                    assert(f.doc@[ci] >= b.ds@.len());
                    assert(false);
                }
                assert(p.clauses[ci] == q.clauses[ci]);
                assert(q.doc[ci] == crate::mc_load::nats(b.doc@)[ci]);
                assert(ckc_spec::model::knowledge(q, ci));
            }
            if ckc_spec::model::kb_namespaces(q).contains(n) {
                let ci = choose|ci: int| #[trigger]
                    ckc_spec::model::knowledge(q, ci) && crate::mc_patient::clause_names(
                        q.clauses[ci],
                        n,
                    );
                assert(p.clauses[ci] == q.clauses[ci]);
                assert(p.doc[ci] < p.patient);
                assert(ckc_spec::model::knowledge(p, ci));
            }
        }
    }
}

// Admission of the call suffix (clauses c0..): G1 + safety + G3 against the base's namespace
// table — every suffix clause is a patient clause (S6 step 3).
fn admit_suffix(
    arena: &ETermArena,
    prog: &EMcProgram,
    c0: usize,
    ns: &Vec<usize>,
    nt: &ERootTable,
    Ghost(pb): Ghost<nat>,
    Ghost(identity): Ghost<Seq<u8>>,
) -> (out: EAdmit)
    requires
        crate::k2_term::arena_ok(arena),
        crate::mc_load::mc_program_ok(arena.nodes@, prog),
        c0 <= prog.clauses@.len(),
        crate::k2_engine::roots_valid(arena.nodes@, ns@),
        crate::mc_index::rtab_ok(crate::k2_engine::root_terms(arena.nodes@, ns@), nt),
        crate::mc_patient::held(arena.nodes@, ns@) == ckc_spec::model::kb_namespaces(
            ckc_spec::model::program_of(prog.ds@, prog.fs@, pb, identity),
        ),
    ensures
        out is Admitted ==> forall|ci: int|
            c0 <= ci < prog.clauses@.len() ==> #[trigger] ckc_spec::model::admitted_clause(
                ckc_spec::model::program_of(prog.ds@, prog.fs@, pb, identity),
                ci,
            ),
{
    let ghost p = ckc_spec::model::program_of(prog.ds@, prog.fs@, pb, identity);
    let mut ci = c0;
    while ci < prog.clauses.len()
        invariant
            crate::k2_term::arena_ok(arena),
            crate::mc_load::mc_program_ok(arena.nodes@, prog),
            p == ckc_spec::model::program_of(prog.ds@, prog.fs@, pb, identity),
            p.clauses == crate::k2_engine::db_view(arena.nodes@, prog.clauses@),
            crate::mc_load::nats(prog.doc@) == p.doc,
            c0 <= ci <= prog.clauses@.len(),
            crate::k2_engine::roots_valid(arena.nodes@, ns@),
            crate::mc_index::rtab_ok(crate::k2_engine::root_terms(arena.nodes@, ns@), nt),
            crate::mc_patient::held(arena.nodes@, ns@) == ckc_spec::model::kb_namespaces(p),
            forall|q: int| c0 <= q < ci ==> #[trigger] ckc_spec::model::admitted_clause(p, q),
        decreases prog.clauses.len() - ci,
    {
        let clause = &prog.clauses[ci];
        let ghost c = p.clauses[ci as int];
        proof {
            assert(crate::k2_engine::clause_valid(arena.nodes@, &prog.clauses@[ci as int]));
            assert(c == crate::k2_engine::clause_view(arena.nodes@, &prog.clauses@[ci as int]));
        }
        if !crate::mc_admit::g1_clause_exec(arena, clause) {
            return EAdmit::Refused(prog.doc[ci], prog.ordinal[ci], EAdmitKind::Shape);
        }
        match crate::mc_safe::safe_clause_exec(arena, clause) {
            None => return EAdmit::TermSize,
            Some(false) => return EAdmit::Refused(
                prog.doc[ci],
                prog.ordinal[ci],
                EAdmitKind::Safety,
            ),
            Some(true) => {},
        }
        if clause.body.len() != 0 || !crate::k2_walk::ground_root(arena, clause.head)
            || !crate::mc_patient::clear_of(arena, clause.head, ns, nt) {
            return EAdmit::Refused(prog.doc[ci], prog.ordinal[ci], EAdmitKind::Patient);
        }
        proof {
            assert(ckc_spec::model::patient_ok(p, ci as int));
            assert(ckc_spec::model::admitted_clause(p, ci as int));
        }
        ci += 1;
    }
    EAdmit::Admitted
}

// The call's decoding (D9: patient documents, direct facts, model lines, claims), then admission
// (the base's own verdict first: its clauses precede the suffix's). Every path only grows arena +
// program, so the epoch's rewind restores the base.
fn decode_admit(
    arena: &mut ETermArena,
    prog: &mut EMcProgram,
    ns: &Vec<usize>,
    nt: &ERootTable,
    verdict: &EAdmit,
    maps: &mut EClauseMaps,
    pdocs: &Vec<Vec<u8>>,
    facts: &Vec<Vec<u8>>,
    env: EEnv,
    Ghost(identity): Ghost<Seq<u8>>,
) -> (out: Result<
    (
        Vec<Vec<u8>>,
        EMcCertificate,
        Result<
            (
                crate::mc_model::EMcModel,
                Vec<crate::mc_cert::EMcDClaim>,
                Ghost<ckc_spec::model::Certificate>,
            ),
            EMcFail,
        >,
    ),
    EEnvelopeFail,
>)
    requires
        base_ok(old(arena), old(prog), ns@, nt, *verdict),
    ensures
        crate::k2_term::arena_ok(final(arena)),
        old(arena).nodes@.is_prefix_of(final(arena).nodes@),
        crate::mc_load::grown(old(prog), final(prog)),
        out matches Err(EEnvelopeFail::Input(EMcInput::Document(i))) ==> i < pdocs@.len(),
        out matches Ok((model, cert, Err(f))) ==> (f is Admission || f is TermSize),
        out matches Ok((model, cert, Ok((m, ds, c)))) ==> {
            &&& env_claim(env, ckc_spec::model::bytes_seq(model@), cert@)
            &&& crate::mc_load::mc_program_ok(final(arena).nodes@, final(prog))
            &&& crate::mc_model::model_ok(final(arena).nodes@, &m)
            &&& crate::mc_cert::dcert_ok(final(arena).nodes@, ds@, c@)
            &&& old(prog).ds@.is_prefix_of(final(prog).ds@)
            &&& ckc_spec::model::docs_decode(
                ckc_spec::model::bytes_seq(pdocs@),
                final(prog).ds@.subrange(old(prog).ds@.len() as int, final(prog).ds@.len() as int),
            )
            &&& ckc_spec::model::terms_decode(ckc_spec::model::bytes_seq(facts@), final(prog).fs@)
            &&& ckc_spec::model::terms_decode(ckc_spec::model::bytes_seq(model@), m.ms@)
            &&& ckc_spec::model::cert_decodes(cert@, c@)
            &&& m.ms@.len() == model@.len()
            &&& ckc_spec::model::admitted(
                ckc_spec::model::program_of(
                    final(prog).ds@,
                    final(prog).fs@,
                    old(prog).ds@.len() as nat,
                    identity,
                ),
            )
        },
{
    let ghost b = *prog;
    let ghost n0 = arena.nodes@;
    let c0 = prog.clauses.len();
    if let Err(e) = crate::mc_load::push_docs(arena, prog, pdocs) {
        return Err(EEnvelopeFail::Input(e));
    }
    let ghost mid = *prog;
    let ghost n1 = arena.nodes@;
    let r2 = crate::mc_load::push_facts(arena, prog, facts);
    proof {
        crate::mc_load::grown_trans(&b, &mid, prog);
        crate::k2_load::prefix_chain(n0, n1, arena.nodes@);
    }
    if let Err(e) = r2 {
        return Err(EEnvelopeFail::Input(e));
    }
    let ghost n2 = arena.nodes@;
    let ghost env0 = env;
    let (model, cert) = match env {
        EEnv::Texts(l, c) => (l, c),
        EEnv::Files(mf, cf) => match crate::mc_envelope::read_env(arena, prog, maps, c0, &mf, &cf) {
            Ok(x) => x,
            Err(e) => return Err(e),
        },
    };
    proof {
        assert(env_claim(env0, ckc_spec::model::bytes_seq(model@), cert@));
    }
    let m = match crate::mc_model::decode_model(arena, &model) {
        Ok(m) => m,
        Err(i) => {
            proof {
                crate::k2_load::prefix_chain(n0, n2, arena.nodes@);
            }
            return Err(EEnvelopeFail::Input(EMcInput::ModelLine(i)));
        },
    };
    let ghost n3 = arena.nodes@;
    proof {
        crate::k2_load::prefix_chain(n0, n2, n3);
        crate::mc_load::mc_program_ok_prefix(n2, n3, prog);
    }
    let (ds, c) = match crate::mc_cert::decode_cert(arena, &cert) {
        Ok(x) => x,
        Err(k) => {
            proof {
                crate::k2_load::prefix_chain(n0, n3, arena.nodes@);
            }
            return Err(EEnvelopeFail::Input(EMcInput::Claim(k)));
        },
    };
    let ghost n4 = arena.nodes@;
    let ghost pb: nat = b.ds@.len() as nat;
    let ghost p = ckc_spec::model::program_of(prog.ds@, prog.fs@, pb, identity);
    let ghost q = base_program(b.ds@);
    proof {
        crate::k2_load::prefix_chain(n0, n3, n4);
        crate::mc_load::mc_program_ok_prefix(n3, n4, prog);
        crate::mc_model::model_ok_prefix(n3, n4, &m);
        assert(m.ms@.len() == model@.len());
        assert forall|j: int| b.doc@.len() <= j < prog.doc@.len() implies #[trigger] prog.doc@[j]
            >= b.ds@.len() by {
            if j < mid.doc@.len() {
                assert(mid.doc@ =~= prog.doc@.subrange(0, mid.doc@.len() as int));
                assert(prog.doc@[j] == mid.doc@[j]);
            }
        }
        assert(b.ds@.is_prefix_of(prog.ds@));
        suffix_frame(n0, n4, &b, prog, ns@, identity, p, q);
    }
    match verdict {
        EAdmit::Admitted => {
            let a = admit_suffix(arena, prog, c0, ns, nt, Ghost(pb), Ghost(identity));
            match a {
                EAdmit::Admitted => {
                    let ghost pds = prog.ds@.subrange(pb as int, prog.ds@.len() as int);
                    proof {
                        assert forall|ci: int|
                            0 <= ci
                                < p.clauses.len() implies #[trigger] ckc_spec::model::admitted_clause(
                        p, ci) by {
                            if ci < c0 {
                                assert(knowledge_clause_ok(q.clauses[ci]));
                                assert(p.clauses[ci] == q.clauses[ci]);
                                assert(p.doc[ci] < p.patient);
                            }
                        }
                        assert(ckc_spec::model::admitted(p));
                        assert forall|k: int|
                            0 <= k < pdocs@.len() implies ckc_spec::model::decode_doc(
                            #[trigger] ckc_spec::model::bytes_seq(pdocs@)[k],
                        ) == Some(pds[k]) by {
                            assert(ckc_spec::model::bytes_seq(pdocs@)[k] == pdocs@[k]@);
                            assert(pds[k] == prog.ds@[b.ds@.len() + k]);
                        }
                    }
                    Ok((model, cert, Ok((m, ds, c))))
                },
                other => Ok((model, cert, Err(fail_of(other)))),
            }
        },
        _ => Ok((model, cert, Err(fail_of(admit_copy(verdict))))),
    }
}

// The certificate check of one call (S6 step 4): decoding + admission, then mc's accept stages
// over the slice; the outcome rendered (owned) before the epoch's rewind.
fn run_check(
    arena: &mut ETermArena,
    prog: EMcProgram,
    ns: &Vec<usize>,
    nt: &ERootTable,
    verdict: &EAdmit,
    maps: &mut EClauseMaps,
    pdocs: &Vec<Vec<u8>>,
    facts: &Vec<Vec<u8>>,
    identity: &[u8],
    env: EEnv,
    slice: &Option<Vec<usize>>,
    Ghost(src): Ghost<Seq<Seq<u8>>>,
) -> (r: (EMcProgram, Result<EMcOutcome, EEnvelopeFail>))
    requires
        base_ok(old(arena), &prog, ns@, nt, *verdict),
        ckc_spec::model::docs_decode(src, prog.ds@),
    ensures
        crate::k2_term::arena_ok(final(arena)),
        old(arena).nodes@.is_prefix_of(final(arena).nodes@),
        crate::mc_load::grown(&prog, &r.0),
        r.1 matches Err(EEnvelopeFail::Input(EMcInput::Document(i))) ==> i < pdocs@.len(),
        r.1 matches Ok(EMcOutcome::Verified) ==> check_claim(
            src + ckc_spec::model::bytes_seq(pdocs@),
            ckc_spec::model::bytes_seq(facts@),
            prog.ds@.len() as nat,
            identity@,
            *slice,
            env,
        ),
{
    let mut p = prog;
    let ghost b = p;
    let ghost a0 = arena.nodes@;
    let ghost env0 = env;
    let dec = decode_admit(
        arena,
        &mut p,
        ns,
        nt,
        verdict,
        maps,
        pdocs,
        facts,
        env,
        Ghost(identity@),
    );
    match dec {
        Err(e) => (p, Err(e)),
        Ok((model, cert, Err(f))) => {
            let o = crate::mc_check::outcome_of(arena, f, &model);
            (p, Ok(o))
        },
        Ok((model, cert, Ok((m, ds, c)))) => {
            let ghost pb: nat = b.ds@.len() as nat;
            let ghost ms = m.ms@;
            let ghost cc = c@;
            let ghost pfull = ckc_spec::model::program_of(p.ds@, p.fs@, pb, identity@);
            let ghost q = ckc_spec::model::under(pfull, ckc_spec::model::slice_view(*slice));
            let active = crate::mc_check::active_of(slice, p.clauses.len());
            let ghost a1 = arena.nodes@;
            let d = EMcDecoded { prog: p, m, ds, c };
            proof {
                let p0 = ckc_spec::model::program_of(d.prog.ds@, d.prog.fs@, 0, Seq::empty());
                assert(q.clauses == p0.clauses);
                assert(q.clauses == crate::k2_engine::db_view(arena.nodes@, d.prog.clauses@));
                assert forall|ci: int| 0 <= ci < active@.len() implies (#[trigger] active@[ci])
                    == q.active.contains(ci as nat) by {}
                assert forall|ci: int| 0 <= ci < q.clauses.len() implies ckc_spec::model::g1_clause(
                    #[trigger] q.clauses[ci],
                ) && ckc_spec::model::safe_clause(q.clauses[ci]) by {
                    assert(ckc_spec::model::admitted_clause(pfull, ci));
                }
            }
            let f = crate::mc_check::accept_stages(
                arena,
                &d,
                &active,
                Ghost(q),
                &cert,
                identity,
                &model,
            );
            let o = match f {
                None => EMcOutcome::Verified,
                Some(f) => crate::mc_check::outcome_of(arena, f, &model),
            };
            let EMcDecoded { prog: p2, .. } = d;
            proof {
                crate::k2_load::prefix_chain(a0, a1, arena.nodes@);
                if o is Verified {
                    let pds = p2.ds@.subrange(pb as int, p2.ds@.len() as int);
                    docs_decode_concat(src, b.ds@, ckc_spec::model::bytes_seq(pdocs@), pds);
                    assert(b.ds@ + pds =~= p2.ds@);
                    assert(ckc_spec::model::docs_decode(
                        src + ckc_spec::model::bytes_seq(pdocs@),
                        p2.ds@,
                    ));
                    assert(ckc_spec::model::terms_decode(
                        ckc_spec::model::bytes_seq(facts@),
                        p2.fs@,
                    ));
                    assert(ckc_spec::model::terms_decode(ckc_spec::model::bytes_seq(model@), ms));
                    assert(ckc_spec::model::cert_decodes(cert@, cc));
                    assert(ckc_spec::model::check_verified(
                        src + ckc_spec::model::bytes_seq(pdocs@),
                        ckc_spec::model::bytes_seq(facts@),
                        pb,
                        identity@,
                        ckc_spec::model::slice_view(*slice),
                        ckc_spec::model::bytes_seq(model@),
                        cert@,
                    ));
                    assert(env_claim(env0, ckc_spec::model::bytes_seq(model@), cert@));
                }
            }
            (p2, Ok(o))
        },
    }
}

// A question over one call (S6 step 4): custody first (D9), then the call's decoding +
// admission, then mc's question stage, accept stages + answers; the result's bytes rendered before
// the epoch's rewind.
fn run_answer(
    arena: &mut ETermArena,
    prog: EMcProgram,
    ns: &Vec<usize>,
    nt: &ERootTable,
    verdict: &EAdmit,
    maps: &mut EClauseMaps,
    pdocs: &Vec<Vec<u8>>,
    facts: &Vec<Vec<u8>>,
    identity: &[u8],
    env: EEnv,
    slice: &Vec<usize>,
    query: &ESrc,
    Ghost(src): Ghost<Seq<Seq<u8>>>,
) -> (r: (EMcProgram, Result<EMcOutcome, EEnvelopeFail>))
    requires
        base_ok(old(arena), &prog, ns@, nt, *verdict),
        ckc_spec::model::docs_decode(src, prog.ds@),
    ensures
        crate::k2_term::arena_ok(final(arena)),
        old(arena).nodes@.is_prefix_of(final(arena).nodes@),
        crate::mc_load::grown(&prog, &r.0),
        r.1 matches Err(EEnvelopeFail::Input(EMcInput::Document(i))) ==> i < pdocs@.len(),
        r.1 matches Ok(EMcOutcome::VerifiedResult(bytes)) ==> answer_claim(
            src + ckc_spec::model::bytes_seq(pdocs@),
            ckc_spec::model::bytes_seq(facts@),
            prog.ds@.len() as nat,
            identity@,
            slice@,
            env,
            *query,
            bytes@,
        ),
{
    let mut p = prog;
    let ghost b = p;
    let ghost s0 = *arena;
    let ghost a0 = arena.nodes@;
    let ghost env0 = env;
    proof {
        crate::mc_load::grown_refl(&p);
    }
    let qy = match crate::k2_answers::custody_exec(arena, query) {
        Ok(qy) => qy,
        Err(out) => return (p, Err(EEnvelopeFail::Input(EMcInput::Query(out)))),
    };
    let ghost a1 = arena.nodes@;
    let ghost rows = crate::k2_engine::root_terms(a1, qy.rows@);
    let ghost q = ckc_spec::model::question_of(qy.file@, rows);
    proof {
        assert(ckc_spec::answers::custody(query@) == Result::<
            (ckc_spec::v1text::QueryFile, Seq<Term>),
            ckc_spec::replay::Out,
        >::Ok((qy.file@, rows)));
        crate::mc_answer::custody_walk(query@, qy.file@, rows);
        crate::mc_answer::walk_comp(qy.file@.goal);
        assert forall|i: int| 0 <= i < q.goals.len() implies (#[trigger] q.goals[i]) is Comp by {
            assert(q.goals == ckc_spec::model::conj_goals(qy.file@.goal));
        }
    }
    let eq = crate::mc_answer::build_question(arena, &qy);
    let ghost s2 = *arena;
    proof {
        crate::k2_load::prefix_chain(a0, a1, s2.nodes@);
        base_ok_grow(&s0, &s2, &p, ns@, nt, *verdict);
    }
    let dec = decode_admit(
        arena,
        &mut p,
        ns,
        nt,
        verdict,
        maps,
        pdocs,
        facts,
        env,
        Ghost(identity@),
    );
    let ghost a3 = arena.nodes@;
    proof {
        crate::k2_load::prefix_chain(a0, s2.nodes@, a3);
    }
    match dec {
        Err(e) => (p, Err(e)),
        Ok((model, cert, Err(f))) => {
            let o = crate::mc_check::outcome_of(arena, f, &model);
            (p, Ok(o))
        },
        Ok((model, cert, Ok((m, ds, c)))) => {
            let ghost pb: nat = b.ds@.len() as nat;
            let ghost ms = m.ms@;
            let ghost cc = c@;
            proof {
                crate::mc_answer::question_ok_prefix(s2.nodes@, a3, &eq, q);
            }
            let d = EMcDecoded { prog: p, m, ds, c };
            let res = crate::mc_check::answer_after(
                arena,
                &eq,
                Ghost(q),
                &d,
                Ghost(pb),
                identity,
                slice,
                &model,
                &cert,
            );
            let o = match res {
                Err(f) => crate::mc_check::outcome_of(arena, f, &model),
                Ok(root) => {
                    let ghost t = arena@[root as int];
                    let mut bytes = crate::k2_term::term_line(arena, root);
                    proof {
                        reveal_strlit(".\n");
                        assert(ckc_spec::v1text::ascii(".\n"@).len() == 2);
                    }
                    bytes.pop();
                    bytes.pop();
                    proof {
                        assert(bytes@ =~= ckc_spec::v1text::term_bytes(t));
                        let pds = d.prog.ds@.subrange(pb as int, d.prog.ds@.len() as int);
                        docs_decode_concat(src, b.ds@, ckc_spec::model::bytes_seq(pdocs@), pds);
                        assert(b.ds@ + pds =~= d.prog.ds@);
                        crate::mc_check::answer_verified_intro(
                            src + ckc_spec::model::bytes_seq(pdocs@),
                            ckc_spec::model::bytes_seq(facts@),
                            pb,
                            identity@,
                            ckc_spec::model::slice_set(slice@),
                            ckc_spec::model::bytes_seq(model@),
                            cert@,
                            query@,
                            ckc_spec::v1text::term_bytes(t),
                            qy.file@,
                            rows,
                            d.prog.ds@,
                            d.prog.fs@,
                            ms,
                            cc,
                            t,
                        );
                        assert(env_claim(env0, ckc_spec::model::bytes_seq(model@), cert@));
                    }
                    EMcOutcome::VerifiedResult(bytes)
                },
            };
            let EMcDecoded { prog: p2, .. } = d;
            proof {
                crate::k2_load::prefix_chain(a0, a3, arena.nodes@);
            }
            (p2, Ok(o))
        },
    }
}

} // verus!
