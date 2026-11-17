use crate::answers::*;
use crate::check::*;
use crate::engine::*;
use crate::model::*;
use crate::replay::*;
use crate::ta::*;
use crate::term::*;
use crate::v1text::*;
use vstd::prelude::*;

verus! {

// Contract `mp` core (.agent/contracts/mp.md): the kernel rows of `ckc v1 model` + `ckc v1
// model-check`. D2 = outcome → rc + stdout + stderr line 1 for the checker + producer rows (the
// shell rows — argv, knobs, host, stdout loss, received signals — = the shell's bytes); D3 = the
// printed model, the answers file + the `model-check` meter. The shared refusal + resource kinds =
// ta D1(a) (`Refusal`, `Resource`); mc D9's later stages = `McRefusal`. A position a line prints is
// 1-based (`<n>`, `<k>`); a clause ordinal stays ta D1(a)'s 0-based one. The composition = mc
// D1's (documents in load order, the patient boundary, direct facts); the CLI's = every manifest
// row knowledge, no direct facts (R1); the whole program for `model-check` + a model without a
// question. The `envelope` stage's lines, the identity framing + the file reader = the D11
// amendment (mc D4, D5, D9).
// --- D3: printed bytes ---
// M's listing: strictly increasing in the standard order of terms, exactly M.
pub open spec fn canonical_model(r: Seq<Term>, m: ISet<Term>) -> bool {
    &&& forall|i: int, j: int| 0 <= i < j < r.len() ==> term_lt(#[trigger] r[i], #[trigger] r[j])
    &&& r.to_iset() == m
}

// One line per fact: its canonical spelling + `.` + LF; an empty M prints nothing.
pub open spec fn lines_bytes(r: Seq<Term>) -> Seq<u8>
    decreases r.len(),
{
    if r.len() == 0 {
        Seq::empty()
    } else {
        term_line(r[0]) + lines_bytes(r.drop_first())
    }
}

// The model texts decode to facts whose set M lists as r.
pub open spec fn model_listing(model: Seq<Seq<u8>>, r: Seq<Term>) -> bool {
    exists|ms: Seq<Term>| #[trigger] terms_decode(model, ms) && canonical_model(r, ms.to_iset())
}

// `model-check`'s meter, the form of the sibling manifest checks (`ace_to_pl recursion ok …`).
pub open spec fn meter_line(n: nat, m: nat) -> Seq<u8> {
    ascii("ace_to_pl model ok "@) + nat_bytes(n) + ascii(" documents "@) + nat_bytes(m) + ascii(
        " facts\n"@,
    )
}

// --- D2: mc D9's stages after admission (ta D1(a) owns admission + the typed analysis) ---
pub ghost enum McRefusal {
    Goal(nat),  // question(goal(<n>)): mc D9's 1-based goal position
    Row(nat),  // question(row(<n>)): its 1-based answer-row ordinal
    Identity,  // identity(composition)
    UnclaimedFact(Term),  // coverage(fact(<fact>)): a model fact without a claim
    ClaimOutside(nat),  // coverage(claim(<k>)): a claim whose fact ∉ M, or a later duplicate
    Claim(nat),  // claim(<k>): a failing claim
    // closure(<clause>, <head>): an active clause + a derivable ground head ∉ M
    Closure(ClauseRef, Term),
}

pub open spec fn comp1(f: Seq<char>, a: Term) -> Term {
    Term::Comp(ascii(f), seq![a])
}

pub open spec fn mc_refusal_term(r: McRefusal) -> Term {
    match r {
        McRefusal::Goal(n) => comp1("question"@, comp1("goal"@, Term::Int(n as int))),
        McRefusal::Row(n) => comp1("question"@, comp1("row"@, Term::Int(n as int))),
        McRefusal::Identity => comp1("identity"@, atom("composition"@)),
        McRefusal::UnclaimedFact(f) => comp1("coverage"@, comp1("fact"@, f)),
        McRefusal::ClaimOutside(k) => comp1("coverage"@, comp1("claim"@, Term::Int(k as int))),
        McRefusal::Claim(k) => comp1("claim"@, Term::Int(k as int)),
        McRefusal::Closure(c, h) => Term::Comp(ascii("closure"@), seq![clause_term(c), h]),
    }
}

// --- D2 + D4: the producer's rows (indeterminate; a report selects among them, never forges a
// verdict) ---
pub ghost enum ProducerKind {
    Missing,  // not found, not executable, or it could not be started
    Version,  // the version probe failed its guard
    Exit(int),  // a nonzero exit without a valid report
    Signal(nat),  // a signal ckc did not send
    Protocol,  // a pipe over its cap; output at rc 0; an output absent, irregular or a link
    Undefined,  // the report `ckc_model_producer(undefined).`
    // the report `ckc_model_producer(resource(<k>)).`, k ≠ deadline
    Reported(Resource),
}

pub open spec fn producer_kind_term(k: ProducerKind) -> Term {
    match k {
        ProducerKind::Missing => atom("missing"@),
        ProducerKind::Version => atom("version"@),
        ProducerKind::Exit(rc) => comp1("exit"@, Term::Int(rc)),
        ProducerKind::Signal(n) => comp1("signal"@, Term::Int(n as int)),
        ProducerKind::Protocol => atom("protocol"@),
        ProducerKind::Undefined => atom("undefined"@),
        ProducerKind::Reported(r) => resource_term(r),
    }
}

// --- D2: the kernel rows ---
pub ghost enum MpOutcome {
    Model(Seq<Term>),  // `model` without a question: M's listing
    Answers(AnswersFile),  // `model` + a question: mc D7's answers file
    Meter(nat, nat),  // `model-check`: manifest rows, |M|
    Refused(Refusal),  // ta D1(a): admission, namespace collision, negative + growth cycles
    RefusedMc(McRefusal),
    Indeterminate(Resource),  // ckc's deadline + the kernel's own bounds (ta D1(a))
    Producer(ProducerKind),
}

pub open spec fn mp_out(o: MpOutcome) -> Out {
    match o {
        MpOutcome::Model(r) => ok(lines_bytes(r)),
        MpOutcome::Answers(a) => ok(print_answers(a)),
        MpOutcome::Meter(n, m) => ok(meter_line(n, m)),
        MpOutcome::Refused(r) => refused(r),
        MpOutcome::RefusedMc(r) => proof_fail(mc_refusal_term(r)),
        MpOutcome::Indeterminate(k) => indeterminate(k),
        MpOutcome::Producer(k) => reject(
            3,
            "indeterminate"@,
            comp1("model_producer"@, producer_kind_term(k)),
        ),
    }
}

// Every kernel output = D2's rendering of some outcome.
pub open spec fn d2_row(o: Out) -> bool {
    exists|x: MpOutcome| #[trigger] mp_out(x) == o
}

// --- verified rows: mc's acceptance over the decoded values + the printed bytes ---
pub open spec fn model_check_verified(
    docs: Seq<Seq<u8>>,
    facts: Seq<Seq<u8>>,
    patient: nat,
    identity: Seq<u8>,
    model: Seq<Seq<u8>>,
    cert: CertText,
    o: Out,
) -> bool {
    &&& check_verified(docs, facts, patient, identity, Option::None, model, cert)
    &&& exists|r: Seq<Term>| #[trigger]
        model_listing(model, r) && o == mp_out(MpOutcome::Meter(docs.len(), r.len()))
}

pub open spec fn model_verified(
    docs: Seq<Seq<u8>>,
    facts: Seq<Seq<u8>>,
    patient: nat,
    identity: Seq<u8>,
    model: Seq<Seq<u8>>,
    cert: CertText,
    o: Out,
) -> bool {
    &&& check_verified(docs, facts, patient, identity, Option::None, model, cert)
    &&& exists|r: Seq<Term>| #[trigger] model_listing(model, r) && o == mp_out(MpOutcome::Model(r))
}

// qsha = sha256 of the raw question bytes (the shell hashes, as `v1 answer`).
pub open spec fn answers_verified(
    docs: Seq<Seq<u8>>,
    facts: Seq<Seq<u8>>,
    patient: nat,
    identity: Seq<u8>,
    slice: ISet<nat>,
    model: Seq<Seq<u8>>,
    cert: CertText,
    query: Src,
    qsha: Seq<u8>,
    o: Out,
) -> bool {
    match custody(query) {
        Result::Ok((qf, _rows)) => exists|t: Term| #[trigger]
            answer_verified(
                docs,
                facts,
                patient,
                identity,
                slice,
                model,
                cert,
                query,
                term_bytes(t),
            ) && o == mp_out(MpOutcome::Answers(AnswersFile { qid: qf.qid, qsha, result: t })),
        Result::Err(_) => false,
    }
}

// --- R8: the stages before the producer ---
// D1's load stage = the v1 composition law of `answer` + `aggregate-check`: the manifest + every
// cell's read (stages 1a, 1b), each document canonical (stage 2), rows ↔ document records (stage
// 3: `proof`, `document_records(<rows>,<n>)`); None = loaded.
pub open spec fn load_out(mpath: Seq<u8>, manifest: Src, pls: Seq<Src>, pys: Seq<Src>) -> Option<
    Out,
> {
    match manifest_stage(mpath, manifest, pls, pys) {
        Result::Err(o) => Option::Some(o),
        Result::Ok(rows) => match composition(rows, pls) {
            Result::Err(o) => Option::Some(o),
            Result::Ok(_docs) => Option::None,
        },
    }
}

// --- exec-facing mirrors ---
pub enum EResource {
    Deadline,
    Memory,
    TermSize,
    NumberSize,
}

impl View for EResource {
    type V = Resource;

    open spec fn view(&self) -> Resource {
        match self {
            EResource::Deadline => Resource::Deadline,
            EResource::Memory => Resource::Memory,
            EResource::TermSize => Resource::TermSize,
            EResource::NumberSize => Resource::NumberSize,
        }
    }
}

pub enum EProducerKind {
    Missing,
    Version,
    Exit(i32),
    Signal(u32),
    Protocol,
    Undefined,
    Reported(EResource),
}

impl View for EProducerKind {
    type V = ProducerKind;

    open spec fn view(&self) -> ProducerKind {
        match self {
            EProducerKind::Missing => ProducerKind::Missing,
            EProducerKind::Version => ProducerKind::Version,
            EProducerKind::Exit(rc) => ProducerKind::Exit(*rc as int),
            EProducerKind::Signal(n) => ProducerKind::Signal(*n as nat),
            EProducerKind::Protocol => ProducerKind::Protocol,
            EProducerKind::Undefined => ProducerKind::Undefined,
            EProducerKind::Reported(r) => ProducerKind::Reported(r@),
        }
    }
}

} // verus!
