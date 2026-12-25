// Contract sb2 D4 (P1, P3): `ckc bench grade` over a synthetic run of the committed plan. The good
// series passes; each rule planted alone gives the run + the series the verdict D4 names. The
// schedule, the pins + the statistics' expected values are written out here, never read from the code.
// CKC_BENCH_GRADE_TEST_BIN = another program.
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const PASS: i32 = 0;
const MISS: i32 = 1;
// A void run; for the series: no verdict.
const VOID: i32 = 3;
const HARNESS: &str = "ckc 11aa\tswipl 22bb";
const CAPSULE: &str = "memory 34359738368 swap 0 cpus 2-3,6-7 prolog 2-3,6-7";
const SHIELD: &str = "shielded\t5\t0-1,4-5\nfinal\t5\t0-1,4-5\n";
const DONE: &str = "Finished with result: success\nrc=0\n";
const SYSTEMD: &str = "Finished with result: x\nMain processes terminated with: code=";
const OOM: &str = "Finished with result: oom-kill\nrc=1\n";
const TIMEOUT: &str = "Finished with result: timeout\nrc=1\n";
const NODE: &str = "1 unit inactive";
const OTHER: &str = "0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f";
const CHECKS: [(&str, &str); 4] = [
    ("clean", "ok"),
    ("paused", NODE),
    ("held", NODE),
    ("same", "ok"),
];
// Cells of a call's line.
const KIND: usize = 2;
const PATIENT: usize = 3;
const PART: usize = 4;
const CALL_S: usize = 7;
const WAIT_S: usize = 8;
const PEAK: usize = 9;
const SAID: usize = 10;

fn root() -> PathBuf {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    here.join("../..").canonicalize().unwrap()
}
fn sha(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let digest = Sha256::digest(bytes);
    digest.iter().map(|b| format!("{b:02x}")).collect()
}
fn program() -> PathBuf {
    let given = std::env::var_os("CKC_BENCH_GRADE_TEST_BIN").map(PathBuf::from);
    given.unwrap_or_else(|| env!("CARGO_BIN_EXE_ckc").into())
}

#[derive(Clone)]
struct Row {
    id: String,
    role: String,
    instance: String,
    calls: String,
}
struct Plan {
    rows: Vec<Row>,
    // (instance, kind) → the digest of its own patient's list or answers.
    union: BTreeMap<(String, String), String>,
    // (instance, "composition" | "model:cancer") → digest.
    more: BTreeMap<(String, String), String>,
}
fn cells(file: &str) -> Vec<Vec<String>> {
    let text = fs::read_to_string(root().join("bench/sb").join(file)).unwrap();
    text.lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| l.split('\t').map(String::from).collect())
        .collect()
}
impl Plan {
    fn read() -> Self {
        let rows = cells("acceptance/series.tsv").into_iter().map(|c| {
            let [id, role, instance, calls] = <[String; 4]>::try_from(c).unwrap();
            Row {
                id,
                role,
                instance,
                calls,
            }
        });
        let union = cells("annex/run-manifest.tsv").into_iter();
        let union = union.filter(|c| c[0] == "union");
        let more = cells("acceptance/pins.tsv").into_iter();
        Self {
            rows: rows.collect(),
            union: union
                .map(|c| ((c[1].clone(), c[2].clone()), c[4].clone()))
                .collect(),
            more: more
                .map(|c| ((c[0].clone(), c[1].clone()), c[2].clone()))
                .collect(),
        }
    }
    fn row(&self, id: &str) -> &Row {
        self.rows.iter().find(|r| r.id == id).unwrap()
    }
    // The own patient's list + answers have the plain instance's digests; the question about the
    // guideline's own records has one answer whoever the patient is; the excluded patient's list has
    // its own row. Every other call = None: the kernel's verdict alone.
    fn pin(&self, instance: &str, kind: &str, patient: &str) -> Option<String> {
        if patient == "own" || kind == "q-one" {
            let plain = instance.strip_suffix("-dc").unwrap();
            let key = (plain.to_string(), kind.to_string());
            return Some(
                self.union
                    .get(&key)
                    .unwrap_or_else(|| panic!("no pin {key:?}"))
                    .clone(),
            );
        }
        let key = (instance.to_string(), format!("{kind}:{patient}"));
        self.more.get(&key).cloned()
    }
}

// (kind, patient, part) of each call: n scheduled ones, each after a call of another patient.
fn schedule(calls: &str) -> Vec<(String, String, &'static str)> {
    let mut out = Vec::new();
    for item in calls.split(',') {
        let c = item.split(':').collect::<Vec<_>>();
        let others = match c[1] {
            "own" => ["cancer", "minor"],
            "cancer" => ["minor", "own"],
            p => panic!("patient {p}"),
        };
        for i in 0..c[2].parse::<usize>().unwrap() {
            let part = if i == 0 { "first" } else { "graded" };
            out.push((c[0].into(), others[i % 2].into(), "reset"));
            out.push((c[0].into(), c[1].into(), part));
        }
    }
    out
}

