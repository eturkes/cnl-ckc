use super::{
    EAsk,
    checker::{Files, Outcome, open, refused},
    harness, numbers,
    reference::{INDICATORS, canonical, raw_document},
};
use proptest::prelude::*;

const GOOD: &str = "guideline_entity(actual,a,p,countable)";
const ID: &str = "'$guideline_id'(product,pid,1,ref(7),[])";

// Position-by-position, including every distinct argument having the same sort.
const SORTS: [&str; 24] = [
    "", "", "CIVV", "CIVNN", "CIV", "CISI", "CIVI", "CIVV", "CCV", "CIVINI", "CIIN", "CIIIN",
    "CIVI", "CIINIIN", "CII", "CIVVI", "CIII", "CIVV", "CIN", "V", "", "N", "VSV", "CN",
];

fn slots(mut f: impl FnMut(char, &dyn Fn(&str) -> String)) {
    for ((name, n), sorts) in INDICATORS.into_iter().zip(SORTS) {
        if sorts.is_empty() {
            continue;
        }
        assert_eq!(sorts.len(), n);
        for (i, sort) in sorts.chars().enumerate() {
            f(sort, &|replacement| {
                let mut args = sorts
                    .chars()
                    .map(|s| match s {
                        'C' => "actual",
                        'I' => "a",
                        'N' | 'S' => "1",
                        'V' => "p",
                        _ => unreachable!(),
                    })
                    .collect::<Vec<_>>();
                args[i] = replacement;
                format!("{name}({})", args.join(","))
            });
        }
    }
}

fn knowledge(line: &str) -> Option<Outcome> {
    open(&vec![raw_document("k", &[line])]).err()
}

#[track_caller]
fn accepts(line: &str) {
    assert_eq!(knowledge(line), None, "{line}");
}

#[track_caller]
fn rejects(line: &str, reason: &str) {
    assert_eq!(
        knowledge(line),
        Some(refused(&format!("admission({reason},clause(k,2))"))),
        "{line}"
    );
}

#[test]
fn p4_d6_every_knowledge_slot() {
    slots(|sort, lit| {
        let bind = match sort {
            'N' | 'S' => "guideline_unit(actual,u,X)",
            _ => "guideline_event(actual,X,v)",
        };
        let linked = format!("{} :- {bind}", lit("X"));
        match sort {
            'V' => {
                accepts(&lit("word"));
                rejects(&lit("1"), "shape");
                rejects(&linked, "shape");
            }
            'S' => {
                accepts(&lit("-3"));
                rejects(&lit("word"), "shape");
                rejects(&lit("rational(1,2)"), "shape");
                rejects(&linked, "shape");
            }
            'N' | 'C' | 'I' => {
                for arg in ["word", "-3", "rational(1,2)"] {
                    accepts(&lit(arg));
                }
                accepts(&linked);
                if sort == 'N' {
                    rejects(&lit(ID), "shape");
                } else {
                    accepts(&lit(ID));
                }
                // The same value in two cells is fine; sharing the variable is not.
                let other = if sort == 'N' {
                    "guideline_event(actual,X,v)"
                } else {
                    "guideline_unit(actual,u,X)"
                };
                rejects(&format!("{} :- {other}", lit("X")), "shape");
            }
            _ => unreachable!(),
        }
        let wrong = lit(match sort {
            'C' | 'I' => "f(1)",
            'N' => ID,
            'V' => "2",
            _ => "word",
        });
        for prefix in ["", "\\+ "] {
            rejects(
                &format!("guideline_event(actual,a,ok) :- {prefix}{wrong}"),
                "shape",
            );
            accepts(&format!(
                "guideline_event(actual,a,ok) :- {prefix}{}",
                lit(if sort == 'V' { "word" } else { "1" })
            ));
        }
    });
}

#[test]
fn p4_d6_builtins_all_arguments_under_naf_and_positive() {
    for (name, n) in [
        ("satisfies", 4),
        ("satisfies", 6),
        ("product", 6),
        ("quotient", 6),
    ] {
        for i in 0..n {
            for prefix in ["", "\\+ "] {
                let line = |replace: &str| {
                    let mut args = vec!["1"; n];
                    args[i] = replace;
                    format!(
                        "guideline_event(actual,a,m) :- {prefix}guideline_{name}({})",
                        args.join(",")
                    )
                };
                accepts(&line("word"));
                accepts(&line("rational(-1,2)"));
                rejects(&line(ID), "shape");
            }
        }
    }
}

