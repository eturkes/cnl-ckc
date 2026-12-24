// Contract kcm P5: safety, variable flags and grouping under injective renaming. No variables.
use crate::cix_tests::{Term, atom, comp, put};
use crate::k2_engine::{EBodyItem, EClause};
use crate::k2_term::{ETermArena, push_comp};
use crate::mc_safe::{clause_bound, pos_binds, pos_step, safe_clause_exec, term_flags};
use crate::wf_compile::ECode;
use std::collections::BTreeSet;
use vstd::prelude::*;

verus! {

fn step(a: &ETermArena, root: usize, cur: &Vec<bool>) -> Option<Vec<bool>> {
    let ghost s = Set::new(|i: nat| i < cur@.len() && cur@[i as int]);
    pos_step(a, root, cur, Ghost(s), cur.len())
}

fn add(code: &mut ECode, a: &ETermArena, c: &EClause, i: usize) -> bool {
    code.add(a, c, i, Ghost(arbitrary()), Ghost(arbitrary())).is_ok()
}

} // verus!
use Term::{Int, Var};
type Vars = BTreeSet<usize>;

#[derive(Clone, Debug)]
enum Item {
    Pos(Term),
    Naf(Vec<Term>),
}
use Item::{Naf, Pos};

impl Item {
    fn goals(&self) -> &[Term] {
        match self {
            Pos(t) => std::slice::from_ref(t),
            Naf(ts) => ts,
        }
    }
}

#[derive(Debug)]
struct Clause(Term, Vec<Item>);

fn vars(t: &Term) -> Vars {
    match t {
        Var(x) => Vars::from([*x]),
        Term::Comp(_, args) => args.iter().flat_map(vars).collect(),
        _ => Vars::new(),
    }
}

// model::lit_safe + binds as (reads, writes), on the generator's tree, before arena encoding.
fn modes(t: &Term, reading: Reading) -> (Vars, Vars) {
    if let Term::Comp(f, args) = t {
        match (f.as_slice(), args.len()) {
            (b"guideline_satisfies", 4 | 6) => return (vars(t), Vars::new()),
            (b"guideline_product" | b"guideline_quotient", 6) => {
                return (
                    args[..if reading == Reading::OutputsRead {
                        6
                    } else {
                        4
                    }]
                        .iter()
                        .flat_map(vars)
                        .collect(),
                    args[4..].iter().flat_map(vars).collect(),
                );
            }
            _ => (),
        }
    }
    (Vars::new(), vars(t))
}

#[derive(Clone, Copy, PartialEq)]
enum Reading {
    Spec,
    AllLocal,
    OutputsRead,
}

fn safe(Clause(head, body): &Clause, reading: Reading) -> bool {
    let mentions: Vec<Vars> = body
        .iter()
        .map(|it| it.goals().iter().flat_map(vars).collect())
        .collect();
    let head = vars(head);
    let mut bound = Vars::new();
    for (j, item) in body.iter().enumerate() {
        if matches!(item, Naf(_)) && reading != Reading::AllLocal {
            for x in mentions[j].difference(&bound) {
                if head.contains(x)
                    || mentions
                        .iter()
                        .enumerate()
                        .any(|(k, xs)| k != j && xs.contains(x))
                {
                    return false;
                }
            }
        }
        let mut local = bound.clone();
        for goal in item.goals() {
            let (read, write) = modes(goal, reading);
            if !read.is_subset(&local) {
                return false;
            }
            local.extend(write);
        }
        if matches!(item, Pos(_)) {
            bound = local;
        }
    }
    head.is_subset(&bound)
}

fn names(Clause(head, body): &Clause) -> Vars {
    vars(head)
        .into_iter()
        .chain(body.iter().flat_map(Item::goals).flat_map(vars))
        .collect()
}

fn renamed(Clause(head, body): &Clause, map: &[usize]) -> Clause {
    fn rename(t: &Term, map: &[usize]) -> Term {
        match t {
            Var(x) => Var(map[*x]),
            Term::Comp(f, args) => comp(f, args.iter().map(|t| rename(t, map)).collect()),
            _ => t.clone(),
        }
    }
    Clause(
        rename(head, map),
        body.iter()
            .map(|item| match item {
                Pos(t) => Pos(rename(t, map)),
                Naf(ts) => Naf(ts.iter().map(|t| rename(t, map)).collect()),
            })
            .collect(),
    )
}

fn bits(xs: &Vars, n: usize) -> Vec<bool> {
    assert!(xs.iter().all(|&x| x < n));
    (0..n).map(|x| xs.contains(&x)).collect()
}