// One run's directory in memory, as the harness + the series tool write it.
#[derive(Clone)]
struct Run {
    log: Vec<String>,
    unit: String,
    shield: String,
}
impl Run {
    // `scale` multiplies every call's time.
    fn good(plan: &Plan, row: &Row, scale: f64) -> Self {
        let cold = row.role == "cold";
        let calls = match cold {
            true => vec![(
                row.calls.split(':').next().unwrap().to_string(),
                "own".to_string(),
                "cold",
            )],
            false => schedule(&row.calls),
        };
        let composition = &plan.more[&(row.instance.clone(), "composition".to_string())];
        let mut log = vec![
            "start\t1".to_string(),
            format!("instance\t{}\t{composition}\t493", row.instance),
            format!("harness\t{HARNESS}"),
            "host\tload 1 1 1".into(),
            format!("capsule\t{CAPSULE}"),
        ];
        if !cold {
            log.push("ready\t120.000\t100.000\t5000000000".into());
        }
        let mut digests = Vec::new();
        for (i, (kind, patient, part)) in calls.iter().enumerate() {
            // The question over one guideline 0.04 s, beside 99 copies 0.052 s: a ratio of 1.3.
            let s = match (row.role.as_str(), kind.as_str()) {
                ("cold", _) => 900.0,
                ("base", _) => 0.04,
                (_, "model") => 20.0,
                _ => 0.052,
            };
            let s = s * scale * (1.0 + 0.01 * ((i * 7) % 5) as f64);
            log.push(format!(
                "call\t{i}\t{kind}\t{patient}\t{part}\t{:.6}\t{:.6}\t{s:.6}\t0.000000\t6000000000\tverified 5",
                0.6 * s,
                0.4 * s
            ));
            let sha = plan.pin(&row.instance, kind, patient);
            digests.push(format!(
                "digest\t{i}\t{}",
                sha.unwrap_or_else(|| "ab".repeat(32))
            ));
        }
        log.push("memory\t4000000000\t3000000000".into());
        log.append(&mut digests);
        log.push(format!("end\tcomplete {}", calls.len()));
        Self {
            log,
            unit: DONE.into(),
            shield: SHIELD.into(),
        }
    }
    fn write(&self, dir: &Path) {
        fs::create_dir_all(dir).unwrap();
        fs::write(dir.join("run.log"), self.log.join("\n") + "\n").unwrap();
        fs::write(dir.join("unit.txt"), &self.unit).unwrap();
        fs::write(dir.join("shield.tsv"), &self.shield).unwrap();
    }
    fn at(&mut self, name: &str) -> &mut String {
        let head = format!("{name}\t");
        self.log.iter_mut().find(|l| l.starts_with(&head)).unwrap()
    }
    fn set(&mut self, name: &str, rest: &str) {
        *self.at(name) = format!("{name}\t{rest}");
    }
    fn drop(&mut self, name: &str) {
        let (head, n) = (format!("{name}\t"), self.log.len());
        self.log.retain(|l| !l.starts_with(&head));
        assert!(self.log.len() < n, "{name}");
    }
    fn before(&mut self, name: &str, line: &str) {
        let head = format!("{name}\t");
        let at = self.log.iter().position(|l| l.starts_with(&head));
        self.log.insert(at.unwrap(), line.into());
    }
    fn cell(&mut self, call: usize, at: usize, value: &str) {
        let line = self.at(&format!("call\t{call}"));
        let mut c = line.split('\t').collect::<Vec<_>>();
        c[at] = value;
        *line = c.join("\t");
    }
    fn time(&self, call: usize) -> f64 {
        let head = format!("call\t{call}\t");
        let line = self.log.iter().find(|l| l.starts_with(&head)).unwrap();
        line.split('\t').nth(CALL_S).unwrap().parse().unwrap()
    }
    fn calls(&self) -> usize {
        self.log.iter().filter(|l| l.starts_with("call\t")).count()
    }
    // The run ended after `n` calls: neither a memory record nor a digest nor an end line.
    fn cut(&mut self, n: usize) {
        let first = self
            .log
            .iter()
            .position(|l| l.starts_with(&format!("call\t{n}\t")));
        self.log.truncate(first.unwrap());
    }
    fn end(&mut self, why: &str, unit: &str) {
        self.log.push(format!("end\t{why}"));
        self.unit = unit.into();
    }
}

struct Series {
    dir: PathBuf,
    plan: Plan,
}
impl Drop for Series {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}
impl Series {
    fn good(test: &str) -> Self {
        let name = format!("ckc-bench-grade-{test}-{}", std::process::id());
        let dir = std::env::temp_dir().join(name);
        let s = Self {
            dir,
            plan: Plan::read(),
        };
        for row in &s.plan.rows {
            Run::good(&s.plan, row, 1.0).write(&s.dir.join(&row.id));
        }
        s.record("ok", "");
        s
    }
    // `bad` = the one check that says something else.
    fn record(&self, said: &str, bad: &str) {
        let mut text = format!("commit\t{OTHER}\nharness\t{HARNESS}\n");
        for (name, good) in CHECKS {
            let word = if name == bad { said } else { good };
            if !word.is_empty() {
                text += &format!("{name}\t{word}\n");
            }
        }
        fs::write(self.dir.join("series.tsv"), text).unwrap();
    }
    fn run(&self, id: &str) -> Run {
        Run::good(&self.plan, self.plan.row(id), 1.0)
    }
    fn put(&self, attempt: &str, run: &Run) {
        run.write(&self.dir.join(attempt));
    }
    fn remove(&self, attempt: &str) {
        fs::remove_dir_all(self.dir.join(attempt)).unwrap();
    }
    fn grade(&self, attempt: Option<&str>) -> (i32, String) {
        let out = Command::new(program())
            .args(["bench", "grade"])
            .arg(&self.dir)
            .args(attempt)
            .current_dir(root())
            .output()
            .unwrap();
        let text = String::from_utf8(out.stdout).unwrap();
        (out.status.code().unwrap(), text)
    }
}

