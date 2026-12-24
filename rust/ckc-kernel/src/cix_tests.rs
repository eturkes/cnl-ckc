// Contract cix P3(b) + cix3 P2: raw solve rows, order, duplicates and cuts. No variables.
use crate::k2_engine::{EBodyItem, EClause, EROut, solve};
use crate::k2_term::{ENodeKind, ETermArena, push_atom, push_comp, push_int, push_nil, push_var};
use std::path::PathBuf;
use vstd::prelude::*;

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) enum Term {
    Var(usize),
    Int(i64),
    Nil,
    Atom(Vec<u8>),
    Comp(Vec<u8>, Vec<Term>),
}

pub(super) fn atom(name: impl AsRef<[u8]>) -> Term {
    Term::Atom(name.as_ref().to_vec())
}

pub(super) fn comp(name: impl AsRef<[u8]>, args: Vec<Term>) -> Term {
    assert!(!args.is_empty());
    Term::Comp(name.as_ref().to_vec(), args)
}

pub(super) fn p(first: Term) -> Term {
    comp("p", vec![first])
}

verus! {

fn integer_root(
    arena: &mut ETermArena,
    value: i64,
    spelling: Vec<u8>,
    magnitude: Vec<u8>,
    negative: bool,
) -> usize {
    push_int(arena, spelling, magnitude, negative, Ghost(value as int))
}

} // verus!
pub(super) fn put(arena: &mut ETermArena, term: &Term) -> usize {
    match term {
        Term::Var(key) => {
            let mut spelling = vec![b'A' + (key % 26) as u8];
            if key / 26 != 0 {
                spelling.extend((key / 26).to_string().bytes());
            }
            push_var(arena, *key, spelling)
        }
        Term::Int(value) => integer_root(
            arena,
            *value,
            value.to_string().into_bytes(),
            value.unsigned_abs().to_string().into_bytes(),
            *value < 0,
        ),
        Term::Nil => push_nil(arena),
        Term::Atom(name) => push_atom(arena, name.clone()),
        Term::Comp(name, args) => {
            let roots = args.iter().map(|t| put(arena, t)).collect();
            push_comp(arena, name.clone(), roots)
        }
    }
}

fn get(arena: &ETermArena, root: usize) -> Term {
    match &arena.nodes[root].kind {
        ENodeKind::Var { key, .. } => Term::Var(*key),
        ENodeKind::Int { spelling, .. } => {
            Term::Int(std::str::from_utf8(spelling).unwrap().parse().unwrap())
        }
        ENodeKind::Nil => Term::Nil,
        ENodeKind::Atom { name } => Term::Atom(name.clone()),
        ENodeKind::Comp {
            name, child_roots, ..
        } => Term::Comp(
            name.clone(),
            child_roots.iter().map(|&r| get(arena, r)).collect(),
        ),
    }
}

#[derive(Clone)]
enum Body {
    Pos(Term),
    Naf(Vec<Term>),
}

type Clause = (Term, Vec<Body>);

fn two(first: Term, second: Term) -> Term {
    comp("p", vec![first, second])
}

