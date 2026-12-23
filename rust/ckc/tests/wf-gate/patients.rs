// Patient oracle: enumerate the concrete goals and patient facts, not their D7
// images. Build the *least* positive envelope (SB's grounding universe can be
// larger), then evaluate every negative conjunction with shared local bindings.
use crate::{
    EAsk,
    checker::{self, Outcome},
    harness,
    mask::{self, Rule, bit},
    model::{
        BuiltinKind::*,
        Goal::{self, *},
        Literal,
        Predicate::*,
        Program, Term,
        Term::Var,
        atom, clause, empty_binding, identity, literal, number,
    },
    oracle,
    reference::{self as r, pos, unary},
    support::*,
    witness::{self, Kind},
};
use proptest::prelude::*;
use std::{
    cell::Cell,
    collections::{BTreeMap, BTreeSet},
};

type Facts = BTreeSet<Literal>;

// The pool is finite by construction: constants in a goal stay fixed. Each
// variable ranges over the case's carrier; R's argument is a context, so it
// also ranges over actual. A knowledge identity can never come from a patient.
fn pool(k: &Program, constants: &[Term]) -> Vec<Literal> {
    fn add(g: &Goal, cs: &[Term], out: &mut Facts) {
        match g {
            Negative(gs) => {
                for goal in gs {
                    add(goal, cs, out);
                }
            }
            Builtin(..) => {}
            Positive(l) => {
                if l.args.iter().any(|t| matches!(t, Term::Identity(..))) {
                    return;
                }
                let mut choices = cs.to_vec();
                if l.predicate == R {
                    choices.push(atom("actual"));
                }
                let mut vars = BTreeSet::new();
                l.variables(&mut vars);
                let mut bindings = vec![empty_binding()];
                for x in vars {
                    let mut next = vec![];
                    for env in bindings {
                        for v in &choices {
                            let mut b = env.clone();
                            b[x] = Some(v.clone());
                            next.push(b);
                        }
                    }
                    bindings = next;
                }
                for env in bindings {
                    out.insert(l.substitute(&env).unwrap());
                }
            }
        }
    }
    let mut facts = Facts::new();
    for g in k.clauses.iter().flat_map(|c| &c.body) {
        add(g, constants, &mut facts);
    }
    assert!(facts.len() <= 8, "patient powerset bound: {facts:?}");
    facts.into_iter().collect()
}

