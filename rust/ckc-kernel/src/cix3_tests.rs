// Contract cix3: P3 exact postings + D5 selectivity and skip safety, P4 term keys + solve,
// P6 CPU scaling (ignored; CIX3_CASE, CIX3_SIZE via .agent/archive/bench/cix3-scaling).
use crate::cix_tests::{Term, atom, comp, p, put};
use crate::k2_db::EDb;
use crate::k2_engine::{EBodyItem, EClause, EROut, solve};
use crate::k2_index::{arg_token_exec, build_index, next_candidate, node_key, pred_token_exec};
use crate::k2_term::{ENodeKind, ETermArena, push_atom, push_comp};
use std::collections::{BTreeMap, BTreeSet};
use std::hint::black_box;

type Goal = (Vec<u8>, Vec<Term>);
type Postings = BTreeMap<u64, Vec<usize>>;

// Reference D1 + D4: evaluate byte polynomials from the low-order end. The exec
// token functions and arena nodes are subjects of checks, never oracle inputs.
const BASE: u64 = 1_099_511_628_211;

fn fold(bytes: &[u8], seed: u64) -> u64 {
    let (mut sum, mut power) = (0u64, 1u64);
    for &b in bytes.iter().rev() {
        sum = sum.wrapping_add(power.wrapping_mul(b as u64));
        power = power.wrapping_mul(BASE);
    }
    sum.wrapping_add(seed.wrapping_mul(power))
}

fn ground(term: &Term) -> bool {
    match term {
        Term::Var(_) => false,
        Term::Comp(_, args) => args.iter().all(ground),
        _ => true,
    }
}

fn leaf(bytes: &mut Vec<u8>, term: &Term) {
    match term {
        Term::Atom(name) => bytes.extend(name),
        Term::Int(n) => bytes.extend(n.to_string().bytes()),
        Term::Nil | Term::Var(_) => (),
        Term::Comp(name, args) => {
            bytes.extend(name);
            if matches!(&args[0], Term::Atom(_) | Term::Int(_)) {
                leaf(bytes, &args[0]);
            }
        }
    }
}

fn key(term: &Term) -> Option<u64> {
    key_reading(term, 4)
}

fn key_reading(term: &Term, parts: usize) -> Option<u64> {
    match term {
        Term::Var(_) => None,
        Term::Nil => Some(5),
        Term::Int(n) => Some(fold(n.to_string().as_bytes(), 3)),
        Term::Atom(name) => Some(fold(name, 1)),
        Term::Comp(name, args) => {
            let mut bytes = name.clone();
            for arg in args.iter().take(parts) {
                if !ground(arg) {
                    return None;
                }
                bytes.push(0);
                leaf(&mut bytes, arg);
            }
            Some(fold(&bytes, (args.len() as u64).wrapping_add(7)))
        }
    }
}

fn pred(name: &[u8], arity: usize) -> u64 {
    fold(name, (arity as u64).wrapping_add(1))
}

fn arg(pred: u64, position: usize, value: Option<u64>) -> u64 {
    let mix = |h: u64, v: u64| (h as u128 * BASE as u128 + v as u128) as u64;
    let prefix = mix(pred, (position as u64).wrapping_add(1));
    match value {
        None => mix(prefix, 0),
        Some(h) => mix(mix(prefix, 1), h),
    }
}

fn reference(heads: &[Term], parts: usize) -> Postings {
    let mut postings = Postings::new();
    for (i, head) in heads.iter().enumerate() {
        if let Term::Comp(name, args) = head {
            let token = pred(name, args.len());
            let mut tokens = BTreeSet::from([token]);
            for (a, t) in args.iter().enumerate() {
                tokens.insert(arg(token, a, key_reading(t, parts)));
            }
            for t in tokens {
                postings.entry(t).or_default().push(i);
            }
        }
    }
    postings
}

// D1–D3, independent of tokens and front. A result is allowed to clash;
// skipping one of these positions is not.
fn candidate(head: &Term, (name, args): &Goal) -> bool {
    matches!(head, Term::Comp(n, ts) if n == name && ts.len() == args.len()
    && ts.iter().zip(args).all(|(t, q)| match (key(t), key(q)) {
        (Some(x), Some(y)) => x == y,
        _ => true,
    }))
}

// D5. Count lists on the whole suffix before filtering or resuming. Then scan
// the original database in order: union by membership, no merge or bisection.
fn selected(
    heads: &[Term],
    front: usize,
    (name, args): &Goal,
    postings: &Postings,
    parts: usize,
    last_tie: bool,
) -> Vec<usize> {
    let list = |token| postings.get(&token).map_or(&[][..], Vec::as_slice);
    let token = pred(name, args.len());
    let mut choices = vec![(list(token), &[][..])];
    for (a, t) in args.iter().enumerate() {
        if let Some(h) = key_reading(t, parts) {
            choices.push((list(arg(token, a, None)), list(arg(token, a, Some(h)))));
        }
    }
    if last_tie {
        choices.reverse();
    }
    let (left, right) = choices
        .into_iter()
        .min_by_key(|(l, r)| l.len() + r.len())
        .unwrap();
    heads
        .iter()
        .enumerate()
        .filter_map(|(i, head)| {
            let matches = matches!(head, Term::Comp(n, ts) if n == name && ts.len() == args.len());
            (matches && (i < front || left.contains(&(i - front)) || right.contains(&(i - front))))
                .then_some(i)
        })
        .collect()
}

