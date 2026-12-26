use super::*;

const ASK: &str = "Does a man sleep?\n";

#[test]
fn p4_disjointness_and_nearest_neighbors() {
    let s = Scene::new("shapes");
    let rejected = [
        "a man is not likely likely",
        "a man does not eat a meal that is old and that is tired",
        "it is false that at least 7 days include a week",
        "it is false that a man who eats eats a meal",
        "a man does not wait for at least 8 hours to 12 hours",
        "it is false that a man should eat and should sleep",
        "a man does not eat 1 tablet with 1 tablet",
        "a man does not eat at least 1 tablet with 2 tablets",
        "it is false that a man eats a red apple and eats a green apple",
    ];
    let green = [
        "a man is not safe likely",
        "a man does not eat a meal that is old and tired",
        "it is false that 7 days include 1 week",
        "it is false that a man who eats sees a meal",
        "a man does not wait for at least 8 hours",
        "it is false that a man should eat and may sleep",
        "a man does not eat 1 tablet with 2 tablets",
        "a man does not eat an apple with a pear",
        "it is false that a man eats an apple and eats a pear",
    ];
    let rules = green
        .iter()
        .map(|x| format!("If {x} then a dog sleeps.\n"))
        .collect::<String>();
    s.certified("near", "doc", &rules);
    let mut checks = Checks::new("D4");
    // Match the source digest + sentence lines even on a refused source: it
    // must reach shape admission, not merely disagree on bytes or clauses.
    let base = "A woman smiles.\nA cat waits.\n";
    let placeholder = s.certified("probe", "doc", base);
    let mut statements = String::new();
    for condition in rejected {
        let sentence = format!("If {condition} then a dog sleeps.");
        let ace = format!("A woman smiles.\n{sentence}\n");
        for mode in ["doc", "proof"] {
            let out = s.emit("probe", mode, &ace);
            checks.require(
                out.reject("unsupported", Some("denial_shape(2)")),
                format!("{mode} {sentence}: {}", out.describe()),
            );
        }
        s.prepare("probe", &ace);
        let pinned = placeholder
            .replace(&super::oracle::hash(base), &super::oracle::hash(&ace))
            .replace("A cat waits.", &sentence);
        let cert = s.certify("probe", "doc", &pinned);
        checks.require(
            cert.rc == Some(1)
                && cert.stdout.is_empty()
                && cert.stderr.contains("unsupported(")
                && cert.stderr.contains("denial_shape"),
            format!("certificate {sentence}: {}", cert.describe()),
        );
        if !condition.contains("likely likely") {
            let mut fact = condition.to_owned();
            fact[..1].make_ascii_uppercase();
            writeln!(statements, "{fact}.").unwrap();
            writeln!(statements, "If a bird sings then {condition}.").unwrap();
        }
    }
    // A weak adverb under a bare negation is still asserted. Under a modal,
    // a statement with the same repeated qualifier is valid (D4 conditions only).
    let bad = s.emit("probe", "doc", "A man is not likely likely.\n");
    checks.require(
        bad.reject("unsupported", Some("qualifier_shape(asserted,1)")),
        bad.describe(),
    );
    statements.push_str("It is recommended that a man is not likely likely.\n");
    let pl = s.certified("facts", "doc", &statements);
    let last = statements.lines().count();
    checks.require(
        pl.contains(&format!(
            "guideline_extent('$guideline_id'(context,facts,{last},box(2),[]),6)."
        )),
        "two occurrences count before deduplication",
    );
    checks.require(
        pl.lines()
            .filter(|l| l.starts_with("guideline_qualifier(") && l.contains(",likely)"))
            .count()
            == 2,
        "two equal qualifier occurrences",
    );
    let q = s.emit("q", "query", "Does a man not eat an apple?\n");
    checks.require(
        q.reject(
            "unsupported",
            Some("query_unsupported(classical_negation,1)"),
        ),
        q.describe(),
    );
    checks.finish();
}

#[test]
fn p4_same_words_different_records() {
    let s = Scene::new("copula");
    s.certified("q", "query", ASK);
    s.certified(
        "rule",
        "doc",
        "If a man is not safe likely then the man sleeps.\n",
    );
    s.certified("world", "doc", "A man is not safe and likely.\n");
    let mut checks = Checks::new("adverb versus coordinated adjective");
    s.ask(&["rule", "world"], false, &mut checks, "safe and likely");
    checks.finish();
}

