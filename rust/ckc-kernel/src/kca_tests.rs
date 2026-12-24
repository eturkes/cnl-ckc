// Contract kca P6: sort + coverage oracles, first rows, witness view and replay, proof log and custody. No variables.
use crate::cix_tests::{Term, atom, comp, put};
use crate::k2_aggregate::first_absent_root;
use crate::k2_bridge::witness_facts;
use crate::k2_db::EDb;
use crate::k2_engine::{EBodyItem, EClause, heads_proved};
use crate::k2_index::build_index;
use crate::k2_load::first_rows;
use crate::k2_sort::{msort, sort_unique};
use crate::k2_term::{ENodeKind, ETermArena, push_comp, push_int};
use crate::k3_coords::{ECoord, join_count_exec, join_index, make_coord};
use crate::k3_materialize::{event_at, log_index};
use crate::k3_state::{EEntry, EEvent};
use ckc_spec::replay::ERow;
use std::cmp::Reverse;
use vstd::prelude::*;

verus! {

fn decimal(arena: &mut ETermArena, text: Vec<u8>, digits: Vec<u8>, negative: bool) -> usize {
    let ghost n = crate::k2_term::decimal_value(digits@) as int;
    let ghost value = if negative {
        -n
    } else {
        n
    };
    push_int(arena, text, digits, negative, Ghost(value))
}

fn coord(doc: &[u8], ordinal: &[u8], s: usize) -> ECoord {
    make_coord(doc, ordinal, Ghost(s as nat))
}

} // verus!
// engine::term_lt as a lexicographic key. Integer magnitude = width then digits;
// for a negative reverse both. Compound arity precedes even the functor name.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Key {
    Negative(Reverse<(usize, Vec<u8>)>),
    Natural(usize, Vec<u8>),
    Nil,
    Atom(Vec<u8>),
    Compound(usize, Vec<u8>, Vec<Key>),
}

fn key(arena: &ETermArena, i: usize) -> Key {
    match &arena.nodes[i].kind {
        ENodeKind::Var { .. } => panic!("nonground generator"),
        ENodeKind::Int { spelling, .. } => match spelling.strip_prefix(b"-") {
            Some(digits) => Key::Negative(Reverse((digits.len(), digits.to_vec()))),
            None => Key::Natural(spelling.len(), spelling.clone()),
        },
        ENodeKind::Nil => Key::Nil,
        ENodeKind::Atom { name } => Key::Atom(name.clone()),
        ENodeKind::Comp {
            name, child_roots, ..
        } => Key::Compound(
            child_roots.len(),
            name.clone(),
            child_roots.iter().map(|&r| key(arena, r)).collect(),
        ),
    }
}

fn next(seed: &mut u32) -> usize {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    (*seed >> 8) as usize
}

fn ground_pool(arena: &mut ETermArena, seed: &mut u32) -> Vec<usize> {
    let mut roots: Vec<_> = [
        Term::Int(0),
        Term::Int(i64::MAX),
        Term::Int(i64::MIN),
        Term::Nil,
        atom(""),
        atom("[]"),
        atom("a"),
        atom("a\0"),
        atom("λ"),
        atom([255]),
        comp("z", vec![Term::Nil]),
        comp("a", vec![Term::Nil; 2]),
        comp("[|]", vec![Term::Int(-1), Term::Nil]),
        comp("{}", vec![atom("a")]),
    ]
    .iter()
    .map(|t| put(arena, t))
    .collect();
    for width in [1, 2, 19, 20, 21, 128, 1025] {
        for number in [format!("1{}", "0".repeat(width - 1)), "9".repeat(width)] {
            for negative in [true, false] {
                let sign = if negative { "-" } else { "" };
                roots.push(decimal(
                    arena,
                    format!("{sign}{number}").into_bytes(),
                    number.as_bytes().to_vec(),
                    negative,
                ));
            }
        }
    }
    for _ in 0..3 {
        let base = roots.len();
        for _ in 0..32 {
            let name = [b"a".to_vec(), b"ab".to_vec(), b"a\0".to_vec()][next(seed) % 3].clone();
            let args = (0..1 + next(seed) % 4)
                .map(|_| roots[next(seed) % base])
                .collect();
            roots.push(push_comp(arena, name, args));
        }
    }
    roots
}