fn check_keys(arena: &ETermArena, root: usize, term: &Term) {
    assert_eq!(node_key(arena, root), key(term), "D1 {term:?}");
    if let Term::Comp(_, args) = term {
        let ENodeKind::Comp { child_roots, .. } = &arena.nodes[root].kind else {
            panic!("expected compound");
        };
        assert_eq!(args.len(), child_roots.len());
        for (&r, child) in child_roots.iter().zip(args) {
            check_keys(arena, r, child);
        }
    }
}

fn checked_put(arena: &mut ETermArena, term: &Term) -> usize {
    let root = put(arena, term);
    check_keys(arena, root, term);
    root
}

fn check_db(heads: &[Term], goals: &[Goal]) -> usize {
    check_clauses(heads, goals, false)
}

fn check_clauses(heads: &[Term], goals: &[Goal], rules: bool) -> usize {
    let mut arena = ETermArena { nodes: vec![] };
    let mut db: Vec<_> = heads
        .iter()
        .enumerate()
        .map(|(j, h)| {
            let head = checked_put(&mut arena, h);
            let body = if rules && j % 3 == 0 {
                let root = checked_put(&mut arena, &p(atom("body-only")));
                vec![
                    EBodyItem::Pos { root },
                    EBodyItem::Naf { roots: vec![root] },
                ]
            } else {
                vec![]
            };
            EClause { head, body }
        })
        .collect();
    let candidates: Vec<Vec<_>> = goals
        .iter()
        .map(|q| {
            heads
                .iter()
                .enumerate()
                .filter_map(|(i, h)| candidate(h, q).then_some(i))
                .collect()
        })
        .collect();
    let mut count = 0;
    for front in 0..=heads.len() {
        let suffix = db.split_off(front);
        let ix = build_index(&arena, &suffix);
        let whole = EDb::new(&db, &suffix);
        let postings = reference(&heads[front..], 4);
        for (token, expected) in &postings {
            assert_eq!(
                ix.lists.get(token),
                Some(expected),
                "D4 token={token} front={front} heads={heads:?}"
            );
        }
        for (token, positions) in ix.lists.iter() {
            assert!(
                positions.is_empty() || postings.contains_key(token),
                "D4 extra token={token} positions={positions:?} front={front} heads={heads:?}"
            );
        }
        for (q, eligible) in goals.iter().zip(&candidates) {
            // The index must survive arena growth between construction and lookup.
            let roots = q.1.iter().map(|t| checked_put(&mut arena, t)).collect();
            let positions = selected(heads, front, q, &postings, 4, false);
            for from in (0..=heads.len() + 1).chain([usize::MAX]) {
                let got = next_candidate(&arena, &whole, &ix, &q.0, &roots, from);
                if let Some(m) = got {
                    assert!(
                        from <= m && m < heads.len(),
                        "D5 range: {from} -> {m} front={front}"
                    );
                    assert!(
                        matches!(&heads[m], Term::Comp(n, ts) if n == &q.0 && ts.len() == q.1.len()),
                        "D5 predicate: {q:?} -> {:?}",
                        heads[m]
                    );
                }
                let stop = got.unwrap_or(heads.len());
                assert!(
                    !eligible.iter().any(|&m| from <= m && m < stop),
                    "D3 skip: front={front} from={from} goal={q:?} got={got:?} candidates={eligible:?} heads={heads:?}"
                );
                let expected = positions.iter().copied().find(|&m| m >= from);
                assert_eq!(
                    got, expected,
                    "D5 front={front} from={from} goal={q:?} heads={heads:?}"
                );
                count += 1;
            }
        }
        db.extend(suffix);
    }
    count
}

fn goals(name: &str, firsts: &[Term]) -> Vec<Goal> {
    firsts
        .iter()
        .map(|t| (name.as_bytes().to_vec(), vec![t.clone()]))
        .collect()
}

fn domain() -> Vec<Term> {
    vec![
        Term::Var(0),
        Term::Var(52),
        Term::Int(i64::MIN),
        Term::Int(-1),
        Term::Int(0),
        Term::Int(i64::MAX),
        Term::Nil,
        atom("alpha"),
        atom("beta"),
        atom(""),
        atom("a\0b"),
        atom("λ"),
        comp("f", vec![atom("alpha")]),
        comp("f", vec![atom("beta")]),
        comp("f", vec![Term::Var(1)]),
        comp("f", vec![atom("alpha"), atom("beta")]),
        comp("g", vec![atom("alpha")]),
        comp("", vec![Term::Nil]),
        comp("[|]", vec![atom("alpha"), Term::Nil]),
        comp("{}", vec![atom("alpha")]),
    ]
}

#[test]
fn b01_every_resume_position() {
    let firsts = domain();
    let heads: Vec<Term> = firsts.iter().cloned().map(p).collect();

    check_db(&heads, &goals("p", &firsts));
}

