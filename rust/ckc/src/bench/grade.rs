// `ckc bench grade <runs dir> [<attempt>]` (contract sb2 D4): the verdict of one attempt, or of the whole
// acceptance series with its report. Reads bench/sb/{acceptance,annex} of the repository root it
// starts in. rc 0 = pass, 1 = miss, 3 = void (an attempt) | no verdict (the series), 2 = usage.
use super::plan::{self, Part, Plan, Res, Row};
use std::collections::BTreeMap;
use std::fs::read_to_string;
use std::path::Path;
use std::process::ExitCode;

const BUDGET_S: f64 = 300.0;
const BUDGET_B: u64 = 32_000_000_000;
const RATIO: f64 = 2.0;
const CAPSULE: &str = "memory 34359738368 swap 0 cpus 2-3,6-7 prolog 2-3,6-7";
const SHIELD: &str = "0-1,4-5";
// What the series must record about itself; the host's one resident node stands still from start to
// end (contract sb2 D5; its name stays on the host).
const NODE: &str = "1 unit inactive";
const CHECKS: [(&str, &str); 4] = [
    ("clean", "ok"),
    ("paused", NODE),
    ("held", NODE),
    ("same", "ok"),
];
// Student's t, one-sided 95 %, 1 to 10 degrees of freedom.
const T95: [f64; 10] = [
    6.314, 2.920, 2.353, 2.132, 2.015, 1.943, 1.895, 1.860, 1.833, 1.812,
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Verdict {
    Pass,
    Miss,
    Void,
}
use Verdict::{Miss, Pass, Void};
impl Verdict {
    fn name(self) -> &'static str {
        match self {
            Pass => "pass",
            Miss => "miss",
            Void => "void",
        }
    }
    fn rc(self) -> ExitCode {
        ExitCode::from(match self {
            Pass => 0,
            Miss => 1,
            Void => 3,
        })
    }
}

// A number that cannot be read is None: the outcome beside it still counts.
struct Timed {
    i: Option<usize>,
    kind: String,
    patient: String,
    part: String,
    call_s: Option<f64>,
    wait_s: Option<f64>,
    peak: Option<u64>,
    said: String,
}
impl Timed {
    fn whole(&self) -> bool {
        self.i.is_some() && self.call_s.is_some() && self.wait_s.is_some() && self.peak.is_some()
    }
}
#[derive(Default)]
struct Log {
    started: bool,
    harness: String,
    composition: String,
    capsule: String,
    // The load's seconds + its largest live sum, each read alone: a field that is no number hides no
    // reading beside it.
    ready: Option<f64>,
    load: Option<u64>,
    calls: Vec<Timed>,
    digests: Vec<(usize, String)>,
    own: [Option<u64>; 2],
    end: String,
    // The names of the records a run writes once, as often as they stand here.
    once: Vec<String>,
}
impl Log {
    fn parse(text: &str) -> Self {
        let mut log = Self::default();
        for line in text.lines() {
            let (name, rest) = line.split_once('\t').unwrap_or((line, ""));
            let cells = rest.split('\t').collect::<Vec<_>>();
            if !["host", "call", "digest"].contains(&name) {
                log.once.push(name.into());
            }
            match (name, &cells[..]) {
                ("start", _) => log.started = true,
                ("harness", _) => log.harness = rest.into(),
                ("instance", [name, sha, _]) => log.composition = format!("{name} {sha}"),
                ("capsule", _) => log.capsule = rest.into(),
                ("ready", [s, _, peak]) => {
                    log.ready = seconds(s);
                    log.load = log.load.max(peak.parse().ok());
                }
                ("call", c) => log.calls.extend(timed(c)),
                ("digest", [i, sha]) => {
                    log.digests
                        .extend(i.parse().ok().map(|i| (i, sha.to_string())));
                }
                ("memory", own) => {
                    for (most, own) in log.own.iter_mut().zip(own) {
                        *most = (*most).max(own.parse().ok());
                    }
                }
                ("end", _) if !failed(&log.end) => log.end = rest.into(),
                _ => {}
            }
        }
        log
    }
    // The largest reading: every sampled sum, each process's own maximum summed.
    fn peak(&self) -> u64 {
        let own = self
            .own
            .iter()
            .flatten()
            .fold(0, |a: u64, b| a.saturating_add(*b));
        let load = self.load.unwrap_or(0);
        self.calls
            .iter()
            .filter_map(|c| c.peak)
            .fold(own.max(load), u64::max)
    }
    // The seconds of a block's calls.
    fn block(&self, kind: &str, patient: &str, part: &str) -> Vec<f64> {
        let those = self.calls.iter();
        let those = those.filter(|c| (&*c.kind, &*c.patient, &*c.part) == (kind, patient, part));
        those.filter_map(|c| c.call_s).collect()
    }
    fn has(&self, name: &str) -> bool {
        self.once.iter().any(|n| n == name)
    }
    // A record that stands twice, or a call whose numbers cannot be read: the log is no run's.
    fn odd(&self) -> bool {
        let twice = |i: usize| self.once[..i].contains(&self.once[i]);
        (0..self.once.len()).any(twice) || !self.calls.iter().all(Timed::whole)
    }
}
fn failed(end: &str) -> bool {
    end.starts_with("load ") || end.starts_with("producer ")
}
fn seconds(x: &str) -> Option<f64> {
    x.parse().ok().filter(|s: &f64| s.is_finite() && *s >= 0.0)
}
// `<number> <kind> <patient> <part> <prolog s> <check s> <call s> <wait s> <peak bytes> <outcome>`
fn timed(c: &[&str]) -> Option<Timed> {
    let [i, kind, patient, part, _, _, call, wait, peak, said] = c else {
        return None;
    };
    Some(Timed {
        i: i.parse().ok(),
        kind: kind.to_string(),
        patient: patient.to_string(),
        part: part.to_string(),
        call_s: seconds(call),
        wait_s: seconds(wait),
        peak: peak.parse().ok(),
        said: said.to_string(),
    })
}