#[test]
fn a_good_series_passes() {
    let s = Series::good("pass");
    let (rc, text) = s.grade(None);
    assert_eq!(rc, PASS, "{text}");
    for row in &s.plan.rows {
        let n = if row.role == "cold" {
            1
        } else {
            schedule(&row.calls).len()
        };
        let line = format!("| {} | {} | pass: {n} calls | {n} |", row.id, row.instance);
        assert!(text.contains(&line), "{line}\n{text}");
    }
    let last = text.lines().rev().take(11).collect::<Vec<_>>();
    let want = [
        "- pass: a question about one guideline, 99 dormant copies loaded against none: ratio 1.300, nominal one-sided 95 % t bound 1.300 over 6 launches (1.300, 1.300, 1.300, 1.300, 1.300, 1.300); limit 2; against the run before alone 1.300, after alone 1.300".to_string(),
        "- longest call 20.800 s (f1a call 2, model minor); limit 300 s".into(),
        "- largest memory of both processes 7000000000 bytes (r1a); limit 32000000000".into(),
        "- pass: clean: ok".into(),
        format!("- pass: paused: {NODE}"),
        format!("- pass: held: {NODE}"),
        "- pass: same: ok".into(),
        format!("- commit: {OTHER}"),
        format!("- harness: {HARNESS}"),
        String::new(),
        "verdict: pass".into(),
    ];
    let want = want.iter().rev().map(String::as_str).collect::<Vec<_>>();
    assert_eq!(last, want);
    assert_eq!(s.grade(Some("f2")), (PASS, "f2\tpass\t24 calls\n".into()));
}