#[test]
fn b02_every_prefix_boundary_generated() {
    let alphabet = [
        p(atom("alpha")),
        p(atom("beta")),
        p(Term::Var(0)),
        p(Term::Int(7)),
        p(Term::Nil),
        p(comp("f", vec![atom("alpha")])),
        p(comp("f", vec![atom("alpha"), atom("beta")])),
        comp("q", vec![atom("alpha")]),
        atom("p"),
    ];
    let mut queries = goals("p", &domain());
    queries.push((b"p".to_vec(), vec![]));
    queries.push((b"q".to_vec(), vec![atom("alpha")]));
    queries.push((b"missing".to_vec(), vec![Term::Var(0)]));

    for len in 0..=3 {
        for mut code in 0..alphabet.len().pow(len as u32) {
            let heads: Vec<Term> = (0..len)
                .map(|_| {
                    let t = alphabet[code % alphabet.len()].clone();
                    code /= alphabet.len();
                    t
                })
                .collect();
            check_db(&heads, &queries);
        }
    }
}

#[test]
fn b03_empty_database_prefix_suffix() {
    let queries = goals("p", &[atom("alpha"), Term::Var(0), Term::Nil]);

    check_db(&[], &queries);
    check_db(&[p(atom("alpha"))], &queries);
    check_db(&[p(atom("alpha")), p(Term::Var(0))], &queries);
}

#[test]
fn b04_missing_predicate_and_key() {
    let mut queries = goals("p", &[atom("absent"), comp("missing", vec![Term::Nil])]);
    queries.extend(goals("missing", &domain()));

    for wild in [vec![], vec![p(Term::Var(0))], vec![p(Term::Nil)]] {
        let mut heads = vec![p(atom("alpha")), comp("q", vec![atom("absent")])];
        heads.extend(wild);
        check_db(&heads, &queries);
    }
}

#[test]
fn b05_name_and_arity_are_both_keys() {
    for name in ["p", "", "a\0b", "λ"] {
        let heads = vec![
            comp(name, vec![atom("alpha")]),
            comp(name, vec![atom("alpha"), Term::Nil]),
            comp("other", vec![atom("alpha")]),
            comp(name, vec![Term::Var(0)]),
            comp(name, vec![Term::Nil, Term::Var(0)]),
        ];
        let queries: Vec<_> = (0..=3)
            .map(|n| (name.as_bytes().to_vec(), vec![atom("alpha"); n]))
            .collect();
        check_db(&heads, &queries);
    }
}

#[test]
fn b06_noncompound_heads_never_match() {
    let heads = vec![
        atom("p"),
        Term::Var(0),
        Term::Int(7),
        Term::Nil,
        p(atom("alpha")),
        atom("alpha"),
        p(Term::Var(1)),
    ];
    let mut queries = goals("p", &domain());
    queries.push((b"p".to_vec(), vec![]));

    check_db(&heads, &queries);
}

#[test]
fn b07_variables_integers_and_nil() {
    let heads = vec![
        p(Term::Var(0)),
        p(Term::Int(i64::MIN)),
        p(Term::Nil),
        p(Term::Var(52)),
        p(Term::Int(i64::MAX)),
    ];

    check_db(&heads, &goals("p", &domain()));
}

#[test]
fn b08_keyed_and_wild_lists_merge_in_original_order() {
    let heads = vec![
        p(atom("alpha")),
        p(Term::Var(0)),
        p(atom("beta")),
        p(comp("f", vec![atom("x")])),
        p(Term::Nil),
        comp("q", vec![atom("alpha")]),
        p(atom("alpha")),
        p(Term::Int(7)),
        p(comp("f", vec![atom("y")])),
        p(comp("f", vec![atom("x"), atom("y")])),
        p(Term::Var(1)),
    ];

    check_db(&heads, &goals("p", &domain()));
}

#[test]
fn b09_duplicate_heads_keep_distinct_positions() {
    for first in domain() {
        let head = p(first.clone());
        let heads = vec![head.clone(), head.clone(), p(Term::Var(0)), head];
        check_db(&heads, &goals("p", &[first, Term::Var(1)]));
    }
}

fn goal(name: impl AsRef<[u8]>, first: Term) -> Goal {
    (name.as_ref().to_vec(), vec![first])
}

#[test]
fn cix3_t4_many_predicates_every_front_and_resume() {
    let mut count = 0;
    for width in [1, 8, 32, 64] {
        let mut heads = vec![];
        let mut goals = vec![];
        for i in 0..width {
            let name = format!("p{i:03}");
            heads.push(comp(&name, vec![atom("a")]));
            goals.push(goal(&name, atom("a")));
            goals.push(goal(&name, atom("missing")));
        }
        for i in (0..width).rev() {
            let name = format!("p{i:03}");
            heads.push(comp(&name, vec![Term::Var(i)]));
        }
        heads.insert(width / 2, comp("p000", vec![atom("a"), Term::Nil]));
        heads.push(comp("p000", vec![atom("a"), atom("b")]));
        goals.extend([
            (b"p000".to_vec(), vec![]),
            (b"p000".to_vec(), vec![atom("a"), Term::Nil]),
            (b"p000".to_vec(), vec![atom("a"); 3]),
            goal("absent", Term::Var(0)),
        ]);
        count += check_db(&heads, &goals);
    }
    println!("cix3-checks predicates {count}");
}

