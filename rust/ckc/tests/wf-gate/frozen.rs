use crate::{
    domain, harness,
    mask::{self, Rule, bit},
    model::{self, Clause, Goal, Predicate, Program, Term, atom},
    reference as r,
    support::*,
    witness,
};
use proptest::strategy::Just;

#[test]
fn p5_t0_exhaustive_oracle() {
    harness::check(1, Just(()), |()| {
        let t = mask::sanity();
        assert_eq!((t.programs, t.references, t.outside), (1177, 4708, 330));
        // The wrong bridge (every interpretation, even outside the envelope).
        let p = [Rule {
            head: 0,
            positive: 0,
            negative: vec![vec![bit(1)]],
        }];
        let env = mask::envelope(&p);
        assert_eq!(env, bit(0));
        assert_ne!(
            mask::gamma(&p, bit(1)),
            mask::gamma(&mask::prune(&p, env), bit(1))
        );
        let docs = vec![raw(
            "t0",
            r"guideline_exclusion(p) :- \+ guideline_exclusion(q).",
        )];
        check(&[Row::Green], &library(&docs)).unwrap();
        Ok(())
    });
}

fn cycle(docs: &[Vec<u8>], kind: &str) -> Vec<Row> {
    let rows = witness::allowed(docs);
    assert!(rows.iter().all(|r|matches!(r,Row::Proof(s) if s.starts_with(&format!("ace_to_pl_error(proof,{kind}_cycle([")))),"{rows:?}");
    rows
}

// The first nine nonempty I choices are the nine singletons with no EDB.
// Match the actual rule ASTs in subsequent cases, independent of the returned row.
fn route(p: &Program, singletons: &mut Vec<Clause>) -> usize {
    match p.family {
        "NC" => 3,
        "B-shape" => {
            let [Goal::Builtin(_, args)] = p.clauses[5].body.as_slice() else {
                unreachable!()
            };
            usize::from(!args.iter().any(|arg| matches!(arg, Term::Identity(..))))
        }
        "I" => {
            if (1..=9).contains(&p.index) {
                assert_eq!(p.clauses.len(), 6);
                singletons.push(p.clauses[5].clone());
            }
            let mut has = [false; 9];
            for rule in p.clauses.iter().filter(|c| !c.body.is_empty()) {
                let i = singletons.iter().position(|c| c == rule).unwrap();
                assert!(!has[i]);
                has[i] = true;
            }
            if has[3] || has[4] || has[5] {
                0
            } else if has[6] && (has[1] || has[8]) {
                2
            } else {
                1
            }
        }
        _ => 1,
    }
}

fn frozen(partition: usize) {
    let mut counts = [0usize; 4];
    let mut result = Census::default();
    let mut templates = vec![];
    for (family, total) in model::family_counts() {
        let mut seen = 0;
        let mut shape = 0;
        domain::enumerate(family, |p| {
            assert_eq!(seen, p.index);
            seen += 1;
            let path = route(&p, &mut templates);
            counts[path] += 1;
            shape += usize::from(path == 0);
            // Suite A grades the shape partition. Keep model, question and
            // adversarial-list comparisons there; here only the load is graded.
            if path != partition {
                return;
            }
            let docs = vec![r::document(&p)];
            let expected = match path {
                1 => vec![Row::Green],
                2 => cycle(&docs, "growth"),
                3 => cycle(&docs, "negative"),
                _ => unreachable!(),
            };
            result.add(p.id(), check(&expected, &library(&docs)));
        });
        assert_eq!(seen, total, "{family}");
        assert_eq!(
            shape,
            match family {
                "I" => 11_264,
                "B-shape" => 22,
                _ => 0,
            }
        );
    }
    assert_eq!(templates.len(), 9);
    assert_eq!(counts, [11_286, 80_923, 1_152, 8]);
    assert_eq!(counts[1] + counts[2], 82_075);
    assert_eq!(counts[0] + counts[1] + counts[2], 93_361);
    assert_eq!(result.count, counts[partition]);
    eprintln!("P1 shape/public/i6/NC={counts:?}; tested {}", result.count);
    result.done();
}

#[test]
fn p1_public_positives() {
    harness::check(1, Just(()), |()| {
        frozen(1);
        Ok(())
    });
}
#[test]
fn p1_i6_growth() {
    harness::check(1, Just(()), |()| {
        frozen(2);
        Ok(())
    });
}
#[test]
fn p1_nc_controls() {
    harness::check(1, Just(()), |()| {
        frozen(3);
        Ok(())
    });
}

fn ground(c: &Clause) -> Rule {
    let index = |p| match p {
        Predicate::P => 0,
        Predicate::Q => 1,
        Predicate::R => 2,
        _ => unreachable!(),
    };
    let mut rule = Rule {
        head: index(c.head.predicate),
        positive: 0,
        negative: vec![],
    };
    for goal in &c.body {
        match goal {
            Goal::Positive(l) => rule.positive |= bit(index(l.predicate)),
            Goal::Negative(gs) => {
                let witness = gs.iter().fold(0, |m, g| {
                    let Goal::Positive(l) = g else { unreachable!() };
                    m | bit(index(l.predicate))
                });
                rule.negative.push(vec![witness]);
            }
            _ => unreachable!(),
        }
    }
    rule
}

#[test]
fn p6_public_raw_negative_graphs() {
    harness::check(1, Just(()), |()| {
        mask::sanity();
        let catalogue = domain::ground_catalogue();
        assert_eq!(catalogue.len(), 66);
        let mut raw = [0usize; 4];
        let mut rejected = [0usize; 4];
        let mut paths = [0usize; 3];
        let mut result = Census::default();
        let mut visit = |clauses: &[Clause]| {
            raw[clauses.len()] += 1;
            if domain::ground_stratified(clauses) {
                return;
            }
            rejected[clauses.len()] += 1;
            let mut rules = clauses.iter().map(ground).collect::<Vec<_>>();
            let (lo, hi) = mask::wfm(&rules);
            let live = mask::negative_cycle(&rules, 3);
            assert!(lo == hi || live);
            paths[if !live {
                0
            } else if lo == hi {
                1
            } else {
                2
            }] += 1;
            // Every goal here is P(a), Q(a) or R(a). The full patient supplies
            // all three, including each member of each conjunctive witness.
            rules.extend(mask::facts(7, 3));
            assert!(mask::negative_cycle(&rules, 3));
            let mut p = Program::new("raw", result.count, &[atom("a"), atom("b")]);
            p.clauses.extend_from_slice(clauses);
            let docs = vec![r::document(&p)];
            result.add(p.id(), check(&cycle(&docs, "negative"), &library(&docs)));
        };
        visit(&[]);
        for (i, a) in catalogue.iter().enumerate() {
            visit(std::slice::from_ref(a));
            for (j, b) in catalogue.iter().enumerate().skip(i + 1) {
                visit(&[a.clone(), b.clone()]);
                for c in &catalogue[j + 1..] {
                    visit(&[a.clone(), b.clone(), c.clone()]);
                }
            }
        }
        assert_eq!(raw, [1, 66, 2145, 45_760]);
        assert_eq!(rejected, [0, 18, 1212, 35_895]);
        assert_eq!(paths, [22_950, 2928, 11_247]);
        assert_eq!(result.count, 37_125);
        eprintln!("P6 raw/negative={raw:?}/{rejected:?}; dead/live-total/undefined={paths:?}");
        result.done();
        Ok(())
    });
}