// Replay the very same heads with the actor supplied by the record. The
// patient contributes the witness only; the manifest loads the rule alone.
fn patient_replay(s: &Scene, yes: bool, label: &str, checks: &mut Checks) {
    let world = text(s.path().join("world.pl"));
    let facts = world
        .split_once("% S1:")
        .unwrap()
        .1
        .lines()
        .skip(1)
        .map(|line| line.strip_suffix('.').unwrap())
        .collect::<Vec<_>>()
        .join(",");
    let p = "'$guideline_id'(product,world,1,ref(1),[])";
    let event = format!("'$guideline_id'(product,rule,1,ref(4),[{p}])");
    let payload = format!(
        "'$guideline_proof'(rule,1,variant(1),witness([{facts}]),\
        prove([guideline_event(actual,{event},sleep),guideline_arg(actual,{event},1,{p})])).\n"
    );
    s.file("trial", payload);
    s.file("replay", "rule.pl\ttrial\n");
    let out = s.native(&["v1", "aggregate-check", "replay"]);
    let expected = if yes {
        out.ok() && out.stdout == "ace_to_pl aggregate ok 1 documents 1 obligations\n"
    } else {
        out.reject("proof", Some("obligation_failed(rule,1,variant(1))"))
    };
    checks.require(expected, format!("replay {label}: {}", out.describe()));
}

#[test]
fn p2_p8_omitted_extent_and_extra_detail() {
    let s = Scene::new("seal");
    let q = s.certified("q", "query", ASK);
    assert!(!q.contains("guideline_extent"));
    s.certified(
        "rule",
        "doc",
        "If a man does not eat an apple then the man sleeps.\n",
    );
    let world = s.certified("world", "doc", "A man does not eat an apple.\n");
    let mut checks = Checks::new("patient denial");
    s.ask(&["rule", "world"], true, &mut checks, "plain");
    patient_replay(&s, true, "plain", &mut checks);
    let absent = world
        .split_inclusive('\n')
        .filter(|x| !x.starts_with("guideline_extent("))
        .collect::<String>();
    s.file("world.pl", absent);
    s.ask(&["rule", "world"], false, &mut checks, "missing extent");
    patient_replay(&s, false, "missing extent", &mut checks);
    s.certified(
        "world",
        "doc",
        "A man does not eat an apple at a hospital.\n",
    );
    s.ask(&["rule", "world"], false, &mut checks, "at a hospital");
    patient_replay(&s, false, "at a hospital", &mut checks);
    checks.finish();
}

const PAIR: &str = "A man does not eat an apple.\nA woman should smile.\nIf a man does not eat an apple and does not wait then the man sleeps.\n";

#[test]
fn p5_clause_mutants() {
    let s = Scene::new("clauses");
    let pl = s.certified("probe", "doc", PAIR);
    assert!(pl.contains(&format!(
        ":- discontiguous(guideline_judgment/3).\n{DECL}guideline_schema_version(2)."
    )));
    assert_eq!(pl.matches(":- multifile(").count(), 24);
    let ctx = "'$guideline_id'(context,probe,1,box(1),[])";
    let even = "'$guideline_id'(context,probe,2,box(1),[])";
    let edge = format!("guideline_operator(actual,{ctx},-).\n");
    let head = format!("guideline_extent({ctx},5).\n");
    assert!(pl.contains(&format!("{edge}{head}")));
    let rule = pl
        .lines()
        .find(|l| l.starts_with("guideline_event(actual,") && l.contains(" :- "))
        .unwrap();
    let ext: Vec<_> = rule
        .split_once(" :- ")
        .unwrap()
        .1
        .trim_end_matches('.')
        .split(", ")
        .filter(|g| g.starts_with("guideline_extent("))
        .collect();
    assert_eq!(ext.len(), 2, "{rule}");
    let (first, second) = (ext[0], ext[1]);
    let slot = |g: &str| {
        g.split_once('(')
            .unwrap()
            .1
            .split_once(',')
            .unwrap()
            .0
            .to_owned()
    };
    assert!(first.ends_with(",5)") && second.ends_with(",2)"));
    for goal in &ext {
        let edge = format!("guideline_operator(actual,{},-)", slot(goal));
        assert!(
            rule.find(&edge).unwrap() < rule.find(goal).unwrap(),
            "{rule}"
        );
    }
    let mut checks = Checks::new("certificate mutants");
    for (label, bad) in [
        ("missing head", pl.replace(&head, "")),
        (
            "moved head",
            pl.replace(&format!("{edge}{head}"), &format!("{head}{edge}")),
        ),
        (
            "wrong count",
            pl.replace(&head, &head.replace(",5)", ",6)")),
        ),
        (
            "extra even head",
            pl.replace(&head, &format!("{head}{}", head.replace(ctx, even))),
        ),
        ("dropped goal", pl.replacen(&format!("{first}, "), "", 1)),
        (
            "doubled goal",
            pl.replacen(first, &format!("{first}, {first}"), 1),
        ),
        (
            "sibling context",
            pl.replacen(second, &second.replace(&slot(second), &slot(first)), 1),
        ),
    ] {
        assert_ne!(pl, bad, "{label}");
        let cert = s.certify("probe", "doc", &bad);
        checks.require(
            cert.rc == Some(1)
                && cert.stdout.is_empty()
                && cert.stderr.starts_with("ckc: certify: probe:"),
            format!("{label}: {}", cert.describe()),
        );
    }
    checks.finish();
}