#[test]
fn cix3_t5_many_classes_every_front_and_resume() {
    let mut count = 0;
    for width in [1, 8, 32] {
        let mut heads = vec![];
        let mut goals = vec![];
        for i in 0..width {
            let name = format!("c{i:03}");
            for first in [
                atom(&name),
                comp(&name, vec![atom("x")]),
                comp(&name, vec![atom("x"), atom("y")]),
            ] {
                heads.push(comp("p", vec![first.clone()]));
                goals.push(goal("p", first));
            }
            if i % 8 == 0 {
                heads.push(comp("p", vec![Term::Var(i)]));
                heads.push(comp("p", vec![Term::Int(i as i64)]));
                heads.push(comp("p", vec![Term::Nil]));
            }
        }
        heads.extend([
            comp("p", vec![atom("c000")]),
            comp("p", vec![comp("c000", vec![atom("different-child")])]),
            comp("q", vec![atom("c000")]),
        ]);
        goals.extend([
            goal("p", Term::Var(100)),
            goal("p", Term::Int(i64::MIN)),
            goal("p", Term::Nil),
            goal("p", atom("missing")),
            goal("p", comp("c000", vec![Term::Nil; 3])),
            goal("p", comp("missing", vec![Term::Nil])),
        ]);
        count += check_db(&heads, &goals);
    }
    println!("cix3-checks classes {count}");
}

fn collision_sets() -> Vec<Vec<Vec<u8>>> {
    vec![
        vec![b"Aa".to_vec(), b"BB".to_vec(), vec![64, 128]],
        ["AaAa", "AaBB", "BBAa", "BBBB"]
            .map(|s| s.as_bytes().to_vec())
            .to_vec(),
    ]
}

#[test]
fn cix3_t7_collision_updates_and_absent_lookups() {
    let mut count = 0;
    for names in collision_sets() {
        let present = &names[..names.len() - 1];
        for shift in 0..present.len() {
            let a = &present[shift];
            let b = &present[(shift + 1) % present.len()];
            for wild in [false, true] {
                let order: Vec<_> = [a, b, a].into_iter().chain(present.iter()).collect();
                let heads: Vec<_> = order
                    .iter()
                    .map(|name| comp(name, vec![atom("x")]))
                    .collect();
                let goals: Vec<_> = names.iter().map(|name| goal(name, atom("x"))).collect();
                count += check_db(&heads, &goals);
                for compounds in [false, true] {
                    let first = |name: &Vec<u8>| {
                        if compounds {
                            comp(name, vec![atom("child")])
                        } else {
                            atom(name)
                        }
                    };
                    let mut heads: Vec<_> = order
                        .iter()
                        .map(|name| comp("p", vec![first(name)]))
                        .collect();
                    if wild {
                        heads.insert(1, comp("p", vec![Term::Var(0)]));
                        heads.push(comp("p", vec![Term::Nil]));
                    }
                    let goals: Vec<_> = names.iter().map(|name| goal("p", first(name))).collect();
                    count += check_db(&heads, &goals);
                }
            }
        }
    }
    let heads = vec![
        comp([127], vec![atom("x")]),
        comp([65], vec![atom("x"), Term::Nil, Term::Nil]),
        comp([127], vec![atom("x")]),
        comp("p", vec![atom([127])]),
        comp("p", vec![comp([65], vec![Term::Nil])]),
        comp("p", vec![atom([127])]),
    ];
    let goals = vec![
        goal([127], atom("x")),
        (vec![65], vec![atom("x"), Term::Nil, Term::Nil]),
        goal("p", atom([127])),
        goal("p", comp([65], vec![Term::Nil])),
        goal("p", comp([65], vec![Term::Nil; 2])),
    ];
    count += check_db(&heads, &goals);
    println!("cix3-checks collisions {count}");
}

fn stat_ticks(stat: &str) -> u64 {
    let (_, fields) = stat
        .rsplit_once(") ")
        .expect("proc stat command terminator");
    let mut fields = fields.split_whitespace().skip(11);
    let user: u64 = fields.next().unwrap().parse().unwrap();
    let system: u64 = fields.next().unwrap().parse().unwrap();
    user.checked_add(system).unwrap()
}

#[test]
fn cix3_t8_empty_classless_and_byte_boundaries() {
    let mut count = 0;
    let names = [
        vec![],
        vec![0],
        b"a\0b".to_vec(),
        "λ".as_bytes().to_vec(),
        vec![255],
    ];
    for name in names {
        let terms = [
            Term::Var(0),
            Term::Var(usize::MAX),
            Term::Int(i64::MIN),
            Term::Int(i64::MAX),
            Term::Nil,
            atom(&name),
            comp(&name, vec![Term::Nil]),
        ];
        let mut heads = terms.to_vec();
        heads.extend(terms.iter().cloned().map(|t| comp(&name, vec![t])));
        let mut goals: Vec<_> = terms.iter().cloned().map(|t| goal(&name, t)).collect();
        goals.push((name.clone(), vec![]));
        goals.push((name, vec![Term::Nil; 2]));
        count += check_db(&[], &goals);
        count += check_db(&heads, &goals);
    }
    assert_eq!(
        stat_ticks("9 (a ) spaced) R 1 2 3 4 5 6 7 8 9 10 23 17 100 200"),
        40
    );
    assert_eq!(stat_ticks("9 (x) R 1 2 3 4 5 6 7 8 9 10 0 0 100 200"), 0);
    println!("cix3-checks boundaries {count}");
}

