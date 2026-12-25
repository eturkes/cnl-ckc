// `ckc bench run <root> <instance dir> <calls> <work dir>` (contract sb2 D1 + D2): the library path a
// program embeds, one `contract::wf_load` beside one SWI-Prolog process in the producer's serve
// mode, then one `contract::wf_call` a request. `ckc bench cold <root> <instance dir> <kind>
// <work dir>`: the command `ckc v1 model` over the same documents. Both start in the repository
// root (`<root>` = the checkout the instance's paths are relative to) + print one log line a step,
// which `ckc bench grade` reads.
use super::plan::{self, Call, Part};
use super::{generate::identity_frame, procfs};
use crate::check::process::locate_swipl;
use crate::model_cli::{PRODUCER, producer};
use crate::trust::sha256_hex;
use ckc_kernel::{EAsk, ESrc, EWarm, EWfOutcome, contract};
use std::fmt::Display;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, ErrorKind, Read, Write};
use std::path::{Path, PathBuf, absolute};
use std::process::{Child, ChildStdin, ChildStdout, Command, ExitCode, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::SeqCst};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

const SAMPLE: Duration = Duration::from_millis(5);

// The end of a run that is not complete: rc 2 = the harness's own trouble, 3 = the producer's, 4 =
// the knowledge base's refusal.
struct Stop(u8, String);
impl<E: Display> From<E> for Stop {
    fn from(e: E) -> Self {
        Self(2, e.to_string())
    }
}
type Run<T> = Result<T, Stop>;

pub(super) fn warm(args: &[String]) -> ExitCode {
    logged(args, warm_run)
}
pub(super) fn cold(args: &[String]) -> ExitCode {
    logged(args, cold_run)
}

fn logged(args: &[String], run: fn(&Instance, &str, &Path) -> Run<usize>) -> ExitCode {
    // Before any input is read: a log without this line never started.
    println!("start\t{}", std::process::id());
    let end = match args {
        [root, dir, what, work] => Instance::read(Path::new(root), Path::new(dir))
            .and_then(|i| run(&i, what, &absolute(work)?)),
        _ => {
            Err("usage: ckc bench <run|cold> <root> <instance dir> <calls|kind> <work dir>".into())
        }
    };
    let (rc, why) = match end {
        Ok(n) => (0, format!("complete {n}")),
        Err(Stop(rc, why)) => (rc, line(&why)),
    };
    println!("end\t{why}");
    ExitCode::from(rc)
}
fn line(text: &str) -> String {
    text.trim().replace(['\t', '\n'], " ")
}

struct Instance {
    root: PathBuf,
    dir: PathBuf,
    // Every document as listed, in load order; the instance's own patient = those that no
    // directory `copies` holds.
    names: Vec<String>,
    all: Vec<PathBuf>,
    own: Vec<PathBuf>,
    composition: String,
}
impl Instance {
    fn read(root: &Path, dir: &Path) -> Run<Self> {
        let (root, dir) = (absolute(root)?, absolute(dir)?);
        let list = plan::text(&dir.join("composition.tsv"))?;
        let names = list
            .lines()
            .filter(|l| !l.is_empty() && !l.starts_with('#'));
        let names: Vec<_> = names.map(String::from).collect();
        let all: Vec<_> = names.iter().map(|n| root.join(n)).collect();
        // Below the instance where it holds the file: a directory above it can be named `copies` too.
        let copied = |(name, path): (&String, &PathBuf)| {
            let below = path.strip_prefix(&dir).unwrap_or(Path::new(name));
            below.iter().any(|part| part == "copies")
        };
        let pairs = names.iter().zip(&all);
        let own: Vec<_> = pairs.filter(|p| !copied(*p)).map(|p| p.1.clone()).collect();
        if own.is_empty() || own.len() == all.len() {
            return Err("an instance = documents under /copies/ + a patient's".into());
        }
        let mut read = Self {
            root,
            dir,
            names,
            all,
            own,
            composition: String::new(),
        };
        read.composition = read.identity()?;
        let name = read.dir.file_name().unwrap_or_default().to_string_lossy();
        println!("instance\t{name}\t{}\t{}", read.composition, read.all.len());
        Ok(read)
    }
    fn identity(&self) -> Run<String> {
        let mut files = Vec::new();
        for name in &self.names {
            let bytes = fs::read(self.root.join(name)).map_err(|e| format!("{name}: {e}"))?;
            files.push((name.as_str(), bytes.len() as u64, sha256_hex(&bytes)));
        }
        let schema = contract::schema_file();
        Ok(identity_frame(
            (schema.len() as u64, &sha256_hex(&schema)),
            files.iter().map(|(n, size, sha)| (*n, *size, sha.as_str())),
        ))
    }
    // After the clocks: the files that both programs read are still the composition the log names.
    fn unchanged(&self) -> Run<()> {
        match self.identity()? == self.composition {
            true => Ok(()),
            false => Err("the instance changed during the run".into()),
        }
    }
    fn question(&self, kind: &str) -> Option<PathBuf> {
        let file = || self.dir.join(format!("queries/{kind}.pl"));
        (kind != "model").then(file)
    }
}