type Edit = fn(&mut Run);
// (planted, its row, the change, the run's verdict, the series')
#[rustfmt::skip]
const FAULTS: &[(&str, &str, Edit, i32, i32)] = &[
    // The system's failures.
    ("a list refused", "f2", |r| r.cell(3, SAID, "refused ace_to_pl_error(proof,answers(line(1)))."), MISS, MISS),
    ("another patient's list refused", "f2", |r| r.cell(0, SAID, "refused x"), MISS, MISS),
    ("an answer indeterminate", "r2", |r| r.cell(7, SAID, "indeterminate x"), MISS, MISS),
    ("a call that is no question", "f2", |r| r.cell(9, SAID, "input"), MISS, MISS),
    ("a graded call past 300 s", "f2", |r| r.cell(3, CALL_S, "300.000001"), MISS, MISS),
    ("a first call past 300 s", "f2", |r| r.cell(1, CALL_S, "300.000001"), MISS, MISS),
    ("another patient's call past 300 s", "f2", |r| r.cell(2, CALL_S, "300.000001"), MISS, MISS),
    ("past 300 s, 90 s of them without a CPU", "f2", |r| (r.cell(3, CALL_S, "310"), r.cell(3, WAIT_S, "90")).1, MISS, MISS),
    ("a sample past 32 GB", "f2", |r| r.cell(3, PEAK, "32000000001"), MISS, MISS),
    ("the load past 32 GB", "f2", |r| r.set("ready", "120\t100\t32000000001"), MISS, MISS),
    ("two maxima past 32 GB together", "f2", |r| r.set("memory", "16000000001\t16000000000"), MISS, MISS),
    ("a refused knowledge base", "f2", |r| (r.cut(0), r.end("load refused x", "rc=4\n")).1, MISS, MISS),
    ("a failed producer", "f2", |r| (r.cut(4), r.end("producer ckc_model_producer(memory).", "rc=3\n")).1, MISS, MISS),
    ("a failed producer, no exit status", "f2", |r| (r.cut(4), r.end("producer x", "")).1, MISS, MISS),
    ("a crash", "f2", |r| (r.cut(4), r.unit = "rc=101\n".into()).1, MISS, MISS),
    ("a crash after its first line", "f2", |r| (r.log.truncate(1), r.unit = "rc=139\n".into()).1, MISS, MISS),
    ("a crash, the tool's line lost", "f2", |r| (r.cut(4), r.unit = format!("{SYSTEMD}exited, status=101/n/a\n")).1, MISS, MISS),
    ("a signal, the tool's line lost", "f2", |r| (r.cut(4), r.unit = format!("{SYSTEMD}dumped, status=11/SEGV\n")).1, MISS, MISS),
    ("the memory cap", "f2", |r| (r.cut(4), r.unit = OOM.into()).1, MISS, MISS),
    ("the memory cap during the load", "f2", |r| (r.log.truncate(1), r.unit = OOM.into()).1, MISS, MISS),
    ("the time limit after the load", "f2", |r| (r.cut(4), r.unit = TIMEOUT.into()).1, MISS, MISS),
    ("a cold command refused", "c1", |r| r.cell(0, SAID, "exit status: 2 ace_to_pl_error(x)."), MISS, MISS),
    ("another list from a cold command", "c3", |r| r.set("digest\t0", OTHER), MISS, MISS),
    ("a cold command at its unit's cap", "c3", |r| (r.log.truncate(5), r.unit = OOM.into()).1, MISS, MISS),
    // A miss stands whatever else the run lacks.
    ("a refusal in a truncated run", "f2", |r| (r.cell(3, SAID, "refused x"), r.cut(6), r.unit = "rc=2\n".into()).2, MISS, MISS),
    ("a refusal under another cap", "f2", |r| (r.cell(3, SAID, "refused x"), r.set("capsule", "memory 1 swap 0 cpus 2-3,6-7 prolog 2-3,6-7")).1, MISS, MISS),
    ("a refusal outside the shield", "f2", |r| (r.cell(3, SAID, "refused x"), r.shield.clear()).1, MISS, MISS),
    ("a refusal beside a number below zero", "f2", |r| (r.cell(3, SAID, "refused x"), r.cell(3, WAIT_S, "-1")).1, MISS, MISS),
    ("a refusal beside a time that is no number", "f2", |r| (r.cell(3, SAID, "refused x"), r.cell(3, CALL_S, "x")).1, MISS, MISS),
    // A record that stands twice hides nothing.
    ("two maxima past 32 GB, then others", "f2", |r| r.before("memory", "memory\t32000000001\t2"), MISS, MISS),
    ("a load past 32 GB, then another", "f2", |r| r.before("ready", "ready\t120\t100\t32000000001"), MISS, MISS),
    // Nor does a field that is no number hide the one beside it.
    ("a maximum past 32 GB beside none", "f2", |r| r.set("memory", "32000000001\tx"), MISS, MISS),
    ("a load past 32 GB of no known length", "f2", |r| r.set("ready", "x\t100\t32000000001"), MISS, MISS),
    ("a failed producer, then a whole end", "f2", |r| r.before("end", "end\tproducer x"), MISS, MISS),
    ("another list, then the oracle's", "c3", |r| r.before("digest\t0", &format!("digest\t0\t{OTHER}")), MISS, MISS),
    // The evidence's defects.
    ("two memory records", "f2", |r| r.before("memory", "memory\t1\t1"), VOID, VOID),
    ("two load records", "f2", |r| r.before("ready", "ready\t1\t1\t1"), VOID, VOID),
    ("two instances", "f2", |r| r.before("instance", "instance\tx\ty\t1"), VOID, VOID),
    ("two programs", "f2", |r| r.before("harness", "harness\tckc 33cc\tswipl 22bb"), VOID, VOID),
    ("two capsules", "f2", |r| r.before("capsule", "capsule\tx"), VOID, VOID),
    ("two ends", "f2", |r| r.before("end", "end\tcomplete 1"), VOID, VOID),
    ("one digest twice", "f2", |r| r.before("digest\t0", &format!("digest\t0\t{OTHER}")), VOID, VOID),
    ("never started", "f2", |r| (r.log.clear(), r.unit = "rc=1\n".into()).1, VOID, VOID),
    ("the memory cap before the first line", "f2", |r| (r.log.clear(), r.unit = OOM.into()).1, VOID, VOID),
    ("the time limit during the load", "f2", |r| (r.log.truncate(5), r.unit = TIMEOUT.into()).1, VOID, VOID),
    ("the harness's own trouble", "f2", |r| (r.cut(4), r.end("No space left on device", "rc=2\n")).1, VOID, VOID),
    ("truncated", "f2", |r| r.cut(4), VOID, VOID),
    ("no exit status", "f2", |r| r.unit = "Finished with result: success\n".into(), VOID, VOID),
    ("no end line", "f2", |r| r.drop("end"), VOID, VOID),
    ("an end after other calls", "f2", |r| r.set("end", "complete 23"), VOID, VOID),
    ("an answer without its digest", "f2", |r| r.drop("digest\t5"), VOID, VOID),
    ("another patient", "f2", |r| r.cell(0, PATIENT, "minor"), VOID, VOID),
    ("another question", "f2", |r| r.cell(0, KIND, "q-patient"), VOID, VOID),
    ("a graded call named first", "f2", |r| r.cell(3, PART, "first"), VOID, VOID),
    ("a call too many", "f2", |r| r.log.push("call\t24\tmodel\tminor\treset\t1\t1\t1\t0\t1\tverified 5".into()), VOID, VOID),
    ("no load record", "f2", |r| r.drop("ready"), VOID, VOID),
    ("no memory record", "f2", |r| r.drop("memory"), VOID, VOID),
    ("a kernel without memory", "f2", |r| r.set("memory", "0\t3000000000"), VOID, VOID),
    ("a producer without memory", "f2", |r| r.set("memory", "4000000000\t0"), VOID, VOID),
    ("a load record in a cold run", "c1", |r| r.log.push("ready\t1\t1\t1".into()), VOID, VOID),
    ("an unread load record in a cold run", "c1", |r| r.log.push("ready\tx\tx\tx".into()), VOID, VOID),
    ("a load of no known length", "f2", |r| r.set("ready", "NaN\t100.000\t5000000000"), VOID, VOID),
    ("a load without its memory", "f2", |r| r.set("ready", "120.000\t100.000\tx"), VOID, VOID),
    ("a producer's memory unread", "f2", |r| r.set("memory", "4000000000\tx"), VOID, VOID),
    ("another build", "f2", |r| r.set("harness", "ckc 33cc\tswipl 22bb"), VOID, VOID),
    ("another SWI-Prolog", "f2", |r| r.set("harness", "ckc 11aa\tswipl 33cc"), VOID, VOID),
    ("another memory cap", "f2", |r| r.set("capsule", "memory 17179869184 swap 0 cpus 2-3,6-7 prolog 2-3,6-7"), VOID, VOID),
    ("swap", "f2", |r| r.set("capsule", "memory 34359738368 swap max cpus 2-3,6-7 prolog 2-3,6-7"), VOID, VOID),
    ("the kernel on other CPUs", "f2", |r| r.set("capsule", "memory 34359738368 swap 0 cpus 0-7 prolog 2-3,6-7"), VOID, VOID),
    ("Prolog on other CPUs", "f2", |r| r.set("capsule", "memory 34359738368 swap 0 cpus 2-3,6-7 prolog 0-7"), VOID, VOID),
    ("a slice outside the shield at the start", "f2", |r| r.shield = SHIELD.replacen("0-1,4-5", "0-1,4-5 0-7", 1), VOID, VOID),
    ("a slice outside the shield at the end", "f2", |r| r.shield = SHIELD.replace("final\t5\t0-1,4-5", "final\t6\t0-1,4-5 0-7"), VOID, VOID),
    ("no opening shield record", "f2", |r| r.shield = SHIELD.replace("shielded", "x"), VOID, VOID),
    ("no closing shield record", "f2", |r| r.shield = SHIELD.replace("final", "x"), VOID, VOID),
    ("two opening shield records", "f2", |r| r.shield = format!("shielded\t5\t0-7\n{SHIELD}"), VOID, VOID),
    ("a shield around two slices", "f2", |r| r.shield = SHIELD.replace("\t5\t", "\t2\t"), VOID, VOID),
    ("a digest outside the plan in a missing one's place", "f2", |r| *r.at("digest\t5") = format!("digest\t99\t{OTHER}"), VOID, VOID),
    ("a time that is no number", "f2", |r| r.cell(3, CALL_S, "NaN"), VOID, VOID),
    ("a time below zero", "f2", |r| r.cell(3, CALL_S, "-1"), VOID, VOID),
    ("two calls in each other's place", "f2", |r| r.log.swap(6, 8), VOID, VOID),
    // The limits' own values + what stays out of the grade.
    ("300 s", "f2", |r| r.cell(3, CALL_S, "300.000000"), PASS, PASS),
    ("32 GB in a sample", "f2", |r| r.cell(3, PEAK, "32000000000"), PASS, PASS),
    ("32 GB in the load", "f2", |r| r.set("ready", "120\t100\t32000000000"), PASS, PASS),
    ("32 GB of two maxima", "f2", |r| r.set("memory", "16000000000\t16000000000"), PASS, PASS),
    ("systemd's word in place of the tool's", "f2", |r| r.unit = format!("{SYSTEMD}exited, status=0/SUCCESS\n"), PASS, PASS),
    ("a cold command of 5,000 s", "c3", |r| r.cell(0, CALL_S, "5000"), PASS, PASS),
    ("a cold command of 33 GB", "c3", |r| r.cell(0, PEAK, "33000000000"), PASS, PASS),
    ("a list no oracle knows", "f2", |r| r.set("digest\t0", OTHER), PASS, PASS),
];