fn identity(part: Option<usize>, deps: Term) -> Term {
    let mut args = vec![
        atom("entity"),
        atom("doc"),
        Term::Int(10),
        Term::Int(2),
        deps,
    ];
    if let Some(i) = part {
        args[i] = match i {
            0 => atom("event"),
            1 => atom("other"),
            2 => Term::Int(11),
            3 => Term::Int(3),
            _ => unreachable!(),
        };
    }
    comp("$guideline_id", args)
}

fn list(t: Term) -> Term {
    comp("[|]", vec![t, Term::Nil])
}

fn nested(t: Term) -> Term {
    comp("outer", vec![comp("inner", vec![t, Term::Int(-12)])])
}

fn first_four(t: Term) -> Term {
    comp("f", vec![atom("a"), atom("b"), atom("c"), atom("d"), t])
}

// A collision for any seed. Search: express multiples of 2^64 in balanced
// base 435 (BASE = 2^40 + 435); group by polynomial at BASE mod 2^64.
// Multipliers 344068333 + 67271301 give this byte-sized coefficient difference.
fn colliding_names() -> [Vec<u8>; 2] {
    [
        vec![21, 20, 179, 0, 0, 53, 12, 0, 0, 0, 52],
        vec![0, 0, 0, 118, 248, 0, 0, 197, 228, 34, 0],
    ]
}

fn terms() -> Vec<Term> {
    let mut ts = domain();
    ts.extend([
        atom("[]"),
        atom("-1"),
        atom([0, 255]),
        list(Term::Var(0)),
        list(list(Term::Nil)),
        comp("[|]", vec![Term::Int(-3), Term::Var(0)]),
        nested(atom("a")),
        nested(Term::Int(-1)),
        nested(Term::Nil),
        nested(list(atom("a"))),
        nested(list(Term::Var(0))),
        first_four(Term::Var(0)),
        first_four(atom("e")),
        // A nested variable outside the inner key's four parts still blocks the outer key.
        nested(first_four(Term::Var(0))),
    ]);
    ts.extend(colliding_names().map(atom));
    for i in 0..6 {
        let mut args = vec![atom("a"); 6];
        args[i] = list(Term::Var(0));
        ts.push(comp("six", args));
    }
    for part in [None, Some(0), Some(1), Some(2), Some(3)] {
        ts.push(identity(part, Term::Nil));
        ts.push(identity(part, list(Term::Var(0))));
    }
    ts
}

#[test]
fn every_kind_at_every_position() {
    let mut seed = 0xc1_03u32;
    let ts = terms();
    let mut count = 0;
    for k in 1..=6 {
        // Independently permuted columns, so coverage is guaranteed, not probable.
        let mut rows = vec![Vec::new(); ts.len()];
        for _ in 0..k {
            let mut column = ts.clone();
            for i in (1..ts.len()).rev() {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                column.swap(i, seed as usize % (i + 1));
            }
            for (row, t) in rows.iter_mut().zip(column) {
                row.push(t);
            }
        }
        let heads: Vec<_> = rows.iter().map(|args| comp("p", args.clone())).collect();
        let mut queries: Vec<_> = rows.into_iter().map(|args| (b"p".to_vec(), args)).collect();
        queries.push((b"p".to_vec(), vec![Term::Var(0); k]));
        queries.push(goal("p", atom("body-only")));
        for a in 0..k {
            let mut args = vec![Term::Var(0); k];
            args[a] = atom("absent");
            queries.push((b"p".to_vec(), args));
        }
        count += check_clauses(&heads, &queries, true);
    }
    println!("cix3-checks position matrix {count}");
}

#[test]
fn shortest_pair_at_each_argument() {
    for k in 1..=6 {
        let goal = (b"p".to_vec(), vec![atom("a"); k]);
        for a in 0..k {
            let row = |t| {
                let mut args = goal.1.clone();
                args[a] = t;
                comp("p", args)
            };
            // Choosing any other argument also returns position 0. At a, merge
            // both lists; a clash elsewhere in the goal must not shrink them.
            let mut heads = vec![
                row(atom("b")),
                row(Term::Var(0)),
                row(atom("a")),
                row(atom("b")),
                row(Term::Var(0)),
            ];
            if k > 1 {
                let mut args = goal.1.clone();
                args[(a + 1) % k] = atom("b");
                heads.push(comp("p", args));
            }
            let positions = selected(&heads, 0, &goal, &reference(&heads, 4), 4, false);
            assert_eq!(
                positions,
                if k == 1 {
                    vec![1, 2, 4]
                } else {
                    vec![1, 2, 4, 5]
                }
            );
            check_db(&heads, std::slice::from_ref(&goal));
        }
    }
}