#[test]
fn standard_order_and_multiplicity() {
    let mut arena = ETermArena { nodes: vec![] };
    let mut pool = ground_pool(&mut arena, &mut 0x4b43_4101);
    // Each term also exists at a different root; identity is not equality.
    let apart = ground_pool(&mut arena, &mut 0x4b43_4101);
    for (&a, &b) in pool.iter().zip(&apart) {
        assert_ne!(a, b);
        assert_eq!(key(&arena, a), key(&arena, b));
    }
    pool.extend(apart);
    let keys: Vec<_> = (0..arena.nodes.len()).map(|i| key(&arena, i)).collect();
    let values = |rs: &[usize]| rs.iter().map(|&i| &keys[i]).collect::<Vec<_>>();
    let check = |rs: &Vec<usize>| {
        let mut expected = values(rs);
        expected.sort();
        assert_eq!(values(&msort(&arena, rs)), expected);
        expected.dedup();
        assert_eq!(values(&sort_unique(&arena, rs)), expected);
    };
    check(&pool);
    let mut seed = 0xd2;
    for n in (0..=32).chain([
        63, 64, 65, 127, 128, 129, 511, 512, 513, 1023, 1024, 1025, 1999, 2000,
    ]) {
        let mut rs: Vec<_> = (0..n).map(|_| pool[next(&mut seed) % pool.len()]).collect();
        check(&rs);
        rs.sort_by_key(|&r| &keys[r]);
        check(&rs);
        rs.reverse();
        check(&rs);
    }
    let repeat = vec![pool[0]; 2000];
    check(&repeat);
    let mut dropped = values(&repeat);
    dropped.pop();
    assert_ne!(
        values(&msort(&arena, &repeat)),
        dropped,
        "dropped-repeat plant"
    );
}

fn pairs(arena: &mut ETermArena, n: usize) -> Vec<usize> {
    (0..n)
        .map(|i| {
            put(
                arena,
                &comp(
                    "-",
                    vec![atom(format!("d{:04}", i / 4)), Term::Int((i % 4) as i64)],
                ),
            )
        })
        .collect()
}

#[test]
fn first_missing_and_extra() {
    let mut arena = ETermArena { nodes: vec![] };
    let n = 2048;
    let a = pairs(&mut arena, n);
    let b = pairs(&mut arena, n);
    // Different allocations; the generator's pair number is the oracle key.
    let check = |xs: &[usize], ys: &[usize]| {
        let left = xs.iter().map(|&i| a[i]).collect();
        let right = ys.iter().map(|&i| b[i]).collect();
        let missing = xs.iter().find(|i| !ys.contains(i)).map(|&i| a[i]);
        let extra = ys.iter().find(|i| !xs.contains(i)).map(|&i| b[i]);
        let got = first_absent_root(&arena, &left, &right);
        let other = first_absent_root(&arena, &right, &left);
        assert_eq!((got, other), (missing, extra));
        if missing.is_some() && extra.is_some() {
            assert_ne!(got.or(other), extra.or(missing), "extra-first plant");
        }
    };
    let subsets: Vec<Vec<_>> = (0..128)
        .map(|mask| (0..7).filter(|i| mask & (1 << i) != 0).collect())
        .collect();
    for xs in &subsets {
        for ys in &subsets {
            check(xs, ys);
        }
    }
    let all: Vec<_> = (0..n).collect();
    check(&all, &all);
    check(&all, &all[..n - 1]);
    let mut seed = 0xd3;
    for start in [0, 511, 1024, n - 2] {
        let mut sample = || {
            (0..n)
                .filter(|&i| i < start || !next(&mut seed).is_multiple_of(3))
                .collect::<Vec<_>>()
        };
        check(&sample(), &sample());
    }
}