#[test]
fn each_fault_alone_decides() {
    let s = Series::good("faults");
    for (name, id, edit, one, whole) in FAULTS {
        let good = s.run(id);
        let mut bad = good.clone();
        edit(&mut bad);
        s.put(id, &bad);
        let (single, series) = (s.grade(Some(id)), s.grade(None));
        assert_eq!(
            (single.0, series.0),
            (*one, *whole),
            "{name}: {}{}",
            single.1,
            series.1
        );
        s.put(id, &good);
    }
    assert_eq!(s.grade(None).0, PASS);
}

// A wait for a CPU is printed, never graded: a rule that repeats the disturbed runs picks among results.
#[test]
fn a_wait_is_printed_alone() {
    let s = Series::good("waits");
    let ids = ["r3a", "r3", "f2"];
    for id in ids {
        let mut run = s.run(id);
        for i in (0..run.calls()).filter(|i| i % 4 == 3) {
            let half = format!("{:.6}", run.time(i) / 2.0);
            run.cell(i, WAIT_S, &half);
        }
        s.put(id, &run);
    }
    let (rc, text) = s.grade(None);
    assert_eq!(rc, PASS, "{text}");
    for row in &s.plan.rows {
        let head = format!("| {} |", row.id);
        let line = text.lines().find(|l| l.starts_with(&head)).unwrap();
        let share = if ids.contains(&&*row.id) {
            "50.0"
        } else {
            "0.0"
        };
        assert!(line.contains(&format!("| {share} % |")), "{line}");
    }
}

