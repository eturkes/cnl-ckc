use crate::{harness, reference as r, support::*};
use ckc_kernel::{ESrc, EV1Verdict, contract};
use proptest::strategy::Just;

const LEFT: &str = "left_recursive(sentence(g1,1),guideline_entity,4)";
const NEG: &str =
    r"guideline_exclusion(k) :- guideline_event(actual,subject,active), \+ guideline_exclusion(k).";
const NEGATIVE: &str = "negative_cycle([edge(clause(n,2),naf(1,0),clause(n,2),neg)])";
const GROWTH: &str = "growth_cycle([step(clause(g2,2),item(1),[D,E])])";
const BAD_SHAPE: &str = "guideline_entity(actual,foreign(X),p,countable).";
const BAD_SAFETY: &str = "guideline_entity(actual,X,p,countable).";

#[test]
fn left_before_growth() {
    let docs = vec![plant("G1")];
    let got = Manifest::new(&docs).cli(&docs, true);
    check(&[proof(LEFT)], &got).unwrap();
}

#[test]
fn d10_meter_and_duplicate_records() {
    // No Stage 3: the same document twice still contributes two rows and two rules.
    let d = raw(
        "same",
        "guideline_event(actual,X,act) :- guideline_entity(actual,X,person,countable).",
    );
    for docs in [vec![], vec![d.clone()], vec![d.clone(), d]] {
        both(&docs, &[Row::Green]).unwrap();
    }
}

// One read per manifest row, straight to the kernel: a path listed twice can read differently.
fn reads(rows: &[(&str, &Vec<u8>)]) -> (u8, String, String) {
    let bytes = |b: &[u8]| ESrc::Bytes(b.to_vec());
    let manifest = rows
        .iter()
        .map(|(path, _)| format!("{path}\tpayload\n"))
        .collect::<String>();
    let cells = rows
        .iter()
        .map(|(_, cell)| {
            assert!(matches!(contract::v1_check(cell), EV1Verdict::Ok));
            bytes(cell)
        })
        .collect();
    let payloads = rows.iter().map(|_| bytes(b"")).collect();
    let o = contract::v1_recursion_check(b"m", &bytes(manifest.as_bytes()), &cells, &payloads);
    let text = |b: Vec<u8>| String::from_utf8(b).unwrap();
    (o.rc, text(o.out), text(o.err))
}

// The gate reads what the load stage loads: one document per distinct path = its first read, a
// member that is no document apart (contract m5u2 R20, R24b).
#[test]
fn d10_the_loaded_documents_alone() {
    let green = |rows: usize| {
        let out = format!("ace_to_pl recursion ok {rows} documents 0 rule clauses\n");
        (0, out, String::new())
    };
    let good = raw("k", "guideline_exclusion(clear).");
    let bad = raw("later", "guideline_exclusion(1).");
    let question = include_bytes!("../../../../bench/sb/queries/q-one.pl.in").to_vec();
    assert_eq!(reads(&[("p", &good)]), green(1));
    assert_eq!(reads(&[("p", &good), ("q", &question)]), green(2));
    assert_eq!(reads(&[("p", &good), ("p", &bad)]), green(2));
    let err = "ace_to_pl_error(proof,admission(shape,clause(later,2))).\n";
    let refused = (1, String::new(), err.to_owned());
    assert_eq!(reads(&[("p", &good), ("q", &bad)]), refused);
}

// Each rule reads the next one's negation: as many levels as rules, no cycle.
#[test]
fn d7_long_ladder() {
    use std::fmt::Write;
    let mut body = String::new();
    for i in 0..4_000 {
        let next = i + 1;
        writeln!(
            body,
            r"guideline_exclusion(k{i}) :- \+ guideline_exclusion(k{next})."
        )
        .unwrap();
    }
    both(&vec![raw("ladder", &body)], &[Row::Green]).unwrap();
}

