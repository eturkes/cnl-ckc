// Contract sb2 D1 + D2 (P2): `ckc bench run` + `cold` over a small knowledge base, SWI-Prolog 11.0.4.
// The shipped command `ckc v1 model` is the oracle of every answer; the composition's identity + the
// order of calls are written out here.
use sha2::{Digest, Sha256};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> PathBuf {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    here.join("../..").canonicalize().unwrap()
}
fn program() -> PathBuf {
    let given = std::env::var_os("CKC_BENCH_RUN_TEST_BIN").map(PathBuf::from);
    given.unwrap_or_else(|| env!("CARGO_BIN_EXE_ckc").into())
}
fn sha(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|b| format!("{b:02x}")).collect()
}
fn repo(path: &str) -> String {
    fs::read_to_string(root().join(path)).unwrap()
}
// A consumer world as the compiler writes a document.
fn world(name: &str) -> String {
    let text = repo(&format!("tests/consumer/{name}.pl.in"));
    let body = &text[text.find(":- ").unwrap()..];
    format!(
        "% {name}.pl compiled from ACE by ace_to_pl; regenerate via ckc compile; do not edit.\n{body}"
    )
}
// The recommendations + the exclusions of the guideline.
fn guideline() -> Vec<(String, String)> {
    let names = (1..=12).map(|i| format!("rec{i:02}"));
    let more = ["s3-03", "s7-02", "s9-01", "s10-04"].map(String::from);
    let of = |n: String| {
        let doc = format!("cdc2022-opioid-{n}.pl");
        let text = repo(&format!("guidelines/cdc-2022-opioid/pl/{doc}"));
        (doc, text)
    };
    names.chain(more).map(of).collect()
}

// The checkout an instance's paths are relative to, with one instance, `inst`.
struct Kb(PathBuf);
impl Drop for Kb {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
impl Kb {
    fn new(test: &str, docs: &[(String, String)]) -> Self {
        let name = format!("ckc-bench-run-{test}-{}", std::process::id());
        let kb = Self(std::env::temp_dir().join(name));
        fs::create_dir_all(kb.0.join("inst/queries")).unwrap();
        fs::create_dir_all(kb.0.join("kb/copies/0001")).unwrap();
        let mut list = String::new();
        for (doc, text) in docs {
            let path = format!("kb/copies/0001/{doc}");
            fs::write(kb.0.join(&path), text).unwrap();
            list += &(path + "\n");
        }
        fs::write(kb.0.join("own.pl"), world("adult")).unwrap();
        let list = format!("# one document a line\n\n{list}own.pl\n");
        fs::write(kb.0.join("inst/composition.tsv"), list).unwrap();
        for q in ["q-one", "q-patient"] {
            let text = repo(&format!("bench/sb/queries/{q}.pl.in"));
            fs::write(kb.0.join(format!("inst/queries/{q}.pl")), text).unwrap();
        }
        kb
    }
    fn paths(&self) -> Vec<String> {
        let list = fs::read_to_string(self.0.join("inst/composition.tsv")).unwrap();
        let docs = list.lines().filter(|l| l.ends_with(".pl"));
        docs.map(String::from).collect()
    }
    // (rc, the log's lines as cells)
    fn bench(&self, mode: &str, what: &str, swipl: Option<&Path>) -> (i32, Vec<Vec<String>>) {
        self.bench_on(Command::new(program()), mode, what, swipl)
    }
    // `c` = the program, or a launcher that ends in it.
    fn bench_on(
        &self,
        mut c: Command,
        mode: &str,
        what: &str,
        swipl: Option<&Path>,
    ) -> (i32, Vec<Vec<String>>) {
        let work = self.0.join("work");
        let _ = fs::remove_dir_all(&work);
        c.args(["bench", mode])
            .arg(&self.0)
            .arg(self.0.join("inst"));
        c.arg(what).arg(&work).current_dir(root());
        if let Some(s) = swipl {
            c.env("SWIPL", s);
        }
        let out = c.output().unwrap();
        let text = String::from_utf8(out.stdout).unwrap();
        let cells = |l: &str| l.split('\t').map(String::from).collect();
        (
            out.status.code().unwrap(),
            text.lines().map(cells).collect(),
        )
    }
    // The command over the same knowledge base + one patient: (rc, stdout, stderr's first line).
    fn command(&self, patient: &str, kind: &str) -> (i32, Vec<u8>, String) {
        // A row's second cell = a payload file, which this command only opens.
        let payload = self.0.join("payload");
        fs::write(&payload, "\n").unwrap();
        let row = |p: &Path| format!("{}\t{}\n", p.display(), payload.display());
        let mut rows = String::new();
        let person = self.0.join(format!("{patient}.pl"));
        let text = world(if patient == "own" { "adult" } else { patient });
        fs::write(&person, text).unwrap();
        for p in self.paths().iter().filter(|p| *p != "own.pl") {
            rows += &row(&self.0.join(p));
        }
        rows += &row(&person);
        let manifest = self.0.join("manifest.tsv");
        fs::write(&manifest, rows).unwrap();
        let mut c = Command::new(program());
        c.args(["v1", "model"]).arg(&manifest);
        if kind != "model" {
            c.arg(self.0.join(format!("inst/queries/{kind}.pl")));
        }
        let out = c.output().unwrap();
        let err = String::from_utf8(out.stderr).unwrap();
        let first = err.lines().next().unwrap_or_default().to_string();
        (out.status.code().unwrap(), out.stdout, first)
    }
    // A program in SWI-Prolog's place that serves requests its own way.
    fn mock(&self, body: &str) -> PathBuf {
        let path = self.0.join("mock");
        fs::write(&path, format!("#!/bin/bash\n{body}\n")).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        path
    }
}
fn names(log: &[Vec<String>]) -> Vec<&str> {
    log.iter().map(|l| l[0].as_str()).collect()
}
fn rows<'a>(log: &'a [Vec<String>], name: &str) -> Vec<&'a [String]> {
    let those = log.iter().filter(|l| l[0] == name);
    those.map(|l| &l[1..]).collect()
}
fn end(log: &[Vec<String>]) -> String {
    let last = log.last().unwrap();
    assert_eq!(last[0], "end");
    last[1..].join("\t")
}
fn number(cell: &str) -> f64 {
    cell.parse().unwrap()
}