#[test]
fn p5_fork_witness_and_head_mismatch() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let s = Scene::new("payload");
    let pl = s.certified("probe", "doc", PAIR);
    let proof = text(s.path().join("probe.proof"));
    for (name, bytes) in [
        ("ace/probe.ace", PAIR),
        ("pl/probe.pl", &pl),
        ("lexicon.ulex", LEX),
        ("vocabulary.tsv", TABLE),
    ] {
        s.file(&format!("guidelines/fx/{name}"), bytes);
    }
    fs::create_dir(s.path().join("guidelines/fx/queries")).unwrap();
    fs::create_dir_all(s.path().join("rust/ckc")).unwrap();
    for part in ["vendor", "rust/ckc/prolog"] {
        symlink(root().join(part), s.path().join(part)).unwrap();
    }
    let shim = s.path().join("shim");
    s.file(
        "shim",
        r#"#!/bin/sh
for last do :; done
if [ "$last" = proof ]; then exec cat "$(dirname "$0")/injected"; fi
exec swipl "$@"
"#,
    );
    fs::set_permissions(&shim, fs::Permissions::from_mode(0o700)).unwrap();
    let run = |payload: &str| -> Observed {
        s.file("injected", payload);
        Command::new(root().join("rust/target/release/ckc"))
            .args(["certify", "fx"])
            .current_dir(s.path())
            .env("SWIPL", &shim)
            .env_remove("CKC_MEMO")
            .env("CKC_JOBS", "1")
            .env("TMPDIR", s.path())
            .output()
            .unwrap()
            .into()
    };
    assert_eq!(
        ok(run(&proof)),
        "ckc: certify ok fx 1 documents 0 queries\n"
    );
    let rows = proof.lines().collect::<Vec<_>>();
    assert_eq!(rows.len(), 3);
    let mut checks = Checks::new("payload mutants");
    for (i, where_) in [(0, "head"), (2, "witness")] {
        let (before, tail) = rows[i]
            .split_once("guideline_extent(")
            .expect("extent in proof");
        let bad = format!(
            "{before}guideline_extent({}",
            tail.replacen(",5)", ",6)", 1)
        );
        assert_ne!(bad, rows[i]);
        let mutated = run(&proof.replace(rows[i], &bad));
        checks.require(
            mutated.rc == Some(1)
                && mutated.stdout.is_empty()
                && mutated.stderr == "ckc: certify: probe: fork_payload_mismatch.\n",
            format!("{where_}: {}", mutated.describe()),
        );
    }
    checks.finish();
}

#[test]
fn p6_p8_guarded_split_keeps_one_box() {
    let s = Scene::new("split");
    s.certified("q", "query", ASK);
    s.certified(
        "reader",
        "doc",
        "If there is a man and it is false that the man should smile then the man sleeps.\n",
    );
    // Neither NAF arm introduces a dependency. Both proofs name the same
    // consequent box, even when both arms succeed.
    let scope = "scope\trecommendation\tfx\nexclusion\tapply\tscope\n";
    let date = "supersession\trules\t20250101 https://example.org/x Law\n";
    s.file("table", format!("{TABLE}{scope}{date}"));
    let split = "If there is a man and the man does not provably run or does not provably wait \
               then it is false that the man should smile.\n\
               If a cat sits then it is false that a recommendation applies.\n";
    let pl = s.certified("rules", "doc", split);
    let mut checks = Checks::new("guarded split");
    let rows = pl
        .split_once("% S1:")
        .unwrap()
        .1
        .split_once("% S2:")
        .unwrap()
        .0
        .lines()
        .skip(1)
        .collect::<Vec<_>>();
    let mut boxes = 0;
    for (i, line) in rows.iter().enumerate() {
        if line.starts_with("guideline_supersession(") {
            continue;
        }
        let (head, body) = line.split_once(" :- ").unwrap();
        assert!(!body.contains("guideline_extent("), "NAF {line}");
        if head.starts_with("guideline_extent(") {
            boxes += 1;
            let (edge, guard) = rows[i - 1].split_once(" :- ").unwrap();
            assert!(
                edge.starts_with("guideline_operator(") && guard == body,
                "{line}"
            );
            assert!(
                body.contains("guideline_evaluation_date(")
                    && body.ends_with(r"\+ guideline_exclusion(fx).")
            );
            let n = if edge.ends_with(",-)") { 1 } else { 2 };
            let slot = if n == 1 { 1 } else { 2 };
            assert_eq!(
                head,
                format!("guideline_extent('$guideline_id'(context,rules,1,box({slot}),[A]),{n})")
            );
        }
    }
    checks.require(boxes == 4, format!("{boxes} extent clauses in two arms"));
    let ids = ["rules", "reader", "world"];
    for (ace, date, yes) in [
        ("There is a man.", 20241231, true),
        ("A man runs.", 20241231, true),
        ("A man waits.", 20241231, true),
        ("A man runs and waits.", 20241231, false),
        ("There is a man.\nA cat sits.", 20241231, false),
        ("There is a man.", 0, false),
        ("There is a man.", 20250101, false),
    ] {
        let mut world = ok(s.emit("world", "doc", &format!("{ace}\n")));
        if date > 0 {
            writeln!(world, "guideline_evaluation_date({date}).").unwrap();
        }
        s.file("world.pl", world);
        s.ask(&ids, yes, &mut checks, &format!("{ace} date={date}"));
        let model = ok(s.native(&["v1", "model", "manifest"]));
        let count = model
            .matches("guideline_extent('$guideline_id'(context,rules,1,")
            .count();
        checks.require(
            count == if yes { 2 } else { 0 },
            format!("{ace} {date}: {count} distinct extents"),
        );
    }
    checks.finish();
}

