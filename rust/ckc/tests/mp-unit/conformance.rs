use super::{harness, support::*};
use ckc_kernel::EMcOutcome;
use proptest::prelude::*;
use std::collections::BTreeSet;
use std::process::{Command, Stdio};
use std::sync::OnceLock;

fn swi(s: &Sandbox, files: &[std::path::PathBuf], goal: &str) -> Vec<u8> {
    static PINNED: OnceLock<()> = OnceLock::new();
    PINNED.get_or_init(|| {
        let o = Command::new("swipl").arg("--version").output().unwrap();
        assert!(o.status.success());
        assert_eq!(
            &String::from_utf8(o.stdout)
                .unwrap()
                .split_whitespace()
                .take(3)
                .collect::<Vec<_>>(),
            &["SWI-Prolog", "version", "10.0.2"]
        );
    });
    let names = files.iter().map(|p| qpath(p)).collect::<Vec<_>>().join(",");
    let o = run(Command::new("swipl")
        .args(["-q", "-f", "none", "-F", "none", "-g"])
        .arg(format!("consult([{names}]),({goal}),halt(0)"))
        .args(["-t", "halt(9)"])
        .current_dir(&s.dir)
        .env("LC_ALL", "C.UTF-8")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped()));
    assert!(
        o.status.success() && o.stderr.is_empty(),
        "SWI oracle: {}",
        describe(&o)
    );
    o.stdout
}
fn driver(s: &Sandbox) -> std::path::PathBuf {
    s.file(
        "oracle.pl",
        include_bytes!("../../../../tests/mp-unit/oracle.pl.in"),
    )
}
pub fn standard_lines(model: &[String]) -> Vec<u8> {
    let s = Sandbox::new("standard-order");
    let bytes = model.iter().map(|f| format!("{f}.\n")).collect::<String>();
    let path = s.file("unsorted", bytes);
    swi(
        &s,
        &[driver(&s)],
        &format!("mp_sort_file({})", qpath(&path)),
    )
}
fn swi_model(s: &Sandbox, c: &Case, wfs: bool) -> Vec<u8> {
    let indicators = INDICATORS
        .iter()
        .map(|(p, n)| format!("{p}/{n}"))
        .collect::<Vec<_>>()
        .join(",");
    let recipe = s.file("recipe.pl", format!(":- table {indicators}.\n"));
    let mut files = vec![driver(s), recipe];
    if wfs {
        files.push(s.file(
            "wfs.pl",
            include_bytes!("../../../../tests/consumer/wfs.pl.in"),
        ));
    }
    files.push(root().join("guidelines/schema.pl"));
    files.extend(
        c.docs
            .iter()
            .enumerate()
            .map(|(i, b)| s.file(&format!("swi-doc-{i}.pl"), b)),
    );
    swi(s, &files, &format!("mp_model([{indicators}])"))
}
#[track_caller]
fn real_model(c: &Case, label: &str) {
    let s = Sandbox::new(label);
    let args = s.model_args(&c.docs);
    let want = standard_lines(&c.model);
    // The producer oracle has no dependency on ckc's checker or writer.
    assert_eq!(swi_model(&s, c, false), want, "recipe vs independent model");
    assert_eq!(
        swi_model(&s, c, true),
        want,
        "WFM vs independent model; every delay true"
    );
    let before = s.snapshot();
    let mut observations = vec![];
    for i in 0..2 {
        let cap = s.dir.join(format!("capture-{i}"));
        let o = run(s
            .command(&args)
            .env("CKC_MODEL_CAPTURE", &cap)
            .env("CKC_MODEL_DEADLINE_S", "20"));
        eprintln!("P2 {label} run={i}: {}", describe(&o));
        observations.push(o);
    }
    assert_eq!(
        signature(&observations[0]),
        signature(&observations[1]),
        "P5 fresh captures"
    );
    s.confined(&before, &["capture-0".into(), "capture-1".into()]);
    for o in observations {
        assert!(
            o.status.success() && o.stderr.is_empty(),
            "{}",
            describe(&o)
        );
        assert_eq!(o.stdout, want);
    }
}

