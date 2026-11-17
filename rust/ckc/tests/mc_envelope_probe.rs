// Spike probe (wip/amend-spike; never merged): mc D5's envelope reader over the prototype
// producer's real output (MC_PROBE_DIR/proto: model.txt + certificate.txt, line 1 renamed to the
// v1 envelope's), compared claim for claim with the m0 converter's decoded claims
// (MC_PROBE_DIR/out/claims.tsv), then the core check over the reader's values.
use ckc_kernel::{EMcInput, EMcItem, EMcOutcome, EMcStage, contract};
use std::time::Instant;

#[test]
#[ignore]
fn mc_envelope_probe() {
    let dir = std::env::var("MC_PROBE_DIR").expect("MC_PROBE_DIR");
    let root = std::env::var("MC_PROBE_ROOT").expect("MC_PROBE_ROOT");
    let read = |p: String| std::fs::read(&p).unwrap_or_else(|e| panic!("{p}: {e}"));
    let docs: Vec<Vec<u8>> = String::from_utf8(read(format!("{dir}/composition.tsv")))
        .unwrap()
        .lines()
        .filter(|l| !l.is_empty())
        .map(|l| std::fs::read(format!("{root}/{l}")).unwrap())
        .collect();
    let model = read(format!("{dir}/proto/model.txt"));
    let raw = read(format!("{dir}/proto/certificate.txt"));
    let old = b"sb1-certificate 1\n";
    assert!(raw.starts_with(old));
    let mut cert = b"ckc-model-certificate v1\n".to_vec();
    cert.extend_from_slice(&raw[old.len()..]);
    // Read split: (a) load + clause maps (empty model, header-only certificate), (b) + the model
    // file, (c) + the claims (the full read).
    let head: Vec<u8> = cert
        .split_inclusive(|&c| c == b'\n')
        .take(2)
        .flatten()
        .copied()
        .collect();
    let t = Instant::now();
    let _ = contract::mc_read_envelope(&docs, &vec![], &vec![], &head);
    let load_s = t.elapsed().as_secs_f64();
    let t = Instant::now();
    let _ = contract::mc_read_envelope(&docs, &vec![], &model, &head);
    let model_s = t.elapsed().as_secs_f64() - load_s;
    let t = Instant::now();
    let r = contract::mc_read_envelope(&docs, &vec![], &model, &cert);
    let read_s = t.elapsed().as_secs_f64();
    let claims_s = read_s - load_s - model_s;
    eprintln!("envelope-split: load+maps={load_s:.3}s model={model_s:.3}s claims={claims_s:.3}s");
    let (lines, c, _) = match r {
        Ok(x) => x,
        Err((file, line, _)) => panic!(
            "envelope refused: {} line {line}",
            if file { "certificate" } else { "model" }
        ),
    };
    let conv = String::from_utf8(read(format!("{dir}/out/claims.tsv"))).unwrap();
    let mut same = 0usize;
    let mut first_diff = None;
    for (k, row) in conv.lines().enumerate() {
        let f: Vec<&str> = row.split('\t').collect();
        let ok = k < c.claims.len() && {
            let cl = &c.claims[k];
            cl.fact == f[0].as_bytes()
                && cl.clause.to_string() == f[1]
                && cl.level.to_string() == f[2]
                && cl.valuation.len() * 2 == f.len() - 3
                && cl
                    .valuation
                    .iter()
                    .zip(f[3..].chunks(2))
                    .all(|(b, p)| b.var.to_string() == p[0] && b.term == p[1].as_bytes())
        };
        if ok {
            same += 1;
        } else if first_diff.is_none() {
            first_diff = Some(k);
        }
    }
    let t = Instant::now();
    let out = contract::mc_check_model(&docs, &vec![], docs.len(), &c.identity, &None, &lines, &c);
    let check_s = t.elapsed().as_secs_f64();
    let outcome = match out {
        Ok(EMcOutcome::Verified) => "verified".to_owned(),
        Ok(EMcOutcome::VerifiedResult(_)) => "verified-result".to_owned(),
        Ok(EMcOutcome::Indeterminate(_)) => "indeterminate".to_owned(),
        Ok(EMcOutcome::Refused(st, i)) => format!(
            "refused {} {}",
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
                EMcItem::Fact(b) => format!("fact({})", String::from_utf8_lossy(&b)),
                EMcItem::ClaimAt(n) => format!("claim({n})"),
                EMcItem::Derivable { clause, head } =>
                    format!("derivable({clause},{})", String::from_utf8_lossy(&head)),
            }
        ),
        Err(EMcInput::Document(n)) => format!("input document({n})"),
        Err(EMcInput::Fact(n)) => format!("input fact({n})"),
        Err(EMcInput::ModelLine(n)) => format!("input model-line({n})"),
        Err(EMcInput::Claim(n)) => format!("input claim({n})"),
        Err(EMcInput::Query(_)) => "input query".to_owned(),
    };
    eprintln!(
        "envelope: docs={} model={} claims={} read={read_s:.3}s same={same}/{} \
         first_diff={first_diff:?} check={check_s:.3}s outcome={outcome}",
        docs.len(),
        lines.len(),
        c.claims.len(),
        conv.lines().count()
    );
}