fn matrix(cli: bool) {
    let mut results = Census::default();
    for (invalid, reason) in [(BAD_SHAPE, "shape"), (BAD_SAFETY, "safety")] {
        for bits in 0..32u8 {
            let (bad, left, admission, neg, grow) = (
                bits & 1 != 0,
                bits & 2 != 0,
                bits & 4 != 0,
                bits & 8 != 0,
                bits & 16 != 0,
            );
            if left && !cli {
                continue;
            }
            let mut ds = vec![];
            // Put lower priority failures first, including an undecodable *last* file.
            if grow {
                ds.push(plant("G2"));
            }
            if neg {
                ds.push(raw("n", NEG));
            }
            if admission {
                ds.push(raw(
                    "bad-doc",
                    &format!("guideline_event(actual,p,see).\n{invalid}\n{BAD_SHAPE}"),
                ));
                ds.push(raw("later", BAD_SAFETY));
            }
            if left {
                ds.push(plant("G1"));
            }
            let index = ds.len();
            if bad {
                ds.push(b"junk".to_vec());
            }
            let want = if bad {
                if cli {
                    Row::Load(format!(
                        "ace_to_pl_error(check_load,noncanonical(doc{index})).\n"
                    ))
                } else {
                    Row::Document(index)
                }
            } else if left {
                proof(LEFT)
            } else if admission {
                proof(&format!("admission({reason},clause('bad-doc',3))"))
            } else if neg {
                proof(NEGATIVE)
            } else if grow {
                proof(GROWTH)
            } else {
                Row::Green
            };
            let got = if cli {
                Manifest::new(&ds).cli(&ds, true)
            } else {
                library(&ds)
            };
            results.add(format!("{reason} {bits:05b}"), check(&[want], &got));
        }
    }
    assert_eq!(results.count, if cli { 64 } else { 32 });
    results.done();
}

#[test]
fn precedence_library() {
    harness::check(1, Just(()), |()| {
        matrix(false);
        Ok(())
    });
}
#[test]
fn precedence_recursion_check() {
    harness::check(1, Just(()), |()| {
        matrix(true);
        Ok(())
    });
}

#[test]
fn load_stages_before_scan() {
    let docs = vec![
        plant("G1"),
        b"junk".to_vec(),
        r::raw_document("n", &[NEG]),
        plant("G2"),
        raw("invalid", BAD_SHAPE),
    ];
    let setup = Manifest::new(&docs);
    let good = "doc0\tpayload\ndoc1\tpayload\ndoc2\tpayload\ndoc3\tpayload\ndoc4\tpayload\n";
    let mut failures = Census::default();
    for (doc, payload, tail, reason) in [
        ("missing", "absent", "x\n", Some("line(x)")),
        ("missing", "absent", "", Some("unreadable(missing)")),
        (
            "doc0",
            "absent",
            "missing\tpayload\n",
            Some("unreadable(missing)"),
        ),
        ("doc0", "absent", "", Some("unreadable(absent)")),
        ("doc0", "payload", "", None),
    ] {
        setup.set(&format!("{good}{doc}\t{payload}\n{tail}"));
        if !tail.is_empty() {
            setup.usage_before_load();
        }
        let got = setup.cli(&docs, true);
        let why = match reason {
            None => "noncanonical(doc1)".to_owned(),
            Some(r) => format!(
                "error(aggregate_manifest({r}),context(:(ace_to_pl,/(aggregate_read_manifest,3)),manifest))"
            ),
        };
        let want = Row::Load(format!("ace_to_pl_error(check_load,{why}).\n"));
        failures.add(why, check(&[want], &got));
    }
    failures.done();
}

#[test]
fn naf_first_left_recursion() {
    let bare = raw(
        "first",
        r"guideline_exclusion(k) :- \+ guideline_exclusion(k).",
    );
    let docs = vec![raw("invalid", BAD_SAFETY), bare];
    let cmd = Manifest::new(&docs).cli(&docs, true);
    check(
        &[proof("left_recursive(unattributed,guideline_exclusion,1)")],
        &cmd,
    )
    .unwrap();
}