#[test]
fn token_collisions_preserve_filtering_and_single_postings() {
    let [a, b] = colliding_names();
    assert_ne!(a, b);
    assert_eq!(pred(&a, 1), pred(&b, 1));
    let heads = [
        comp(&b, vec![Term::Var(0)]),
        comp(&a, vec![atom("x")]),
        comp(&b, vec![atom("x")]),
        comp(&a, vec![atom("y")]),
        comp(&a, vec![Term::Var(0)]),
        comp(&b, vec![atom("x")]),
        comp(&b, vec![Term::Var(0)]),
        comp(&b, vec![atom("x")]),
    ];
    for name in [&a, &b] {
        check_db(
            &heads,
            &[
                goal(name, Term::Var(0)),
                goal(name, atom("x")),
                goal(name, atom("z")),
            ],
        );
    }
    // The second argument contributes BASE^2 more via its position; the
    // first atom contributes exactly that difference to its key.
    let x = atom([0, 1]);
    let y = atom("");
    let token = pred(b"p", 2);
    assert_eq!(arg(token, 0, key(&x)), arg(token, 1, key(&y)));
    let pair = |l, r| comp("p", vec![l, r]);
    let repeated = pair(x.clone(), y.clone());
    check_db(
        &[
            repeated.clone(),
            pair(atom("other"), y.clone()),
            repeated,
            pair(x.clone(), atom("other")),
        ],
        &[(b"p".to_vec(), vec![x, y])],
    );

    // A foreign predicate contributes to the keyed list. Predicate and pair
    // tie before the foreign clause is discarded. Choosing the pair loses p(a).
    let foreign = [b'p', 1, 1, 5];
    assert_eq!(pred(&foreign, 1), arg(pred(b"p", 1), 0, key(&Term::Nil)));
    let heads = [p(atom("a")), comp(foreign, vec![atom("x")]), p(Term::Nil)];
    let q = goal("p", Term::Nil);
    assert_eq!(
        selected(&heads, 0, &q, &reference(&heads, 4), 4, false),
        [0, 2]
    );
    check_db(&heads, &[q, goal(foreign, Term::Var(0))]);
}

#[test]
fn cix3_t6_token_boundaries_and_equal_terms_apart() {
    let mut left = ETermArena { nodes: vec![] };
    let mut right = ETermArena { nodes: vec![] };
    checked_put(&mut right, &atom("padding"));
    let mut names: Vec<_> = (0..=u8::MAX).map(|byte| vec![byte]).collect();
    for len in 0..=128 {
        names.push((0..len).map(|i| ((i * 73 + len) % 256) as u8).collect());
        names.push(vec![u8::MAX; len]);
    }
    let mut inputs = terms();
    for name in names.into_iter().chain(colliding_names()) {
        for arity in [0, 1, 2, 31, usize::MAX - 1, usize::MAX] {
            let token = pred(&name, arity);
            assert_eq!(pred_token_exec(&name, arity), token, "D4 {name:?}/{arity}");
            for position in [0, 1, 5, usize::MAX - 1] {
                for value in [None, Some(0), Some(1), Some(u64::MAX)] {
                    assert_eq!(
                        arg_token_exec(token, position, value),
                        arg(token, position, value)
                    );
                }
            }
        }
        inputs.extend([atom(&name), comp(&name, vec![Term::Nil])]);
    }
    for t in inputs {
        let l = checked_put(&mut left, &t);
        let r = checked_put(&mut right, &t);
        assert_ne!(l, r);
        assert_eq!(node_key(&left, l), node_key(&right, r), "D1 {t:?}");
    }
}

// Count raw rows only on a complete search: a cut is not evidence of clash.
fn solutions(heads: &[Term], query: &Term) -> usize {
    let mut arena = ETermArena { nodes: vec![] };
    let db = heads
        .iter()
        .map(|t| EClause {
            head: checked_put(&mut arena, &p(t.clone())),
            body: vec![],
        })
        .collect();
    let root = checked_put(&mut arena, &p(query.clone()));
    match solve(&mut arena, &db, root, 2, vec![], true, 16) {
        EROut::End {
            complete: true,
            rows,
        } => rows.len(),
        _ => panic!("expected complete solve: {heads:?}, {query:?}"),
    }
}

#[test]
fn different_keys_never_unify() {
    let ts = terms();
    let mut count = 0;
    for h in &ts {
        assert_eq!(solutions(std::slice::from_ref(h), h), 1);
        for q in &ts {
            if matches!((key(h),key(q)), (Some(a), Some(b)) if a != b) {
                assert_eq!(
                    solutions(std::slice::from_ref(h), q),
                    0,
                    "D2 {h:?} vs {q:?}"
                );
                // Hide the pair in a fifth argument to force a shared-key candidate,
                // rather than trusting only an answer obtained by skipping it.
                assert_eq!(
                    solutions(&[first_four(h.clone())], &first_four(q.clone())),
                    0,
                    "D2 fifth position: {h:?} vs {q:?}"
                );
                count += 1;
            }
        }
    }
    assert!(count > 1000);
    println!("cix3-different-key pairs {count}");
}

