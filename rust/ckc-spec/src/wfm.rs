use crate::answers::*;
use crate::engine::*;
use crate::model::*;
use crate::replay::*;
use crate::term::*;
use crate::v1text::*;
use vstd::prelude::*;

verus! {

// Trusted spec: what the verified model check claims (contract wfc D2) and the bytes of its kernel
// rows (D9). Prolog proposes a list; the kernel accepts it iff it is the well-founded model of the
// composition, byte for byte.
// --- the printed model ---
// Strictly increasing in the standard order of terms, exactly m.
pub open spec fn canonical_model(r: Seq<Term>, m: ISet<Term>) -> bool {
    &&& forall|i: int, j: int| 0 <= i < j < r.len() ==> term_lt(#[trigger] r[i], #[trigger] r[j])
    &&& r.to_iset() == m
}

// One line per fact: its canonical spelling + `.` + LF; the empty model prints nothing.
pub open spec fn lines_bytes(r: Seq<Term>) -> Seq<u8>
    decreases r.len(),
{
    if r.len() == 0 {
        Seq::empty()
    } else {
        term_line(r[0]) + lines_bytes(r.drop_first())
    }
}

// --- the claims ---
// A composition = documents in load order (the patient's from `patient` on) + the direct facts.
pub open spec fn composes(
    docs: Seq<Seq<u8>>,
    facts: Seq<Seq<u8>>,
    patient: nat,
    p: Program,
) -> bool {
    exists|ds: Seq<DocFile>, fs: Seq<Term>|
        #![trigger program_of(ds, fs, patient)]
        docs_decode(docs, ds) && terms_decode(facts, fs) && p == program_of(ds, fs, patient)
}

// list = the lines of the composition's well-founded model, n of them; no fact stays undefined.
pub open spec fn model_claim(
    docs: Seq<Seq<u8>>,
    facts: Seq<Seq<u8>>,
    patient: nat,
    list: Seq<u8>,
    n: nat,
) -> bool {
    exists|p: Program, r: Seq<Term>|
        #![trigger composes(docs, facts, patient, p), lines_bytes(r)]
        {
            &&& composes(docs, facts, patient, p)
            &&& admitted(p)
            &&& two_valued(p)
            &&& canonical_model(r, lower(p))
            &&& r.len() == n
            &&& lines_bytes(r) == list
        }
}

// answers = the answers file of the question over that model (n facts). qsha = the caller's SHA-256
// of the raw question bytes: a digest outside this proof.
pub open spec fn answers_claim(
    docs: Seq<Seq<u8>>,
    facts: Seq<Seq<u8>>,
    patient: nat,
    query: Src,
    qsha: Seq<u8>,
    answers: Seq<u8>,
    n: nat,
) -> bool {
    match custody(query) {
        Result::Ok((qf, rows)) => {
            &&& safe_question(question_of(qf, rows))
            &&& exists|p: Program, r: Seq<Term>, t: Term|
                #![trigger composes(docs, facts, patient, p), canonical_model(r, lower(p)), result_ok(lower(p), question_of(qf, rows), t)]
                {
                    &&& composes(docs, facts, patient, p)
                    &&& admitted(p)
                    &&& two_valued(p)
                    &&& canonical_model(r, lower(p))
                    &&& r.len() == n
                    &&& result_ok(lower(p), question_of(qf, rows), t)
                    &&& answers == print_answers(AnswersFile { qid: qf.qid, qsha, result: t })
                }
        },
        Result::Err(_) => false,
    }
}

// The knowledge documents decode + their clauses pass admission's knowledge half.
pub open spec fn knowledge_loads(docs: Seq<Seq<u8>>) -> bool {
    exists|ds: Seq<DocFile>| #[trigger] docs_decode(docs, ds) && knowledge_admitted(ds)
}

// --- the static gate's promise ---
// Clause ci under th is live in e: its schema positives lie in e + its built-ins hold, its
// negations dropped.
pub open spec fn live(p: Program, e: ISet<Term>, ci: int, th: Map<nat, Term>) -> bool {
    &&& instance_of(p, ci, th)
    &&& forall|j: int|
        0 <= j < p.clauses[ci].body.len() && p.clauses[ci].body[j] is Pos ==> #[trigger] item_holds(
            e,
            e,
            p.clauses[ci].body[j],
            th,
        )
}

pub open spec fn head_at(p: Program, ci: int, th: Map<nat, Term>) -> Term {
    apply(p.clauses[ci].head, th)
}

pub open spec fn env_closed(p: Program, e: ISet<Term>) -> bool {
    forall|ci: int, th: Map<nat, Term>| #[trigger]
        live(p, e, ci, th) ==> e.contains(head_at(p, ci, th))
}

// The goals of a negation under th + one valuation s of its own variables.
pub open spec fn witness(gs: Seq<Term>, th: Map<nat, Term>, s: Map<nat, Term>) -> Seq<Term> {
    apply_all(apply_all(gs, th), s)
}

// A positive read never ranks above n; every fact of a witness inside e ranks strictly below n.
pub open spec fn item_ordered(
    e: ISet<Term>,
    r: spec_fn(Term) -> nat,
    it: BodyItem,
    th: Map<nat, Term>,
    n: nat,
) -> bool {
    match it {
        BodyItem::Pos(l) => builtin(apply(l, th)) || r(apply(l, th)) <= n,
        BodyItem::Naf(gs) => forall|w: Map<nat, Term>| #[trigger]
            conj_holds(e, witness(gs, th, w)) ==> forall|k: int|
                0 <= k < witness(gs, th, w).len() && !builtin(#[trigger] witness(gs, th, w)[k])
                    ==> r(witness(gs, th, w)[k]) < n,
    }
}

pub open spec fn ordered(p: Program, e: ISet<Term>, r: spec_fn(Term) -> nat) -> bool {
    forall|ci: int, th: Map<nat, Term>, j: int|
        #![trigger live(p, e, ci, th), p.clauses[ci].body[j]]
        live(p, e, ci, th) && 0 <= j < p.clauses[ci].body.len() ==> item_ordered(
            e,
            r,
            p.clauses[ci].body[j],
            th,
            r(head_at(p, ci, th)),
        )
}

// No live cycle through a negation + a finite grounding: a finite set e holds every fact derivable
// with negations dropped, and one rank orders every live instance.
pub open spec fn locally_stratified(p: Program) -> bool {
    exists|e: Set<Term>, r: spec_fn(Term) -> nat|
        #![trigger ordered(p, e.to_iset(), r)]
        env_closed(p, e.to_iset()) && ordered(p, e.to_iset(), r)
}

// Every admitted patient (documents + direct facts) keeps the knowledge base locally stratified.
pub open spec fn gated(docs: Seq<Seq<u8>>) -> bool {
    forall|ds: Seq<DocFile>, pds: Seq<DocFile>, fs: Seq<Term>|
        #![trigger docs_decode(docs, ds), program_of(ds + pds, fs, ds.len())]
        docs_decode(docs, ds) && admitted(program_of(ds + pds, fs, ds.len()))
            ==> locally_stratified(program_of(ds + pds, fs, ds.len()))
}

// --- the kernel's rows (D9) ---
// ordinal = 0-based among the document's loaded clauses, its two records included; a direct fact =
// docid '' + its 0-based index.
pub ghost struct ClauseRef {
    pub docid: Seq<u8>,
    pub ordinal: nat,
}

// A body position, 0-based in `DocClause.body` as written: Item(i) = positive item i, Naf(i, j) =
// goal j inside negation i.
pub ghost enum Position {
    Item(nat),
    Naf(nat, nat),
}

// consumer reads what producer derives at this position; negative iff the position is a Naf.
pub ghost struct Edge {
    pub consumer: ClauseRef,
    pub position: Position,
    pub producer: ClauseRef,
    pub negative: bool,
}

// clause builds or forwards an identity or a number from what it reads at this position; sources =
// the variables that carry it.
pub ghost struct Step {
    pub clause: ClauseRef,
    pub position: Position,
    pub sources: Seq<nat>,
}

pub ghost enum Refusal {
    Admission(bool, ClauseRef),  // true = shape, false = left-to-right safety
    NamespaceCollision(ClauseRef),  // a patient clause outside G3
    NegativeCycle(Seq<Edge>),
    GrowthCycle(Seq<Step>),
    Goal(nat),  // 1-based: the first question goal that is not safe
    ModelLine(nat),  // 1-based: the first line that differs
    AnswersLine(nat),
}

pub ghost enum Resource {
    Deadline,
    Memory,
    TermSize,
    NumberSize,
    Work,
}

pub ghost enum ProducerKind {
    Missing,  // not found, not executable, or it could not be started
    Version,  // the version probe failed its guard
    Exit(int),  // a nonzero exit without a valid report
    Signal(nat),  // a signal ckc did not send
    Protocol,  // a pipe over its cap; output at rc 0; the output file absent, irregular or a link
    Undefined,  // the producer's own reports
    Reported(Resource),
}

pub open spec fn comp1(f: Seq<char>, a: Term) -> Term {
    Term::Comp(ascii(f), seq![a])
}

pub open spec fn clause_term(c: ClauseRef) -> Term {
    Term::Comp(ascii("clause"@), seq![Term::Atom(c.docid), Term::Int(c.ordinal as int)])
}

pub open spec fn position_term(p: Position) -> Term {
    match p {
        Position::Item(i) => comp1("item"@, Term::Int(i as int)),
        Position::Naf(i, j) => Term::Comp(
            ascii("naf"@),
            seq![Term::Int(i as int), Term::Int(j as int)],
        ),
    }
}

pub open spec fn edge_term(e: Edge) -> Term {
    Term::Comp(
        ascii("edge"@),
        seq![
            clause_term(e.consumer),
            position_term(e.position),
            clause_term(e.producer),
            atom(
                if e.negative {
                    "neg"@
                } else {
                    "pos"@
                },
            ),
        ],
    )
}

pub open spec fn step_term(s: Step) -> Term {
    Term::Comp(
        ascii("step"@),
        seq![
            clause_term(s.clause),
            position_term(s.position),
            list_term(s.sources.map_values(|x: nat| Term::Var(x))),
        ],
    )
}

pub open spec fn line_term(n: nat) -> Term {
    comp1("line"@, Term::Int(n as int))
}

pub open spec fn refusal_term(r: Refusal) -> Term {
    match r {
        Refusal::Admission(shape, c) => Term::Comp(
            ascii("admission"@),
            seq![
                atom(
                    if shape {
                        "shape"@
                    } else {
                        "safety"@
                    },
                ),
                clause_term(c),
            ],
        ),
        Refusal::NamespaceCollision(c) => comp1("namespace_collision"@, clause_term(c)),
        Refusal::NegativeCycle(es) => comp1(
            "negative_cycle"@,
            list_term(es.map_values(|e: Edge| edge_term(e))),
        ),
        Refusal::GrowthCycle(ss) => comp1(
            "growth_cycle"@,
            list_term(ss.map_values(|s: Step| step_term(s))),
        ),
        Refusal::Goal(n) => comp1("question"@, comp1("goal"@, Term::Int(n as int))),
        Refusal::ModelLine(n) => comp1("model"@, line_term(n)),
        Refusal::AnswersLine(n) => comp1("answers"@, line_term(n)),
    }
}

pub open spec fn resource_term(k: Resource) -> Term {
    comp1(
        "resource"@,
        atom(
            match k {
                Resource::Deadline => "deadline"@,
                Resource::Memory => "memory"@,
                Resource::TermSize => "term_size"@,
                Resource::NumberSize => "number_size"@,
                Resource::Work => "work"@,
            },
        ),
    )
}

pub open spec fn producer_term(k: ProducerKind) -> Term {
    comp1(
        "model_producer"@,
        match k {
            ProducerKind::Missing => atom("missing"@),
            ProducerKind::Version => atom("version"@),
            ProducerKind::Exit(rc) => comp1("exit"@, Term::Int(rc)),
            ProducerKind::Signal(n) => comp1("signal"@, Term::Int(n as int)),
            ProducerKind::Protocol => atom("protocol"@),
            ProducerKind::Undefined => atom("undefined"@),
            ProducerKind::Reported(r) => resource_term(r),
        },
    )
}

pub ghost enum Row {
    Refused(Refusal),
    Bound(Resource),
    Unsettled,  // the kernel's own defect: a fact it could not settle
    Producer(ProducerKind),
}

pub open spec fn row_out(r: Row) -> Out {
    match r {
        Row::Refused(x) => proof_fail(refusal_term(x)),
        Row::Bound(k) => reject(3, "indeterminate"@, resource_term(k)),
        Row::Unsettled => reject(3, "indeterminate"@, comp1("internal"@, atom("unsettled"@))),
        Row::Producer(k) => reject(3, "indeterminate"@, producer_term(k)),
    }
}

// The rows a load can end in: admission of its clauses, a cycle, a bound, the kernel's own defect.
pub open spec fn load_row(r: Row) -> bool {
    match r {
        Row::Refused(x) => x is Admission || x is NegativeCycle || x is GrowthCycle,
        Row::Producer(_) => false,
        _ => true,
    }
}

// The rows a call can end in before its comparison: admission of the patient's clauses, a goal of
// the question it asks, a bound, the kernel's own defect.
pub open spec fn call_row(r: Row, asks: bool) -> bool {
    match r {
        Row::Refused(x) => x is Admission || x is NamespaceCollision || (asks && x is Goal),
        Row::Producer(_) => false,
        _ => true,
    }
}

// `recursion-check`: its stages before the gate end it as they stand; past them the green meter
// only of documents that pass admission + the static gate, else a load's row.
pub open spec fn recursion_ok(
    mpath: Seq<u8>,
    manifest: Src,
    pls: Seq<Src>,
    pys: Seq<Src>,
    o: Out,
) -> bool {
    match recursion_stage(mpath, manifest, pls, pys) {
        Result::Err(x) => o == x,
        Result::Ok((rows, rules)) => {
            ||| {
                &&& o == ok(rec_meter(rows.len(), rules))
                &&& knowledge_loads(doc_texts(rows, pls))
                &&& gated(doc_texts(rows, pls))
            }
            ||| exists|r: Row| load_row(r) && o == #[trigger] row_out(r)
        },
    }
}

// `model-check`'s line for an accepted list: manifest rows, facts.
pub open spec fn meter_line(rows: nat, n: nat) -> Seq<u8> {
    ascii("ace_to_pl model ok "@) + crate::check::nat_bytes(rows) + ascii(" documents "@)
        + crate::check::nat_bytes(n) + ascii(" facts\n"@)
}

// --- exec-facing mirrors ---
pub enum EResource {
    Deadline,
    Memory,
    TermSize,
    NumberSize,
    Work,
}

impl View for EResource {
    type V = Resource;

    open spec fn view(&self) -> Resource {
        match self {
            EResource::Deadline => Resource::Deadline,
            EResource::Memory => Resource::Memory,
            EResource::TermSize => Resource::TermSize,
            EResource::NumberSize => Resource::NumberSize,
            EResource::Work => Resource::Work,
        }
    }
}

// What the caller saw of a producer's process; its own report names one of the last four.
pub enum EProducerKind {
    Missing,
    Version,
    Exit(i32),
    Signal(u32),
    Protocol,
    Undefined,
    Memory,
    TermSize,
    NumberSize,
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
            EProducerKind::Memory => ProducerKind::Reported(Resource::Memory),
            EProducerKind::TermSize => ProducerKind::Reported(Resource::TermSize),
            EProducerKind::NumberSize => ProducerKind::Reported(Resource::NumberSize),
        }
    }
}

