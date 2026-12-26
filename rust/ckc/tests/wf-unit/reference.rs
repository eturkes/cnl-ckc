// Transport between the independent SB semantics and v1 document, model and question bytes.
use super::model::{self, Binding, Clause, Goal, Literal, Predicate, Program, Term, empty_binding};
use super::numbers;
use super::{EV1Verdict, contract};
use std::collections::{BTreeMap, BTreeSet};
// The frozen oracle uses underscore-separated case symbols; v1 document names admit hyphens.
// This injective namespace renaming changes no clause, support, or domain member.
pub fn doc(p: &Program) -> String {
    p.id().replace('_', "-")
}
pub const INDICATORS: [(&str, usize); 24] = [
    ("guideline_schema_version", 1),
    ("guideline_document", 4),
    ("guideline_entity", 4),
    ("guideline_cardinality", 5),
    ("guideline_event", 3),
    ("guideline_arg", 4),
    ("guideline_pp", 4),
    ("guideline_property", 4),
    ("guideline_operator", 3),
    ("guideline_interval", 6),
    ("guideline_recurrence", 4),
    ("guideline_frequency", 5),
    ("guideline_order", 4),
    ("guideline_recurrence_window", 7),
    ("guideline_range", 3),
    ("guideline_grade", 5),
    ("guideline_preference", 4),
    ("guideline_qualifier", 4),
    ("guideline_unit", 3),
    ("guideline_exclusion", 1),
    ("guideline_supersession", 4),
    ("guideline_evaluation_date", 1),
    ("guideline_judgment", 3),
    ("guideline_extent", 2),
];
#[track_caller]
pub fn canonical(bytes: &[u8]) {
    if let EV1Verdict::Reject { at } = contract::v1_check(bytes) {
        panic!(
            "generated v1 file noncanonical at {at}: {}",
            String::from_utf8_lossy(bytes)
        );
    }
}
fn variable_spans(s: &str) -> Vec<(usize, usize)> {
    let b = s.as_bytes();
    let (mut out, mut i) = (vec![], 0);
    while i < b.len() {
        if b[i] == b'\'' {
            i += 1;
            while i < b.len() {
                if b[i] == b'\\' {
                    i += 2;
                } else if b[i] == b'\'' {
                    i += 1;
                    break;
                } else {
                    i += 1;
                }
            }
        } else if b[i].is_ascii_alphanumeric() || b[i] == b'_' {
            let start = i;
            i += 1;
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
                i += 1;
            }
            if b[start].is_ascii_uppercase() {
                out.push((start, i));
            }
        } else {
            i += 1;
        }
    }
    out
}
pub fn rename(s: &str, singletons: bool) -> String {
    let spans = variable_spans(s);
    let mut counts = BTreeMap::new();
    let mut ids = BTreeMap::new();
    for (a, b) in &spans {
        let word = &s[*a..*b];
        *counts.entry(word).or_insert(0) += 1;
        let next = ids.len();
        ids.entry(word.to_owned()).or_insert(next);
    }
    let (mut out, mut at) = (String::new(), 0);
    for (a, b) in spans {
        let word = &s[a..b];
        let n = ids[word];
        out.push_str(&s[at..a]);
        if singletons && counts[word] == 1 {
            out.push('_');
        } else {
            out.push(char::from(b'A' + (n % 26) as u8));
            if n >= 26 {
                out.push_str(&(n / 26).to_string());
            }
        }
        at = b;
    }
    out.push_str(&s[at..]);
    out
}
fn goals_text(goals: &[Goal], doc: &str) -> String {
    goals
        .iter()
        .map(|g| goal_text(g, doc))
        .collect::<Vec<_>>()
        .join(", ")
}
pub fn goal_text(g: &Goal, doc: &str) -> String {
    match g {
        Goal::Negative(gs) if gs.len() == 1 => format!("\\+ {}", goal_text(&gs[0], doc)),
        Goal::Negative(gs) => format!("\\+ ({})", goals_text(gs, doc)),
        _ => g.render(doc),
    }
}
pub fn clause_text(c: &Clause, doc: &str) -> String {
    if c.body.is_empty() {
        c.head.render(doc)
    } else {
        format!("{} :- {}", c.head.render(doc), goals_text(&c.body, doc))
    }
}