#[test]
fn a_run_answers_as_the_command() {
    let kb = Kb::new("answers", &guideline());
    let what = "model:own:2,q-one:own:1,q-patient:own:2,model:cancer:2";
    let (rc, log) = kb.bench("run", what, None);
    assert_eq!((rc, end(&log).as_str()), (0, "complete 14"), "{log:?}");
    // n scheduled calls, each after another patient's: cancer + minor in turn before the own one,
    // minor + the own one before cancer.
    let calls = [
        ("model", "cancer", "reset"),
        ("model", "own", "first"),
        ("model", "minor", "reset"),
        ("model", "own", "graded"),
        ("q-one", "cancer", "reset"),
        ("q-one", "own", "first"),
        ("q-patient", "cancer", "reset"),
        ("q-patient", "own", "first"),
        ("q-patient", "minor", "reset"),
        ("q-patient", "own", "graded"),
        ("model", "minor", "reset"),
        ("model", "cancer", "first"),
        ("model", "own", "reset"),
        ("model", "cancer", "graded"),
    ];
    let mut want = vec![
        "start", "instance", "harness", "host", "capsule", "ready", "host",
    ];
    for n in [4, 2, 4, 4] {
        want.extend(vec!["call"; n]);
        want.push("host");
    }
    want.push("memory");
    want.extend(["digest"; 14]);
    want.push("end");
    assert_eq!(names(&log), want);

    // sha256 over the framed schema, then each document as the instance lists it.
    let schema = fs::read(root().join("guidelines/schema.pl")).unwrap();
    let mut frame = format!("schema\0{}\0{}\n", schema.len(), sha(&schema));
    for p in kb.paths() {
        let bytes = fs::read(kb.0.join(&p)).unwrap();
        frame += &format!("file\0{p}\0{}\0{}\n", bytes.len(), sha(&bytes));
    }
    let instance = ["inst".to_string(), sha(frame.as_bytes()), "17".into()];
    assert_eq!(rows(&log, "instance"), [&instance[..]]);
    let path = std::env::var_os("PATH").unwrap();
    let mut found = std::env::split_paths(&path).map(|d| d.join("swipl"));
    let swipl = found.find(|p| p.exists()).unwrap();
    let of = |p: &Path| sha(&fs::read(p).unwrap());
    let harness = [
        format!("ckc {}", of(&program())),
        format!("swipl {}", of(&swipl)),
    ];
    assert_eq!(rows(&log, "harness"), [&harness[..]]);

    // Seconds until the first call can start; the kernel's share of them.
    let ready = rows(&log, "ready")[0];
    assert!(
        0.0 < number(&ready[1]) && number(&ready[1]) <= number(&ready[0]),
        "{ready:?}"
    );
    let memory = rows(&log, "memory")[0];
    let most = number(&memory[0]) + number(&memory[1]);
    // Two processes of more than 10 MB each; no sampled sum past the sum of their maxima.
    assert!(memory.iter().all(|m| number(m) > 1e7), "{memory:?}");
    assert!(
        number(&ready[2]) > 2e7 && number(&ready[2]) <= most,
        "{ready:?} {memory:?}"
    );

    let (timed, digests) = (rows(&log, "call"), rows(&log, "digest"));
    for (i, (kind, patient, part)) in calls.iter().enumerate() {
        let [n, k, p, q, prolog, check, call, wait, peak, said] = timed[i] else {
            panic!("{:?}", timed[i]);
        };
        assert_eq!(
            (n.as_str(), k.as_str(), p.as_str(), q.as_str()),
            (&*i.to_string(), *kind, *patient, *part)
        );
        let (rc, list, err) = kb.command(patient, kind);
        assert_eq!((rc, err.as_str()), (0, ""));
        assert_eq!(digests[i], [i.to_string(), sha(&list)], "call {i}");
        let lines = list.iter().filter(|b| **b == b'\n').count();
        if *kind == "model" {
            assert_eq!(*said, format!("verified {lines}"));
        }
        assert!(said.starts_with("verified "), "{said}");
        let [prolog, check, call, wait, peak] =
            [prolog, check, call, wait, peak].map(|c| number(c));
        assert!(
            0.0 < prolog && 0.0 < check && prolog + check <= call + 2e-6,
            "{:?}",
            timed[i]
        );
        // A call shorter than the sampling step can end without a sample.
        let sampled = peak == 0.0 || 2e7 < peak;
        assert!(0.0 <= wait && sampled && peak <= most, "{:?}", timed[i]);
    }
    // A patient's facts are gone with its call: three patients, three lists, each as often as asked.
    let lists = [0, 1, 2, 3, 10, 11, 12, 13].map(|i| &digests[i][1]);
    let [cancer, own, minor, ..] = lists;
    assert!(cancer != own && own != minor && minor != cancer);
    assert_eq!(lists, [cancer, own, minor, own, minor, cancer, own, cancer]);
    // Each answer file was hashed + removed.
    assert_eq!(fs::read_dir(kb.0.join("work/answers")).unwrap().count(), 0);
}