#[test]
fn p4_d6_constructor_and_reference_variables() {
    let head = "guideline_event(actual,'$guideline_id'(product,k,1,ref(1),[X,X]),new)";
    accepts(&format!("{head} :- guideline_event(actual,X,old)"));
    rejects(&format!("{head} :- guideline_unit(actual,u,X)"), "shape");
    rejects(
        &format!("{head} :- guideline_product(exactly,1,exactly,1,exactly,X)"),
        "shape",
    );
    for prefix in ["", "\\+ "] {
        let valid = format!(
            "guideline_event(actual,x,new) :- guideline_event(actual,X,start), {prefix}guideline_event(X,{ID},old)"
        );
        accepts(&valid);
        rejects(&valid.replace("[]", "[X]"), "shape");
        let pair = "guideline_event(actual,X,start), guideline_unit(actual,u,X)";
        let group = if prefix.is_empty() {
            pair.to_owned()
        } else {
            format!("{prefix}({pair})")
        };
        rejects(
            &format!("guideline_event(actual,x,new) :- {group}"),
            "shape",
        );
    }
}

#[test]
fn p4_g1_atoms_numbers_identity_fields_and_metadata() {
    let fact = |term: &str| format!("guideline_event(actual,{term},v)");
    for term in [
        "a",
        "-1",
        "rational(-3,4)",
        ID,
        "'$guideline_id'(context,d,-1,box(0),[])",
    ] {
        accepts(&fact(term));
    }
    for term in [
        "[]",
        "[a]",
        "rational(2,4)",
        "rational(1,1)",
        "rational(0,2)",
        "rational(1,-2)",
        "rational(1,0)",
        "rational(a,2)",
        "rational(1)",
        "ace_sha256(a)",
        "f(a)",
        "'$guideline_id'(product,d,1,ref(1))",
        "'$guideline_id'(1,d,1,ref(1),[])",
        "'$guideline_id'(product,1,1,ref(1),[])",
        "'$guideline_id'(product,d,s,ref(1),[])",
        "'$guideline_id'(product,d,1,wrong(1),[])",
        "'$guideline_id'(product,d,1,ref(a),[])",
        "'$guideline_id'(product,d,1,box(1,2),[])",
        "'$guideline_id'(product,d,1,ref(1),nil)",
        "'$guideline_id'(product,d,1,ref(1),[a])",
    ] {
        rejects(&fact(term), "shape");
    }
    rejects(
        "guideline_entity(actual,f(A),adult,countable) :- guideline_entity(actual,A,patient,countable)",
        "shape",
    );
    let record = "guideline_supersession(k,1,source(c,u),20220202)";
    for prefix in [
        "",
        "guideline_exclusion(e) :- ",
        "guideline_exclusion(e) :- \\+ ",
    ] {
        accepts(&format!("{prefix}{record}"));
        for (old, new) in [
            ("k,", "1,"),
            ("1,", "s,"),
            ("source(c,u)", "s(c,u)"),
            ("source(c,u)", "source(c)"),
            ("c,u", "c,1"),
            ("20220202", "X"),
        ] {
            rejects(&format!("{prefix}{}", record.replace(old, new)), "shape");
        }
    }
}

#[test]
fn p4_safety_bind_before_read_including_naf_locals() {
    for (bad, good) in [
        ("guideline_event(actual,X,v)", "guideline_event(actual,x,v)"),
        (
            "guideline_event(actual,X,v) :- guideline_event(actual,y,w)",
            "guideline_event(actual,X,v) :- guideline_event(actual,X,w)",
        ),
        (
            "guideline_exclusion(k) :- guideline_satisfies(exactly,X,geq,1), guideline_unit(actual,u,X)",
            "guideline_exclusion(k) :- guideline_unit(actual,u,X), guideline_satisfies(exactly,X,geq,1)",
        ),
        (
            "guideline_operator(actual,X,should) :- \\+ guideline_event(actual,X,w), guideline_event(actual,X,v)",
            "guideline_operator(actual,X,should) :- guideline_event(actual,X,v), \\+ guideline_event(actual,X,w)",
        ),
        (
            "guideline_event(actual,X,v) :- \\+ guideline_event(actual,X,w)",
            "guideline_event(actual,x,v) :- \\+ guideline_event(actual,X,w)",
        ),
        (
            "guideline_exclusion(k) :- \\+ guideline_event(actual,X,v), \\+ guideline_event(actual,X,w)",
            "guideline_exclusion(k) :- \\+ guideline_event(actual,X,v), \\+ guideline_event(actual,Y,w)",
        ),
        (
            "guideline_exclusion(k) :- \\+ (guideline_satisfies(exactly,X,geq,0), guideline_unit(actual,u,X))",
            "guideline_exclusion(k) :- \\+ (guideline_unit(actual,u,X), guideline_satisfies(exactly,X,geq,0))",
        ),
        (
            "guideline_unit(actual,v,X) :- \\+ guideline_quotient(exactly,4,exactly,2,exactly,X)",
            "guideline_unit(actual,v,X) :- guideline_quotient(exactly,4,exactly,2,exactly,X)",
        ),
        (
            "guideline_exclusion(k) :- \\+ guideline_satisfies(exactly,X,geq,0)",
            "guideline_exclusion(k) :- \\+ (guideline_quotient(exactly,4,exactly,2,exactly,X), guideline_satisfies(exactly,X,geq,0))",
        ),
    ] {
        rejects(bad, "safety");
        accepts(good);
    }
    rejects(
        "guideline_unit(actual,r,Y) :- guideline_product(exactly,X,exactly,1,exactly,Y), guideline_unit(actual,u,X)",
        "safety",
    );
    // Its safe order passes admission; the gate behind it reads r + u as one patient. B = the
    // clause's second letter: the head's Y is A.
    assert_eq!(
        knowledge(
            "guideline_unit(actual,r,Y) :- guideline_unit(actual,u,X), guideline_product(exactly,X,exactly,1,exactly,Y)"
        ),
        Some(refused("growth_cycle([step(clause(k,2),item(0),[B])])"))
    );
}

