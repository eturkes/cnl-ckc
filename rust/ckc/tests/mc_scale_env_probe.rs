// Spike probe (wip/amend-spike; never merged): mc D5's envelope reader + the core check + the
// question path over the producer port's own files, timed by stage with each stage's own peak RSS
// (/proc/self/clear_refs = 5 resets VmHWM). MC_COMP = a composition (one document path per line,
// relative to MC_ROOT; the trailing run of /intakes/ + /patient.pl paths = the patient side, so G3
// runs; MC_PB=last = the last path alone); MC_OUT = the port's output directory (model +
// certificate); the composition's queries/q-one.pl + q-patient.pl run through mc_answer.
use ckc_kernel::{EMcItem, EMcOutcome, EMcStage, ESrc, contract};
use std::time::Instant;

fn reset_peak() {
    let _ = std::fs::write("/proc/self/clear_refs", "5");
}

fn peak_mb() -> u64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("VmHWM:"))
                .and_then(|l| l.split_whitespace().nth(1)?.parse::<u64>().ok())
        })
        .map_or(0, |kb| kb / 1024)
}

fn outcome(v: &Result<EMcOutcome, ckc_kernel::EMcInput>) -> String {
    match v {
        Ok(EMcOutcome::Verified) => "verified".to_owned(),
        Ok(EMcOutcome::VerifiedResult(b)) => format!("verified-result:{}-bytes", b.len()),
        Ok(EMcOutcome::Indeterminate(_)) => "indeterminate".to_owned(),
        Ok(EMcOutcome::Refused(st, i)) => format!(
            "refused:{}:{}",
            match st {
                EMcStage::Admission => "admission",
                EMcStage::Question => "question",
                EMcStage::Identity => "identity",
                EMcStage::Coverage => "coverage",
                EMcStage::Claim => "claim",
                EMcStage::Closure => "closure",
            },
            match i {
                EMcItem::Clause { doc, ordinal } => format!("clause({doc},{ordinal})"),
                EMcItem::Goal(n) => format!("goal({n})"),
                EMcItem::Row(n) => format!("row({n})"),
                EMcItem::Composition => "composition".to_owned(),
                EMcItem::Fact(b) => format!("fact({})", String::from_utf8_lossy(b)),
                EMcItem::ClaimAt(n) => format!("claim({n})"),
                EMcItem::Derivable { clause, head } => {
                    format!("derivable({clause},{})", String::from_utf8_lossy(head))
                }
            }
        ),
        Err(_) => "input".to_owned(),
    }
}

#[test]
#[ignore]
fn mc_scale_env_probe() {
    let comp = std::env::var("MC_COMP").expect("MC_COMP");
    let root = std::env::var("MC_ROOT").expect("MC_ROOT");
    let out = std::env::var("MC_OUT").expect("MC_OUT");
    let read = |p: String| std::fs::read(&p).unwrap_or_else(|e| panic!("{p}: {e}"));
    let dir = comp
        .rsplit_once('/')
        .map_or(".".to_owned(), |(d, _)| d.to_owned());
    let paths: Vec<String> = String::from_utf8(read(comp))
        .unwrap()
        .lines()
        .filter(|l| !l.is_empty())
        .map(str::to_owned)
        .collect();
    let docs: Vec<Vec<u8>> = paths.iter().map(|l| read(format!("{root}/{l}"))).collect();
    let pb = if std::env::var("MC_PB").as_deref() == Ok("last") {
        paths.len() - 1
    } else {
        paths.len()
            - paths
                .iter()
                .rev()
                .take_while(|l| l.ends_with("/patient.pl") || l.contains("/intakes/"))
                .count()
    };
    let model = read(format!("{out}/model"));
    let cert = read(format!("{out}/certificate"));
    let head: Vec<u8> = cert
        .split_inclusive(|&c| c == b'\n')
        .take(2)
        .flatten()
        .copied()
        .collect();
    let base = peak_mb();
    reset_peak();
    let t = Instant::now();
    let _ = contract::mc_read_envelope(&docs, &vec![], &vec![], &head);
    let (load_s, load_mb) = (t.elapsed().as_secs_f64(), peak_mb());
    reset_peak();
    let t = Instant::now();
    let r = contract::mc_read_envelope(&docs, &vec![], &model, &cert);
    let (read_s, read_mb) = (t.elapsed().as_secs_f64(), peak_mb());
    let (lines, c, n) = match r {
        Ok(x) => x,
        Err(_) => panic!("envelope refused"),
    };
    reset_peak();
    let t = Instant::now();
    let v = contract::mc_check_model(&docs, &vec![], pb, &c.identity, &None, &lines, &c);
    let (check_s, check_mb) = (t.elapsed().as_secs_f64(), peak_mb());
    eprintln!(
        "scale-probe: docs={} patient_boundary={pb} clauses={n} doc_bytes={} model_lines={} \
         model_bytes={} claims={} cert_bytes={} base_mb={base} load_maps={load_s:.3}s/{load_mb}MB \
         read={read_s:.3}s/{read_mb}MB check={check_s:.3}s/{check_mb}MB outcome={}",
        docs.len(),
        docs.iter().map(|d| d.len()).sum::<usize>(),
        lines.len(),
        model.len(),
        c.claims.len(),
        cert.len(),
        outcome(&v)
    );
    let slice: Vec<usize> = (0..n).collect();
    for q in ["q-one.pl", "q-patient.pl"] {
        let Ok(bytes) = std::fs::read(format!("{root}/{dir}/queries/{q}")) else {
            continue;
        };
        reset_peak();
        let t = Instant::now();
        let a = contract::mc_answer(
            &docs,
            &vec![],
            pb,
            &c.identity,
            &slice,
            &lines,
            &c,
            &ESrc::Bytes(bytes),
        );
        eprintln!(
            "scale-probe-q: {q} {:.3}s/{}MB {}",
            t.elapsed().as_secs_f64(),
            peak_mb(),
            outcome(&a)
        );
    }
}