fn literal(a: &mut ETermArena, t: &Term, n: usize) -> usize {
    let root = put(a, t);
    let (reads, writes) = modes(t, Reading::Spec);
    assert_eq!(term_flags(a, root, n), bits(&vars(t), n), "flags {t:?}");
    assert_eq!(pos_binds(a, root, n), bits(&writes, n), "binds {t:?}");
    // Each input is independently necessary, including an alias of an output.
    let full: Vars = (0..n).collect();
    let check = |cur: Vars| {
        let next = reads
            .is_subset(&cur)
            .then(|| bits(&cur.union(&writes).copied().collect(), n));
        assert_eq!(
            step(a, root, &bits(&cur, n)),
            next,
            "step {t:?} from {cur:?}"
        );
    };
    check(Vars::new());
    check(reads.clone());
    check((1..n).step_by(2).collect());
    check(full.clone());
    for x in &reads {
        let mut missing = full.clone();
        missing.remove(x);
        check(missing);
    }
    root
}

fn encode(a: &mut ETermArena, c: &Clause) -> EClause {
    let n = names(c).last().map_or(0, |x| x + 1);
    let mut put = |t: &Term| literal(a, t, n);
    let clause = EClause {
        head: put(&c.0),
        body: c
            .1
            .iter()
            .map(|item| match item {
                Pos(t) => EBodyItem::Pos { root: put(t) },
                Naf(ts) => EBodyItem::Naf {
                    roots: ts.iter().map(&mut put).collect(),
                },
            })
            .collect(),
    };
    assert!(clause_bound(a, &clause).is_some_and(|k| k >= n), "{c:?}");
    clause
}

fn inspect(c: &Clause, copy: &Clause) -> bool {
    let expected = safe(c, Reading::Spec);
    assert_eq!(
        safe(copy, Reading::Spec),
        expected,
        "renaming {c:?} → {copy:?}"
    );
    let mut arena = ETermArena { nodes: vec![] };
    let mut code = ECode::new();
    for (i, case) in [c, copy].into_iter().enumerate() {
        let clause = encode(&mut arena, case);
        let got = safe_clause_exec(&arena, &clause);
        assert_eq!(got, Some(expected), "safety {case:?}");
        if expected {
            assert!(add(&mut code, &arena, &clause, i), "add {case:?}");
            assert_eq!(code.groups.len(), 1, "group {case:?}");
            let group = &code.groups[0];
            assert_eq!(group.nv, names(c).len(), "dense slots {case:?}");
            assert_eq!(group.heads.len(), i + 1);
            assert_eq!(group.clauses, (0..=i).collect::<Vec<_>>());
        }
    }
    expected
}

struct Draw(u32);
impl Draw {
    fn pick(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.0 >> 8) as usize % n
    }
    fn copy(&mut self, c: &Clause) -> Clause {
        let mut keys: Vec<_> = (1..=65).step_by(2).collect();
        for i in (1..keys.len()).rev() {
            let j = self.pick(i + 1);
            keys.swap(i, j);
        }
        renamed(c, &keys)
    }
    fn arg(&mut self, depth: usize) -> Term {
        match self.pick(10) {
            0 => atom("actual"),
            1 => Int(-7),
            2 => Term::Nil,
            3 | 4 if depth > 0 => comp("nested", vec![self.arg(depth - 1), self.arg(depth - 1)]),
            _ => Var(self.pick(5)),
        }
    }
    fn goal(&mut self) -> Term {
        let (name, arity) = match self.pick(8) {
            0 => ("guideline_satisfies", 4),
            1 => ("guideline_satisfies", 6),
            2 => ("guideline_product", 6),
            3 => ("guideline_quotient", 6),
            _ => ("guideline_event", 3),
        };
        comp(name, (0..arity).map(|_| self.arg(2)).collect())
    }
    fn clause(&mut self) -> Clause {
        let mut body = vec![];
        if self.pick(4) == 0 {
            body.push(Pos(comp(
                "guideline_interval",
                vec![atom("actual"), Var(0), Var(1), Var(2), Var(3), Var(4)],
            )));
        }
        for _ in 0..self.pick(6) {
            body.push(if self.pick(3) == 0 {
                Naf((0..=self.pick(3)).map(|_| self.goal()).collect())
            } else {
                Pos(self.goal())
            });
        }
        Clause(comp("guideline_exclusion", vec![self.arg(3)]), body)
    }
}

#[test]
fn safety_flags_and_groups() {
    let mut rng = Draw(0x4b43_4d05);
    let mut counts = [0; 2];
    let mut killed = [0; 2];
    for _ in 0..2048 {
        let c = rng.clause();
        let got = inspect(&c, &rng.copy(&c));
        counts[usize::from(got)] += 1;
        for (i, plant) in [Reading::AllLocal, Reading::OutputsRead]
            .into_iter()
            .enumerate()
        {
            killed[i] += usize::from(safe(&c, plant) != got);
        }
    }
    eprintln!("refused/safe {counts:?}, all-local/output-read disagreements {killed:?}");
    assert!(counts.iter().all(|&n| n >= 512));
    assert!(killed.iter().all(|&n| n > 0));
}