// (kind, patient, part) of each call a row plans.
fn wanted(row: &Row) -> Res<Vec<(&str, &str, &str)>> {
    let part = |p| match p {
        Part::Reset => "reset",
        Part::First => "first",
        Part::Graded => "graded",
    };
    let calls = plan::calls(&row.calls)?;
    Ok(match row.role.as_str() {
        "cold" => vec![(calls[0].kind, "own", "cold")],
        _ => calls
            .iter()
            .map(|c| (c.kind, c.patient, part(c.part)))
            .collect(),
    })
}

// A failure of the system under test outranks every defect of the evidence.
fn judge(plan: &Plan, row: &Row, dir: &Path, harness: &str) -> Res<(Verdict, String, Log)> {
    let text = |name: &str| read_to_string(dir.join(name)).unwrap_or_default();
    let (log, unit) = (Log::parse(&text("run.log")), text("unit.txt"));
    let want = wanted(row)?;
    let (v, why) = verdict(plan, row, &want, &log, &unit, &text("shield.tsv"), harness);
    Ok((v, why, log))
}
fn verdict(
    plan: &Plan,
    row: &Row,
    want: &[(&str, &str, &str)],
    log: &Log,
    unit: &str,
    shield: &str,
    harness: &str,
) -> (Verdict, String) {
    let cold = row.role == "cold";
    let mut odd = log.calls.len() != want.len() || log.odd();
    for (i, c) in log.calls.iter().enumerate() {
        let name = format!("call {i} ({} {} {})", c.kind, c.patient, c.part);
        odd |= c.i != Some(i) || want.get(i) != Some(&(&*c.kind, &*c.patient, &*c.part));
        if !c.said.starts_with("verified ") {
            return (Miss, format!("{name}: {}", c.said));
        }
        if let Some(s) = c.call_s.filter(|s| *s > BUDGET_S && !cold) {
            return (Miss, format!("{name}: {s:.1} s"));
        }
        let pin = plan.pin(&row.instance, &c.kind, &c.patient);
        let mut answers = log.digests.iter().filter(|d| Some(d.0) == c.i);
        if let Some(pin) = pin
            && answers.any(|(_, got)| got != pin)
        {
            return (Miss, format!("{name}: the answer is not the oracle's"));
        }
    }
    if failed(&log.end) {
        return (Miss, log.end.clone());
    }
    let rc = ended(unit);
    let rc = rc.as_deref();
    let timeout = unit.contains("result: timeout");
    if log.started && unit.contains("result: oom-kill") {
        return (Miss, "the unit ended by its memory cap".into());
    }
    if timeout && log.has("ready") {
        return (Miss, "the unit ended by its time limit".into());
    }
    if log.started && !timeout && !matches!(rc, None | Some("0" | "2")) {
        return (
            Miss,
            format!(
                "rc {}: a process of the system ended",
                rc.unwrap_or_default()
            ),
        );
    }
    if log.peak() > BUDGET_B && !cold {
        return (Miss, format!("{} bytes of memory", log.peak()));
    }
    let void = |why: &str| (Void, why.to_string());
    if !log.started {
        return void("the harness never started");
    }
    let complete = log.end == format!("complete {}", want.len());
    let mut digests = log.digests.iter().map(|d| d.0).collect::<Vec<_>>();
    digests.sort_unstable();
    let digests = digests.into_iter().eq(0..want.len());
    if rc != Some("0") || !complete || !digests {
        return (
            Void,
            format!("incomplete: rc {}, end {:?}", rc.unwrap_or("none"), log.end),
        );
    }
    if odd {
        return void("other calls than the plan's");
    }
    let measured = log.own.iter().all(|m| m.is_some_and(|m| m > 0));
    let load = [log.has("ready"), log.ready.is_some(), log.load.is_some()];
    if !measured || load != [!cold; 3] {
        return void("no load or memory record");
    }
    if Some(&*log.composition)
        != plan
            .composition(&row.instance)
            .map(|c| format!("{} {c}", row.instance))
            .as_deref()
    {
        return void("another composition");
    }
    if harness.is_empty() || log.harness != harness || log.capsule != CAPSULE {
        return void("another program or capsule");
    }
    let covered = |(r, end): (&Vec<&str>, &str)| {
        r.len() == 3 && r[0] == end && r[1].parse().is_ok_and(|n: u32| n >= 3) && r[2] == SHIELD
    };
    let ends = plan::rows(shield).collect::<Vec<_>>();
    if ends.len() != 2 || !ends.iter().zip(["shielded", "final"]).all(covered) {
        return void("a slice or scope stood outside the shield");
    }
    (Pass, format!("{} calls", want.len()))
}
// Whether the log's last record + the unit's exit status read.
pub(super) fn ends(text: &str) -> [bool; 2] {
    let log = Log::parse(text);
    let _ = log.peak();
    [!log.end.is_empty(), ended(text).is_some()]
}
// The exit status: the series tool's own line, else (its caller died) systemd's word on the process.
fn ended(unit: &str) -> Option<String> {
    let own = unit.lines().rev().find_map(|l| l.strip_prefix("rc="));
    own.map(String::from).or_else(|| {
        let said = unit.split("terminated with: code=").nth(1)?;
        let (code, rest) = said.lines().next()?.split_once(", status=")?;
        let status = rest.split('/').next()?;
        Some(match code {
            "exited" => status.into(),
            _ => format!("{code} {status}"),
        })
    })
}
fn blocks<'a>(want: &[(&'a str, &'a str, &'a str)]) -> Vec<(&'a str, &'a str)> {
    let graded = want.iter().filter(|w| w.2 == "graded");
    let mut out: Vec<_> = graded.map(|w| (w.0, w.1)).collect();
    out.dedup();
    out
}