#[test]
fn shared_key_returns_both_clauses() {
    let fg = |t| comp("f", vec![comp("g", vec![atom("a"), t])]);
    let [a, b] = colliding_names();
    for (h, q, unify) in [
        (fg(atom("b")), fg(atom("c")), false),
        (first_four(Term::Var(0)), first_four(atom("e")), true),
        (atom(a), atom(b), false),
        (
            identity(None, list(Term::Var(0))),
            identity(None, list(atom("x"))),
            true,
        ),
    ] {
        assert_ne!(h, q);
        assert!(key(&h).is_some());
        assert_eq!(key(&h), key(&q));
        let heads = [p(h.clone()), p(q.clone()), p(atom("unrelated"))];
        let queries = goals("p", &[h.clone(), q.clone()]);
        for query in &queries {
            assert_eq!(
                selected(&heads, 0, query, &reference(&heads, 4), 4, false),
                [0, 1]
            );
        }
        check_db(&heads, &queries);
        for t in [&h, &q] {
            assert_eq!(
                solutions(&[h.clone(), q.clone()], t),
                1 + usize::from(unify)
            );
        }
    }
}

#[test]
fn self_plants_disagree_with_lookup() {
    // Attack the oracle, never the implementation. A dropped posting, a later
    // tied pair and an identity without its slot must each change a lookup.
    let pair = |l, r| comp("p", vec![atom(l), atom(r)]);
    let two = (b"p".to_vec(), vec![atom("a"), atom("a")]);
    let id = identity(None, Term::Nil);
    for (plant, heads, query) in [
        (
            "drop",
            vec![p(atom("a")), p(atom("b"))],
            goal("p", atom("a")),
        ),
        ("tie", vec![pair("a", "b"), pair("b", "a")], two),
        (
            "slot",
            vec![p(identity(Some(3), Term::Nil)), p(id.clone())],
            goal("p", id),
        ),
    ] {
        check_db(&heads, std::slice::from_ref(&query));
        let mut arena = ETermArena { nodes: vec![] };
        let db = heads
            .iter()
            .map(|h| EClause {
                head: checked_put(&mut arena, h),
                body: vec![],
            })
            .collect();
        let ix = build_index(&arena, &db);
        let args = query.1.iter().map(|t| checked_put(&mut arena, t)).collect();
        let got = next_candidate(&arena, &EDb::new(&vec![], &db), &ix, &query.0, &args, 0);
        let parts = if plant == "slot" { 3 } else { 4 };
        let mut lists = reference(&heads, parts);
        if plant == "drop" {
            let token = arg(pred(b"p", 1), 0, key(&atom("a")));
            assert_eq!(lists.get_mut(&token).unwrap().pop(), Some(0));
        }
        let mutant = selected(&heads, 0, &query, &lists, parts, plant == "tie")
            .first()
            .copied();
        assert_ne!(mutant, got, "survived plant: {plant}");
    }
}

const CLOCK_TICKS: u64 = 100;
const LOOKUPS: usize = 10_000;

fn cpu_ticks() -> u64 {
    stat_ticks(&std::fs::read_to_string("/proc/self/stat").unwrap())
}

struct ProbeGoal {
    name: Vec<u8>,
    args: Vec<usize>,
    expected: usize,
}

fn probe_size(case: &str, sizes: &[usize]) -> Option<usize> {
    if std::env::var("CIX3_CASE").is_ok_and(|selected| selected != case) {
        return None;
    }
    let size = std::env::var("CIX3_SIZE")
        .map(|size| size.parse().expect("CIX3_SIZE integer"))
        .unwrap_or(sizes[0]);
    assert!(sizes.contains(&size), "CIX3_SIZE outside declared sizes");
    Some(size)
}