// What a call checks: a proposed model | a proposed answers file with its question + the
// question's sha256 | nothing yet (admission + the question's goals, before a producer runs).
pub enum EAsk {
    Model(Vec<u8>),
    Answers(ESrc, Vec<u8>, Vec<u8>),
    Admit(Option<ESrc>),
}

pub enum EWfOutcome {
    Verified(usize),  // the model's fact count
    Admitted,
    Refused(EOut),
    Indeterminate(EOut),
    Input(EMcInput),
}

pub open spec fn asked(ask: EAsk) -> Option<Src> {
    match ask {
        EAsk::Answers(query, _, _) => Option::Some(query@),
        EAsk::Admit(Option::Some(query)) => Option::Some(query@),
        _ => Option::None,
    }
}

// --- failures ---
pub open spec fn carries(o: EWfOutcome, r: Row) -> bool {
    match o {
        EWfOutcome::Refused(x) => r is Refused && x@ == row_out(r),
        EWfOutcome::Indeterminate(x) => !(r is Refused) && x@ == row_out(r),
        _ => false,
    }
}

pub open spec fn load_ends(o: EWfOutcome) -> bool {
    exists|r: Row| load_row(r) && #[trigger] carries(o, r)
}

pub open spec fn call_ends(o: EWfOutcome, asks: bool) -> bool {
    exists|r: Row| call_row(r, asks) && #[trigger] carries(o, r)
}