fn concrete(p: &Program) -> (bool, Facts, Facts) {
    let mut env = Facts::new();
    let bodies = p
        .clauses
        .iter()
        .map(|c| {
            c.body
                .iter()
                .filter(|g| !matches!(g, Negative(_)))
                .cloned()
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    loop {
        let n = env.len();
        for (c, body) in p.clauses.iter().zip(&bodies) {
            for (binding, _) in r::join(body, &empty_binding(), &env) {
                env.insert(c.head.substitute(&binding).unwrap());
            }
        }
        // The finite generators have at most two constructor layers and no
        // arithmetic feedback. Exceeding the bound is an oracle error, not a cycle.
        assert!(env.len() < 64, "mask bound: {}", p.id());
        if env.len() == n {
            break;
        }
    }
    let index = env
        .iter()
        .cloned()
        .enumerate()
        .map(|(i, l)| (l, i))
        .collect::<BTreeMap<_, _>>();
    let encode = |facts: &[Literal]| facts.iter().fold(0, |m, l| m | bit(index[l]));
    let mut rules = vec![];
    for (c, body) in p.clauses.iter().zip(&bodies) {
        for (binding, reads) in r::join(body, &empty_binding(), &env) {
            let mut negative = vec![];
            for g in &c.body {
                if let Negative(gs) = g {
                    negative.push(
                        r::join(gs, &binding, &env)
                            .into_iter()
                            .map(|(_, w)| encode(&w))
                            .collect(),
                    );
                }
            }
            rules.push(Rule {
                head: index[&c.head.substitute(&binding).unwrap()],
                positive: encode(&reads),
                negative,
            });
        }
    }
    assert_eq!(mask::envelope(&rules), bit(env.len()) - 1);
    let (lo, hi) = mask::wfm(&rules);
    let decode = |m| {
        env.iter()
            .enumerate()
            .filter(|(i, _)| m & bit(*i) != 0)
            .map(|(_, l)| l.clone())
            .collect::<Facts>()
    };
    let truth = decode(lo);
    let undefined = decode(hi & !lo);
    // Cross-check the two independent evaluators throughout the SB bounds.
    // The larger ground family only needs the four-atom mask evaluator.
    if p.family != "ground" {
        let sb = oracle::evaluate(p);
        assert_eq!(truth, sb.truth);
        assert_eq!(undefined, sb.undefined);
    }
    (mask::negative_cycle(&rules, env.len()), truth, undefined)
}

#[derive(Default)]
struct Counts {
    programs: Cell<usize>,
    patients: Cell<usize>,
    spurious: Cell<usize>,
    live: Cell<usize>,
    verified: Cell<usize>,
}
impl Counts {
    fn record(&self) {
        eprintln!(
            "P5 K={} E={} live-negative={} verified={} refused-without-live-cycle={}",
            self.programs.get(),
            self.patients.get(),
            self.live.get(),
            self.verified.get(),
            self.spurious.get()
        );
    }
}

fn compare(k: &Program, constants: &[Term], stats: &Counts) -> Result<(), String> {
    mask::sanity();
    let id = r::doc(k);
    let docs = vec![r::document(k)];
    let pool = pool(k, constants);
    let mut cases = vec![];
    let mut live = false;
    for bits in 0..bit(pool.len()) {
        let mut all = k.clone();
        let mut facts = vec![];
        for (i, l) in pool.iter().enumerate() {
            if bits & bit(i) != 0 {
                facts.push(l.render(&id).into_bytes());
                all.clauses.push(clause(l.clone(), vec![]));
            }
        }
        let (cycle, truth, undefined) = concrete(&all);
        live |= cycle;
        assert!(undefined.is_empty() || cycle);
        cases.push((facts, truth, undefined));
    }
    stats.programs.set(stats.programs.get() + 1);
    stats.patients.set(stats.patients.get() + cases.len());
    if live {
        stats.live.set(stats.live.get() + 1);
    }
    let rows = witness::allowed(&docs);
    let kind = witness::kind(&rows);
    if live {
        assert_eq!(
            kind,
            Kind::Negative,
            "live cycle missing from independent abstract graph"
        );
    }
    let mut open = checker::open(&docs);
    let got = observed(open.as_ref().err().cloned());
    // D7 fixes the abstraction, so an abstract cycle is refused although no
    // patient of the pool closes it: counted. A concrete cycle forces refusal
    // even if every WFM is total.
    if got != Row::Green && !live {
        stats.spurious.set(stats.spurious.get() + 1);
    }
    check(&rows, &got)?;
    if let Ok(warm) = &mut open {
        for (facts, truth, undefined) in cases {
            if !undefined.is_empty() {
                return Err(format!("{id} admitted undefined facts {undefined:?}"));
            }
            let ask = EAsk::Model(r::lines(&truth, &id).concat().into_bytes());
            let got = warm(&vec![], &facts, &ask);
            let want = Outcome::Verified(truth.len());
            assert_ne!(want, checker::refused("model(line(1))"));
            if got != want {
                return Err(format!("{id} E={facts:?}: {got:?}, expected {want:?}"));
            }
            stats.verified.set(stats.verified.get() + 1);
        }
    }
    Ok(())
}

fn program(family: &'static str) -> Program {
    Program::new(family, 0, &[atom("a"), atom("b")])
}
fn lit(i: usize) -> Literal {
    unary([P, Q, R, F][i], atom("a"))
}
fn ground(rows: &[(usize, u8, u8)]) -> Program {
    let mut k = program("ground");
    for &(h, m, f) in rows {
        let mut goals = vec![pos(D, atom("a"))];
        goals.extend(
            (0..4)
                .filter(|&i| m & (1 << i) != 0)
                .map(|i| Positive(lit(i))),
        );
        let (a, b) = (Positive(lit(0)), Positive(lit(1)));
        goals.extend(match f {
            0 => vec![],
            1 => vec![Negative(vec![a])],
            2 => vec![Negative(vec![b])],
            3 => vec![Negative(vec![a, b])],
            4 => vec![Negative(vec![a]), Negative(vec![b])],
            _ => unreachable!(),
        });
        k.clauses.push(clause(lit(h), goals));
    }
    k
}

#[test]
fn generated_ground_patients() {
    let stats = Counts::default();
    let strategy = prop::collection::vec((0usize..4, 0u8..16, 0u8..5), 0..9);
    harness::check(64, strategy, |rows| {
        prop_assert_eq!(compare(&ground(&rows), &[atom("a")], &stats), Ok(()));
        Ok(())
    });
    stats.record();
    assert!(stats.verified.get() > 0 && stats.live.get() > 0);
}

#[test]
fn patient_activates_dead_cycle() {
    let k = ground(&[(0, 2, 1)]);
    let stats = Counts::default();
    assert!(!concrete(&k).0);
    let mut extended = k.clone();
    extended.clauses.push(clause(lit(1), vec![]));
    assert_eq!(concrete(&extended).2, Facts::from([lit(0)]));
    compare(&k, &[atom("a")], &stats).unwrap();
}

fn ring(n: usize) -> Program {
    let mut k = program("ground");
    for i in 0..n {
        k.clauses.push(clause(
            lit(i),
            vec![
                pos(D, atom("a")),
                Negative(vec![Positive(lit((i + 1) % n))]),
            ],
        ));
    }
    k
}
#[test]
fn one_atom_ring() {
    compare(&ring(1), &[atom("a")], &Counts::default()).unwrap();
}
#[test]
fn generated_negative_rings() {
    let stats = Counts::default();
    harness::check(24, 1usize..5, |n| {
        prop_assert_eq!(compare(&ring(n), &[atom("a")], &stats), Ok(()));
        Ok(())
    });
    stats.record();
    assert_eq!(stats.live.get(), 24);
}

fn joined(live: bool) -> Program {
    let mut k = program("join");
    let origin = identity(0, vec![]);
    if live {
        k.clauses.push(clause(unary(Q, origin.clone()), vec![]));
    }
    k.clauses.push(clause(
        unary(P, origin),
        vec![Negative(vec![pos(P, Var(0)), pos(Q, Var(0))])],
    ));
    k
}

#[test]
fn correlated_negative() {
    let k = joined(true);
    assert!(concrete(&k).0);
    compare(&k, &[atom("a"), atom("b")], &Counts::default()).unwrap();
}

#[test]
fn split_witness_is_dead() {
    let k = joined(false);
    let stats = Counts::default();
    compare(&k, &[atom("a"), atom("b")], &stats).unwrap();
    assert_eq!(stats.live.get(), 0);
    assert_eq!(stats.verified.get(), 16);
}

fn safe_case(shape: u8, n: i16) -> Program {
    let mut k = program("finite");
    let x = Var(0);
    let p = |pred| pos(pred, x.clone());
    let v = |amount| literal(V, vec![atom("exactly"), amount]);
    let e = |a, b| Positive(literal(E, vec![a, b]));
    k.clauses.extend(match shape {
        0 => vec![
            clause(unary(P, x.clone()), vec![p(Q)]),
            clause(unary(Q, x.clone()), vec![p(P)]),
            clause(unary(R, x.clone()), vec![p(D), Negative(vec![p(Q)])]),
        ],
        1 => vec![
            clause(unary(F, identity(1, vec![x.clone()])), vec![p(P)]),
            clause(unary(G, identity(2, vec![x.clone()])), vec![p(F)]),
            clause(unary(R, x.clone()), vec![p(G)]),
        ],
        2 => vec![clause(
            unary(R, x.clone()),
            vec![p(D), Negative(vec![e(x.clone(), Var(1)), pos(P, Var(1))])],
        )],
        3 => vec![
            clause(
                v(Var(5)),
                vec![Builtin(
                    Quotient,
                    vec![
                        atom("exactly"),
                        number(n.into()),
                        atom("exactly"),
                        number(3),
                        atom("exactly"),
                        Var(5),
                    ],
                )],
            ),
            clause(
                lit(2),
                vec![
                    Positive(v(Var(5))),
                    Builtin(
                        Satisfies4,
                        vec![atom("exactly"), Var(5), atom("greater"), number(0)],
                    ),
                ],
            ),
        ],
        4 => vec![clause(
            unary(Q, x.clone()),
            vec![p(R), Negative(vec![p(P)])],
        )],
        5 => vec![
            clause(unary(P, identity(1, vec![])), vec![]),
            clause(unary(F, identity(1, vec![x.clone()])), vec![p(P)]),
        ],
        _ => unreachable!(),
    });
    k
}

#[test]
fn p5c_generated_models() {
    let stats = Counts::default();
    harness::check(8, -7i16..8, |n| {
        for shape in 0..6 {
            let constants = match shape {
                2 => vec![atom("a")],
                3 => vec![number(0), number(1)],
                _ => vec![atom("a"), atom("b")],
            };
            prop_assert_eq!(compare(&safe_case(shape, n), &constants, &stats), Ok(()));
        }
        Ok(())
    });
    stats.record();
    assert_eq!(stats.programs.get(), 48);
    assert_eq!(stats.patients.get(), 8 * (64 + 64 + 8 + 4 + 32 + 4));
    assert_eq!(stats.live.get(), 0);
    assert_eq!(stats.verified.get(), stats.patients.get());
}

#[test]
fn grounded_self_loop_with_independent_support() {
    // The WFM is total without a patient; the live graph is still cyclic.
    let k = ground(&[(0, 0, 1), (0, 0, 0)]);
    let (live, _, undefined) = concrete(&k);
    assert!(live && undefined.is_empty());
    compare(&k, &[atom("a")], &Counts::default()).unwrap();
}

#[test]
fn conservative_refusals_counted_separately() {
    let stats = Counts::default();
    for pred in [P, Q, F, G, R] {
        // D7 merges a and b; the concrete negative read never returns to its
        // head: a refusal no patient of the pool needs.
        let mut k = program("alias");
        k.clauses.push(clause(
            unary(pred, atom("a")),
            vec![Negative(vec![pos(pred, atom("b"))])],
        ));
        compare(&k, &[atom("a"), atom("b")], &stats).unwrap();
    }
    stats.record();
    assert_eq!(stats.live.get(), 0);
    assert_eq!(stats.patients.get(), 10);
    assert_eq!((stats.verified.get(), stats.spurious.get()), (0, 5));
    // Identify b with a: a genuine live cycle now forces a refusal.
    let mut k = program("alias");
    k.clauses
        .push(clause(lit(0), vec![Negative(vec![Positive(lit(0))])]));
    compare(&k, &[atom("a"), atom("b")], &stats).unwrap();
}