// A consumer world of the test suite as the compiler writes a document: its own first line in place
// of the fixture's comment.
fn world(name: &str) -> Run<Vec<u8>> {
    let text = plan::text(Path::new(&format!("tests/consumer/{name}.pl.in")))?;
    let body = text.lines().skip_while(|l| l.starts_with('%'));
    let head = format!(
        "% {name}.pl compiled from ACE by ace_to_pl; regenerate via ckc compile; do not edit.\n"
    );
    Ok(body.fold(head, |t, l| t + l + "\n").into_bytes())
}

fn harness() -> Run<PathBuf> {
    let swipl = locate_swipl().ok_or("no swipl")?.canonicalize()?;
    let sha = |p: &Path| fs::read(p).map(|b| sha256_hex(&b));
    let own = sha(Path::new("/proc/self/exe"))?;
    println!("harness\tckc {own}\tswipl {}", sha(&swipl)?);
    Ok(swipl)
}

// The producer in its serve mode (contract wfc D11): `ok` + LF once loaded, one line a request; any
// other byte on its stdout or stderr ends its use.
struct Prolog {
    child: Child,
    to: Option<ChildStdin>,
    from: BufReader<ChildStdout>,
    errors: PathBuf,
}
impl Prolog {
    fn start(swipl: &Path, work: &Path) -> Run<Self> {
        let errors = work.join("producer.err");
        let mut command = producer(swipl, work, "serve");
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(File::create(&errors)?)
            .spawn()?;
        let from = BufReader::new(child.stdout.take().ok_or("no stdout")?);
        let to = child.stdin.take();
        Ok(Self {
            child,
            to,
            from,
            errors,
        })
    }
    fn ask(&mut self, request: &str) -> Run<()> {
        let to = self.to.as_mut().ok_or("no stdin")?;
        let sent = to.write_all(request.as_bytes()).and_then(|()| to.flush());
        sent.map_err(|e| Stop(3, format!("producer {e}")))?;
        self.ready()
    }
    fn ready(&mut self) -> Run<()> {
        let mut reply = Vec::new();
        self.from.read_until(b'\n', &mut reply)?;
        self.quiet()?;
        match &reply[..] {
            b"ok\n" => Ok(()),
            b"" => Err(Stop(3, "producer ended".into())),
            _ => Err(said(&reply)),
        }
    }
    fn quiet(&self) -> Run<()> {
        match fs::read(&self.errors)? {
            none if none.is_empty() => Ok(()),
            bytes => Err(said(&bytes)),
        }
    }
    fn stop(&mut self) -> Run<()> {
        drop(self.to.take());
        let mut rest = Vec::new();
        self.from.read_to_end(&mut rest)?;
        let status = self.child.wait()?;
        self.quiet()?;
        match () {
            () if !rest.is_empty() => Err(said(&rest)),
            () if !status.success() => Err(Stop(3, format!("producer {status}"))),
            () => Ok(()),
        }
    }
}
fn said(bytes: &[u8]) -> Stop {
    let text = String::from_utf8_lossy(bytes);
    Stop(3, format!("producer {}", line(&text)))
}
impl Drop for Prolog {
    fn drop(&mut self) {
        self.child.kill().ok();
        self.child.wait().ok();
    }
}

