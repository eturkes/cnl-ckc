use ckc_kernel::{
    EMcBinding, EMcCertificate, EMcClaim, EMcInput, EMcItem, EMcOutcome, EMcReason, EMcStage, EOut,
    ESrc, EV1Verdict, contract,
};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Read;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

pub const ID: &[u8] = b"mp-unit\0root";
pub const USAGE: &str = "usage: ckc v1 <check|render> <pl> | ckc v1 <aggregate-check|recursion-check> <manifest> | ckc v1 answer <manifest> <query.pl> | ckc v1 trace <manifest> <query.pl> <answers.pl> | ckc v1 trace-check <manifest> <query.pl> <answers.pl> <traces.pl> | ckc v1 model <manifest> [<query.pl>] | ckc v1 model-check <manifest> <model> <certificate>\n";
pub const INDICATORS: [(&str, usize); 22] = [
    ("guideline_schema_version", 1),
    ("guideline_document", 4),
    ("guideline_entity", 4),
    ("guideline_cardinality", 5),
    ("guideline_event", 3),
    ("guideline_arg", 4),
    ("guideline_pp", 4),
    ("guideline_property", 4),
    ("guideline_operator", 3),
    ("guideline_interval", 6),
    ("guideline_recurrence", 4),
    ("guideline_frequency", 5),
    ("guideline_order", 4),
    ("guideline_recurrence_window", 7),
    ("guideline_range", 3),
    ("guideline_grade", 5),
    ("guideline_preference", 4),
    ("guideline_qualifier", 4),
    ("guideline_unit", 3),
    ("guideline_exclusion", 1),
    ("guideline_supersession", 4),
    ("guideline_evaluation_date", 1),
];

pub fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}
pub fn program() -> PathBuf {
    std::env::var_os("CKC_MP_TEST_BIN")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_BIN_EXE_ckc")))
}
pub fn hash(b: &[u8]) -> String {
    Sha256::digest(b)
        .iter()
        .map(|v| format!("{v:02x}"))
        .collect()
}
pub fn quote(s: &str) -> String {
    if !s.is_empty()
        && s.as_bytes()[0].is_ascii_lowercase()
        && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
    {
        s.to_owned()
    } else {
        format!("'{}'", s.replace('\\', "\\\\").replace('\'', "\\'"))
    }
}
pub fn qpath(p: &Path) -> String {
    quote(p.to_str().unwrap())
}
pub fn entity(t: &str, noun: &str) -> String {
    format!("guideline_entity(actual,{t},{noun},countable)")
}
pub fn record(id: &str) -> String {
    format!(
        "guideline_document({},ace_sha256('{}'),ulex(none),vocabulary(none))",
        quote(id),
        "0".repeat(64)
    )
}
// Clause writer's numbervars order; singleton positions print `_` (contract sgw).
fn clause_variables(line: &str) -> String {
    let b = line.as_bytes();
    let mut spans = vec![];
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'\'' {
            i += 1;
            while i < b.len() {
                if b[i] == b'\\' {
                    i += 2;
                } else if b[i] == b'\'' {
                    i += 1;
                    break;
                } else {
                    i += 1;
                }
            }
        } else if b[i].is_ascii_alphabetic() || b[i] == b'_' {
            let start = i;
            i += 1;
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
                i += 1;
            }
            if b[start].is_ascii_uppercase() {
                spans.push((start, i));
            }
        } else {
            i += 1;
        }
    }
    let mut counts = BTreeMap::new();
    let mut ids = BTreeMap::new();
    for (a, z) in &spans {
        *counts.entry(&line[*a..*z]).or_insert(0) += 1;
        let n = ids.len();
        ids.entry(&line[*a..*z]).or_insert(n);
    }
    let mut out = String::new();
    let mut at = 0;
    for (a, z) in spans {
        out.push_str(&line[at..a]);
        let name = &line[a..z];
        if counts[name] == 1 {
            out.push('_');
        } else {
            let n = ids[name];
            out.push(char::from(b'A' + (n % 26) as u8));
            if n >= 26 {
                out.push_str(&(n / 26).to_string());
            }
        }
        at = z;
    }
    out.push_str(&line[at..]);
    out
}
pub fn document(id: &str, lines: &[String]) -> Vec<u8> {
    assert!(!lines.is_empty(), "wf_doc requires a nonempty bundle");
    let mut s = format!(
        "% {id}.pl compiled from ACE by ace_to_pl; regenerate via ckc compile; do not edit.\n"
    );
    for (name, arity) in INDICATORS {
        s.push_str(&format!(
            ":- multifile({name}/{arity}).\n:- discontiguous({name}/{arity}).\n"
        ));
    }
    s.push_str(&format!("guideline_schema_version(2).\n{}.\n", record(id)));
    s.push_str("% S1: MP contract fixture.\n");
    for l in lines {
        s.push_str(&clause_variables(l));
        s.push_str(".\n");
    }
    let b = s.into_bytes();
    canonical(&b);
    b
}
pub fn clauses(b: &[u8]) -> Vec<String> {
    std::str::from_utf8(b)
        .unwrap()
        .lines()
        .filter(|l| !l.starts_with('%') && !l.starts_with(":-") && !l.is_empty())
        .map(|l| l.strip_suffix('.').unwrap().to_owned())
        .collect()
}
#[track_caller]
pub fn canonical(b: &[u8]) {
    if let EV1Verdict::Reject { at } = contract::v1_check(b) {
        panic!(
            "fixture is not canonical at {at}: {}",
            String::from_utf8_lossy(b)
        );
    }
}
pub fn query(goal: &str, rows: &str) -> Vec<u8> {
    let s = format!(
        "% q compiled from ACE question by ace_to_pl question mode; do not edit.\n'$guideline_query'(v2,q,ace_sha256('{}'),ulex(none),vocabulary(none)).\n% Q1: Which MP values hold?\n'$guideline_query_projection'(goal({goal}),answers({rows})).\n",
        "0".repeat(64)
    );
    canonical(s.as_bytes());
    s.into_bytes()
}
pub fn answers(q: &[u8], result: &[u8]) -> Vec<u8> {
    format!("% q answered against the loaded composition by ckc queries; do not edit.\n'$guideline_answers'(v1,q,query_sha256({}),result({})).\n", quote(&hash(q)), std::str::from_utf8(result).unwrap()).into_bytes()
}