#[test]
fn a_refused_knowledge_base_ends_the_run() {
    // A fact that holds as long as it does not.
    let bad = world("adult").replace("adult", "loop");
    let head = bad.find("% S1: ").unwrap();
    let a = "guideline_event(actual,'$guideline_id'(product,loop,1,ref(1),[]),see)";
    let text = format!("{}% S1: x.\n{a} :- \\+ {a}.\n", &bad[..head]);
    let mut docs = guideline();
    docs.push(("loop.pl".into(), text));
    let kb = Kb::new("refused", &docs);
    let (rc, out, words) = kb.command("own", "model");
    assert_eq!((rc, out.len()), (1, 0), "{words}");
    assert!(
        words.starts_with("ace_to_pl_error(proof,negative_cycle(["),
        "{words}"
    );
    let (rc, log) = kb.bench("run", "model:own:1", None);
    assert_eq!((rc, end(&log)), (4, format!("load refused {words}")));
    assert_eq!(
        names(&log),
        ["start", "instance", "harness", "host", "capsule", "end"]
    );
    // The command states it by its own exit + words.
    let (rc, log) = kb.bench("cold", "model", None);
    assert_eq!((rc, end(&log).as_str()), (0, "complete 1"));
    let call = rows(&log, "call")[0];
    assert_eq!(call[9], format!("exit status: 1 {words}"));
    assert!(rows(&log, "digest").is_empty());
}