// The report's row of one run, its cells computed here from the calls' own times.
#[test]
fn a_report_row_in_full() {
    let s = Series::good("row");
    for id in ["f1a", "r1a"] {
        let row = s.plan.row(id);
        let mut run = s.run(id);
        for i in 0..run.calls() {
            run.cell(i, CALL_S, &format!("{}.5", 100 + (i * 17) % 47));
        }
        s.put(id, &run);
        let mut blocks: Vec<(String, f64, Vec<f64>)> = Vec::new();
        for (i, (kind, patient, part)) in schedule(&row.calls).iter().enumerate() {
            match *part {
                "first" => blocks.push((format!("{kind} {patient}"), run.time(i), Vec::new())),
                "graded" => blocks.last_mut().unwrap().2.push(run.time(i)),
                _ => {}
            }
        }
        let cell = |(name, first, times): &(String, f64, Vec<f64>)| {
            let mut t = times.clone();
            t.sort_by(f64::total_cmp);
            assert_eq!(t.len() % 2, 1);
            let below = t.len() / 2;
            let (middle, most) = (t[below], t[t.len() - 1]);
            format!("{name} {middle:.3} ({most:.3}) of {}; {first:.3}", t.len())
        };
        let cells = blocks.iter().map(cell).collect::<Vec<_>>().join("<br>");
        let n = run.calls();
        let want = format!(
            "| {id} | {} | pass: {n} calls | {n} | 120.0 | {:.3} | {cells} | 0.0 % | 7.00 |",
            row.instance,
            run.time(0)
        );
        let (_, text) = s.grade(None);
        assert!(text.lines().any(|l| l == want), "{want}\n{text}");
    }
}

// A plan that names an unknown role or no call grades nothing.
#[test]
fn a_broken_plan_has_its_own_exit() {
    let s = Series::good("plan");
    let repo = s.dir.with_extension("repo");
    let tables = [
        "acceptance/series.tsv",
        "acceptance/pins.tsv",
        "annex/run-manifest.tsv",
    ];
    let text = |t: &str| fs::read_to_string(root().join("bench/sb").join(t)).unwrap();
    let broken = [
        ("budget\tF2", "budgets\tF2", "series row f2"),
        ("base\tF1a", "base\tx\tF1a", "series row r1a"),
        ("q-one:own:22", "q-one:own:0", "calls q-one:own:0"),
    ];
    for (good, bad, why) in broken {
        for t in tables {
            let path = repo.join("bench/sb").join(t);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, text(t).replacen(good, bad, 1)).unwrap();
        }
        assert!(text(tables[0]).contains(good), "{good}");
        let out = Command::new(program())
            .args(["bench", "grade"])
            .arg(&s.dir)
            .current_dir(&repo)
            .output()
            .unwrap();
        let said = String::from_utf8(out.stderr).unwrap();
        assert_eq!(out.status.code(), Some(2), "{bad}: {said}");
        assert!(
            said.starts_with(&format!("ckc: bench: grade: {why}")),
            "{said}"
        );
    }
    fs::remove_dir_all(repo).unwrap();
}

// The frozen bytes (`.claude/rules/bench.md`): the annex, the semantics + every committed run, as one
// digest over `sha256sum`'s line of each file in path order. The grade reads their meaning alone, so a
// changed byte would pass it.
#[test]
fn the_frozen_files_keep_their_bytes() {
    let base = root().join("bench/sb");
    let mut files = Vec::new();
    let mut dirs = vec![base.join("annex"), base.join("acceptance/runs")];
    while let Some(dir) = dirs.pop() {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let place = if path.is_dir() { &mut dirs } else { &mut files };
            place.push(path);
        }
    }
    files.push(base.join("semantics.md"));
    let name = |p: &PathBuf| p.strip_prefix(root()).unwrap().to_str().unwrap().to_owned();
    files.sort_by_key(name);
    let line = |p: &PathBuf| format!("{}  {}\n", sha(&fs::read(p).unwrap()), name(p));
    let lines: String = files.iter().map(line).collect();
    let want = "b4f370bf4a87b71404a358f041262a835f3a76ae44a2c001c66d249b7305590e";
    assert_eq!((files.len(), sha(lines.as_bytes()).as_str()), (138, want));
}

