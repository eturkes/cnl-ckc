use super::{
    checker::{open, refused},
    domain, exercise,
    model::{self, Program},
    oracle, reference as r,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Path {
    Shape(usize),
    Public,
    Growth,
    Undefined,
}

// Reconstruct the catalogue choices (size first, then lexicographic), not a
// classification based on the returned row. In I, the EDB precedes all rules.
fn path(p: &Program) -> Path {
    match p.family {
        "NC" => Path::Undefined,
        "B-shape" => {
            let [model::Goal::Builtin(_, args)] = p.clauses[5].body.as_slice() else {
                unreachable!()
            };
            if args.iter().any(|t| matches!(t, model::Term::Identity(..))) {
                Path::Shape(5)
            } else {
                Path::Public
            }
        }
        "I" => {
            static CHOICES: std::sync::OnceLock<Vec<Vec<usize>>> = std::sync::OnceLock::new();
            let choices = CHOICES.get_or_init(|| {
                let mut sets = vec![vec![]];
                for a in 0..9 {
                    sets.push(vec![a]);
                }
                for a in 0..9 {
                    for b in a + 1..9 {
                        sets.push(vec![a, b]);
                    }
                }
                for a in 0..9 {
                    for b in a + 1..9 {
                        for c in b + 1..9 {
                            sets.push(vec![a, b, c]);
                        }
                    }
                }
                assert_eq!(sets.len(), 130);
                sets
            });
            let mask = p.index / 130 % 64;
            let rules = &choices[p.index % 130];
            let start = 5 + mask.count_ones() as usize;
            assert_eq!(p.clauses.len(), start + rules.len());
            if let Some(i) = rules.iter().position(|k| (3..=5).contains(k)) {
                Path::Shape(start + i)
            } else if rules.contains(&6) && (rules.contains(&1) || rules.contains(&8)) {
                Path::Growth
            } else {
                Path::Public
            }
        }
        _ => Path::Public,
    }
}

#[derive(Default)]
struct Family {
    counts: [usize; 4],
    attempted: usize,
    failures: usize,
    first: Option<String>,
}

fn family(name: &'static str, expected: usize, seam: bool) -> Family {
    let mut report = Family::default();
    let mut seen = 0;
    domain::enumerate(name, |p| {
        assert_eq!(p.index, seen);
        seen += 1;
        let route = path(&p);
        report.counts[match route {
            Path::Shape(_) => 0,
            Path::Public => 1,
            Path::Growth => 2,
            Path::Undefined => 3,
        }] += 1;
        let res = match route {
            Path::Shape(_) if seam => return,
            Path::Shape(i) => {
                let bytes = r::document(&p);
                r::canonical(&bytes);
                let item = format!("admission(shape,clause('{}',{i}))", r::doc(&p));
                let got = open(&vec![bytes]).err();
                if got == Some(refused(&item)) {
                    Ok(())
                } else {
                    Err(format!("{got:?}, expected {item}"))
                }
            }
            Path::Growth | Path::Undefined if !seam => return,
            _ => {
                let o = oracle::evaluate(&p);
                assert_eq!(o.undefined, p.expected_undefined, "{}", p.id());
                assert_eq!(p.refused, route == Path::Undefined);
                assert_eq!(o.undefined.is_empty(), !p.refused);
                let s = &o.statistics;
                assert!(
                    s.values <= 256
                        && s.schema_heads <= 512
                        && s.ground_clauses <= 4096
                        && s.identity_depth <= 2
                        && s.rounds > 0
                );
                exercise::check(&p, &vec![], &o)
            }
        };
        report.attempted += 1;
        if let Err(e) = res {
            report.failures += 1;
            report
                .first
                .get_or_insert_with(|| format!("{}: {e}", p.id()));
        }
    });
    assert_eq!(seen, expected, "{name}");
    report
}

pub fn run(seam: bool) -> exercise::Check {
    exercise::controls();
    let jobs = std::thread::scope(|scope| {
        let threads = model::family_counts()
            .into_iter()
            .map(|(name, count)| (name, scope.spawn(move || family(name, count, seam))))
            .collect::<Vec<_>>();
        threads
            .into_iter()
            .map(|(name, j)| (name, j.join().unwrap()))
            .collect::<Vec<_>>()
    });
    let mut counts = [0; 4];
    let (mut attempts, mut failures) = (0, 0);
    let mut first = vec![];
    for (name, r) in jobs {
        if name == "I" {
            assert_eq!(r.counts[0], 11_264);
        }
        if name == "B-shape" {
            assert_eq!(r.counts[0], 22);
        }
        for (total, n) in counts.iter_mut().zip(r.counts) {
            *total += n;
        }
        attempts += r.attempted;
        failures += r.failures;
        if let Some(e) = r.first {
            first.push(e);
        }
    }
    assert_eq!(counts, [11_264 + 22, 80_923, 1_152, 8]);
    assert_eq!(counts[1] + counts[2], 82_075);
    assert_eq!(counts[..3].iter().sum::<usize>(), 93_361);
    assert_eq!(
        attempts,
        if seam {
            82_075 + 8
        } else {
            11_264 + 22 + 80_923
        }
    );
    eprintln!("[shape,public,growth,NC]={counts:?}; {attempts} checked; {failures} failed");
    if failures == 0 {
        Ok(())
    } else {
        Err(format!("first failure per family: {}", first.join("\n")))
    }
}