// cix3_tests' equal-length byte collision. Equal polynomial values remain
// equal with any common prefix + suffix (docid or digest can vary alone).
const X: &[u8] = &[21, 20, 179, 0, 0, 53, 12, 0, 0, 0, 52];
const Y: &[u8] = &[0, 0, 0, 118, 248, 0, 0, 197, 228, 34, 0];
fn fold(steps: impl IntoIterator<Item = u64>) -> u64 {
    steps.into_iter().fold(0, |h: u64, b| {
        h.wrapping_mul(1_099_511_628_211).wrapping_add(b)
    })
}

#[test]
fn manifest_first_positions() {
    assert_ne!(X, Y);
    assert_eq!(
        fold(X.iter().copied().map(u64::from)),
        fold(Y.iter().copied().map(u64::from))
    );
    let alphabet: [&[u8]; 5] = [X, Y, b"p", b"p.pl", b"p.pl/"];
    for n in 0..=6 {
        for mut word in 0..alphabet.len().pow(n) {
            let rows: Vec<_> = (0..n)
                .map(|i| {
                    let pl = alphabet[word % alphabet.len()].to_vec();
                    word /= alphabet.len();
                    ERow {
                        pl,
                        payload: i.to_string().into_bytes(),
                    }
                })
                .collect();
            let first: Vec<_> = (0..rows.len())
                .filter(|&i| !rows[..i].iter().any(|r| r.pl == rows[i].pl))
                .collect();
            assert_eq!(first_rows(&rows), first);
        }
    }
}

#[test]
fn log_first_position_even_on_collision() {
    let mut arena = ETermArena { nodes: vec![] };
    let t = put(&mut arena, &comp("p", vec![atom("a")]));
    let paths = [
        vec![],
        vec![0],
        vec![0, 0],
        vec![1],
        vec![0, 1],
        vec![1, 0],
        vec![1, 0, 1],
        vec![1],
        vec![usize::MAX],
        vec![1; 1000],
    ];
    assert_eq!(fold([1]), fold([0, 1]));
    let mut killed = false;
    for n in 0..=paths.len() {
        let log: Vec<_> = paths[..n]
            .iter()
            .enumerate()
            .map(|(i, path)| EEntry {
                path: path.clone(),
                event: match i % 3 {
                    0 => EEvent::Clause(i),
                    1 => EEvent::Naf(t),
                    _ => EEvent::Builtin(t),
                },
            })
            .collect();
        let ix = log_index(&log);
        for path in paths.iter().chain([&vec![0, 0, 1], &vec![1, 0, 2]]) {
            let got = event_at(&arena, &log, &ix, path);
            assert_eq!(got, log.iter().position(|entry| &entry.path == path));
            killed |= got != log.iter().rposition(|entry| &entry.path == path);
        }
    }
    assert!(killed, "last-path plant");
}

#[test]
fn custody_counts_exact_triples() {
    let h = |doc: &[u8], ord: usize, digest: &[u8]| {
        fold(
            [doc, b"\0", ord.to_string().as_bytes(), b"\0", digest]
                .concat()
                .into_iter()
                .map(u64::from),
        )
    };
    assert_eq!(h(X, 1, X), h(Y, 1, X));
    assert_eq!(h(X, 1, X), h(X, 1, Y));
    let keys = [
        (X, 1, X),
        (Y, 1, X),
        (X, 1, Y),
        (X, 10, X),
        (Y, 0, Y),
        (X, usize::MAX, X),
        (X, 1, b"".as_slice()),
    ];
    let at = |doc: &[u8], s: usize| coord(doc, s.to_string().as_bytes(), s);
    for n in [0, 1, 2, 7, 8, 67] {
        let rows: Vec<_> = keys
            .into_iter()
            .chain(std::iter::repeat_n(keys[0], 60))
            .take(n)
            .collect();
        let coords = rows.iter().map(|&(d, s, _)| at(d, s)).collect();
        for m in [0, n / 2, n, n + 1] {
            let hashes: Vec<_> = rows
                .iter()
                .map(|&(_, _, hash)| hash.to_vec())
                .chain([X.to_vec()])
                .take(m)
                .collect();
            let ix = join_index(&coords, &hashes);
            for (d, s, _) in keys {
                for hash in [X, Y, b"", b"other"] {
                    let expected = rows
                        .iter()
                        .enumerate()
                        .filter(|&(i, &(doc, ord, value))| {
                            doc == d && ord == s && (if i < m { value } else { b"" }) == hash
                        })
                        .count();
                    assert_eq!(
                        join_count_exec(&coords, &hashes, &ix, &at(d, s), &hash.to_vec()),
                        expected,
                        "n={n} m={m} ordinal={s}"
                    );
                }
            }
        }
    }
}