// Of the odd count every whole run of the plan has (3 or 21); an incomplete run can show the upper
// middle one.
fn median(mut xs: Vec<f64>) -> f64 {
    xs.sort_by(f64::total_cmp);
    xs.get(xs.len() / 2).copied().unwrap_or(f64::NAN)
}
// R from launches: each `full` run between two `base` runs of its own gives one log ratio of the
// blocks' medians; the geometric mean + its nominal one-sided 95 % upper bound (Student's t over
// launches, as if their log ratios were independent + normal).
fn ratio(each: &[f64]) -> (f64, f64) {
    let n = each.len() as f64;
    let mean = each.iter().sum::<f64>() / n;
    let var = each.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (n - 1.0);
    let t = each.len().checked_sub(2).and_then(|d| T95.get(d));
    let bound = t.map_or(f64::NAN, |t| mean + t * (var / n).sqrt());
    (mean.exp(), bound.exp())
}

// One run, or a void one + its one replacement; anything else = no evidence.
fn attempts(
    plan: &Plan,
    row: &Row,
    runs: &Path,
    harness: &str,
) -> Res<Vec<(String, Verdict, String, Log)>> {
    let mut out = Vec::new();
    for id in [row.id.clone(), format!("{}r", row.id)] {
        let dir = runs.join(&id);
        if dir.is_dir() {
            let (v, why, log) = judge(plan, row, &dir, harness)?;
            out.push((id, v, why, log));
        }
    }
    Ok(out)
}
fn settled(row: &Row, tries: &[(String, Verdict, String, Log)]) -> Verdict {
    let of = tries.iter().map(|t| t.1).collect::<Vec<_>>();
    match (tries.first(), &of[..]) {
        (_, vs) if vs.contains(&Miss) => Miss,
        (Some(first), [Pass] | [Void, Pass]) if first.0 == row.id => Pass,
        _ => Void,
    }
}