#[test]
fn a_producer_that_fails_is_never_an_answer() {
    let kb = Kb::new("producer", &guideline());
    let (_, list, _) = kb.command("own", "model");
    fs::write(kb.0.join("list"), &list).unwrap();
    let cut = list[..list.len() - 1]
        .iter()
        .rposition(|b| *b == b'\n')
        .unwrap()
        + 1;
    fs::write(kb.0.join("short"), &list[..cut]).unwrap();
    let give = |file: &str| {
        format!(
            "echo ok; while IFS=$'\\t' read -r out rest; do cp {} \"$out\"; echo ok; done",
            kb.0.join(file).display()
        )
    };
    let ends = [
        ("exit 7", "producer ended", 0),
        (
            "echo 'ckc_model_producer(memory).'",
            "producer ckc_model_producer(memory).",
            0,
        ),
        ("echo ok; read -r x", "producer ended", 0),
        (
            "echo ok; read -r x; echo 'ckc_model_producer(time).'",
            "producer ckc_model_producer(time).",
            0,
        ),
        (
            "echo ok; read -r x; echo ok",
            "producer list: No such file or directory (os error 2)",
            0,
        ),
    ];
    for (body, why, calls) in ends {
        let (rc, log) = kb.bench("run", "model:own:1", Some(&kb.mock(body)));
        assert_eq!((rc, end(&log).as_str()), (3, why), "{body}");
        assert_eq!(rows(&log, "call").len(), calls, "{body}");
    }
    // It answers every call + fails at its close.
    let bad = give("list") + "; exit 3";
    let (rc, log) = kb.bench("run", "model:own:1", Some(&kb.mock(&bad)));
    let why = "producer exit status: 3";
    assert_eq!((rc, end(&log).as_str()), (3, why));
    // It answers wrong + stays: the harness leaves no process behind.
    let pid = kb.0.join("pid");
    let bad = format!("echo $$ > {}; echo no; exec sleep 60", pid.display());
    let (rc, log) = kb.bench("run", "model:own:1", Some(&kb.mock(&bad)));
    assert_eq!((rc, end(&log).as_str()), (3, "producer no"));
    let left = Path::new("/proc").join(fs::read_to_string(pid).unwrap().trim());
    assert!(!left.exists(), "{}", left.display());
    // One list for every patient: right for the own one alone. The refused calls leave no digest.
    let (rc, log) = kb.bench("run", "model:own:2", Some(&kb.mock(&give("list"))));
    assert_eq!((rc, end(&log).as_str()), (0, "complete 4"));
    let said = rows(&log, "call")
        .iter()
        .map(|c| c[9].clone())
        .collect::<Vec<_>>();
    let refused = |s: &String| s.starts_with("refused ace_to_pl_error(proof,");
    assert!(refused(&said[0]) && refused(&said[2]), "{said:?}");
    assert!(
        [1, 3].iter().all(|i| said[*i].starts_with("verified ")),
        "{said:?}"
    );
    let sum = sha(&list);
    assert_eq!(rows(&log, "digest"), [["1", &sum], ["3", &sum]]);
    // The own patient's list without its last line.
    let (rc, log) = kb.bench("run", "model:own:1", Some(&kb.mock(&give("short"))));
    assert_eq!(rc, 0);
    assert!(rows(&log, "call").iter().all(|c| refused(&c[9])), "{log:?}");
    assert!(rows(&log, "digest").is_empty());
}

#[test]
fn a_cold_run_is_the_command() {
    let kb = Kb::new("cold", &guideline());
    for kind in ["model", "q-one"] {
        let (_, list, _) = kb.command("own", kind);
        let (rc, log) = kb.bench("cold", kind, None);
        assert_eq!((rc, end(&log).as_str()), (0, "complete 1"));
        let want = [
            "start", "instance", "harness", "host", "capsule", "call", "host", "memory", "digest",
            "end",
        ];
        assert_eq!(names(&log), want);
        let call = rows(&log, "call")[0];
        let named = [&call[..4], &call[9..]].concat();
        assert_eq!(named, ["0", kind, "own", "cold", "verified 0"]);
        assert!(number(&call[6]) > 0.0 && number(&call[8]) > 2e7, "{call:?}");
        assert_eq!(rows(&log, "digest"), [["0", &sha(&list)]]);
    }
}

// Both processes count: SWI-Prolog's stand-in holds 200 MB for a moment, then fails.
#[test]
fn a_cold_run_sees_the_memory_below_the_command() {
    let kb = Kb::new("below", &guideline()[..1]);
    let mock = kb.mock("x=$(head -c 200000000 /dev/zero | tr '\\0' x); sleep 0.5; exit 7");
    let (rc, log) = kb.bench("cold", "model", Some(&mock));
    assert_eq!((rc, end(&log).as_str()), (0, "complete 1"));
    let (call, memory) = (rows(&log, "call")[0], rows(&log, "memory")[0]);
    assert!(!call[9].starts_with("verified"), "{call:?}");
    assert!(
        number(&call[8]) > 2e8 && number(&memory[1]) > 2e8,
        "{call:?} {memory:?}"
    );
    assert!(number(&memory[0]) < 1e8, "{memory:?}");
}