#[derive(Clone, Debug)]
struct Rule {
    head: usize,
    positive: Vec<usize>,
    negative: Vec<usize>,
}
fn fact(i: usize) -> String {
    entity("patient", &format!("node{i}"))
}
// Enumerate every candidate interpretation and compute its reduct's least fixed point.
// Negative dependencies point to a lower node. Positive self-loops remain unsupported alone.
fn reference(rules: &[Rule], n: usize) -> BTreeSet<usize> {
    let mut stable = vec![];
    for mask in 0..(1_usize << n) {
        let candidate = (0..n)
            .filter(|i| mask & (1 << i) != 0)
            .collect::<BTreeSet<_>>();
        let mut least = BTreeSet::new();
        loop {
            let before = least.len();
            for r in rules {
                if r.negative.iter().all(|i| !candidate.contains(i))
                    && r.positive.iter().all(|i| least.contains(i))
                {
                    least.insert(r.head);
                }
            }
            if least.len() == before {
                break;
            }
        }
        if least == candidate {
            stable.push(candidate);
        }
    }
    assert_eq!(stable.len(), 1, "stratified reference has one stable model");
    stable.pop().unwrap()
}
fn generated(mask: u8, edges: &[u8], reverse: bool) -> Case {
    let n = 6;
    let mut rules = vec![];
    for h in 0..n {
        if mask & (1 << h) != 0 {
            rules.push(Rule {
                head: h,
                positive: vec![],
                negative: vec![],
            });
        }
        rules.push(Rule {
            head: h,
            positive: vec![h],
            negative: vec![],
        });
        if h > 0 {
            let e = usize::from(edges[h - 1]);
            rules.push(Rule {
                head: h,
                positive: vec![e % h],
                negative: if e & 2 != 0 {
                    vec![(e / 3) % h]
                } else {
                    vec![]
                },
            });
        }
    }
    if reverse {
        rules.reverse();
    }
    let truth = reference(&rules, n);
    let lines = rules
        .iter()
        .map(|r| {
            let mut gs = r.positive.iter().map(|i| fact(*i)).collect::<Vec<_>>();
            gs.extend(r.negative.iter().map(|i| format!("\\+ {}", fact(*i))));
            if gs.is_empty() {
                fact(r.head)
            } else {
                format!("{} :- {}", fact(r.head), gs.join(", "))
            }
        })
        .collect::<Vec<_>>();
    let mut c = Case::fact_doc("mp-ground", &[]);
    c.docs[0] = document("mp-ground", &lines);
    let mut found = BTreeSet::new();
    while found != truth {
        let before = found.len();
        for (i, r) in rules.iter().enumerate() {
            if found.contains(&r.head)
                || !truth.contains(&r.head)
                || !r.positive.iter().all(|n| found.contains(n))
                || !r.negative.iter().all(|n| !truth.contains(n))
            {
                continue;
            }
            let f = fact(r.head);
            if r.positive.is_empty() && r.negative.is_empty() {
                c.add_fact(&f, i + 2);
            } else {
                let level = r
                    .positive
                    .iter()
                    .map(|n| c.claims[c.position(&fact(*n))].level)
                    .max()
                    .unwrap_or(0)
                    + 1;
                c.add_derived(&f, i + 2, level, vec![]);
            }
            found.insert(r.head);
        }
        assert!(
            found.len() > before,
            "reference certificate construction must progress"
        );
    }
    verified(&c);
    c
}
fn correlated(mask: u8) -> Case {
    let mut facts = vec![
        entity("alice", "patient"),
        entity("bob", "patient"),
        "guideline_event(actual,e1,blocked)".into(),
        "guideline_event(actual,e2,blocked)".into(),
        "guideline_arg(actual,e1,1,alice)".into(),
        "guideline_arg(actual,e2,1,bob)".into(),
    ];
    if mask & 1 != 0 {
        facts.push("guideline_property(actual,e1,active,pos)".into());
    }
    if mask & 2 != 0 {
        facts.push("guideline_property(actual,e2,active,pos)".into());
    }
    if mask & 4 != 0 {
        facts.push("guideline_arg(actual,e1,1,bob)".into());
    }
    let mut c = Case::fact_doc("mp-correlated", &facts);
    let rule_id = facts.len() + 2;
    facts.push("guideline_property(actual,A,eligible,pos) :- guideline_entity(actual,A,patient,countable), \\+ (guideline_event(actual,B,blocked), guideline_arg(actual,B,1,A), guideline_property(actual,B,active,pos))".into());
    c.docs[0] = document("mp-correlated", &facts);
    for (person, blocked) in [
        ("alice", mask & 1 != 0),
        ("bob", mask & 2 != 0 || mask & 5 == 5),
    ] {
        if !blocked {
            c.add_derived(
                &format!("guideline_property(actual,{person},eligible,pos)"),
                rule_id,
                1,
                vec![(0, person.into())],
            );
        }
    }
    verified(&c);
    c
}
#[test]
fn control_standard_order_oracle_uses_msort_not_lexical_sort() {
    assert_eq!(
        standard_lines(&[
            "guideline_evaluation_date(10)".into(),
            "guideline_evaluation_date(2)".into(),
            "guideline_evaluation_date(2)".into()
        ]),
        b"guideline_evaluation_date(2).\nguideline_evaluation_date(10).\n"
    );
}
#[test]
fn control_generated_reference_and_well_founded_oracle_agree() {
    let s = Sandbox::new("oracle-control");
    for (mask, edges) in [
        (0, [0, 0, 0, 0, 0]),
        (1, [2, 7, 9, 1, 4]),
        (63, [1, 2, 3, 4, 5]),
    ] {
        let c = generated(mask, &edges, true);
        verified(&c);
        assert_eq!(swi_model(&s, &c, true), standard_lines(&c.model));
    }
    let c = correlated(5);
    assert_eq!(swi_model(&s, &c, true), standard_lines(&c.model));
}
#[test]
fn p2_generated_stratified_programs_match_the_independent_reduct_oracle() {
    harness::check(
        24,
        (0_u8..64, proptest::array::uniform5(0_u8..32), any::<bool>()),
        |(mask, edges, reverse)| {
            let c = generated(mask, &edges, reverse);
            real_model(&c, "generated");
            Ok(())
        },
    );
}
#[test]
fn p2_minimal_unsupported_positive_cycles_leave_only_records() {
    let c = generated(0, &[0; 5], false);
    assert_eq!(c.model.len(), 2);
    real_model(&c, "unsupported-cycles");
}
#[test]
fn p2_three_goal_naf_preserves_one_existential_witness() {
    harness::check(8, 0_u8..8, |mask| {
        real_model(&correlated(mask), "three-goal-naf");
        Ok(())
    });
}
#[test]
fn p2_minimal_correlated_naf_counterexample() {
    real_model(&correlated(0), "correlated-zero");
}
#[test]
fn p6_generated_conformance_cases_match_decoded_library_rendering() {
    harness::check(
        24,
        (0_u8..64, proptest::array::uniform5(0_u8..32), any::<bool>()),
        |(mask, edges, reverse)| {
            let c = generated(mask, &edges, reverse);
            let reference = render_mc(&c, c.check(), "safety");
            prop_assert_eq!(mp_bytes(c.mp_check()), reference);
            prop_assert_eq!(mp_bytes(c.mp_model()), Bytes::ok(standard_lines(&c.model)));
            let q = query(
                "guideline_entity(actual,patient,A,countable)",
                "[answer(A,wh(what))]",
            );
            let result = match c.mc_answer(&q) {
                Ok(EMcOutcome::VerifiedResult(b)) => b,
                _ => panic!("MC generated answer control"),
            };
            prop_assert_eq!(mp_bytes(c.mp_answer(&q)), Bytes::ok(answers(&q, &result)));
            Ok(())
        },
    );
}
#[test]
fn p6_minimal_generated_conformance_counterexample() {
    let c = generated(0, &[0; 5], false);
    assert_eq!(mp_bytes(c.mp_check()), render_mc(&c, c.check(), "safety"));
}
#[test]
fn p6_correlated_naf_models_and_answers_have_library_parity() {
    harness::check(8, 0_u8..8, |mask| {
        let c = correlated(mask);
        let q = query(
            "guideline_property(actual,A,eligible,pos)",
            "[answer(A,wh(what))]",
        );
        let result = match c.mc_answer(&q) {
            Ok(EMcOutcome::VerifiedResult(b)) => b,
            _ => panic!("MC correlated answer control"),
        };
        prop_assert_eq!(mp_bytes(c.mp_check()), render_mc(&c, c.check(), "safety"));
        prop_assert_eq!(mp_bytes(c.mp_answer(&q)), Bytes::ok(answers(&q, &result)));
        Ok(())
    });
}
#[test]
fn p6_minimal_correlated_conformance_counterexample() {
    let c = correlated(0);
    assert_eq!(mp_bytes(c.mp_check()), render_mc(&c, c.check(), "safety"));
}
