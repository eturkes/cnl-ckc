use super::{
    exercise,
    model::{
        self, BuiltinKind, Clause, Goal, Literal, Predicate, Program, Term, atom, clause, literal,
        number,
    },
    numbers, oracle,
    reference::{self as r, pos, unary},
};

// Their ground constants overlap across rules; their recursive edges are positive; arithmetic
// has no feedback; identities follow a constructor DAG.
pub type Generated = (u8, u8, i16, u8);
pub fn generated(input: Generated) -> Program {
    let (mask, shape, n, d) = input;
    let mut p = Program::new("generated", 0, &[atom("a"), atom("b")]);
    let facts = [
        unary(Predicate::P, atom("a")),
        unary(Predicate::P, atom("b")),
        unary(Predicate::Q, atom("a")),
        unary(Predicate::Q, atom("b")),
        literal(Predicate::E, vec![atom("a"), atom("b")]),
        literal(Predicate::E, vec![atom("b"), atom("a")]),
    ];
    p.clauses.extend(
        facts
            .into_iter()
            .enumerate()
            .filter(|(i, _)| mask & (1 << i) != 0)
            .map(|(_, f)| clause(f, vec![])),
    );
    let (x, y, l, k) = (Term::Var(0), Term::Var(1), Term::Var(2), Term::Var(3));
    let e = |a: Term, b: Term| Goal::Positive(literal(Predicate::E, vec![a, b]));
    let r = |body| clause(unary(Predicate::R, x.clone()), body);
    let rules: Vec<Clause> = match shape {
        0 => vec![
            clause(
                unary(Predicate::Q, x.clone()),
                vec![pos(Predicate::P, x.clone())],
            ),
            clause(
                unary(Predicate::P, x.clone()),
                vec![pos(Predicate::Q, x.clone())],
            ),
            r(vec![pos(Predicate::P, x.clone())]),
        ],
        1 => vec![
            r(vec![
                pos(Predicate::D, x.clone()),
                Goal::Negative(vec![e(x.clone(), l.clone()), pos(Predicate::Q, l.clone())]),
            ]),
            clause(
                unary(Predicate::F, x.clone()),
                vec![pos(Predicate::P, x.clone())],
            ),
            clause(
                unary(Predicate::G, x.clone()),
                vec![pos(Predicate::F, x.clone())],
            ),
        ],
        2 => vec![
            r(vec![pos(Predicate::P, x.clone())]),
            r(vec![pos(Predicate::Q, x.clone())]),
            clause(
                unary(Predicate::Q, x.clone()),
                vec![pos(Predicate::P, x.clone())],
            ),
        ],
        3 => vec![
            clause(
                literal(Predicate::V, vec![Term::Var(4), Term::Var(5)]),
                vec![Goal::Builtin(
                    BuiltinKind::Product,
                    vec![
                        atom("exactly"),
                        number(i128::from(n)),
                        atom("exactly"),
                        Term::Number(numbers::Rational::new(1, i128::from(d))),
                        Term::Var(4),
                        Term::Var(5),
                    ],
                )],
            ),
            r(vec![
                pos(Predicate::D, x.clone()),
                Goal::Negative(vec![Goal::Builtin(
                    BuiltinKind::Quotient,
                    vec![
                        atom("exactly"),
                        number(i128::from(n)),
                        atom("exactly"),
                        number(i128::from(d)),
                        Term::Var(4),
                        Term::Var(5),
                    ],
                )]),
            ]),
            clause(
                unary(Predicate::F, x.clone()),
                vec![pos(Predicate::P, x.clone())],
            ),
        ],
        4 => vec![
            clause(
                unary(Predicate::F, model::identity(1, vec![x.clone()])),
                vec![pos(Predicate::P, x.clone())],
            ),
            clause(
                unary(Predicate::G, model::identity(2, vec![x.clone()])),
                vec![pos(Predicate::F, x.clone())],
            ),
            r(vec![
                pos(Predicate::D, x.clone()),
                Goal::Negative(vec![pos(Predicate::F, l.clone()), e(x.clone(), l.clone())]),
            ]),
        ],
        _ => vec![
            r(vec![
                pos(Predicate::D, x.clone()),
                e(x.clone(), y.clone()),
                Goal::Negative(vec![e(y, l.clone()), pos(Predicate::Q, l)]),
                Goal::Negative(vec![e(x.clone(), k.clone()), pos(Predicate::P, k)]),
            ]),
            clause(
                unary(Predicate::F, x.clone()),
                vec![pos(Predicate::P, x.clone())],
            ),
            clause(unary(Predicate::G, x.clone()), vec![pos(Predicate::Q, x)]),
        ],
    };
    p.clauses.extend(rules);
    p
}

// 5 common + <=6 EDB + 3 rules + one patient fact: in the oracle's bounds.
// The same constant 'a' crosses the boundary. A patient's Q(a) can already
// be derived from P(a), or be the seed that starts the positive recursion.
pub fn compare(g: Generated, q: bool) -> exercise::Check {
    let k = generated(g);
    let mut all = k.clone();
    let patient = if q {
        unary(Predicate::Q, atom("a"))
    } else {
        literal(Predicate::E, vec![atom("b"), atom("a")])
    };
    let facts = vec![patient.render(&r::doc(&k)).into_bytes()];
    all.clauses.push(clause(patient, vec![]));
    let o = oracle::evaluate(&all);
    assert!(o.undefined.is_empty());
    assert_eq!(
        oracle::evaluate(&all.transform()).truth,
        o.truth.iter().map(Literal::transform).collect()
    );
    exercise::check(&k, &facts, &o)
}

// The seam has no proptest dependency. Replay the same six shapes over all
// fact masks and both patients there and inside the public property harness.
pub fn grid() -> exercise::Check {
    let mut first = None;
    let mut n = 0;
    for mask in 0u8..64 {
        for shape in 0..6 {
            for patient in [true, false] {
                let g = (mask, shape, i16::from(mask % 17) - 8, mask % 5 + 1);
                if let Err(e) = compare(g, patient) {
                    first.get_or_insert_with(|| format!("{g:?} {patient}: {e}"));
                }
                n += 1;
            }
        }
    }
    assert_eq!(n, 768);
    first.map_or(Ok(()), Err)
}