fn gate(s: &Scene, ids: &[&str], expected: Option<&str>, checks: &mut Checks) {
    s.manifest(ids);
    for mode in ["recursion-check", "model"] {
        let out = s.native(&["v1", mode, "manifest"]);
        let passes = match expected {
            None => out.ok(),
            Some(kind) => {
                out.rc == Some(1)
                    && out.stdout.is_empty()
                    && out
                        .stderr
                        .starts_with(&format!("ace_to_pl_error(proof,{kind}(["))
            }
        };
        checks.require(
            passes,
            format!("{ids:?} {mode} {expected:?}: {}", out.describe()),
        );
    }
}
#[test]
fn p6_existing_union_verdicts() {
    let mut s = Scene::new("unions");
    let mut checks = Checks::new("cross-guideline gate");
    for case in [
        "apart", "defeat", "defeats", "entity", "formula", "loop", "scope",
    ] {
        let mut members = Vec::new();
        for side in ["a", "b"] {
            let source = repo().join(format!("tests/combination/{case}/{case}-{side}"));
            let lex = source.join("lexicon.ulex");
            s.file(
                "lex",
                if lex.exists() {
                    text(lex)
                } else {
                    String::new()
                },
            );
            s.table = if source.join("vocabulary.tsv").exists() {
                s.file("table", text(source.join("vocabulary.tsv")));
                "table"
            } else {
                "-"
            };
            for entry in fs::read_dir(source.join("ace")).unwrap() {
                let path = entry.unwrap().path();
                let id = path.file_stem().unwrap().to_str().unwrap().to_owned();
                let pl = ok(s.emit(&id, "doc", &text(path)));
                s.file(&format!("{id}.pl"), pl);
                members.push(id);
            }
        }
        members.sort();
        let ids = members.iter().map(String::as_str).collect::<Vec<_>>();
        let expected = match case {
            "loop" => Some("negative_cycle"),
            "formula" => Some("growth_cycle"),
            _ => None,
        };
        gate(&s, &ids, expected, &mut checks);
    }
    checks.finish();
}
#[test]
fn p6_extent_positive_read_and_cycle_witnesses() {
    let s = Scene::new("cycles");
    let base = ok(s.emit("probe", "doc", "A man waits.\n"));
    let header = base.split_once("guideline_entity(").unwrap().0;
    // These are gate inputs, not claims about a patient or certified ACE.
    // Extent is the only bridge between the two clauses in each planted loop.
    let mut checks = Checks::new("gate bridge");
    for (a, b, expected) in [
        (
            "guideline_extent(c,2) :- guideline_exclusion(fx).",
            "guideline_exclusion(fx) :- guideline_extent(c,2).",
            None,
        ),
        (
            r"guideline_extent(c,2) :- \+ guideline_exclusion(fx).",
            "guideline_exclusion(fx) :- guideline_extent(c,2).",
            Some("negative_cycle"),
        ),
        (
            "guideline_extent('$guideline_id'(context,probe,1,box(1),[A]),2) :- guideline_event(A,e,run).",
            "guideline_event(A,e,run) :- guideline_extent(A,2).",
            Some("growth_cycle"),
        ),
    ] {
        s.file("probe.pl", format!("{header}{a}\n{b}\n"));
        gate(&s, &["probe"], expected, &mut checks);
    }
    checks.finish();
}
