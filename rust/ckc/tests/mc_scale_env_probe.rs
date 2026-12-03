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

// Spike census (never merged): the KB load's arena canonicalized bottom-up by (kind, name,
// canonical children) = the node count a hash-consed store holds, beside today's one node per
// occurrence; name + child-slot totals for the A/B/C memory projections (joint-freeze D8 package).
#[test]
#[ignore]
fn mc_dag_census() {
    use ckc_kernel::k2_term::{ENode, ENodeKind, ETermArena};
    use std::collections::{HashMap, HashSet};
    let comp = std::env::var("MC_COMP").expect("MC_COMP");
    let root = std::env::var("MC_ROOT").expect("MC_ROOT");
    let docs: Vec<Vec<u8>> = std::fs::read_to_string(&comp)
        .unwrap()
        .lines()
        .filter(|l| !l.is_empty())
        .map(|l| std::fs::read(format!("{root}/{l}")).unwrap())
        .collect();
    let mut arena = ETermArena { nodes: Vec::new() };
    assert!(ckc_kernel::mc_load::load_program(&mut arena, &docs, &vec![]).is_ok());
    let n = arena.nodes.len();
    let mut canon: Vec<u32> = Vec::with_capacity(n);
    let mut map: HashMap<(u8, Vec<u8>, Vec<u32>), u32> = HashMap::new();
    let mut names: HashSet<Vec<u8>> = HashSet::new();
    let (mut name_occ, mut slots_occ, mut comps, mut vars) = (0usize, 0usize, 0usize, 0usize);
    for node in &arena.nodes {
        let key = match &node.kind {
            ENodeKind::Var { key, .. } => {
                vars += 1;
                (0u8, key.to_le_bytes().to_vec(), Vec::new())
            }
            ENodeKind::Int { spelling, .. } => (1, spelling.clone(), Vec::new()),
            ENodeKind::Nil => (2, Vec::new(), Vec::new()),
            ENodeKind::Atom { name } => {
                name_occ += name.len();
                names.insert(name.clone());
                (3, name.clone(), Vec::new())
            }
            ENodeKind::Comp {
                name, child_roots, ..
            } => {
                comps += 1;
                name_occ += name.len();
                slots_occ += child_roots.len();
                names.insert(name.clone());
                (
                    4,
                    name.clone(),
                    child_roots.iter().map(|&c| canon[c]).collect(),
                )
            }
        };
        let next = map.len() as u32;
        canon.push(*map.entry(key).or_insert(next));
    }
    let name_distinct: usize = names.iter().map(|k| k.len()).sum();
    let slots_distinct: usize = map.keys().map(|k| k.2.len()).sum();
    eprintln!(
        "dag-census: docs={} doc_bytes={} nodes={n} comps={comps} vars={vars} distinct={} \
         names={} name_bytes_occ={name_occ} name_bytes_distinct={name_distinct} \
         child_slots_occ={slots_occ} child_slots_distinct={slots_distinct} enode_size={}",
        docs.len(),
        docs.iter().map(|d| d.len()).sum::<usize>(),
        map.len(),
        names.len(),
        std::mem::size_of::<ENode>()
    );
}
