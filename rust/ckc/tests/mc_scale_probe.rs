// Spike probe (wip/amend-spike; never merged): times the MC core check over a converted
// producer output. MC_PROBE_DIR = composition.tsv + out/model.txt + out/claims.tsv;
// MC_PROBE_ROOT = the root the composition's paths resolve against.
use ckc_kernel::{
    EMcBinding, EMcCertificate, EMcClaim, EMcInput, EMcItem, EMcOutcome, EMcStage, contract,
};
use std::time::Instant;

#[test]
#[ignore]
fn mc_scale_probe() {
    let dir = std::env::var("MC_PROBE_DIR").expect("MC_PROBE_DIR");
    let root = std::env::var("MC_PROBE_ROOT").expect("MC_PROBE_ROOT");
    let read = |p: String| std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{p}: {e}"));
    let docs: Vec<Vec<u8>> = read(format!("{dir}/composition.tsv"))
        .lines()
        .filter(|l| !l.is_empty())
        .map(|l| std::fs::read(format!("{root}/{l}")).unwrap())
        .collect();
    let model: Vec<Vec<u8>> = read(format!("{dir}/out/model.txt"))
        .lines()
        .map(|l| l.as_bytes().to_vec())
        .collect();
    let claims: Vec<EMcClaim> = read(format!("{dir}/out/claims.tsv"))
        .lines()
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            let valuation = f[3..]
                .chunks(2)
                .map(|p| EMcBinding {
                    var: p[0].parse().unwrap(),
                    term: p[1].as_bytes().to_vec(),
                })
                .collect();
            EMcClaim {
                fact: f[0].as_bytes().to_vec(),
                clause: f[1].parse().unwrap(),
                valuation,
                level: f[2].parse().unwrap(),
            }
        })
        .collect();
    let id = b"probe".to_vec();
    let cert = EMcCertificate {
        identity: id.clone(),
        claims,
    };
    let t = Instant::now();
    let r = contract::mc_check_model(&docs, &vec![], docs.len(), &id, &None, &model, &cert);
    let secs = t.elapsed().as_secs_f64();
    let outcome = match r {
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
        "probe: docs={} model={} claims={} elapsed={secs:.3}s outcome={outcome}",
        docs.len(),
        model.len(),
        cert.claims.len()
    );
}