#[test]
fn p4_g3_actual_for_every_slot_and_patient_shapes() {
    let mut call = open(&vec![]).unwrap();
    slots(|s, lit| {
        for value in ["actual", "ordinary", ID] {
            let line = lit(value);
            let fail = value == "actual" && s == 'I';
            let patient = call(
                &vec![raw_document("patient", &[&line])],
                &vec![],
                &EAsk::Admit(None),
            );
            let direct = call(&vec![], &vec![line.as_bytes().to_vec()], &EAsk::Admit(None));
            let want = |who: &str| {
                if fail {
                    refused(&format!("namespace_collision(clause({who}))"))
                } else {
                    Outcome::Admitted
                }
            };
            assert_eq!(patient, want("patient,2"), "{line}");
            assert_eq!(direct, want("'',0"), "{line}");
        }
    });
}

#[test]
fn p4_g3_all_namespace_origins_and_subterms() {
    for line in [
        format!("guideline_event(actual,{ID},v)"),
        format!("guideline_exclusion(k) :- guideline_event(actual,{ID},v)"),
        format!("guideline_exclusion(k) :- \\+ guideline_event(actual,{ID},v)"),
    ] {
        let mut call = open(&vec![raw_document("kb", &[&line])]).unwrap();
        for term in [
            "pid",
            "kb",
            ID,
            "'$guideline_id'(kb,other,1,ref(8),[])",
            "'$guideline_id'(product,pid,1,ref(8),[])",
        ] {
            let bad = format!("guideline_event(actual,{term},v)");
            let neighbor = bad.replace("pid", "patient").replace("kb", "ok");
            assert_eq!(
                call(&vec![], &vec![neighbor.into_bytes()], &EAsk::Admit(None)),
                Outcome::Admitted
            );
            assert_eq!(
                call(
                    &vec![],
                    &vec![GOOD.as_bytes().to_vec(), bad.as_bytes().to_vec()],
                    &EAsk::Admit(None)
                ),
                refused("namespace_collision(clause('',1))")
            );
            assert_eq!(
                call(
                    &vec![raw_document("suffix", &[GOOD, &bad])],
                    &vec![],
                    &EAsk::Admit(None)
                ),
                refused("namespace_collision(clause(suffix,3))")
            );
        }
        assert_eq!(
            call(
                &vec![raw_document("kb", &[GOOD])],
                &vec![],
                &EAsk::Admit(None)
            ),
            refused("namespace_collision(clause(kb,1))")
        );
        assert_eq!(
            call(
                &vec![raw_document(
                    "other",
                    &["guideline_exclusion(e) :- guideline_event(actual,x,v)"]
                )],
                &vec![],
                &EAsk::Admit(None)
            ),
            refused("namespace_collision(clause(other,2))")
        );
        assert_eq!(
            call(
                &vec![],
                &vec![b"guideline_supersession(other,1,source(pid,u),20200101)".to_vec()],
                &EAsk::Admit(None)
            ),
            refused("namespace_collision(clause('',0))")
        );
    }
}