pub fn document(p: &Program) -> Vec<u8> {
    let id = doc(p);
    let mut s = prefix(&id, &p.clauses[1].head.render(&id));
    for c in &p.clauses[2..] {
        let body = clause_text(c, &id);
        if c.body.is_empty() {
            s.push_str(&body);
        } else {
            s.push_str(&rename(&body, true));
        }
        s.push_str(".\n");
    }
    s.into_bytes()
}

fn prefix(doc: &str, record: &str) -> String {
    static DECLS: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    let decls = DECLS.get_or_init(|| {
        INDICATORS
            .iter()
            .map(|(name, arity)| {
                format!(":- multifile({name}/{arity}).\n:- discontiguous({name}/{arity}).\n")
            })
            .collect()
    });
    format!(
        "% {doc}.pl compiled from ACE by ace_to_pl; regenerate via ckc compile; do not edit.\n{decls}guideline_schema_version(2).\n{record}.\n% S1: Model-checker semantic fixture.\n"
    )
}

pub fn raw_document(doc: &str, lines: &[&str]) -> Vec<u8> {
    let record = format!(
        "guideline_document({},ace_sha256('{}'),ulex(none),vocabulary(none))",
        model::quote(doc),
        "0".repeat(64)
    );
    let mut out = prefix(doc, &record);
    for line in lines {
        out.push_str(&rename(line.trim_end_matches('.'), true));
        out.push_str(".\n");
    }
    let bytes = out.into_bytes();
    canonical(&bytes);
    bytes
}
pub fn query_text(goal: &str, rows: &str) -> Vec<u8> {
    let projection = rename(
        &format!("'$guideline_query_projection'(goal({goal}),answers({rows}))"),
        false,
    );
    let out = format!("% q compiled from ACE question by ace_to_pl question mode; do not edit.\n'$guideline_query'(v2,q,ace_sha256('{}'),ulex(none),vocabulary(none)).\n% Q1: Which model values hold?\n{projection}.\n", "0".repeat(64)).into_bytes();
    canonical(&out);
    out
}
pub fn query(goals: &[Goal], projection: &[Term], doc: &str) -> Vec<u8> {
    fn conjunction(gs: &[Goal], doc: &str) -> String {
        if gs.len() == 1 {
            goal_text(&gs[0], doc)
        } else {
            format!(
                "','({},{})",
                goal_text(&gs[0], doc),
                conjunction(&gs[1..], doc)
            )
        }
    }
    assert!(!goals.is_empty());
    let rows = format!(
        "[{}]",
        projection
            .iter()
            .map(|t| format!("answer({},wh(what))", t.render(doc)))
            .collect::<Vec<_>>()
            .join(",")
    );
    query_text(&conjunction(goals, doc), &rows)
}

pub fn answers(qsha: &str, result: &str) -> Vec<u8> {
    format!("% q answered against the loaded composition by ckc queries; do not edit.\n'$guideline_answers'(v1,q,query_sha256({}),result({result})).\n",model::quote(qsha)).into_bytes()
}