// Live memory of the kernel's process + of SWI-Prolog's, read every 5 ms: the largest sum since the
// last `take` + each one's own maximum over the run.
struct Sampler {
    stop: Arc<AtomicBool>,
    sum: Arc<AtomicU64>,
    own: Arc<[AtomicU64; 2]>,
    thread: JoinHandle<()>,
}
impl Sampler {
    fn start(read: impl Fn() -> [(u64, u64); 2] + Send + 'static) -> Self {
        let stop = Arc::<AtomicBool>::default();
        let sum = Arc::<AtomicU64>::default();
        let own = Arc::<[AtomicU64; 2]>::default();
        let at = (stop.clone(), sum.clone(), own.clone());
        let thread = std::thread::spawn(move || {
            while !at.0.load(SeqCst) {
                let now = read();
                at.1.fetch_max(now[0].0 + now[1].0, SeqCst);
                at.2[0].fetch_max(now[0].1, SeqCst);
                at.2[1].fetch_max(now[1].1, SeqCst);
                std::thread::sleep(SAMPLE);
            }
        });
        Self {
            stop,
            sum,
            own,
            thread,
        }
    }
    fn take(&self) -> u64 {
        self.sum.swap(0, SeqCst)
    }
    fn end(self) {
        self.stop.store(true, SeqCst);
        self.thread.join().ok();
        let [kernel, prolog] = [0, 1].map(|i| self.own[i].load(SeqCst));
        println!("memory\t{kernel}\t{prolog}");
    }
}

fn outcome(o: &EWfOutcome) -> String {
    let said = |x: &ckc_kernel::EOut| line(&String::from_utf8_lossy(&x.err));
    match o {
        EWfOutcome::Verified(n) => format!("verified {n}"),
        EWfOutcome::Admitted => "admitted".into(),
        EWfOutcome::Refused(x) => format!("refused {}", said(x)),
        EWfOutcome::Indeterminate(x) => format!("indeterminate {}", said(x)),
        EWfOutcome::Input(_) => "input".into(),
    }
}

fn warm_run(instance: &Instance, spec: &str, work: &Path) -> Run<usize> {
    let calls = plan::calls(spec)?;
    let swipl = harness()?;
    fs::create_dir_all(work.join("answers"))?;
    fs::write(work.join("producer.pl"), PRODUCER)?;
    fs::write(work.join("schema.pl"), contract::schema_file())?;
    for name in ["cancer", "minor"] {
        fs::write(work.join(format!("{name}.pl")), world(name)?)?;
    }
    println!("host\t{}", procfs::host());
    let started = Instant::now();
    let knowledge = instance.all.iter().filter(|p| !instance.own.contains(p));
    let mut paths = String::from("schema.pl\n");
    let mut docs = Vec::new();
    for p in knowledge {
        paths.push_str(p.to_str().ok_or("a path is not UTF-8")?);
        paths.push('\n');
        docs.push(fs::read(p)?);
    }
    fs::write(work.join("paths"), paths)?;
    let mut prolog = Prolog::start(&swipl, work)?;
    let (me, other) = (std::process::id(), prolog.child.id());
    println!("capsule\t{}", procfs::capsule(other));
    let sampler = Sampler::start(move || [procfs::memory(me), procfs::memory(other)]);
    let mut kernel =
        contract::wf_load(&docs).map_err(|o| Stop(4, format!("load {}", outcome(&o))))?;
    drop(docs);
    let kernel_s = started.elapsed().as_secs_f64();
    prolog.ready()?;
    let ready_s = started.elapsed().as_secs_f64();
    println!("ready\t{ready_s:.3}\t{kernel_s:.3}\t{}", sampler.take());
    println!("host\t{}", procfs::host());
    for (i, call) in calls.iter().enumerate() {
        kernel = one(instance, call, i, work, kernel, &mut prolog, &sampler)?;
        // The host's state after each kind of call.
        if calls.get(i + 1).is_none_or(|c| c.kind != call.kind) {
            println!("host\t{}", procfs::host());
        }
    }
    prolog.stop()?;
    sampler.end();
    instance.unchanged()?;
    // After the clocks: the bytes each closed file holds.
    for i in 0..calls.len() {
        digest(work, i)?;
    }
    Ok(calls.len())
}

