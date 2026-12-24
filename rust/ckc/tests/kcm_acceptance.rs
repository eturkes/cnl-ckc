// Contract kcm P5: opening order and handle contents against staged bindings and
// pre-unit command bytes. CKC_KCM_TEST_BIN selects the CLI for command rows.
#[path = "support/prop.rs"]
mod prop;

use ckc_kernel::{EAsk, EOut, ESrc, EWarm, EWfOutcome, contract::*};
use sha2::{Digest, Sha256};
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::PathBuf,
    process::Command,
    sync::atomic::{AtomicUsize, Ordering},
};

const LIST_CAP: u64 = 1_073_741_824;
const VERSION: &str = "guideline_schema_version(2).\n";
const HASH: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const QUESTION: &str = "% q compiled from ACE question by ace_to_pl question mode; do not edit.\n\
    '$guideline_query'(v2,q,ace_sha256(aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa),ulex(none),vocabulary(none)).\n\
    % Q1: Seen?\n\
    '$guideline_query_projection'(goal(guideline_property(actual,d0,seen,pos)),answers([])).\n";

fn answer(nonempty: bool) -> (String, Vec<u8>) {
    let hash: String = Sha256::digest(QUESTION.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let atom = if hash.as_bytes()[0].is_ascii_digit() {
        format!("'{hash}'")
    } else {
        hash.clone()
    };
    let result = if nonempty {
        "yes"
    } else {
        "no(finite_failure)"
    };
    let text = format!(
        "% q answered against the loaded composition by ckc queries; do not edit.\n\
        '$guideline_answers'(v1,q,query_sha256({atom}),result({result})).\n"
    );
    (hash, text.into_bytes())
}

fn record(id: &str) -> String {
    format!("guideline_document({id},ace_sha256({HASH}),ulex(none),vocabulary(none)).\n")
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Cell {
    Clean,
    Broken,
    QueryFile,
    AnswersFile,
    MissingPl,
    MissingPayload,
    BadPl,
    BadPayload,
    RepeatPath,
    RepeatName,
    Shape,
    Safety,
    Negative,
    Growth,
    NumberSize,
}
use Cell::*;
const FAULTS: [Cell; 14] = [
    Broken,
    QueryFile,
    AnswersFile,
    MissingPl,
    MissingPayload,
    BadPl,
    BadPayload,
    RepeatPath,
    RepeatName,
    Shape,
    Safety,
    Negative,
    Growth,
    NumberSize,
];

fn pl(cell: Cell, i: usize) -> Option<Vec<u8>> {
    let id = format!("d{i}");
    let body = match cell {
        MissingPl => return None,
        BadPl => return Some(vec![0xff]),
        QueryFile => return Some(QUESTION.as_bytes().to_vec()),
        AnswersFile => return Some(answer(true).1),
        // Same name, different bytes: distinct content is not a distinct document.
        RepeatName => "guideline_event(actual,other,see)".into(),
        Shape => "guideline_event(actual,f(a),see)".into(),
        Safety => "guideline_event(actual,_,see) :- guideline_event(actual,a,see)".into(),
        Negative => r"guideline_exclusion(k) :- guideline_event(actual,a,see), \+ guideline_exclusion(k)".into(),
        Growth => "guideline_cardinality(actual,A,na,B,C) :- guideline_entity(actual,A,unit,countable), guideline_cardinality(actual,A,na,D,E), guideline_product(D,E,exactly,2,B,C)".into(),
        // wf-cli/bounds: 512 digits fit; multiplying that number by two needs 513.
        NumberSize => format!("guideline_cardinality(actual,x,na,exactly,{}).\nguideline_cardinality(actual,y,result,exactly,A) :- guideline_cardinality(actual,x,na,exactly,B), guideline_product(exactly,B,exactly,2,exactly,A)","9".repeat(512)),
        _ => format!("guideline_event(actual,{id},see).\nguideline_property(actual,A,seen,pos) :- guideline_event(actual,A,see)"),
    };
    let header = include_str!("../../../tests/certify-one/doc/pl.txt.in")
        .split_once("guideline_document(")
        .unwrap()
        .0
        .replace("fx-doc", &id);
    let mut bytes = format!("{header}{}% S1: World.\n{body}.\n", record(&id)).into_bytes();
    if cell == Broken {
        bytes.pop();
    }
    Some(bytes)
}

type Row = (u8, Vec<u8>, Vec<u8>);
fn row(o: EOut) -> Row {
    (o.rc, o.out, o.err)
}
fn ok(bytes: impl AsRef<[u8]>) -> Row {
    (0, bytes.as_ref().to_vec(), vec![])
}
fn reject(rc: u8, why: &str) -> Row {
    let class = match rc {
        1 => "proof",
        2 => "check_load",
        3 => "indeterminate",
        _ => unreachable!(),
    };
    (
        rc,
        vec![],
        format!("ace_to_pl_error({class},{why}).\n").into_bytes(),
    )
}
fn manifest_error(why: &str) -> Row {
    reject(
        2,
        &format!(
            "error(aggregate_manifest({why}),context(:(ace_to_pl,/(aggregate_read_manifest,3)),m))"
        ),
    )
}
fn src(cell: Option<&[u8]>) -> ESrc {
    match cell {
        None => ESrc::Missing,
        Some(bytes) => match std::str::from_utf8(bytes) {
            Ok(_) => ESrc::Bytes(bytes.to_vec()),
            Err(e) => ESrc::Bad(e.valid_up_to()),
        },
    }
}

#[derive(Clone, Copy, Debug)]
enum Query {
    Off,
    Valid,
    Malformed,
    Foreign,
    Missing,
    Bad,
}
const QUESTIONS: [Query; 6] = [
    Query::Off,
    Query::Valid,
    Query::Malformed,
    Query::Foreign,
    Query::Missing,
    Query::Bad,
];
impl Query {
    fn bytes(self) -> Option<Vec<u8>> {
        match self {
            Self::Off | Self::Missing => None,
            Self::Bad => Some(b"abc\xff".to_vec()),
            Self::Malformed => Some(b"bad".to_vec()),
            Self::Valid => Some(QUESTION.as_bytes().to_vec()),
            Self::Foreign => Some(
                QUESTION
                    .replace("guideline_property(actual,d0,seen,pos)", "foreign(a)")
                    .into_bytes(),
            ),
        }
    }
    fn refusal(self) -> Option<Row> {
        Some(reject(
            2,
            match self {
                Self::Off | Self::Valid => return None,
                Self::Missing => "unreadable",
                Self::Bad => {
                    "error(syntax_error(invalid_utf8),context(:(ace_to_pl,/(read_utf8_input,3)),byte_offset(3)))"
                }
                Self::Malformed => "query_file(noncanonical)",
                Self::Foreign => "query_file(goal_foreign(foreign,1))",
            },
        ))
    }
}

#[derive(Debug)]
struct World(Vec<Cell>);

impl World {
    // Each duplicate has its own original. Two faults in either order stay independent.
    fn new(cells: &[Cell]) -> Self {
        let mut rows = vec![];
        for &c in cells {
            if matches!(c, RepeatName | RepeatPath) {
                rows.push(Clean);
            }
            rows.push(c);
        }
        Self(rows)
    }
    fn files(&self) -> Vec<(String, Option<Vec<u8>>)> {
        let mut files = vec![];
        for (i, &c) in self.0.iter().enumerate() {
            let name = i - usize::from(matches!(c, RepeatPath | RepeatName));
            let path = i - usize::from(c == RepeatPath);
            files.push((format!("d{path}"), pl(c, name)));
            let payload = match c {
                MissingPayload => None,
                BadPayload => Some(vec![0xff]),
                _ => Some(vec![]),
            };
            files.push((format!("p{i}"), payload));
        }
        files
    }
    fn manifest(files: &[(String, Option<Vec<u8>>)]) -> Vec<u8> {
        let text: String = files
            .as_chunks::<2>()
            .0
            .iter()
            .map(|[(pl, _), (py, _)]| format!("{pl}\t{py}\n"))
            .collect();
        text.into_bytes()
    }
    // WFC D9 and replay::assertions. Pin the bytes independently of either binding.
    fn documents_error(&self) -> Option<Row> {
        for (bad, col) in [(MissingPl, 'd'), (MissingPayload, 'p')] {
            if let Some(i) = self.0.iter().position(|&c| c == bad) {
                return Some(manifest_error(&format!("unreadable({col}{i})")));
            }
        }
        if let Some(i) = self.0.iter().position(|c| matches!(c, Broken | BadPl)) {
            return Some(reject(2, &format!("noncanonical(d{i})")));
        }
        let n = self.0.len();
        let lost = self
            .0
            .iter()
            .filter(|c| matches!(c, QueryFile | AnswersFile | RepeatPath))
            .count();
        let lost = if lost == 0 {
            self.0.iter().filter(|&&c| c == RepeatName).count()
        } else {
            lost
        };
        (lost != 0).then(|| reject(1, &format!("document_records({n},{})", n - lost)))
    }
    fn load_error(&self) -> Option<Row> {
        for (i, c) in self.0.iter().enumerate() {
            let why = match c {
                Shape => "shape",
                Safety => "safety",
                _ => continue,
            };
            return Some(reject(1, &format!("admission({why},clause(d{i},2))")));
        }
        if let Some(i) = self.0.iter().position(|&c| c == Negative) {
            return Some(reject(
                1,
                &format!("negative_cycle([edge(clause(d{i},2),naf(1,0),clause(d{i},2),neg)])"),
            ));
        }
        if let Some(i) = self.0.iter().position(|&c| c == Growth) {
            return Some(reject(
                1,
                &format!("growth_cycle([step(clause(d{i},2),item(1),[D,E])])"),
            ));
        }
        self.0
            .contains(&NumberSize)
            .then(|| reject(3, "resource(number_size)"))
    }
    fn expected(&self, q: Query) -> Option<Row> {
        self.documents_error()
            .or_else(|| q.refusal())
            .or_else(|| self.load_error())
    }
    // A common rule derives one property for each distinct event, not one per document.
    fn model(&self) -> (Vec<u8>, Row) {
        let n = self.0.len();
        let mut ids: Vec<_> = (0..n).map(|i| format!("d{i}")).collect();
        ids.sort();
        let mut text = String::new();
        if n > 0 {
            text.push_str(VERSION);
        }
        for id in &ids {
            text.push_str(&format!("guideline_event(actual,{id},see).\n"));
        }
        for id in &ids {
            text.push_str(&record(id));
        }
        for id in &ids {
            text.push_str(&format!("guideline_property(actual,{id},seen,pos).\n"));
        }
        let facts = 3 * n + usize::from(n != 0);
        (
            text.into_bytes(),
            ok(format!("ace_to_pl model ok {n} documents {facts} facts\n")),
        )
    }
}

fn load(docs: Vec<Vec<u8>>) -> Result<EWarm, Row> {
    wf_load(&docs).map_err(|o| match o {
        EWfOutcome::Refused(e) | EWfOutcome::Indeterminate(e) => row(e),
        _ => panic!("unexpected outcome after document decoding"),
    })
}

impl World {
    fn reports(&self, mut first: EWarm, mut second: EWarm) {
        let (list, meter) = self.model();
        let (hash, answers) = answer(!self.0.is_empty());
        let query = || ESrc::Bytes(QUESTION.as_bytes().to_vec());
        for (ask, count, want) in [
            (EAsk::Model(list.clone()), true, meter),
            (EAsk::Model(vec![0xff]), false, reject(1, "model(line(1))")),
            (EAsk::Admit(Some(query())), false, ok([])),
            (
                EAsk::Answers(query(), hash.into_bytes(), answers.clone()),
                false,
                ok(answers),
            ),
            (EAsk::Model(list.clone()), false, ok(list)),
        ] {
            let (next, a) = wf_report(first, &ask, count);
            first = next;
            let (next, b) = wf_report(second, &ask, count);
            second = next;
            assert_eq!(row(a), want, "wf_load {self:?}");
            assert_eq!(row(b), want, "wf_start {self:?}");
        }
    }
    // True if moving custody ahead of the documents changes the actual outcome.
    fn check(&self, q: Query, delta: (i8, i8)) -> bool {
        let files = self.files();
        let m = ESrc::Bytes(Self::manifest(&files));
        let cells = |column: usize, change: i8| {
            let mut v: Vec<_> = files
                .iter()
                .skip(column)
                .step_by(2)
                .map(|(_, b)| src(b.as_deref()))
                .collect();
            match change {
                -1 => {
                    v.pop().unwrap();
                }
                0 => (),
                1 => v.push(ESrc::Bad(0)),
                _ => unreachable!(),
            }
            v
        };
        let pls = cells(0, delta.0);
        let pys = cells(1, delta.1);
        let query = (!matches!(q, Query::Off)).then(|| src(q.bytes().as_deref()));
        let context = format!("{self:?} q={q:?} cells={delta:?}");
        let docs = wf_documents(b"m", &m, &pls, &pys).map_err(row);
        let doc_err = if delta == (0, 0) {
            self.documents_error()
        } else {
            Some(reject(3, "internal(unsettled)"))
        };
        assert_eq!(
            docs.as_ref().err(),
            doc_err.as_ref(),
            "wf_documents {context}"
        );
        let custody = query.as_ref().and_then(wf_custody).map(row);
        assert_eq!(custody, q.refusal(), "wf_custody {context}");
        let staged = docs.and_then(|docs| {
            assert_eq!(docs.len(), self.0.len());
            for (doc, (_, bytes)) in docs.iter().zip(files.iter().step_by(2)) {
                assert_eq!(Some(doc), bytes.as_ref(), "document order {context}");
            }
            if let Some(why) = custody.clone() {
                return Err(why);
            }
            load(docs)
        });
        let direct = wf_start(b"m", &m, pls, pys, &query).map_err(row);
        let expected = doc_err
            .clone()
            .or_else(|| q.refusal())
            .or_else(|| self.load_error());
        assert_eq!(staged.as_ref().err(), expected.as_ref(), "staged {context}");
        assert_eq!(
            direct.as_ref().err(),
            expected.as_ref(),
            "wf_start {context}"
        );
        let plant = custody.or(doc_err).or_else(|| self.load_error());
        let killed = plant.as_ref() != direct.as_ref().err();
        if let (Ok(first), Ok(second)) = (staged, direct) {
            self.reports(first, second);
        }
        killed
    }
}

#[test]
fn single_faults_and_queries() {
    for q in QUESTIONS {
        World::new(&[]).check(q, (0, 0));
        World::new(&[Clean]).check(q, (0, 0));
        for fault in FAULTS {
            for i in 0..3 {
                let mut cells = [Clean; 3];
                cells[i] = fault;
                World::new(&cells).check(q, (0, 0));
            }
        }
    }
}

#[test]
fn ordered_fault_pairs() {
    let mut killed = 0;
    let mut cases = 0;
    for x in FAULTS {
        for y in FAULTS {
            if x == y {
                continue;
            }
            let w = World::new(&[x, Clean, y]);
            for q in QUESTIONS {
                killed += usize::from(w.check(q, (0, 0)));
                cases += 1;
            }
        }
    }
    eprintln!("{cases} ordered worlds, {killed} custody-first disagreements");
    assert_eq!(cases, 14 * 13 * 6);
    assert!(killed > 0);
}

#[test]
fn cell_counts_precede_other_faults() {
    for fault in FAULTS.into_iter().chain([Clean]) {
        for w in [World::new(&[fault, Clean]), World::new(&[Clean, fault])] {
            for q in [Query::Off, Query::Malformed] {
                for pl in -1..=1 {
                    for py in -1..=1 {
                        w.check(q, (pl, py));
                    }
                }
            }
        }
    }
    for change in [(1, 0), (0, 1), (1, 1)] {
        for q in [Query::Off, Query::Malformed] {
            World::new(&[]).check(q, change);
        }
    }
}

#[test]
fn manifest_before_columns_and_custody() {
    for (m, want) in [
        (ESrc::Missing, reject(2, "unreadable")),
        (ESrc::Bad(3), Query::Bad.refusal().unwrap()),
        (
            ESrc::Bytes(b"d\tp".to_vec()),
            manifest_error("missing_final_newline"),
        ),
        (
            ESrc::Bytes(b"d\tp\nbroken\n".to_vec()),
            manifest_error("line(broken)"),
        ),
    ] {
        for n in 0..=2 {
            let pl = (0..n).map(|_| ESrc::Missing).collect();
            let py = vec![];
            let q = Some(ESrc::Bytes(vec![]));
            let staged = wf_documents(b"m", &m, &pl, &py).err().map(row);
            let direct = wf_start(b"m", &m, pl, py, &q).err().map(row);
            assert_eq!(staged.as_ref(), Some(&want));
            assert_eq!(direct.as_ref(), Some(&want));
        }
    }
}

#[test]
fn repeated_path_uses_first_cell_only_after_readability() {
    let w = World::new(&[RepeatPath]);
    let m = ESrc::Bytes(World::manifest(&w.files()));
    for i in 0..2 {
        for fault in [Clean, BadPl, MissingPl] {
            let mut cells = vec![
                ESrc::Bytes(pl(Clean, 0).unwrap()),
                ESrc::Bytes(pl(Clean, 1).unwrap()),
            ];
            cells[i] = src(pl(fault, i).as_deref());
            let pys = vec![ESrc::Bad(0), ESrc::Bad(3)];
            let q = Some(ESrc::Missing);
            let want = if fault == MissingPl {
                manifest_error("unreadable(d0)")
            } else if fault == BadPl && i == 0 {
                reject(2, "noncanonical(d0)")
            } else {
                reject(1, "document_records(2,1)")
            };
            let staged = wf_documents(b"m", &m, &cells, &pys).err().map(row);
            let direct = wf_start(b"m", &m, cells, pys, &q).err().map(row);
            assert_eq!(staged.as_ref(), Some(&want));
            assert_eq!(direct.as_ref(), Some(&want));
        }
    }
}

#[test]
fn successful_handles_and_opaque_payloads() {
    prop::check(
        48,
        proptest::collection::vec(proptest::bool::ANY, 0..17),
        |opaque| {
            let cells: Vec<_> = opaque
                .into_iter()
                .map(|bad| if bad { BadPayload } else { Clean })
                .collect();
            let world = World::new(&cells);
            for q in [Query::Off, Query::Valid] {
                world.check(q, (0, 0));
            }
            Ok(())
        },
    );
}

struct Stage(PathBuf);
impl Drop for Stage {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
impl Stage {
    fn new(w: &World) -> Self {
        static SERIAL: AtomicUsize = AtomicUsize::new(0);
        let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
            "kcm-{}-{}",
            std::process::id(),
            SERIAL.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        let files = w.files();
        fs::write(root.join("m"), World::manifest(&files)).unwrap();
        for (name, contents) in files {
            if let Some(bytes) = contents {
                fs::write(root.join(name), bytes).unwrap();
            }
        }
        let sentinel = root.join("probe");
        fs::write(&sentinel, b"#!/bin/sh\n: > \"$0.ran\"\nexit 97\n").unwrap();
        fs::set_permissions(&sentinel, fs::Permissions::from_mode(0o700)).unwrap();
        Self(root)
    }
    #[track_caller]
    fn expect(&self, w: &World, mode: &str, extra: &str, want: Row) {
        let bin = std::env::var_os("CKC_KCM_TEST_BIN")
            .map(PathBuf::from)
            .unwrap_or_else(|| env!("CARGO_BIN_EXE_ckc").into());
        let output = Command::new(bin.canonicalize().unwrap())
            .current_dir(&self.0)
            .args(["v1", mode, "m", extra])
            .env_remove("CKC_MODEL_DEADLINE_S")
            .env("SWIPL", self.0.join("probe"))
            .output()
            .unwrap();
        let got = (
            u8::try_from(output.status.code().unwrap()).unwrap(),
            output.stdout,
            output.stderr,
        );
        assert_eq!(got, want, "{mode} {extra}: {w:?}");
        assert!(
            !self.0.join("probe.ran").try_exists().unwrap(),
            "unexpected producer: {w:?}"
        );
    }
    fn readable_list(&self, w: &World) {
        let (bytes, want) = match w.expected(Query::Off) {
            Some(e) => (vec![], e),
            None => w.model(),
        };
        fs::write(self.0.join("list"), bytes).unwrap();
        self.expect(w, "model-check", "list", want);
    }
}

#[test]
fn command_list_precedence() {
    let check = |w: World| {
        let s = Stage::new(&w);
        let first = w.documents_error();
        fs::create_dir(s.0.join("directory")).unwrap();
        for file in ["missing", "directory"] {
            s.expect(
                &w,
                "model-check",
                file,
                first.clone().unwrap_or_else(|| reject(2, "unreadable")),
            );
        }
        fs::File::create(s.0.join("large"))
            .unwrap()
            .set_len(LIST_CAP + 1)
            .unwrap();
        s.expect(
            &w,
            "model-check",
            "large",
            first.unwrap_or_else(|| reject(3, "resource(memory)")),
        );
        s.readable_list(&w);
    };
    check(World::new(&[]));
    check(World::new(&[Clean, Clean, Clean]));
    for c in FAULTS {
        for cells in [[c, Clean, Clean], [Clean, c, Clean], [Clean, Clean, c]] {
            check(World::new(&cells));
        }
    }
}

#[test]
fn command_question_precedence() {
    for c in FAULTS.into_iter().chain([Clean]) {
        for w in [World::new(&[c, Clean]), World::new(&[Clean, c])] {
            let s = Stage::new(&w);
            for q in QUESTIONS.into_iter().skip(1) {
                let Some(want) = w.expected(q) else { continue }; // Only pre-producer rows.
                let name = format!("q{q:?}");
                if let Some(bytes) = q.bytes() {
                    fs::write(s.0.join(&name), bytes).unwrap();
                }
                s.expect(&w, "model", &name, want);
            }
        }
    }
}

#[test]
fn pre_unit_rows_for_both_document_orders() {
    for x in FAULTS {
        for y in FAULTS {
            if x == y {
                continue;
            }
            let w = World::new(&[x, Clean, y]);
            Stage::new(&w).readable_list(&w);
        }
    }
}