// The kernel's own words on the CPUs + the caps of the run; the wait of a call that shares its one CPU
// with a busy neighbor.
#[test]
fn a_run_records_its_conditions() {
    let kb = Kb::new("conditions", &guideline());
    let shell = |script: &str| {
        let out = Command::new("bash").args(["-c", script]).output().unwrap();
        String::from_utf8(out.stdout).unwrap().trim().to_string()
    };
    let all = shell("taskset -cp $$");
    let cpu = all
        .rsplit(' ')
        .next()
        .unwrap()
        .split([',', '-'])
        .next()
        .unwrap();
    let cap = |f: &str| {
        shell(&format!(
            "cat /sys/fs/cgroup$(sed -n 's/^0:://p' /proc/self/cgroup)/{f}"
        ))
    };
    let caps = format!(
        "memory {} swap {}",
        cap("memory.max"),
        cap("memory.swap.max")
    );
    struct Busy(std::process::Child);
    impl Drop for Busy {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
    let spin = ["-c", cpu, "bash", "-c", "while :; do :; done"];
    let busy = Busy(Command::new("taskset").args(spin).spawn().unwrap());
    let mut pinned = Command::new("taskset");
    pinned.args(["-c", cpu]).arg(program());
    let (rc, log) = kb.bench_on(pinned, "run", "model:own:2", None);
    drop(busy);
    assert_eq!((rc, end(&log).as_str()), (0, "complete 4"));
    let want = format!("{caps} cpus {cpu} prolog {cpu}");
    assert_eq!(rows(&log, "capsule"), [[want]]);
    // No share of its call bounds a wait from below: a call also holds time in which its processes are
    // blocked or the host runs another machine; but each wakes on a busy CPU. From above: both can wait
    // at once, + a wait counts once its process gets the CPU, the producer's after its last answer
    // included: near twice the call on a loaded host.
    for c in rows(&log, "call") {
        let (call, wait) = (number(&c[6]), number(&c[7]));
        assert!(1e-4 < wait && wait < 3.0 * call, "{c:?}");
    }
    let cores = shell("grep -c ^processor /proc/cpuinfo");
    for h in rows(&log, "host") {
        let cell = |i: usize, name: &str| h[i].strip_prefix(name).unwrap().trim().to_string();
        let load = cell(0, "load");
        assert_eq!(load.split(' ').map(number).count(), 3, "{h:?}");
        let mhz = cell(1, "mhz");
        assert_eq!(mhz.split(',').map(number).count().to_string(), cores);
        let free = cell(3, "available");
        assert!(number(free.strip_suffix(" kB").unwrap()) > 0.0, "{h:?}");
    }
}

#[test]
fn its_own_trouble_has_its_own_exit() {
    let kb = Kb::new("trouble", &guideline()[..1]);
    for calls in [
        "",
        "model:own",
        "model:own:0",
        "model:adult:1",
        "all:own:1",
        "model:own:x",
    ] {
        let (rc, log) = kb.bench("run", calls, None);
        assert_eq!(
            (rc, end(&log)),
            (2, format!("calls {calls}").trim_end().to_string())
        );
    }
    let (rc, log) = kb.bench("run", "model:own:1", Some(Path::new("/nonexistent/swipl")));
    assert_eq!((rc, end(&log).as_str()), (2, "no swipl"));
    // Without a document under /copies/ everything would be the patient's.
    let list = kb.0.join("inst/composition.tsv");
    let whole = fs::read_to_string(&list).unwrap();
    for part in ["own.pl\n", whole.strip_suffix("own.pl\n").unwrap()] {
        fs::write(&list, part).unwrap();
        let (rc, log) = kb.bench("run", "model:own:1", None);
        assert_eq!(rc, 2);
        assert_eq!(
            end(&log),
            "an instance = documents under /copies/ + a patient's"
        );
    }
    fs::write(&list, whole).unwrap();
    fs::remove_file(kb.0.join("own.pl")).unwrap();
    let (rc, log) = kb.bench("run", "model:own:1", None);
    assert_eq!(rc, 2);
    assert_eq!(end(&log), "own.pl: No such file or directory (os error 2)");
}