pub open spec fn reads_fact(text: Seq<u8>) -> bool {
    exists|t: Term| term_decodes(text, t)
}

// The input a failure names: the first document | direct fact that does not decode, or the question
// by custody's own reject.
pub open spec fn input_ok(
    x: EMcInput,
    docs: Seq<Seq<u8>>,
    facts: Seq<Seq<u8>>,
    query: Option<Src>,
) -> bool {
    match x {
        EMcInput::Document(i) => {
            &&& i < docs.len()
            &&& decode_doc(docs[i as int]) is None
            &&& forall|k: int| 0 <= k < i ==> decode_doc(#[trigger] docs[k]) is Some
        },
        EMcInput::Fact(i) => {
            &&& i < facts.len()
            &&& !reads_fact(facts[i as int])
            &&& forall|k: int| 0 <= k < i ==> reads_fact(#[trigger] facts[k])
        },
        EMcInput::Query(o) => query matches Option::Some(q) && custody(q) == Result::<
            (QueryFile, Seq<Term>),
            Out,
        >::Err(o@),
    }
}

// A failure = such an input, or such a row.
pub open spec fn load_failed(o: EWfOutcome, docs: Seq<Seq<u8>>) -> bool {
    match o {
        EWfOutcome::Input(x) => input_ok(x, docs, Seq::empty(), Option::None),
        _ => load_ends(o),
    }
}

pub open spec fn call_failed(
    o: EWfOutcome,
    docs: Seq<Seq<u8>>,
    facts: Seq<Seq<u8>>,
    query: Option<Src>,
) -> bool {
    match o {
        EWfOutcome::Input(x) => input_ok(x, docs, facts, query),
        _ => call_ends(o, query is Some),
    }
}

// Two texts agree on their first k bytes + no further.
pub open spec fn part_at(a: Seq<u8>, b: Seq<u8>, k: int) -> bool {
    &&& 0 <= k <= a.len()
    &&& k <= b.len()
    &&& a.take(k) == b.take(k)
    &&& k < a.len() && k < b.len() ==> a[k] != b[k]
}

pub open spec fn line_feeds(a: Seq<u8>) -> nat
    decreases a.len(),
{
    if a.len() == 0 {
        0
    } else {
        line_feeds(a.drop_last()) + if a.last() == 10 {
            1nat
        } else {
            0
        }
    }
}

// The given text is not the right one: it leaves it in line n (1-based).
pub open spec fn leaves_at(given: Seq<u8>, right: Seq<u8>, n: nat) -> bool {
    &&& given != right
    &&& exists|k: int| #[trigger] part_at(given, right, k) && n == 1 + line_feeds(given.take(k))
}

// What a comparison reports: the claim over the given text, or the line where that text leaves the
// one the claim holds for.
pub open spec fn compared_ok(
    ask: EAsk,
    docs: Seq<Seq<u8>>,
    facts: Seq<Seq<u8>>,
    patient: nat,
    o: EWfOutcome,
) -> bool {
    match (ask, o) {
        (EAsk::Model(list), EWfOutcome::Verified(n)) => model_claim(
            docs,
            facts,
            patient,
            list@,
            n as nat,
        ),
        (EAsk::Model(list), EWfOutcome::Refused(x)) => exists|right: Seq<u8>, m: nat, n: nat|
            #![trigger model_claim(docs, facts, patient, right, m), leaves_at(list@, right, n)]
            {
                &&& model_claim(docs, facts, patient, right, m)
                &&& leaves_at(list@, right, n)
                &&& x@ == row_out(Row::Refused(Refusal::ModelLine(n)))
            },
        (EAsk::Answers(query, qsha, given), EWfOutcome::Verified(n)) => answers_claim(
            docs,
            facts,
            patient,
            query@,
            qsha@,
            given@,
            n as nat,
        ),
        (EAsk::Answers(query, qsha, given), EWfOutcome::Refused(x)) => exists|
            right: Seq<u8>,
            m: nat,
            n: nat,
        |
            #![trigger answers_claim(docs, facts, patient, query@, qsha@, right, m), leaves_at(given@, right, n)]
            {
                &&& answers_claim(docs, facts, patient, query@, qsha@, right, m)
                &&& leaves_at(given@, right, n)
                &&& x@ == row_out(Row::Refused(Refusal::AnswersLine(n)))
            },
        (EAsk::Admit(_), EWfOutcome::Admitted) => true,
        _ => false,
    }
}

// A call's outcome over the whole composition, the patient's documents from `patient` on.
pub open spec fn call_ok(
    ask: EAsk,
    docs: Seq<Seq<u8>>,
    facts: Seq<Seq<u8>>,
    patient: nat,
    o: EWfOutcome,
) -> bool {
    ||| compared_ok(ask, docs, facts, patient, o)
    ||| call_failed(o, docs.skip(patient as int), facts, asked(ask))
}

// --- the commands `model` | `model-check` ---
// A manifest's documents, one a row, all of them knowledge: the stages that `answer` runs before
// its own work (the manifest, every cell read, canonical documents, rows = document records).
pub open spec fn documents(mpath: Seq<u8>, manifest: Src, pls: Seq<Src>, pys: Seq<Src>) -> Result<
    Seq<Seq<u8>>,
    Out,
> {
    match manifest_stage(mpath, manifest, pls, pys) {
        Result::Err(o) => Result::Err(o),
        Result::Ok(rows) => match composition(rows, pls) {
            Result::Err(o) => Result::Err(o),
            Result::Ok(_) => Result::Ok(pls.map_values(|s: Src| src_bytes(s))),
        },
    }
}

// The question's custody reject, before any document is read further.
pub open spec fn rejected(query: Option<Src>) -> Option<Out> {
    match query {
        Option::Some(q) => match custody(q) {
            Result::Err(o) => Option::Some(o),
            Result::Ok(_) => Option::None,
        },
        Option::None => Option::None,
    }
}

// Those documents do not open: the custody reject | else a row that a load ends in.
pub open spec fn opening_failed(o: Out, query: Option<Src>) -> bool {
    match rejected(query) {
        Option::Some(e) => o == e,
        Option::None => exists|r: Row| load_row(r) && o == #[trigger] row_out(r),
    }
}

// What a command prints of its call's outcome: an accepted text as it was given (`model`) | the
// meter line over its documents (`model-check`) | nothing yet (`Admit`) | a failure's row.
pub open spec fn shown(ask: EAsk, meter: Option<nat>, x: EWfOutcome) -> Out {
    match x {
        EWfOutcome::Verified(n) => ok(
            match (meter, ask) {
                (Option::Some(k), _) => meter_line(k, n as nat),
                (Option::None, EAsk::Model(list)) => list@,
                (Option::None, EAsk::Answers(_, _, given)) => given@,
                (Option::None, EAsk::Admit(_)) => Seq::empty(),
            },
        ),
        EWfOutcome::Admitted => ok(Seq::empty()),
        EWfOutcome::Refused(o) => o@,
        EWfOutcome::Indeterminate(o) => o@,
        EWfOutcome::Input(EMcInput::Query(o)) => o@,
        // no document | fact of a command is the patient's: `call_ok` allows no such outcome
        EWfOutcome::Input(_) => row_out(Row::Unsettled),
    }
}

// A command's output: `shown` of an outcome that `call_ok` allows over its documents alone.
pub open spec fn reported(ask: EAsk, meter: bool, docs: Seq<Seq<u8>>, o: Out) -> bool {
    let rows = if meter {
        Option::Some(docs.len())
    } else {
        Option::None
    };
    exists|x: EWfOutcome| #[trigger]
        call_ok(ask, docs, Seq::empty(), docs.len(), x) && o == shown(ask, rows, x)
}

} // verus!