#[derive(Clone, Debug)]
pub struct Claim {
    pub fact: String,
    pub clause: usize,
    pub valuation: Vec<(usize, String)>,
    pub level: u64,
}
impl Claim {
    pub fn fact(f: &str, clause: usize) -> Self {
        Self {
            fact: f.into(),
            clause,
            valuation: vec![],
            level: 0,
        }
    }
    fn exec(&self) -> EMcClaim {
        EMcClaim {
            fact: self.fact.as_bytes().to_vec(),
            clause: self.clause,
            valuation: self
                .valuation
                .iter()
                .map(|(i, t)| EMcBinding {
                    var: *i,
                    term: t.as_bytes().to_vec(),
                })
                .collect(),
            level: self.level,
        }
    }
}
#[derive(Clone, Debug)]
pub struct Case {
    pub docs: Vec<Vec<u8>>,
    pub facts: Vec<Vec<u8>>,
    pub patient: usize,
    pub identity: Vec<u8>,
    pub cert_id: Vec<u8>,
    pub model: Vec<String>,
    pub claims: Vec<Claim>,
}
impl Case {
    pub fn empty() -> Self {
        Self {
            docs: vec![],
            facts: vec![],
            patient: 0,
            identity: ID.to_vec(),
            cert_id: ID.to_vec(),
            model: vec![],
            claims: vec![],
        }
    }
    pub fn raw(id: &str, lines: &[&str]) -> Self {
        let mut c = Self::empty();
        c.docs.push(document(
            id,
            &lines.iter().map(|s| (*s).into()).collect::<Vec<_>>(),
        ));
        c.patient = 1;
        c
    }
    pub fn fact_doc(id: &str, lines: &[String]) -> Self {
        let mut c = Self::empty();
        c.add_fact_doc(id, lines);
        c.patient = c.docs.len();
        c
    }
    pub fn add_fact_doc(&mut self, id: &str, lines: &[String]) {
        let start = self.all_ids().len();
        // wf_doc requires a nonempty bundle. An unsupported positive loop contributes no fact.
        let fallback = vec![
            "guideline_exclusion(mp_empty_document) :- guideline_exclusion(mp_empty_document)"
                .into(),
        ];
        let d = document(id, if lines.is_empty() { &fallback } else { lines });
        for (i, f) in clauses(&d).into_iter().enumerate() {
            if !f.contains(" :- ") {
                self.add_fact(&f, start + i);
            }
        }
        self.docs.push(d);
    }
    pub fn add_fact(&mut self, f: &str, id: usize) {
        if !self.model.iter().any(|t| t == f) {
            self.model.push(f.into());
            self.claims.push(Claim::fact(f, id));
        }
    }
    pub fn add_derived(&mut self, f: &str, id: usize, level: u64, valuation: Vec<(usize, String)>) {
        assert!(!self.model.iter().any(|t| t == f));
        self.model.push(f.into());
        self.claims.push(Claim {
            fact: f.into(),
            clause: id,
            level,
            valuation,
        });
    }
    pub fn all_ids(&self) -> Vec<usize> {
        (0..self.docs.iter().map(|d| clauses(d).len()).sum::<usize>() + self.facts.len()).collect()
    }
    pub fn model_bytes(&self) -> Vec<Vec<u8>> {
        self.model.iter().map(|f| f.as_bytes().to_vec()).collect()
    }
    pub fn cert(&self) -> EMcCertificate {
        EMcCertificate {
            identity: self.cert_id.clone(),
            claims: self.claims.iter().map(Claim::exec).collect(),
        }
    }
    pub fn check(&self) -> Result<EMcOutcome, EMcInput> {
        contract::mc_check_model(
            &self.docs,
            &self.facts,
            self.patient,
            &self.identity,
            &None,
            &self.model_bytes(),
            &self.cert(),
        )
    }
    pub fn mc_answer(&self, q: &[u8]) -> Result<EMcOutcome, EMcInput> {
        contract::mc_answer(
            &self.docs,
            &self.facts,
            self.patient,
            &self.identity,
            &self.all_ids(),
            &self.model_bytes(),
            &self.cert(),
            &ESrc::Bytes(q.to_vec()),
        )
    }
    pub fn mp_check(&self) -> Result<EOut, EMcInput> {
        contract::mp_model_check(
            &self.docs,
            &self.facts,
            self.patient,
            &self.identity,
            &self.model_bytes(),
            &self.cert(),
        )
    }
    pub fn mp_model(&self) -> Result<EOut, EMcInput> {
        contract::mp_model(
            &self.docs,
            &self.facts,
            self.patient,
            &self.identity,
            &self.model_bytes(),
            &self.cert(),
        )
    }
    pub fn mp_answer(&self, q: &[u8]) -> Result<EOut, EMcInput> {
        contract::mp_answer(
            &self.docs,
            &self.facts,
            self.patient,
            &self.identity,
            &self.all_ids(),
            &self.model_bytes(),
            &self.cert(),
            &ESrc::Bytes(q.to_vec()),
            hash(q).as_bytes(),
        )
    }
    pub fn position(&self, f: &str) -> usize {
        self.claims.iter().position(|c| c.fact == f).unwrap()
    }
    pub fn remove(&mut self, f: &str) {
        self.model.retain(|v| v != f);
        self.claims.retain(|v| v.fact != f);
    }
    pub fn clause_ref(&self, doc: usize, ordinal: usize) -> String {
        let id = if doc == self.docs.len() {
            String::new()
        } else {
            let rec = clauses(&self.docs[doc])[1].clone();
            rec.strip_prefix("guideline_document(")
                .unwrap()
                .split(',')
                .next()
                .unwrap()
                .to_owned()
        };
        format!(
            "clause({},{ordinal})",
            if id.is_empty() { "''" } else { &id }
        )
    }
    pub fn dense_ref(&self, id: usize) -> String {
        let mut rest = id;
        for (d, bytes) in self.docs.iter().enumerate() {
            let n = clauses(bytes).len();
            if rest < n {
                return self.clause_ref(d, rest);
            }
            rest -= n;
        }
        assert!(rest < self.facts.len());
        self.clause_ref(self.docs.len(), rest)
    }
}
pub fn chain() -> Case {
    let p = entity("a", "p");
    let mut c = Case::fact_doc("mp", std::slice::from_ref(&p));
    c.docs[0] = document(
        "mp",
        &[
            p,
            "guideline_entity(actual,A,q,countable) :- guideline_entity(actual,A,p,countable)"
                .into(),
            "guideline_entity(actual,A,r,countable) :- guideline_entity(actual,A,q,countable)"
                .into(),
        ],
    );
    c.add_derived(&entity("a", "q"), 3, 1, vec![(0, "a".into())]);
    c.add_derived(&entity("a", "r"), 4, 2, vec![(0, "a".into())]);
    c
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Bytes {
    pub rc: u8,
    pub out: Vec<u8>,
    pub err: Vec<u8>,
}
impl Bytes {
    pub fn ok(out: impl AsRef<[u8]>) -> Self {
        Self {
            rc: 0,
            out: out.as_ref().to_vec(),
            err: vec![],
        }
    }
    pub fn error(rc: u8, class: &str, detail: &str) -> Self {
        Self {
            rc,
            out: vec![],
            err: format!("ace_to_pl_error({class},{detail}).\n").into_bytes(),
        }
    }
    pub fn from(o: EOut) -> Self {
        eprintln!(
            "MP-OBS kernel rc={} out={:?} err1={:?}",
            o.rc,
            o.out,
            first(&o.err)
        );
        Self {
            rc: o.rc,
            out: o.out,
            err: o.err,
        }
    }
}
#[track_caller]
pub fn mp_bytes(r: Result<EOut, EMcInput>) -> Bytes {
    match r {
        Ok(o) => Bytes::from(o),
        Err(e) => panic!("MP returned undecodable input: {}", input_name(e)),
    }
}
pub fn input_name(e: EMcInput) -> String {
    match e {
        EMcInput::Query(o) => format!("Query({:?})", Bytes::from(o)),
        EMcInput::Document(n) => format!("Document({n})"),
        EMcInput::Fact(n) => format!("Fact({n})"),
        EMcInput::ModelLine(n) => format!("ModelLine({n})"),
        EMcInput::Claim(n) => format!("Claim({n})"),
    }
}
// MC has no admission-kind tag. Each fixture supplies its contract-derived shape/safety/G3 kind.
pub fn render_mc(c: &Case, r: Result<EMcOutcome, EMcInput>, admission: &str) -> Bytes {
    match r {
        Ok(EMcOutcome::Verified) => Bytes::ok(format!(
            "ace_to_pl model ok {} documents {} facts\n",
            c.docs.len(),
            c.model.iter().collect::<BTreeSet<_>>().len()
        )),
        Ok(EMcOutcome::VerifiedResult(_)) => panic!("answer rendering requires the raw question"),
        Ok(EMcOutcome::Indeterminate(k)) => Bytes::error(
            3,
            "indeterminate",
            &format!(
                "resource({})",
                match k {
                    EMcReason::TermSize => "term_size",
                    EMcReason::NumberSize => "number_size",
                    EMcReason::Memory => "memory",
                    EMcReason::Deadline => "deadline",
                }
            ),
        ),
        Ok(EMcOutcome::Refused(stage, item)) => {
            let detail = match (stage, item) {
                (EMcStage::Admission, EMcItem::Clause { doc, ordinal }) => {
                    let cr = c.clause_ref(doc, ordinal);
                    if admission == "namespace" {
                        format!("namespace_collision({cr})")
                    } else {
                        format!("admission({admission},{cr})")
                    }
                }
                (EMcStage::Question, EMcItem::Goal(n)) => format!("question(goal({n}))"),
                (EMcStage::Question, EMcItem::Row(n)) => format!("question(row({n}))"),
                (EMcStage::Identity, EMcItem::Composition) => "identity(composition)".into(),
                (EMcStage::Coverage, EMcItem::Fact(f)) => {
                    format!("coverage(fact({}))", String::from_utf8(f).unwrap())
                }
                (EMcStage::Coverage, EMcItem::ClaimAt(k)) => format!("coverage(claim({}))", k + 1),
                (EMcStage::Claim, EMcItem::ClaimAt(k)) => format!("claim({})", k + 1),
                (EMcStage::Closure, EMcItem::Derivable { clause, head }) => format!(
                    "closure({},{})",
                    c.dense_ref(clause),
                    String::from_utf8(head).unwrap()
                ),
                _ => panic!("MC returned a stage/item pair outside contract D9"),
            };
            Bytes::error(1, "proof", &detail)
        }
        Err(e) => panic!("MC fixture did not decode: {}", input_name(e)),
    }
}
#[track_caller]
pub fn verified(c: &Case) {
    assert!(
        matches!(c.check(), Ok(EMcOutcome::Verified)),
        "independent fixture control: MC did not verify"
    );
}

static NEXT: AtomicU64 = AtomicU64::new(0);
pub struct Sandbox {
    pub dir: PathBuf,
}
impl Sandbox {
    pub fn new(label: &str) -> Self {
        let base = root().join("rust/target/mp-unit");
        fs::create_dir_all(&base).unwrap();
        let dir = base.join(format!(
            "{}-{}-{label}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&dir).unwrap();
        fs::create_dir(dir.join("tmp")).unwrap();
        fs::create_dir(dir.join("empty-path")).unwrap();
        Self { dir }
    }
    pub fn file(&self, name: &str, b: impl AsRef<[u8]>) -> PathBuf {
        let p = self.dir.join(name);
        fs::write(&p, b).unwrap();
        p
    }
    pub fn hook(&self, name: &str, probe: &str, body: &str) -> PathBuf {
        let p = self.file(
            name,
            format!("#!/bin/sh\nif [ \"${{1-}}\" = --version ]; then\n{probe}\nfi\n{body}\n"),
        );
        fs::set_permissions(&p, fs::Permissions::from_mode(0o700)).unwrap();
        p
    }
    pub fn pin_hook(&self, body: &str) -> PathBuf {
        self.hook(
            "swipl-hook",
            "printf 'SWI-Prolog version 10.0.2 for x86_64-linux\\n'; exit 0",
            body,
        )
    }
    pub fn manifest(&self, docs: &[Vec<u8>]) -> PathBuf {
        let payload = self.file("payload", b"opaque readable payload\n");
        let mut m = String::new();
        for (i, d) in docs.iter().enumerate() {
            let p = self.file(&format!("doc-{i}.pl"), d);
            m.push_str(&format!("{}\t{}\n", p.display(), payload.display()));
        }
        self.file("manifest.tsv", m)
    }
    pub fn command(&self, args: &[String]) -> Command {
        let mut cmd = Command::new(program());
        cmd.args(args)
            .current_dir(&self.dir)
            .env_remove("SWIPL")
            .env_remove("CKC_MODEL_CAPTURE")
            .env_remove("CKC_MODEL_DEADLINE_S")
            .env("LANG", "C.UTF-8")
            .env("LC_ALL", "C.UTF-8")
            .env("TMPDIR", self.dir.join("tmp"))
            .env("MP_TEST_ROOT", &self.dir)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .process_group(0);
        cmd
    }
    pub fn model_args(&self, docs: &[Vec<u8>]) -> Vec<String> {
        vec![
            "v1".into(),
            "model".into(),
            self.manifest(docs).display().to_string(),
        ]
    }
    pub fn snapshot(&self) -> BTreeSet<String> {
        fs::read_dir(&self.dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect()
    }
    #[track_caller]
    pub fn confined(&self, before: &BTreeSet<String>, captures: &[String]) {
        let now = self.snapshot();
        let mut allowed = before.clone();
        allowed.extend(captures.iter().cloned());
        allowed.extend(
            [
                "hook.info",
                "hook.pids",
                "probe.called",
                "producer.called",
                "scratch.path",
                "hook.argv",
            ]
            .map(str::to_owned),
        );
        assert!(
            now.is_subset(&allowed),
            "unexpected cwd entries: {:?}",
            now.difference(&allowed).collect::<Vec<_>>()
        );
        assert_eq!(
            fs::read_dir(self.dir.join("tmp")).unwrap().count(),
            0,
            "ckc scratch remains"
        );
    }
}
impl Drop for Sandbox {
    fn drop(&mut self) {
        // The harness also reaps planted groups on a failing test; this is outside ckc's credit.
        if let Ok(text) = fs::read_to_string(self.dir.join("hook.pids")) {
            for pid in text
                .split_whitespace()
                .filter_map(|s| s.parse::<u32>().ok())
            {
                let _ = Command::new("/bin/kill")
                    .args(["-KILL", "--", &format!("-{pid}")])
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status();
                let _ = Command::new("/bin/kill")
                    .args(["-KILL", "--", &pid.to_string()])
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status();
            }
        }
        let _ = fs::remove_dir_all(&self.dir);
    }
}
pub fn first(b: &[u8]) -> Vec<u8> {
    let n = b
        .iter()
        .position(|x| *x == b'\n')
        .map_or(b.len(), |i| i + 1);
    b[..n].to_vec()
}
pub fn signature(o: &Output) -> (Option<i32>, Option<i32>, Vec<u8>, Vec<u8>) {
    (
        o.status.code(),
        o.status.signal(),
        o.stdout.clone(),
        first(&o.stderr),
    )
}
pub fn describe(o: &Output) -> String {
    format!(
        "rc={:?} signal={:?} out={} B first={:?}",
        o.status.code(),
        o.status.signal(),
        o.stdout.len(),
        String::from_utf8_lossy(&first(&o.stderr))
    )
}
#[track_caller]
pub fn exact(o: &Output, rc: i32, err: &str) {
    eprintln!("MP-OBS cli {:?}", signature(o));
    assert_eq!(o.status.code(), Some(rc), "{}", describe(o));
    assert!(o.stdout.is_empty(), "{}", describe(o));
    assert_eq!(first(&o.stderr), err.as_bytes(), "{}", describe(o));
}
pub struct Running {
    child: Option<Child>,
}
impl Running {
    pub fn start(cmd: &mut Command) -> Self {
        Self {
            child: Some(cmd.spawn().unwrap()),
        }
    }
    pub fn id(&self) -> u32 {
        self.child.as_ref().unwrap().id()
    }
    pub fn stdout(&mut self) -> std::process::ChildStdout {
        self.child.as_mut().unwrap().stdout.take().unwrap()
    }
    pub fn poll(&mut self) -> Option<std::process::ExitStatus> {
        self.child.as_mut().unwrap().try_wait().unwrap()
    }
    pub fn finish(mut self, limit: Duration) -> Output {
        let child = self.child.as_mut().unwrap();
        let stdout = child.stdout.take();
        let stderr = child.stderr.take();
        let out = std::thread::spawn(move || {
            let mut b = vec![];
            if let Some(mut p) = stdout {
                p.read_to_end(&mut b).unwrap();
            }
            b
        });
        let err = std::thread::spawn(move || {
            let mut b = vec![];
            if let Some(mut p) = stderr {
                p.read_to_end(&mut b).unwrap();
            }
            b
        });
        let start = Instant::now();
        let status = loop {
            if let Some(s) = child.try_wait().unwrap() {
                break s;
            }
            assert!(
                start.elapsed() < limit,
                "harness timeout; ckc exceeded {:?}",
                limit
            );
            std::thread::sleep(Duration::from_millis(5));
        };
        self.child.take();
        Output {
            status,
            stdout: out.join().unwrap(),
            stderr: err.join().unwrap(),
        }
    }
}
impl Drop for Running {
    fn drop(&mut self) {
        if let Some(c) = &mut self.child {
            let _ = Command::new("/bin/kill")
                .args(["-KILL", "--", &format!("-{}", c.id())])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
            let _ = c.kill();
            let _ = c.wait();
        }
    }
}
pub fn run(cmd: &mut Command) -> Output {
    let target = cmd.get_program() == program().as_os_str() || cmd.get_program() == "/bin/bash";
    let footprint = if target {
        cmd.get_current_dir().map(|cwd| {
            let mut allowed = inventory(cwd);
            allowed.extend(
                [
                    "hook.info",
                    "hook.pids",
                    "probe.called",
                    "producer.called",
                    "scratch.path",
                    "hook.argv",
                ]
                .map(str::to_owned),
            );
            let capture = cmd
                .get_envs()
                .find_map(|(k, v)| (k == "CKC_MODEL_CAPTURE").then_some(v).flatten());
            if let Some(name) = capture
                .and_then(|p| Path::new(p).strip_prefix(cwd).ok())
                .and_then(|p| p.components().next())
            {
                allowed.insert(name.as_os_str().to_string_lossy().into_owned());
            }
            let tmp = cmd
                .get_envs()
                .find_map(|(k, v)| (k == "TMPDIR").then_some(v).flatten())
                .map(PathBuf::from);
            let tmp = tmp.filter(|p| p.is_dir()).map(|p| {
                let old = inventory(&p);
                (p, old)
            });
            (cwd.to_owned(), allowed, tmp)
        })
    } else {
        None
    };
    let o = Running::start(cmd).finish(Duration::from_secs(30));
    if target {
        eprintln!("MP-OBS cli {:?}", signature(&o));
    }
    if let Some((cwd, allowed, tmp)) = footprint {
        let now = inventory(&cwd);
        assert!(
            now.is_subset(&allowed),
            "unexpected ckc cwd entries: {:?}",
            now.difference(&allowed).collect::<Vec<_>>()
        );
        if let Some((dir, old)) = tmp {
            let now = inventory(&dir);
            assert!(
                now.is_subset(&old),
                "new scratch entries survive ckc: {:?}",
                now.difference(&old).collect::<Vec<_>>()
            );
        }
    }
    o
}
pub fn wait_for(mut condition: impl FnMut() -> bool, limit: Duration) -> bool {
    let start = Instant::now();
    loop {
        if condition() {
            return true;
        }
        if start.elapsed() >= limit {
            return false;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}
pub fn mode(p: &Path) -> u32 {
    fs::symlink_metadata(p).unwrap().mode() & 0o777
}
pub fn inventory(p: &Path) -> BTreeSet<String> {
    fs::read_dir(p)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect()
}