fn probe_start(case: &str, size: usize) {
    let load = std::fs::read_to_string("/proc/loadavg").unwrap();
    let load = load.split_whitespace().next().unwrap();
    // A host without the `heavy` slot wrapper: the probe is the only holder.
    let status = match std::process::Command::new("heavy").arg("--status").output() {
        Ok(out) => {
            assert!(out.status.success(), "heavy status failed");
            String::from_utf8(out.stdout).unwrap()
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => "slot 1: probe (no heavy)\n".into(),
        Err(e) => panic!("heavy status: {e}"),
    };
    let holders = status
        .lines()
        .filter(|line| line.starts_with("slot "))
        .count();
    println!("\ncix3-clock-ticks {CLOCK_TICKS}");
    println!("cix3-start {case} {size} load {load} holders {holders}");
    for holder in status.lines() {
        println!("cix3-holder {holder}");
    }
}

fn probe(case: &str, sizes: &[usize]) {
    let Some(size) = probe_size(case, sizes) else {
        return;
    };
    let (predicates, classes) = match case {
        "classes" => (1, size),
        "predicates" => (size, 10),
        _ => panic!("undeclared probe case"),
    };
    let mut arena = ETermArena { nodes: vec![] };
    let mut db = vec![];
    let mut goals = vec![];
    let mut predicate_hashes = BTreeSet::new();
    for p in 0..predicates {
        let name = format!("p{p:04}").into_bytes();
        assert!(predicate_hashes.insert(pred(&name, 1)));
        let mut class_hashes = BTreeSet::new();
        for c in 0..classes {
            let first = format!("a{c:06}").into_bytes();
            assert!(class_hashes.insert(fold(&first, 1)));
            let args = vec![push_atom(&mut arena, first)];
            let head = push_comp(&mut arena, name.clone(), args.clone());
            goals.push(ProbeGoal {
                name: name.clone(),
                args,
                expected: db.len(),
            });
            db.push(EClause { head, body: vec![] });
        }
    }
    let batch: Vec<_> = (0..LOOKUPS)
        .map(|i| &goals[i * goals.len() / LOOKUPS])
        .collect();
    let mut answers = vec![None; LOOKUPS];
    probe_start(case, size);
    let start = cpu_ticks();
    let ix = black_box(build_index(black_box(&arena), black_box(&db)));
    let build = cpu_ticks().checked_sub(start).unwrap();
    let none = vec![];
    let whole = EDb::new(&none, &db);
    let start = cpu_ticks();
    for (answer, goal) in answers.iter_mut().zip(&batch) {
        *answer = black_box(next_candidate(
            black_box(&arena),
            black_box(&whole),
            black_box(&ix),
            black_box(&goal.name),
            black_box(&goal.args),
            0,
        ));
    }
    let lookup = cpu_ticks().checked_sub(start).unwrap();
    for (answer, goal) in answers.iter().zip(batch) {
        assert_eq!(*answer, Some(goal.expected));
    }
    println!(
        "cix3-probe {case} {size} build {:.2} lookup {:.2}",
        build as f64 / CLOCK_TICKS as f64,
        lookup as f64 / CLOCK_TICKS as f64
    );
}

#[test]
#[ignore = "CPU probe: run .agent/archive/bench/cix3-scaling"]
fn cix3_t1_probe_classes() {
    probe("classes", &[1_000, 10_000, 100_000]);
}

#[test]
#[ignore = "CPU probe: run .agent/archive/bench/cix3-scaling"]
fn cix3_t2_probe_predicates() {
    probe("predicates", &[100, 1_000]);
}

// P6: same batch at N and 2N to resolve the 100 Hz clock. Arena + db
// construction, destruction, and result validation stay outside the samples.
const ENUMERATIONS: usize = 16;
const WIDE_BUILDS: usize = 64;

fn enumerate(case: &str, query: Term) {
    let Some(size) = probe_size(case, &[100_000, 200_000]) else {
        return;
    };
    let mut arena = ETermArena { nodes: vec![] };
    let heads = [p(Term::Var(0)), p(atom("a")), p(atom("b"))];
    let db = (0..size)
        .map(|i| EClause {
            head: put(&mut arena, &heads[i % 3]),
            body: vec![],
        })
        .collect();
    let ix = build_index(&arena, &db);
    let none = vec![];
    let whole = EDb::new(&none, &db);
    let name = b"p".to_vec();
    let args = vec![put(&mut arena, &query)];
    let expected: Vec<_> = (0..size).filter(|i| case == "open" || i % 3 != 2).collect();
    let mut actual = Vec::with_capacity(size);
    probe_start(case, size);
    let mut ticks = 0;
    for _ in 0..ENUMERATIONS {
        actual.clear();
        let mut from = 0;
        let start = cpu_ticks();
        while let Some(m) = black_box(next_candidate(&arena, &whole, &ix, &name, &args, from)) {
            assert!(from <= m && m < size);
            actual.push(m);
            from = m + 1;
        }
        ticks += cpu_ticks().checked_sub(start).unwrap();
        assert_eq!(actual, expected);
    }
    println!(
        "cix3-probe {case} {size} enumeration {:.2} passes {ENUMERATIONS}",
        ticks as f64 / CLOCK_TICKS as f64
    );
}

#[test]
#[ignore = "CPU probe: run .agent/archive/bench/cix3-scaling"]
fn cix3_probe_open() {
    enumerate("open", Term::Var(0));
}

#[test]
#[ignore = "CPU probe: run .agent/archive/bench/cix3-scaling"]
fn cix3_probe_keyed() {
    enumerate("keyed", atom("a"));
}

#[test]
#[ignore = "CPU probe: run .agent/archive/bench/cix3-scaling"]
fn cix3_probe_wide() {
    let Some(size) = probe_size("wide", &[20_000, 40_000]) else {
        return;
    };
    let mut arena = ETermArena { nodes: vec![] };
    let args = (0..size)
        .map(|_| push_atom(&mut arena, b"a".to_vec()))
        .collect();
    let head = push_comp(&mut arena, b"p".to_vec(), args);
    let db = vec![EClause { head, body: vec![] }];
    let last = arg(pred(b"p", size), size - 1, key(&atom("a")));
    probe_start("wide", size);
    let mut ticks = 0;
    for _ in 0..WIDE_BUILDS {
        let start = cpu_ticks();
        let ix = black_box(build_index(black_box(&arena), black_box(&db)));
        ticks += cpu_ticks().checked_sub(start).unwrap();
        assert_eq!(ix.lists.get(&last).map(Vec::as_slice), Some(&[0][..]));
    }
    println!(
        "cix3-probe wide {size} build {:.2} passes {WIDE_BUILDS}",
        ticks as f64 / CLOCK_TICKS as f64
    );
}
