use super::{
    checker::{self, Files},
    reference::{query_text, raw_document},
    support::*,
};
use std::{
    process::Command,
    sync::Mutex,
    time::{Duration, Instant, SystemTime},
};

const DIGITS: usize = 512;
const TERM_DEPTH: usize = 1_000;
const TERM_BYTES: usize = 1_048_576;
const PARTIALS: usize = 50_000_000;
const READS: usize = 400_000_000;
const FACTS: usize = 20_000_000;
const INSTANCES: usize = 10_000_000;

#[track_caller]
fn bound(docs: Files, kind: &str) {
    let want = limit(kind);
    let lib = library(&docs, None, b"", true);
    assert_eq!(lib, want, "D5 fixture, {kind}");
    let s = Case::new(&docs);
    for args in [CHECK, MODEL] {
        s.twice(&mut s.fake(args, "sys.exit(23)"), &lib);
    }
}
#[test]
fn number_size() {
    let n = "9".repeat(DIGITS);
    let first = format!("guideline_cardinality(actual,x,na,exactly,{n})");
    let docs = vec![raw_document("k", &[&first])];
    let s = Case::new(&docs);
    let good = format!("{VERSION}{}{first}.\n", record("k"));
    s.put("list", &good);
    let lib = library(&docs, None, good.as_bytes(), true);
    assert_eq!(lib, meter(1, 3));
    s.twice(&mut s.command(CHECK), &lib);
    bound(
        vec![raw_document(
            "k",
            &[
                &first,
                "guideline_cardinality(actual,y,result,exactly,Y) :- guideline_cardinality(actual,x,na,exactly,X), guideline_product(exactly,X,exactly,2,exactly,Y)",
            ],
        )],
        "number_size",
    );
}
fn ladder(depth: usize, deps: &str) -> Files {
    let mut lines = vec!["guideline_entity(actual,x,k0,countable)".to_owned()];
    for n in 1..=depth {
        lines.push(format!("guideline_entity(actual,'$guideline_id'(product,k,1,ref({n}),[{deps}]),k{n},countable) :- guideline_entity(actual,X,k{},countable)",n-1));
    }
    vec![raw_document(
        "k",
        &lines.iter().map(String::as_str).collect::<Vec<_>>(),
    )]
}
#[test]
fn term_depth() {
    bound(ladder(TERM_DEPTH + 1, "X"), "term_size");
}
#[test]
fn term_width() {
    // One binder per level, repeated in the constructor; exponential text, linear source.
    bound(ladder(TERM_BYTES.ilog2() as usize + 1, "X,X"), "term_size");
}

// A fact is the longest term a list can hold: its text counts, without the `.` + the line end. The
// static gate reads `x` twice, each time as a longer term (contract rvk S1: its bound is its own).
#[test]
fn term_bytes() {
    let long = |bytes: usize| {
        let (head, tail) = ("guideline_entity(actual,x,", ",countable)");
        format!(
            "{head}{}{tail}",
            "a".repeat(bytes - head.len() - tail.len())
        )
    };
    let fact = long(TERM_BYTES);
    let docs = vec![raw_document("k", &[&fact])];
    let s = Case::new(&docs);
    let good = format!("{VERSION}{}{fact}.\n", record("k"));
    s.put("list", &good);
    let lib = library(&docs, None, good.as_bytes(), true);
    assert_eq!(lib, meter(1, 3));
    s.twice(&mut s.command(CHECK), &lib);
    bound(
        vec![raw_document("k", &[&long(TERM_BYTES + 1)])],
        "term_size",
    );
}

// One rule with > INSTANCES matches, each kept for its negation.
#[test]
fn work() {
    let n = 222_usize;
    assert!(n < FACTS && n.pow(3) > INSTANCES);
    let mut lines = (0..n)
        .map(|i| format!("guideline_event(actual,x{i},see)"))
        .collect::<Vec<_>>();
    lines.push("guideline_exclusion(yes) :- guideline_event(actual,A,see), guideline_event(actual,B,see), guideline_event(actual,C,see), \\+ guideline_exclusion(never)".to_owned());
    let docs = vec![raw_document(
        "k",
        &lines.iter().map(String::as_str).collect::<Vec<_>>(),
    )];
    let _guard = HEAVY.lock().unwrap_or_else(|e| e.into_inner());
    assert_eq!(library(&docs, None, b"", true), limit("work"));
    let s = Case::new(&docs);
    for args in [CHECK, MODEL] {
        assert_eq!(s.run(&mut s.fake(args, "sys.exit(23)")), limit("work"));
    }
}

// --- P8: a deadline that ends one named phase ---
// The phase under test must outlast the deadline, and the deadline all that comes before that phase:
// the input grows until an undisturbed run on this host shows both.
const TIMES: u32 = 3;