// P4: the committed record gives the committed report, byte for byte, + passes; one call 1 ms longer
// gives another. A run's directory holds the three files its verdict reads: no other file can carry a
// path or a slice's name in.
#[test]
fn the_committed_record_gives_the_committed_report() {
    let here = root().join("bench/sb/acceptance");
    let (runs, report) = (here.join("runs"), here.join("report.md"));
    let grade = |runs: &Path| {
        let mut ckc = Command::new(program());
        ckc.args(["bench", "grade"]).arg(runs).current_dir(root());
        let out = ckc.output().unwrap();
        let text = String::from_utf8(out.stdout).unwrap();
        (out.status.code().unwrap(), text)
    };
    let names = |dir: &Path| {
        let all = fs::read_dir(dir).unwrap().map(|d| d.unwrap().file_name());
        let mut all: Vec<_> = all.map(|n| n.into_string().unwrap()).collect();
        all.sort();
        all
    };
    let report = fs::read_to_string(report).unwrap();
    assert_eq!(grade(&runs), (PASS, report.clone()));
    for run in names(&runs).iter().filter(|n| *n != "series.tsv") {
        let want = ["run.log", "shield.tsv", "unit.txt"];
        assert_eq!(names(&runs.join(run)), want, "{run}");
    }
    let copy = std::env::temp_dir().join(format!("ckc-bench-record-{}", std::process::id()));
    let cp = Command::new("cp").arg("-r").args([&runs, &copy]).status();
    assert!(cp.unwrap().success());
    let at = copy.join("f2/run.log");
    let log = fs::read_to_string(&at).unwrap();
    let line = log.lines().find(|l| l.starts_with("call\t0\t")).unwrap();
    let mut c = line.split('\t').collect::<Vec<_>>();
    let longer = format!("{:.6}", c[CALL_S].parse::<f64>().unwrap() + 0.001);
    c[CALL_S] = &longer;
    fs::write(&at, log.replacen(line, &c.join("\t"), 1)).unwrap();
    let (rc, text) = grade(&copy);
    fs::remove_dir_all(&copy).unwrap();
    assert!(rc == PASS && text != report, "{text}");
}

// P1: every call of every run that has an oracle is compared with it, every knowledge base with its
// identity.
#[test]
fn every_pinned_answer_is_compared() {
    let s = Series::good("pins");
    let (mut calls, mut seen) = (0, 0);
    for row in &s.plan.rows {
        let good = s.run(&row.id);
        let said: Vec<Vec<&str>> = good
            .log
            .iter()
            .filter(|l| l.starts_with("call\t"))
            .map(|l| l.split('\t').collect())
            .collect();
        for (i, c) in said.iter().enumerate() {
            let (kind, patient) = (c[KIND], c[PATIENT]);
            let pinned = s.plan.pin(&row.instance, kind, patient).is_some();
            // The plan's own calls all have one; a call between them can lack it.
            let planned = format!(",{}", row.calls).contains(&format!(",{kind}:{patient}:"));
            assert!(pinned || !planned, "{} {kind} {patient}", row.id);
            let mut bad = good.clone();
            bad.set(&format!("digest\t{i}"), OTHER);
            s.put(&row.id, &bad);
            let (rc, text) = s.grade(Some(&row.id));
            let want = (if pinned { MISS } else { PASS }, pinned);
            let refused = text.contains("the answer is not the oracle's");
            assert_eq!((rc, refused), want, "{} call {i}: {text}", row.id);
            calls += 1;
            seen += usize::from(pinned);
        }
        for name in [row.instance.clone(), "F9-g100-s1-dc".into()] {
            let mut bad = good.clone();
            bad.set("instance", &format!("{name}\t{OTHER}\t493"));
            s.put(&row.id, &bad);
            assert_eq!(s.grade(Some(&row.id)).0, VOID, "{name}");
        }
        s.put(&row.id, &good);
    }
    // Contract sb2 D2's own count: the other 104 rest on the kernel's verdict.
    assert_eq!((calls, seen), (1_115, 1_011));
}

#[test]
fn a_void_run_has_one_replacement() {
    let s = Series::good("replacement");
    let good = s.run("f3");
    let (mut void, mut miss) = (good.clone(), good.clone());
    void.cut(4);
    miss.cell(3, SAID, "refused x");
    type Runs<'a> = &'a [(&'a str, &'a Run)];
    let cases: [(&str, Runs, i32); 10] = [
        ("one good run", &[("f3", &good)], PASS),
        (
            "a void run, then a good one",
            &[("f3", &void), ("f3r", &good)],
            PASS,
        ),
        ("two void runs", &[("f3", &void), ("f3r", &void)], VOID),
        (
            "a void run, then a miss",
            &[("f3", &void), ("f3r", &miss)],
            MISS,
        ),
        (
            "a miss, then a good run",
            &[("f3", &miss), ("f3r", &good)],
            MISS,
        ),
        ("no run", &[], VOID),
        ("a replacement alone", &[("f3r", &good)], VOID),
        (
            "a second run after a good one",
            &[("f3", &good), ("f3r", &good)],
            VOID,
        ),
        (
            "a third run",
            &[("f3", &void), ("f3r", &void), ("f3rr", &good)],
            VOID,
        ),
        (
            "a run outside the plan",
            &[("f3", &good), ("f9", &good)],
            VOID,
        ),
    ];
    for (name, runs, want) in cases {
        s.remove("f3");
        for (attempt, run) in runs {
            s.put(attempt, run);
        }
        let (rc, text) = s.grade(None);
        assert_eq!(rc, want, "{name}: {text}");
        for (attempt, _) in runs {
            s.remove(attempt);
        }
        s.put("f3", &good);
    }
}