#[test]
fn witness_view_and_index_reuse() {
    use EBodyItem::{Naf, Pos};
    let mut arena = ETermArena { nodes: vec![] };
    let mut lit = |name: &str, arg| put(&mut arena, &comp(name, vec![arg]));
    let chosen = lit("chosen", Term::Var(0));
    let safe = lit("safe", Term::Var(0));
    let good = lit("chosen", atom("good"));
    let bad = lit("chosen", atom("bad"));
    let ok = lit("safe", atom("good"));
    let unsafe_choice = lit("safe", atom("bad"));
    let diverge = lit("loop", atom("x"));
    let target = lit("target", atom("x"));
    let blocked = lit("blocked", atom("x"));
    let allowed = lit("allowed", atom("x"));
    let rest = vec![
        EClause {
            head: target,
            body: vec![Pos { root: chosen }, Pos { root: safe }],
        },
        EClause {
            head: ok,
            body: vec![],
        },
        EClause {
            head: unsafe_choice,
            body: vec![Naf {
                roots: vec![diverge],
            }],
        },
        EClause {
            head: diverge,
            body: vec![Pos { root: diverge }],
        },
        EClause {
            head: allowed,
            body: vec![Naf {
                roots: vec![blocked],
            }],
        },
        EClause {
            head: bad,
            body: vec![],
        },
    ];
    let empty = vec![];
    for (db, cases) in [
        (
            &empty,
            vec![
                (vec![], vec![], true),
                (vec![], vec![target], false),
                (vec![good], vec![good], true),
                (vec![bad, good], vec![bad, good, target], false),
            ],
        ),
        (
            &rest,
            vec![
                (vec![], vec![allowed, ok], true),
                (vec![blocked], vec![allowed], false),
                (vec![good], vec![target], true),
                (vec![diverge], vec![diverge], true),
                // Choosing bad first cuts inside a negation: replay stops incomplete,
                // before trying good. Last witness wins even ahead of the bad fact in rest.
                (vec![bad, good], vec![target], true),
                (vec![good, bad], vec![target], false),
                (vec![], vec![target], false),
                (vec![good, good], vec![allowed, target], true),
            ],
        ),
    ] {
        let ix = build_index(&arena, db);
        for (facts, heads, expected) in cases {
            let front = witness_facts(&arena, &facts);
            assert_eq!(front.len(), facts.len());
            for (clause, &fact) in front.iter().zip(facts.iter().rev()) {
                assert_eq!(clause.head, fact);
                assert!(clause.body.is_empty());
            }
            let view = EDb::new(&front, db);
            assert_eq!(view.len(), facts.len() + db.len());
            assert_eq!(view.ahead_len(), facts.len());
            for (i, clause) in front.iter().chain(db).enumerate() {
                assert!(std::ptr::eq(view.at(i), clause));
            }
            assert_eq!(
                heads_proved(&mut arena, &view, &ix, &heads),
                expected,
                "{facts:?} {heads:?}"
            );
        }
    }
}