// A load of n statements: read, admitted, gated, listed.
fn wide(n: usize) -> Files {
    let lines = (0..n)
        .map(|i| format!("guideline_event(actual,x{i},see)"))
        .collect::<Vec<_>>();
    vec![raw_document(
        "k",
        &lines.iter().map(String::as_str).collect::<Vec<_>>(),
    )]
}

// n^3 reads in one question over n statements: two unbound goals, then one whose two fields no
// statement has equal. No answer survives.
fn reads(n: usize) -> (Files, Vec<u8>) {
    assert!(
        n.pow(3) < READS && n.pow(2) < PARTIALS,
        "this host outruns the bounds"
    );
    let lines = (0..n)
        .map(|i| format!("guideline_preference(actual,e,x{i},y{i})"))
        .collect::<Vec<_>>();
    let (a, b, c) = (
        "guideline_preference(actual,e,A,B)",
        "guideline_preference(actual,e,C,D)",
        "guideline_preference(actual,e,E,E)",
    );
    let q = query_text(&format!("','({a},','({b},{c}))"), "[answer(A,wh(what))]");
    (
        vec![raw_document(
            "k",
            &lines.iter().map(String::as_str).collect::<Vec<_>>(),
        )],
        q,
    )
}

// One heavy input at a time, also on a many-core runner.
static HEAVY: Mutex<()> = Mutex::new(());
struct Timed {
    row: Row,
    start: SystemTime,
    whole: Duration,
}
fn timed(s: &Case, cmd: &mut Command) -> Timed {
    let (start, clock) = (SystemTime::now(), Instant::now());
    let row = s.run(cmd);
    Timed {
        row,
        start,
        whole: clock.elapsed(),
    }
}
// How long after the start the stand-in left its mark.
fn mark(s: &Case, label: &str, run: &Timed) -> Option<Duration> {
    let at = std::fs::metadata(s.log(label)).ok()?.modified().unwrap();
    Some(at.duration_since(run.start).unwrap())
}
#[track_caller]
fn expiry(args: &[&str]) {
    let _guard = HEAVY.lock().unwrap_or_else(|e| e.into_inner());
    let ask = args == ASK;
    let (mut n, mut late) = (if ask { 200 } else { 100_000 }, 0);
    loop {
        let (docs, q, want) = if ask {
            let (docs, q) = reads(n);
            (docs, Some(q), proof("answers(line(1))"))
        } else {
            (wide(n), None, proof("model(line(1))"))
        };
        let s = Case::new(&docs);
        s.put("question", q.as_deref().unwrap_or_default());
        let mut cmd = s.fake(args, &format!("{COPY}\nmarker('done')"));
        let free = timed(&s, &mut cmd);
        assert_eq!(free.row, want);
        // (before the phase, the phase itself)
        let (before, phase) = if ask {
            let done = mark(&s, "done", &free).unwrap();
            (done, free.whole.saturating_sub(done))
        } else if args == MODEL {
            (Duration::ZERO, mark(&s, "probe", &free).unwrap())
        } else {
            let clock = Instant::now();
            assert!(checker::open(&docs).is_ok());
            (Duration::ZERO, clock.elapsed().min(free.whole))
        };
        let deadline = (before * 2).as_secs() + 1;
        eprintln!(
            "{args:?} n={n}: {before:?} before, {phase:?} in the phase, deadline {deadline} s"
        );
        let need = Duration::from_secs(deadline) * TIMES;
        if phase < need {
            let short = (need.as_secs_f64() / phase.as_secs_f64() * 1.3).min(16.0);
            n = (n as f64 * if ask { short.cbrt() } else { short }) as usize + 1;
            continue;
        }
        cmd.env(KNOB, deadline.to_string());
        let cut = timed(&s, &mut cmd);
        assert_eq!(cut.row, limit("deadline"));
        assert!(cut.whole >= Duration::from_secs(deadline));
        // The clock ended the run, not the phase: that one lasts 3 deadlines.
        if cut.whole >= Duration::from_secs(2 * deadline) {
            late += 1;
            assert!(late < 3, "three runs outlived twice their deadline");
            continue;
        }
        if ask {
            // The producer had ended well before the deadline, else a slower moment of the host.
            match mark(&s, "done", &cut) {
                Some(done) if done * 4 < Duration::from_secs(deadline) * 3 => {}
                other => {
                    eprintln!("the producer ended at {other:?}: once more");
                    continue;
                }
            }
        } else {
            assert_eq!(inventory(&s.path("log")).len(), 0, "past the load");
        }
        assert_eq!(free.row, library(&docs, q.as_deref(), b"", args == CHECK));
        return;
    }
}
#[test]
fn model_load_deadline() {
    expiry(MODEL);
}
#[test]
fn standalone_load_deadline() {
    expiry(CHECK);
}
#[test]
fn kernel_check_deadline() {
    expiry(ASK);
}