#[test]
fn the_series_states_its_own_conditions() {
    let s = Series::good("record");
    for (name, _) in CHECKS {
        // "ok" says nothing about the node; an empty word = no record.
        let vague = if name == "paused" || name == "held" {
            "ok"
        } else {
            "changed"
        };
        for said in [vague, "0 unit inactive", "1 unit running", ""] {
            s.record(said, name);
            let (rc, text) = s.grade(None);
            assert_eq!(rc, VOID, "{name}: {text}");
            assert!(text.contains(&format!("- void: {name}: ")), "{text}");
        }
    }
    // A key that stands twice says neither value.
    s.record("ok", "");
    let path = s.dir.join("series.tsv");
    let text = fs::read_to_string(&path).unwrap();
    fs::write(&path, format!("clean\tchanged\n{text}")).unwrap();
    assert_eq!(s.grade(None).0, VOID);
    // No program is named: equal silence on both sides is no identity.
    fs::write(&path, text.replace("harness\t", "x\t")).unwrap();
    for row in &s.plan.rows {
        let mut run = s.run(&row.id);
        run.drop("harness");
        s.put(&row.id, &run);
    }
    assert_eq!((s.grade(Some("f2")).0, s.grade(None).0), (VOID, VOID));
    for row in &s.plan.rows {
        s.put(&row.id, &s.run(&row.id));
    }
    s.record("", "clean");
    // A miss outranks a missing verdict.
    let mut miss = s.run("f3");
    miss.cell(3, SAID, "refused x");
    s.put("f3", &miss);
    assert_eq!(s.grade(None).0, MISS);
    fs::remove_file(s.dir.join("series.tsv")).unwrap();
    assert_eq!(s.grade(None).0, 2);
    s.record("ok", "");
    assert_eq!(s.grade(Some("f9")).0, 2);
}

// R = the geometric mean over six launches of (the full run's median : the geometric mean of its two
// neighbours' medians), its bound = exp(mean + 2.015 · s / √6): Student's t, 5 degrees of freedom.
#[test]
fn the_ratio_passes_by_its_bound() {
    let s = Series::good("ratio");
    let set = |id: &str, scale: f64| {
        let row = s.plan.row(id);
        s.put(id, &Run::good(&s.plan, row, scale));
    };
    let ids = ["r1", "r2", "r3", "r4", "r5", "r6"];
    // ln(ratio) = ln 1.5 ± d: s = d · √(6/5), so the bound = 1.5 · exp(0.9011 · d).
    let spread = |d: f64| [d, -d, d, -d, d, -d].map(|x: f64| 1.5 * x.exp());
    let cases: [(&str, [f64; 6], i32, &str); 5] = [
        (
            "1.9 in every launch",
            [1.9; 6],
            PASS,
            "ratio 1.900, nominal one-sided 95 % t bound 1.900 over 6",
        ),
        (
            "2.1 in every launch",
            [2.1; 6],
            MISS,
            "ratio 2.100, nominal one-sided 95 % t bound 2.100 over 6",
        ),
        (
            "1.5, narrow",
            spread(0.31),
            PASS,
            "ratio 1.500, nominal one-sided 95 % t bound 1.983 over 6",
        ),
        (
            "1.5, wide",
            spread(0.33),
            MISS,
            "ratio 1.500, nominal one-sided 95 % t bound 2.019 over 6",
        ),
        (
            "one launch at 2.4",
            [1.2, 1.2, 1.2, 2.4, 1.2, 1.2],
            PASS,
            "ratio 1.347, nominal one-sided 95 % t bound 1.700 over 6",
        ),
    ];
    for (name, ratios, want, said) in cases {
        for (id, r) in ids.iter().zip(ratios) {
            set(id, r / 1.3);
        }
        let (rc, text) = s.grade(None);
        assert_eq!(rc, want, "{name}: {text}");
        assert!(text.contains(said), "{name}: {text}");
    }
    // A launch counts against its own neighbours alone: both of r4's twice as slow → 2.4 becomes 1.2;
    // one of them alone → a factor of √2.
    set("r4a", 2.0);
    let one = "over 6 launches (1.200, 1.200, 1.200, 1.697, 1.200, 1.200)";
    let sides = "against the run before alone 1.200, after alone 1.347";
    let (_, text) = s.grade(None);
    assert!(text.contains(one) && text.contains(sides), "{text}");
    set("r4b", 2.0);
    let both = "over 6 launches (1.200, 1.200, 1.200, 1.200, 1.200, 1.200)";
    assert!(s.grade(None).1.contains(both), "{}", s.grade(None).1);
    // The median: ten slow graded calls of 21 leave it inside the fast ones; the first call +
    // another patient's never enter it.
    let mut run = Run::good(&s.plan, s.plan.row("r5"), 1.2 / 1.3);
    for i in [0, 1, 2].into_iter().chain((3..43).step_by(4)) {
        run.cell(i, CALL_S, "50");
    }
    assert_eq!(
        (3..44).step_by(2).filter(|i| run.time(*i) > 1.0).count(),
        10
    );
    s.put("r5", &run);
    let (rc, text) = s.grade(None);
    assert_eq!(rc, PASS, "{text}");
    // Without one of its runs R has no launches enough.
    for id in ["r6", "r6b"] {
        s.remove(id);
        let (rc, text) = s.grade(None);
        assert_eq!(rc, VOID, "{text}");
        assert!(text.contains("over 5 launches"), "{text}");
        let line = "\n- void: a question about one guideline";
        assert!(text.contains(line), "{text}");
        set(id, 1.0);
    }
}