fn raw_case(name: &str) -> (Vec<Clause>, Term, Vec<Term>) {
    let a = atom("alpha");
    let v = Term::Var(0);
    match name {
        "mixed" => (
            vec![
                (two(a.clone(), atom("zeta")), vec![]),
                (comp("q", vec![a.clone()]), vec![]),
                (two(v.clone(), atom("alpha")), vec![]),
                (two(atom("beta"), atom("clash")), vec![]),
                (two(Term::Int(7), atom("integer")), vec![]),
                (two(Term::Nil, atom("nil")), vec![]),
                (two(a.clone(), atom("zeta")), vec![]),
                (two(a.clone(), atom("mu")), vec![]),
            ],
            two(a, v.clone()),
            vec![v],
        ),
        "occurs" => {
            let f = comp("f", vec![v.clone()]);
            let z = comp("f", vec![atom("z")]);
            (
                vec![
                    (two(comp("g", vec![a.clone()]), a.clone()), vec![]),
                    (two(f.clone(), v.clone()), vec![]),
                    (two(z.clone(), z.clone()), vec![]),
                    (two(z.clone(), z), vec![]),
                ],
                two(f.clone(), f),
                vec![v],
            )
        }
        "chain" => (
            vec![
                (p(a.clone()), vec![Body::Pos(p(atom("beta")))]),
                (p(atom("beta")), vec![Body::Pos(p(atom("gamma")))]),
                (p(atom("gamma")), vec![]),
                (p(a.clone()), vec![]),
            ],
            p(a.clone()),
            vec![a],
        ),
        "recursive" => (
            vec![
                (two(a.clone(), atom("zeta")), vec![]),
                (
                    two(a.clone(), v.clone()),
                    vec![Body::Pos(two(a.clone(), v.clone()))],
                ),
                (two(a.clone(), atom("alpha")), vec![]),
            ],
            two(a, v.clone()),
            vec![v],
        ),
        "negation" => (
            vec![
                (p(a.clone()), vec![Body::Naf(vec![p(atom("beta"))])]),
                (p(atom("beta")), vec![Body::Pos(p(atom("gamma")))]),
                (p(atom("gamma")), vec![Body::Pos(p(atom("delta")))]),
                (p(a.clone()), vec![]),
            ],
            p(a.clone()),
            vec![a],
        ),
        "eso" => {
            let operator = |inner| {
                comp(
                    "guideline_operator",
                    vec![atom("actual"), inner, atom("may")],
                )
            };
            let content = |first, second| {
                comp(
                    "guideline_property",
                    vec![first, second, atom("item"), atom("pos")],
                )
            };
            let f = comp("f", vec![atom("box")]);
            let g = comp("g", vec![atom("box")]);
            (
                vec![
                    (operator(f.clone()), vec![]),
                    (operator(g.clone()), vec![]),
                    (content(g, atom("zeta")), vec![]),
                    (content(f, atom("alpha")), vec![]),
                ],
                comp(",", vec![operator(v.clone()), content(v, Term::Var(1))]),
                vec![Term::Var(1)],
            )
        }
        _ => panic!("unlisted raw case: {name}"),
    }
}

fn term_text(term: &Term) -> String {
    match term {
        Term::Var(key) => format!("v{key}"),
        Term::Int(value) => value.to_string(),
        Term::Nil => "[]".into(),
        Term::Atom(name) => String::from_utf8(name.clone()).unwrap(),
        Term::Comp(name, args) => format!(
            "{}({})",
            String::from_utf8(name.clone()).unwrap(),
            args.iter().map(term_text).collect::<Vec<_>>().join(",")
        ),
    }
}

fn raw_output(name: &str, depth: usize, fuel: usize, collect: bool) -> String {
    let (clauses, goal, projection) = raw_case(name);
    let mut arena = ETermArena { nodes: vec![] };
    let db: Vec<EClause> = clauses
        .iter()
        .map(|(head, body)| EClause {
            head: put(&mut arena, head),
            body: body
                .iter()
                .map(|item| match item {
                    Body::Pos(t) => EBodyItem::Pos {
                        root: put(&mut arena, t),
                    },
                    Body::Naf(ts) => EBodyItem::Naf {
                        roots: ts.iter().map(|t| put(&mut arena, t)).collect(),
                    },
                })
                .collect(),
        })
        .collect();
    let goal = put(&mut arena, &goal);
    let projection = projection.iter().map(|t| put(&mut arena, t)).collect();
    match solve(&mut arena, &db, goal, depth, projection, collect, fuel) {
        EROut::Sol => "sol".into(),
        EROut::End { complete, rows } => format!(
            "end({complete},[{}])",
            rows.iter()
                .map(|row| format!(
                    "[{}]",
                    row.iter()
                        .map(|&root| term_text(&get(&arena, root)))
                        .collect::<Vec<_>>()
                        .join(",")
                ))
                .collect::<Vec<_>>()
                .join(",")
        ),
    }
}

#[test]
fn b10_raw_solve_order_duplicates_and_bounds() {
    let mut actual = String::from("case\tdepth\tfuel\tcollect\tresult\n");
    for name in ["mixed", "occurs", "chain", "recursive", "negation", "eso"] {
        for depth in [0, 1, 2, 3, 8] {
            for fuel in [0, 1, 2, 3, 4, 5, 8, 12, 24, 32] {
                for collect in [false, true] {
                    actual.push_str(&format!(
                        "{name}\t{depth}\t{fuel}\t{collect}\t{}\n",
                        raw_output(name, depth, fuel, collect)
                    ));
                }
            }
        }
    }
    let file = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/cix/raw-solve.tsv");
    let expected = std::fs::read_to_string(file).unwrap();
    assert_eq!(actual.lines().count(), 601);
    assert_eq!(expected.lines().count(), 601);
    for (line, (actual, expected)) in actual.lines().zip(expected.lines()).enumerate() {
        assert_eq!(actual, expected, "raw solve pin line {}", line + 1);
    }
}