#[test]
fn p4_direct_g1_headers_and_non_schema_literals() {
    let mut call = open(&vec![raw_document("kb", &[GOOD])]).unwrap();
    let record = format!(
        "guideline_document(kb,ace_sha256('{}'),ulex(none),vocabulary(none))",
        "0".repeat(64)
    );
    for bad in [
        "guideline_schema_version(2)",
        &record,
        "guideline_entity(actual,'$guideline_id'(product,pid,1,ref(1),[a]),p,countable)",
        "guideline_exclusion(abc(f))",
        "foo(a)",
        "guideline_event(actual,x)",
        "abc",
        "guideline_product(exactly,1,exactly,2,exactly,2)",
    ] {
        assert_eq!(
            call(&vec![], &vec![bad.as_bytes().to_vec()], &EAsk::Admit(None)),
            refused("admission(shape,clause('',0))"),
            "{bad}"
        );
    }
    assert_eq!(
        call(&vec![], &vec![GOOD.as_bytes().to_vec()], &EAsk::Admit(None)),
        Outcome::Admitted
    );
}

#[test]
fn p4_generated_original_clause_location() {
    harness::check(48, (0usize..5, 0usize..6), |(doc, prefix)| {
        let mut docs = (0..doc)
            .map(|i| raw_document(&format!("ok-{i}"), &[GOOD]))
            .collect::<Files>();
        let mut lines = vec![GOOD; prefix];
        lines.push("guideline_event(actual,X,w) :- guideline_event(actual,a,v)");
        docs.push(raw_document(&format!("bad-{doc}"), &lines));
        docs.push(raw_document("later", &["guideline_exclusion(4)"]));
        let expected = refused(&format!(
            "admission(safety,clause('bad-{doc}',{}))",
            prefix + 2
        ));
        prop_assert_eq!(open(&docs).err(), Some(expected));
        Ok(())
    });
}

#[test]
fn p4_generated_canonical_patient_rationals() {
    harness::check(48, (-64_i32..65, 1_i32..17, 0_u8..16), |(n, d, label)| {
        let r = numbers::Rational::new(n.into(), d.into());
        let term = format!(
            "guideline_cardinality(actual,patient_{label},na,exactly,{})",
            r.render()
        );
        let mut call = open(&vec![]).unwrap();
        prop_assert_eq!(
            call(
                &vec![],
                &vec![term.as_bytes().to_vec()],
                &EAsk::Model(format!("{term}.\n").into_bytes())
            ),
            Outcome::Verified(1)
        );
        Ok(())
    });
}

#[test]
fn p4_cdc_and_four_consumer_worlds() {
    use std::{fs, path::PathBuf};
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    // Every guideline's compiled documents, one composition.
    let mut paths = fs::read_dir(root.join("guidelines"))
        .unwrap()
        .map(|g| g.unwrap().path().join("pl"))
        .filter(|pl| pl.is_dir())
        .flat_map(|pl| fs::read_dir(pl).unwrap())
        .map(|f| f.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "pl"))
        .collect::<Vec<_>>();
    paths.sort();
    let docs = paths
        .iter()
        .map(|p| fs::read(p).unwrap())
        .collect::<Files>();
    let clauses = |b: &[u8]| {
        std::str::from_utf8(b)
            .unwrap()
            .lines()
            .filter(|s| !s.is_empty() && !s.starts_with('%') && !s.starts_with(":-"))
            .map(|s| s.strip_suffix('.').unwrap().as_bytes().to_vec())
            .collect::<Files>()
    };
    assert_eq!(docs.iter().map(|d| clauses(d).len()).sum::<usize>(), 19_350);
    let mut worlds = vec![];
    for name in ["adult", "minor", "cancer", "world"] {
        let bytes = if name == "world" {
            fs::read(
                root.join("tests/queries/green/dose-arithmetic/tree/guidelines/fx/pl/world.pl"),
            )
            .unwrap()
        } else {
            let s = fs::read_to_string(root.join(format!("tests/consumer/{name}.pl.in"))).unwrap();
            // The recipe comments precede the directives instead of the v1 doc banner.
            let body = &s[s.find(":- multifile(").unwrap()..];
            format!("% {name}.pl compiled from ACE by ace_to_pl; regenerate via ckc compile; do not edit.\n{body}").into_bytes()
        };
        canonical(&bytes);
        let mut facts = clauses(&bytes);
        assert!(facts.len() > 10);
        assert!(facts[0].starts_with(b"guideline_schema_version("));
        assert!(facts[1].starts_with(b"guideline_document("));
        facts.drain(..2);
        worlds.push((bytes, facts));
    }
    let mut warm = open(&docs).unwrap();
    let ask = EAsk::Admit(None);
    assert_eq!(warm(&vec![], &vec![], &ask), Outcome::Admitted);
    for (bytes, facts) in worlds {
        assert_eq!(warm(&vec![bytes.clone()], &vec![], &ask), Outcome::Admitted);
        assert_eq!(warm(&vec![], &facts, &ask), Outcome::Admitted);
        let mut all = docs.clone();
        all.push(bytes);
        assert_eq!(
            open(&all).unwrap()(&vec![], &vec![], &ask),
            Outcome::Admitted
        );
    }
}