#[test]
fn scope_and_modes() {
    let h = |x| comp("guideline_exclusion", vec![x]);
    let a = || comp("guideline_event", vec![atom("actual"), Var(3), Var(3)]);
    let x = || {
        comp(
            "guideline_product",
            vec![
                atom("exactly"),
                Var(3),
                atom("exactly"),
                Int(2),
                Var(8),
                Var(15),
            ],
        )
    };
    let y = || {
        comp(
            "guideline_satisfies",
            vec![Var(8), Var(15), atom("geq"), Int(1)],
        )
    };
    let mut rng = Draw(0xa5);
    for (head, body, want) in [
        (Int(0), vec![], true),
        (Var(0), vec![], false),
        (Var(15), vec![Pos(a())], false),
        (Int(0), vec![Naf(vec![a(), x(), y()])], true),
        (Int(0), vec![Naf(vec![a(), y(), x()])], false),
        (Int(0), vec![Naf(vec![a()]), Naf(vec![a()])], false),
        (Int(0), vec![Pos(a()), Naf(vec![a()]), Naf(vec![a()])], true),
        (Int(0), vec![Naf(vec![a()]), Pos(a())], false),
        (Var(15), vec![Pos(a()), Naf(vec![x(), y()])], false),
        (Var(15), vec![Pos(x()), Pos(a())], false),
        (Var(15), vec![Pos(a()), Pos(x()), Pos(y())], true),
        (
            Var(15),
            vec![Pos(a()), Pos(h(Var(15))), Pos(x()), Pos(y())],
            true,
        ),
    ] {
        let c = Clause(h(head), body);
        assert_eq!(inspect(&c, &rng.copy(&c)), want, "{c:?}");
    }
}

#[test]
fn ten_slots_not_sixteen() {
    let keys = [15, 2, 7, 0, 14, 6, 8, 1, 3, 11];
    let item = |x| Pos(comp("guideline_exclusion", vec![Var(x)]));
    let c = Clause(
        comp("guideline_exclusion", vec![Var(15)]),
        keys.into_iter().map(item).collect(),
    );
    assert_eq!(names(&c).len(), 10);
    assert!(inspect(&c, &Draw(10).copy(&c)));
}

#[test]
fn list_and_wide_term() {
    let mut arena = ETermArena { nodes: vec![] };
    let mut list = put(&mut arena, &Term::Nil);
    let mut wide = vec![];
    let mut want = Vars::new();
    for i in 0..512 {
        let t = match i {
            0 => Var(0),
            255 | 256 => Var(26),
            511 => Var(63),
            _ => Int(i),
        };
        want.extend(vars(&t));
        let x = put(&mut arena, &t);
        assert_eq!(term_flags(&arena, x, 67), bits(&vars(&t), 67));
        list = push_comp(&mut arena, b"[|]".to_vec(), vec![x, list]);
        wide.push(x);
    }
    let star = push_comp(&mut arena, b"wide".to_vec(), wide);
    for root in [star, list] {
        let goal = push_comp(&mut arena, b"guideline_exclusion".to_vec(), vec![root]);
        assert_eq!(term_flags(&arena, root, 67), bits(&want, 67));
        assert_eq!(pos_binds(&arena, goal, 67), bits(&want, 67));
        assert_eq!(step(&arena, goal, &vec![false; 67]), Some(bits(&want, 67)));
        for key in [0, 26, 62, 63] {
            let head = put(&mut arena, &comp("guideline_exclusion", vec![Var(key)]));
            let c = EClause {
                head,
                body: vec![EBodyItem::Pos { root: goal }],
            };
            assert_eq!(safe_clause_exec(&arena, &c), Some(want.contains(&key)));
        }
    }
}

#[test]
fn variable_bound_overflow() {
    let mut a = ETermArena { nodes: vec![] };
    let h = put(&mut a, &comp("guideline_exclusion", vec![Int(0)]));
    let bad = put(&mut a, &comp("guideline_exclusion", vec![Var(usize::MAX)]));
    for c in [
        EClause {
            head: bad,
            body: vec![],
        },
        EClause {
            head: h,
            body: vec![EBodyItem::Pos { root: bad }],
        },
        EClause {
            head: h,
            body: vec![EBodyItem::Naf {
                roots: vec![h, bad],
            }],
        },
    ] {
        assert_eq!(clause_bound(&a, &c), None);
        assert_eq!(safe_clause_exec(&a, &c), None);
    }
}
