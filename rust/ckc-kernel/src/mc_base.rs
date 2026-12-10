use crate::k2_term::{ENode, ETermArena};
use crate::mc_admit::{EAdmit, EAdmitKind};
use crate::mc_index::ERootTable;
use crate::mc_load::EMcProgram;
use ckc_spec::model::{EMcInput, Program};
use ckc_spec::term::Term;
use ckc_spec::v1text::{DocClause, DocFile};
use vstd::prelude::*;

verus! {

// S6 warm seam (contract mc D8 amendment, A′; spike, never merged): the knowledge documents
// loaded + admitted once; a call appends its patient suffix (documents, then direct facts),
// admits it against the base's namespace table, then truncates every grown vector back. Owned +
// taken by value: Verus refuses a `&mut` field call on a type-invariant struct (probe hinva) and
// accepts destructure + rebuild (hinvb).
pub struct EMcBase {
    arena: ETermArena,
    prog: EMcProgram,
    ns: Vec<usize>,
    nt: ERootTable,
    verdict: EAdmit,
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

// One call's outcome (S6 step 3; step 4 adds the check): an input error (Document(i) indexes the
// call's patient documents), the composition's refusal (the base's own verdict first: D9 order),
// or the admitted composition's decoded suffix.
pub enum EEpochOut {
    Input(EMcInput),
    Refused(EAdmit),
    Admitted(Ghost<Seq<DocFile>>, Ghost<Seq<Term>>),
}

impl EMcBase {
    #[verifier::type_invariant]
    spec fn inv(self) -> bool {
        base_ok(&self.arena, &self.prog, self.ns@, &self.nt, self.verdict)
    }

    // The knowledge documents, in load order.
    pub closed spec fn kb(self) -> Seq<DocFile> {
        self.prog.ds@
    }

    // One call (S6): the suffix appended + admitted, then the A′ rewind — every vector the call
    // grew truncated to its base length, the ghost documents + facts restored; ns, nt + the
    // verdict never move. Every return path rebuilds the same base view.
    pub fn epoch(
        self,
        pdocs: &Vec<Vec<u8>>,
        facts: &Vec<Vec<u8>>,
        Ghost(identity): Ghost<Seq<u8>>,
    ) -> (r: (EMcBase, EEpochOut))
        ensures
            r.0.kb() == self.kb(),
            r.1 matches EEpochOut::Input(e) ==> ((e matches EMcInput::Document(i) && i
                < pdocs@.len()) || (e matches EMcInput::Fact(j) && j < facts@.len())),
            r.1 matches EEpochOut::Admitted(pds, fs) ==> {
                &&& ckc_spec::model::docs_decode(ckc_spec::model::bytes_seq(pdocs@), pds@)
                &&& ckc_spec::model::terms_decode(ckc_spec::model::bytes_seq(facts@), fs@)
                &&& ckc_spec::model::admitted(
                    ckc_spec::model::program_of(
                        self.kb() + pds@,
                        fs@,
                        self.kb().len() as nat,
                        identity,
                    ),
                )
            },
    {
        proof {
            use_type_invariant(&self);
        }
        let EMcBase { mut arena, mut prog, ns, nt, verdict } = self;
        let ghost a0 = arena;
        let ghost b0 = prog;
        let n0 = arena.nodes.len();
        let c0 = prog.clauses.len();
        let dl0 = prog.doc.len();
        let o0 = prog.ordinal.len();
        let i0 = prog.docids.len();
        let out = extend_admit(
            &mut arena,
            &mut prog,
            &ns,
            &nt,
            &verdict,
            pdocs,
            facts,
            Ghost(identity),
        );
        arena.nodes.truncate(n0);
        prog.clauses.truncate(c0);
        prog.doc.truncate(dl0);
        prog.ordinal.truncate(o0);
        prog.docids.truncate(i0);
        prog.ds = Ghost(b0.ds@);
        prog.fs = Ghost(b0.fs@);
        proof {
            assert(arena.nodes@ =~= a0.nodes@);
            assert(prog.clauses@ =~= b0.clauses@);
            assert(prog.doc@ =~= b0.doc@);
            assert(prog.ordinal@ =~= b0.ordinal@);
            assert(prog.docids@ =~= b0.docids@);
        }
        (EMcBase { arena, prog, ns, nt, verdict }, out)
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
        r matches Ok(b) ==> ckc_spec::model::docs_decode(ckc_spec::model::bytes_seq(docs@), b.kb()),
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
    proof {
        assert(ckc_spec::model::program_of(prog.ds@, prog.fs@, pb as nat, Seq::empty())
            == base_program(prog.ds@));
        assert forall|k: int| 0 <= k < docs@.len() implies ckc_spec::model::decode_doc(
            #[trigger] ckc_spec::model::bytes_seq(docs@)[k],
        ) == Some(prog.ds@[k]) by {
            assert(ckc_spec::model::bytes_seq(docs@)[k] == docs@[k]@);
        }
    }
    Ok(EMcBase { arena, prog, ns, nt, verdict })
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
    crate::k2_engine::roots_models_prefix(n0, n1, ns);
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

// The call's suffix appended (patient documents, then direct facts) + admitted (S6 step 3);
// every path only grows arena + program, so the caller's rewind restores the base.
fn extend_admit(
    arena: &mut ETermArena,
    prog: &mut EMcProgram,
    ns: &Vec<usize>,
    nt: &ERootTable,
    verdict: &EAdmit,
    pdocs: &Vec<Vec<u8>>,
    facts: &Vec<Vec<u8>>,
    Ghost(identity): Ghost<Seq<u8>>,
) -> (out: EEpochOut)
    requires
        base_ok(old(arena), old(prog), ns@, nt, *verdict),
    ensures
        crate::k2_term::arena_ok(final(arena)),
        old(arena).nodes@.is_prefix_of(final(arena).nodes@),
        crate::mc_load::grown(old(prog), final(prog)),
        out matches EEpochOut::Input(e) ==> ((e matches EMcInput::Document(i) && i < pdocs@.len())
            || (e matches EMcInput::Fact(j) && j < facts@.len())),
        out matches EEpochOut::Admitted(pds, fs) ==> {
            &&& ckc_spec::model::docs_decode(ckc_spec::model::bytes_seq(pdocs@), pds@)
            &&& ckc_spec::model::terms_decode(ckc_spec::model::bytes_seq(facts@), fs@)
            &&& ckc_spec::model::admitted(
                ckc_spec::model::program_of(
                    old(prog).ds@ + pds@,
                    fs@,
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
        return EEpochOut::Input(e);
    }
    let ghost mid = *prog;
    let ghost n1 = arena.nodes@;
    let r2 = crate::mc_load::push_facts(arena, prog, facts);
    proof {
        crate::mc_load::grown_trans(&b, &mid, prog);
        crate::k2_load::prefix_chain(n0, n1, arena.nodes@);
    }
    if let Err(e) = r2 {
        return EEpochOut::Input(e);
    }
    let ghost pb: nat = b.ds@.len() as nat;
    let ghost p = ckc_spec::model::program_of(prog.ds@, prog.fs@, pb, identity);
    let ghost q = base_program(b.ds@);
    proof {
        assert forall|j: int| b.doc@.len() <= j < prog.doc@.len() implies #[trigger] prog.doc@[j]
            >= b.ds@.len() by {
            if j < mid.doc@.len() {
                assert(mid.doc@ =~= prog.doc@.subrange(0, mid.doc@.len() as int));
                assert(prog.doc@[j] == mid.doc@[j]);
            }
        }
        assert(b.ds@.is_prefix_of(prog.ds@));
        suffix_frame(n0, arena.nodes@, &b, prog, ns@, identity, p, q);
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
                        assert(b.ds@ + pds =~= prog.ds@);
                        assert forall|k: int|
                            0 <= k < pdocs@.len() implies ckc_spec::model::decode_doc(
                            #[trigger] ckc_spec::model::bytes_seq(pdocs@)[k],
                        ) == Some(pds[k]) by {
                            assert(ckc_spec::model::bytes_seq(pdocs@)[k] == pdocs@[k]@);
                            assert(pds[k] == prog.ds@[b.ds@.len() + k]);
                        }
                    }
                    EEpochOut::Admitted(Ghost(pds), Ghost(prog.fs@))
                },
                other => EEpochOut::Refused(other),
            }
        },
        _ => EEpochOut::Refused(admit_copy(verdict)),
    }
}

} // verus!