// Relational reference: schema joins + functional arithmetic; each NAF keeps one correlated
// substitution for its whole conjunction. No production checker/spec predicate is called.
pub fn join(
    goals: &[Goal],
    initial: &Binding,
    m: &BTreeSet<Literal>,
) -> Vec<(Binding, Vec<Literal>)> {
    let mut rows = vec![(initial.clone(), vec![])];
    for goal in goals {
        let mut next = vec![];
        for (env, positive) in rows {
            match goal {
                Goal::Positive(pattern) => {
                    for fact in m {
                        let mut e = env.clone();
                        if pattern.match_ground(fact, &mut e) {
                            let mut ps = positive.clone();
                            ps.push(fact.clone());
                            next.push((e, ps));
                        }
                    }
                }
                Goal::Builtin(kind, args) => {
                    if let Some(e) = numbers::apply(*kind, args, &env) {
                        next.push((e, positive));
                    }
                }
                Goal::Negative(gs) => {
                    if join(gs, &env, m).is_empty() {
                        next.push((env, positive));
                    }
                }
            }
        }
        rows = next;
    }
    rows
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum Standard {
    Integer(i128),
    Atom(String),
    Compound(String, Vec<Standard>),
}
fn standard(t: &Term, doc: &str) -> Standard {
    match t {
        Term::Var(_) => panic!("ground result"),
        Term::Atom(s) => Standard::Atom(s.clone()),
        Term::Document => Standard::Atom(doc.to_owned()),
        Term::Number(n) if n.denominator == 1 => Standard::Integer(n.numerator),
        Term::Number(n) => Standard::Compound(
            "rational".into(),
            vec![
                Standard::Integer(n.numerator),
                Standard::Integer(n.denominator),
            ],
        ),
        Term::Compound(n, ts) => {
            Standard::Compound((*n).into(), ts.iter().map(|t| standard(t, doc)).collect())
        }
        Term::Identity(slot, deps) => {
            let mut list = Standard::Atom("[]".into());
            for d in deps.iter().rev() {
                list = Standard::Compound("[|]".into(), vec![standard(d, doc), list]);
            }
            Standard::Compound(
                "$guideline_id".into(),
                vec![
                    Standard::Atom("product".into()),
                    Standard::Atom(doc.into()),
                    Standard::Integer(1),
                    Standard::Compound("ref".into(), vec![Standard::Integer(i128::from(*slot))]),
                    list,
                ],
            )
        }
    }
}
impl Ord for Standard {
    fn cmp(&self, rhs: &Self) -> std::cmp::Ordering {
        use Standard::*;
        match (self, rhs) {
            (Integer(a), Integer(b)) => a.cmp(b),
            (Integer(_), _) => std::cmp::Ordering::Less,
            (_, Integer(_)) => std::cmp::Ordering::Greater,
            (Atom(a), Atom(b)) => a.cmp(b),
            (Atom(_), _) => std::cmp::Ordering::Less,
            (_, Atom(_)) => std::cmp::Ordering::Greater,
            (Compound(a, xs), Compound(b, ys)) => xs
                .len()
                .cmp(&ys.len())
                .then_with(|| a.cmp(b))
                .then_with(|| xs.cmp(ys)),
        }
    }
}
impl PartialOrd for Standard {
    fn partial_cmp(&self, rhs: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(rhs))
    }
}
pub fn answer_oracle(
    m: &BTreeSet<Literal>,
    goals: &[Goal],
    projection: &[Term],
    doc: &str,
) -> String {
    let rows = join(goals, &empty_binding(), m);
    if projection.is_empty() {
        return if rows.is_empty() {
            "no(finite_failure)".into()
        } else {
            "yes".into()
        };
    }
    let mut results = rows
        .into_iter()
        .map(|(env, _)| {
            projection
                .iter()
                .map(|t| t.substitute(&env).expect("admitted projection"))
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    results.sort_by_cached_key(|r| r.iter().map(|t| standard(t, doc)).collect::<Vec<_>>());
    results.dedup();
    format!(
        "solutions([{}])",
        results
            .iter()
            .map(|r| format!(
                "sol([{}])",
                r.iter()
                    .map(|t| t.render(doc))
                    .collect::<Vec<_>>()
                    .join(",")
            ))
            .collect::<Vec<_>>()
            .join(",")
    )
}

// Standard order: arity, then functor, then arguments. For each SB predicate,
// erase common argument positions only; entity labels sort AFTER the individual.
fn key(l: &Literal, doc: &str) -> (u8, Vec<Standard>, &'static str) {
    use Predicate::*;
    let (rank, label) = match l.predicate {
        Version => (0, ""),
        R => (1, ""),
        Document => (2, ""),
        D => (3, "domain"),
        P => (3, "p"),
        Q => (3, "q"),
        F => (3, "f"),
        G => (3, "g"),
        E => (4, ""),
        H => (5, ""),
        Supersession => (6, ""),
        V => (7, ""),
    };
    (
        rank,
        l.args.iter().map(|t| standard(t, doc)).collect(),
        label,
    )
}

pub fn lines(m: &BTreeSet<Literal>, doc: &str) -> Vec<String> {
    let mut facts = m.iter().collect::<Vec<_>>();
    facts.sort_by_cached_key(|l| key(l, doc));
    facts
        .iter()
        .map(|l| format!("{}.\n", l.render(doc)))
        .collect()
}

pub fn unary(p: Predicate, t: Term) -> Literal {
    model::literal(p, vec![t])
}
pub fn pos(p: Predicate, t: Term) -> Goal {
    Goal::Positive(unary(p, t))
}