// A key that stands twice says neither of its values.
fn record(runs: &Path) -> Res<BTreeMap<String, String>> {
    let text = plan::text(&runs.join("series.tsv"))?;
    let mut rows = BTreeMap::<String, String>::new();
    for (k, v) in text.lines().filter_map(|l| l.split_once('\t')) {
        let row = rows.entry(k.into());
        row.and_modify(|had| *had += &format!(" | {v}"))
            .or_insert_with(|| v.into());
    }
    Ok(rows)
}

fn report(plan: &Plan, runs: &Path) -> Res<(Verdict, String)> {
    let record = record(runs)?;
    let harness = record.get("harness").cloned().unwrap_or_default();
    let mut out = String::from(
        "| run | instance | verdict | calls | ready s | first call s | graded calls: median (max) s of n; the first scheduled one | largest wait for a CPU in a graded call | peak GB |\n|---|---|---|---|---|---|---|---|---|\n",
    );
    let mut all = Vec::new();
    let mut last = Vec::new();
    let (mut longest, mut largest) = ((0.0, String::new()), (0, String::new()));
    for row in &plan.rows {
        let mut tries = attempts(plan, row, runs, &harness)?;
        let v = settled(row, &tries);
        for (id, v, why, log) in &tries {
            let mut cells = Vec::new();
            for (kind, patient) in blocks(&wanted(row)?) {
                let xs = log.block(kind, patient, "graded");
                let first = log.block(kind, patient, "first");
                let max = xs.iter().copied().fold(0.0, f64::max);
                let first = first.first().copied().unwrap_or(f64::NAN);
                cells.push(format!(
                    "{kind} {patient} {:.3} ({max:.3}) of {}; {first:.3}",
                    median(xs.clone()),
                    xs.len()
                ));
            }
            if row.role == "cold" {
                cells.extend(log.calls.first().map(|c| c.kind.clone()));
            }
            let ready = log.ready.map_or("-".into(), |s| format!("{s:.1}"));
            let first = log.calls.first().and_then(|c| c.call_s);
            let first = first.map_or("-".into(), |s| format!("{s:.3}"));
            let waits = log.calls.iter().filter(|c| c.part == "graded");
            let shares = waits.filter_map(|c| Some(c.wait_s? / c.call_s?));
            let wait = shares.fold(0.0, f64::max) * 100.0;
            let gb = log.peak() as f64 / 1e9;
            let (n, cells) = (log.calls.len(), cells.join("<br>"));
            out += &format!(
                "| {id} | {} | {}: {why} | {n} | {ready} | {first} | {cells} | {wait:.1} % | {gb:.2} |\n",
                row.instance,
                v.name()
            );
            if row.role != "cold" {
                for (i, c) in log.calls.iter().enumerate() {
                    if let Some(s) = c.call_s.filter(|s| *s > longest.0) {
                        longest = (s, format!("{id} call {i}, {} {}", c.kind, c.patient));
                    }
                }
                if log.peak() > largest.0 {
                    largest = (log.peak(), id.clone());
                }
            }
        }
        all.push(v);
        last.push(tries.pop().map(|t| t.3).filter(|_| v == Pass));
    }
    let q_one = |i: usize| {
        last[i]
            .as_ref()
            .map(|l| median(l.block("q-one", "own", "graded")).ln())
    };
    let role = |i: usize| plan.rows[i].role.as_str();
    let (mut each, mut sides) = (Vec::new(), [Vec::new(), Vec::new()]);
    for i in (0..plan.rows.len()).filter(|i| role(*i) == "full") {
        let is_base = |n: &usize| plan.rows.get(*n).is_some_and(|r| r.role == "base");
        let beside = [i.checked_sub(1), Some(i + 1)];
        let base = beside.map(|n| n.filter(is_base).and_then(q_one));
        if let (Some(full), [Some(a), Some(b)]) = (q_one(i), base) {
            each.push(full - (a + b) / 2.0);
            sides[0].push(full - a);
            sides[1].push(full - b);
        }
    }
    let fulls = plan.rows.iter().filter(|r| r.role == "full").count();
    let (r, bound) = ratio(&each);
    let shown = each
        .iter()
        .map(|x| format!("{:.3}", x.exp()))
        .collect::<Vec<_>>()
        .join(", ");
    all.push(match () {
        () if each.len() < fulls || bound.is_nan() => Void,
        () if bound <= RATIO => Pass,
        () => Miss,
    });
    let [before, after] = sides.map(|s| ratio(&s).0);
    out += &format!(
        "\n- {}: a question about one guideline, 99 dormant copies loaded against none: ratio {r:.3}, nominal one-sided 95 % t bound {bound:.3} over {} launches ({shown}); limit {RATIO}; against the run before alone {before:.3}, after alone {after:.3}\n",
        all[all.len() - 1].name(),
        each.len()
    );
    out += &format!(
        "- longest call {:.3} s ({}); limit {BUDGET_S} s\n",
        longest.0, longest.1
    );
    out += &format!(
        "- largest memory of both processes {} bytes ({}); limit {BUDGET_B}\n",
        largest.0, largest.1
    );
    for (name, want) in CHECKS {
        let said = record.get(name).map_or("no record", String::as_str);
        all.push(if said == want { Pass } else { Void });
        out += &format!("- {}: {name}: {said}\n", all[all.len() - 1].name());
    }
    for name in ["commit", "harness"] {
        out += &format!(
            "- {name}: {}\n",
            record.get(name).map_or("no record", String::as_str)
        );
    }
    let known = plan
        .rows
        .iter()
        .flat_map(|r| [r.id.clone(), format!("{}r", r.id)])
        .collect::<Vec<_>>();
    let found = std::fs::read_dir(runs)
        .map_err(|e| e.to_string())?
        .flatten();
    let found = found
        .filter(|d| d.path().is_dir())
        .map(|d| d.file_name().to_string_lossy().into_owned());
    let stray = found.filter(|d| !known.contains(d)).collect::<Vec<_>>();
    if !stray.is_empty() {
        all.push(Void);
        out += &format!("- void: runs outside the plan: {}\n", stray.join(", "));
    }
    let v = [Miss, Void]
        .into_iter()
        .find(|v| all.contains(v))
        .unwrap_or(Pass);
    out += &format!("\nverdict: {}\n", if v == Void { "none" } else { v.name() });
    Ok((v, out))
}

fn one(plan: &Plan, runs: &Path, attempt: &str) -> Res<(Verdict, String)> {
    let id = attempt.strip_suffix('r').unwrap_or(attempt);
    let row = plan.rows.iter().find(|r| r.id == id).ok_or("no such row")?;
    let harness = record(runs)?.remove("harness").unwrap_or_default();
    let (v, why, _) = judge(plan, row, &runs.join(attempt), &harness)?;
    Ok((v, format!("{attempt}\t{}\t{why}\n", v.name())))
}

pub(super) fn run(args: &[String]) -> ExitCode {
    let said = Plan::read(Path::new(".")).and_then(|plan| match args {
        [runs] => report(&plan, Path::new(runs)),
        [runs, attempt] => one(&plan, Path::new(runs), attempt),
        _ => Err("usage: ckc bench grade <runs dir> [<attempt>]".into()),
    });
    match said {
        Ok((v, text)) => {
            crate::say(text.as_bytes());
            v.rc()
        }
        Err(why) => {
            eprintln!("ckc: bench: grade: {why}");
            ExitCode::from(2)
        }
    }
}
