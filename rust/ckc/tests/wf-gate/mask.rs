use std::collections::BTreeSet;
use std::sync::OnceLock;

pub type Mask = u64;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rule {
    pub head: usize,
    pub positive: Mask,
    // One outer vector = one NAF item; its masks = alternative correlated witnesses.
    pub negative: Vec<Vec<Mask>>,
}

pub fn bit(i: usize) -> Mask {
    1 << i
}

pub fn subset(a: Mask, b: Mask) -> bool {
    a & !b == 0
}

pub fn closes(program: &[Rule], reference: Option<Mask>, bound: usize) -> Option<Mask> {
    let mut model = 0;
    for _ in 0..=bound {
        let next = program.iter().fold(model, |m, r| {
            let retained = reference.is_none_or(|i| {
                r.negative
                    .iter()
                    .all(|item| !item.iter().any(|w| subset(*w, i)))
            });
            if subset(r.positive, model) && retained {
                m | bit(r.head)
            } else {
                m
            }
        });
        if next == model {
            return Some(model);
        }
        model = next;
    }
    None
}

pub fn gamma(program: &[Rule], reference: Mask) -> Mask {
    // Every strict round adds a distinct head. Thus this certificate bounds every reduct.
    closes(program, Some(reference), program.len()).expect("finite head-domain closure bound")
}

pub fn envelope(program: &[Rule]) -> Mask {
    closes(program, None, program.len()).expect("finite head-domain envelope bound")
}

pub fn prune(program: &[Rule], possible: Mask) -> Vec<Rule> {
    program
        .iter()
        .filter(|r| subset(r.positive, possible))
        .map(|r| Rule {
            head: r.head,
            positive: r.positive,
            negative: r
                .negative
                .iter()
                .map(|item| {
                    item.iter()
                        .copied()
                        .filter(|w| subset(*w, possible))
                        .collect()
                })
                .collect(),
        })
        .collect()
}

pub fn wfm(program: &[Rule]) -> (Mask, Mask) {
    let mut lower = 0;
    for _ in 0..=program.len() {
        let next = gamma(program, gamma(program, lower));
        if next == lower {
            return (lower, gamma(program, lower));
        }
        assert!(
            subset(lower, next),
            "alternating lower iteration is monotone"
        );
        lower = next;
    }
    panic!("finite head-domain alternating-fixpoint bound");
}

pub fn stable(program: &[Rule], atoms: usize) -> BTreeSet<Mask> {
    (0..bit(atoms))
        .filter(|i| gamma(program, *i) == *i)
        .collect()
}

pub fn negative_cycle(program: &[Rule], atoms: usize) -> bool {
    let program = prune(program, envelope(program));
    let mut reach = vec![vec![false; atoms]; atoms];
    let mut negative = Vec::new();
    for r in &program {
        for (a, edge) in reach[r.head].iter_mut().enumerate() {
            if r.positive & bit(a) != 0 {
                *edge = true;
            }
        }
        for witness in r.negative.iter().flatten() {
            for (a, edge) in reach[r.head].iter_mut().enumerate() {
                if witness & bit(a) != 0 {
                    *edge = true;
                    negative.push((r.head, a));
                }
            }
        }
    }
    for (i, row) in reach.iter_mut().enumerate() {
        row[i] = true;
    }
    for via in 0..atoms {
        for from in 0..atoms {
            for to in 0..atoms {
                reach[from][to] |= reach[from][via] && reach[via][to];
            }
        }
    }
    negative.into_iter().any(|(u, v)| reach[v][u])
}

pub fn facts(mask: Mask, atoms: usize) -> Vec<Rule> {
    (0..atoms)
        .filter(|a| mask & bit(*a) != 0)
        .map(|head| Rule {
            head,
            positive: 0,
            negative: Vec::new(),
        })
        .collect()
}

#[derive(Debug, PartialEq, Eq)]
pub struct Sanity {
    pub programs: usize,
    pub references: usize,
    pub outside: usize,
}

pub fn sanity() -> &'static Sanity {
    static CHECKED: OnceLock<Sanity> = OnceLock::new();
    CHECKED.get_or_init(|| {
        let forms = [
            vec![],
            vec![vec![1]],
            vec![vec![2]],
            vec![vec![3]],
            vec![vec![1, 2]],
            vec![vec![1], vec![2]],
        ];
        let mut domain = Vec::new();
        for head in 0..2 {
            for positive in 0..4 {
                for negative in &forms {
                    domain.push(Rule {
                        head,
                        positive,
                        negative: negative.clone(),
                    });
                }
            }
        }
        assert_eq!(domain.len(), 48);
        let mut programs = vec![Vec::new()];
        programs.extend(domain.iter().cloned().map(|r| vec![r]));
        for a in 0..domain.len() {
            for b in a + 1..domain.len() {
                programs.push(vec![domain[a].clone(), domain[b].clone()]);
            }
        }
        let mut summary = Sanity {
            programs: programs.len(),
            references: 0,
            outside: 0,
        };
        assert_eq!(summary.programs, 1177, "oracle domain = 0–2 distinct rules");
        for p in programs {
            let l = envelope(&p);
            let cut = prune(&p, l);
            for i in 0..4 {
                summary.references += 1;
                let original = gamma(&p, i);
                let pruned = gamma(&cut, i);
                assert!(subset(original, l));
                if subset(i, l) {
                    assert_eq!(original, pruned, "inside-envelope reduct equality");
                } else if original != pruned {
                    summary.outside += 1;
                }
            }
            assert_eq!(wfm(&p), wfm(&cut));
            assert_eq!(stable(&p, 2), stable(&cut, 2));
            assert!(stable(&p, 2).iter().all(|m| subset(*m, l)));
        }
        assert_eq!(
            summary,
            Sanity {
                programs: 1177,
                references: 4708,
                outside: 330,
            }
        );
        summary
    })
}