// One request. Its clock runs from the first byte of the patient's facts read to the accepted
// answer in its closed file; the producer's removal of a call's facts +
// tables falls into that clock or into the next call's.
fn one(
    instance: &Instance,
    call: &Call,
    i: usize,
    work: &Path,
    kernel: EWarm,
    prolog: &mut Prolog,
    sampler: &Sampler,
) -> Run<EWarm> {
    let patient = match call.patient {
        "own" => instance.own.clone(),
        name => vec![work.join(format!("{name}.pl"))],
    };
    let question = instance.question(call.kind);
    let (answer, list) = (work.join(format!("answers/{i}")), work.join("list"));
    // The call's own list or none: an earlier call's file would read as this one's.
    match fs::remove_file(&list) {
        Err(e) if e.kind() != ErrorKind::NotFound => return Err(e.into()),
        _ => {}
    }
    let tasks = ["thread-self".to_string(), prolog.child.id().to_string()];
    let before = tasks.each_ref().map(|t| procfs::waited(t));
    sampler.take();
    let started = Instant::now();
    let facts = patient
        .iter()
        .map(fs::read)
        .collect::<Result<Vec<_>, _>>()?;
    let asked = question.as_ref().map(fs::read).transpose()?;
    let sha = asked.as_ref().map(|q| sha256_hex(q)).unwrap_or_default();
    let mut request = format!("{}\t", list.display());
    if let Some(q) = &question {
        request += &q.to_string_lossy();
    }
    request = request + "\t" + &sha;
    for p in &patient {
        request = request + "\t" + &p.to_string_lossy();
    }
    prolog.ask(&(request + "\n"))?;
    let prolog_s = started.elapsed().as_secs_f64();
    let given = fs::read(&list).map_err(|e| Stop(3, format!("producer list: {e}")))?;
    let ask = match asked {
        None => EAsk::Model(given),
        Some(q) => EAsk::Answers(ESrc::Bytes(q), sha.into_bytes(), given),
    };
    let (kernel, said) = contract::wf_call(kernel, &facts, &Vec::new(), &ask);
    let check_s = started.elapsed().as_secs_f64() - prolog_s;
    if let (EWfOutcome::Verified(_), EAsk::Model(b) | EAsk::Answers(_, _, b)) = (&said, &ask) {
        File::create_new(&answer)?.write_all(b)?;
    }
    let call_s = started.elapsed().as_secs_f64();
    let after = tasks.each_ref().map(|t| procfs::waited(t));
    let part = match call.part {
        Part::Reset => "reset",
        Part::First => "first",
        Part::Graded => "graded",
    };
    println!(
        "call\t{i}\t{}\t{}\t{part}\t{prolog_s:.9}\t{check_s:.9}\t{call_s:.9}\t{:.9}\t{}\t{}",
        call.kind,
        call.patient,
        after[0] - before[0] + after[1] - before[1],
        sampler.take(),
        outcome(&said)
    );
    Ok(kernel)
}

fn digest(work: &Path, i: usize) -> Run<()> {
    let path = work.join(format!("answers/{i}"));
    if path.exists() {
        println!("digest\t{i}\t{}", sha256_hex(&fs::read(&path)?));
        fs::remove_file(&path)?;
    }
    Ok(())
}

// One process a question, every document read + checked anew.
fn cold_run(instance: &Instance, kind: &str, work: &Path) -> Run<usize> {
    let swipl = harness()?;
    fs::create_dir_all(work.join("answers"))?;
    // `v1 model` reads a row's payload cell + asks nothing of its content.
    let payload = work.join("payload");
    fs::write(&payload, "\n")?;
    let rows = instance
        .all
        .iter()
        .map(|p| format!("{}\t{}\n", p.display(), payload.display()));
    let manifest = work.join("manifest.tsv");
    fs::write(&manifest, rows.collect::<String>())?;
    println!("host\t{}", procfs::host());
    let mut command = Command::new("/proc/self/exe");
    command
        .args(["v1", "model"])
        .arg(&manifest)
        .args(instance.question(kind));
    command.env("SWIPL", &swipl).stdin(Stdio::null());
    command.stdout(File::create_new(work.join("answers/0"))?);
    let errors = work.join("errors");
    command.stderr(File::create(&errors)?);
    let started = Instant::now();
    let mut child = command.spawn()?;
    let pid = child.id();
    println!("capsule\t{}", procfs::capsule(pid));
    let sampler = Sampler::start(move || {
        let below = procfs::children(pid).into_iter().map(procfs::memory);
        let sum = |a: (u64, u64), b: (u64, u64)| (a.0 + b.0, a.1 + b.1);
        [procfs::memory(pid), below.fold((0, 0), sum)]
    });
    let status = child.wait()?;
    let call_s = started.elapsed().as_secs_f64();
    let said = match status.code() {
        Some(0) => "verified 0".to_string(),
        _ => line(&format!("{status} {}", plan::text(&errors)?)),
    };
    println!(
        "call\t0\t{kind}\town\tcold\t0\t0\t{call_s:.9}\t0\t{}\t{said}",
        sampler.take()
    );
    println!("host\t{}", procfs::host());
    sampler.end();
    instance.unchanged()?;
    if status.success() {
        digest(work, 0)?;
    }
    Ok(1)
}
