// D7/D9, small synthetic programs only. Enumerate *all* legal first lines and compare
// bytes, instead of accepting a syntactically plausible witness. In particular the
// printed sequence must lift to ONE simple cycle on abstract nodes, not clauses.
// This projection never decides concrete liveness in the patient oracle.
use crate::{
    model::quote,
    support::{Row, proof},
};
use std::collections::{BTreeMap, BTreeSet};

// Synthetic inputs use canonical v1 spelling with ASCII identifiers. Split only
// top-level arguments/goals (TA suite's splitter); the kernel never parses for us.
fn split(s: &str) -> Vec<&str> {
    let (mut quoted, mut escaped, mut depth, mut start) = (false, false, 0, 0);
    let mut result = Vec::new();
    for (i, b) in s.bytes().enumerate() {
        if escaped {
            escaped = false;
        } else if quoted && b == b'\\' {
            escaped = true;
        } else if b == b'\'' {
            quoted = !quoted;
        } else if !quoted {
            match b {
                b'(' | b'[' => depth += 1,
                b')' | b']' => depth -= 1,
                b',' if depth == 0 => {
                    result.push(s[start..i].trim());
                    start = i + 1;
                }
                _ => (),
            }
        }
    }
    if start < s.len() {
        result.push(s[start..].trim());
    }
    result
}

fn sorts(name: &str) -> &'static str {
    match name {
        "entity" | "property" | "qualifier" => "CIVV",
        "cardinality" => "CIVNN",
        "event" => "CIV",
        "arg" => "CISI",
        "pp" | "order" => "CIVI",
        "operator" => "CCV",
        "interval" => "CIVINI",
        "recurrence" => "CIIN",
        "frequency" => "CIIIN",
        "recurrence_window" => "CIINIIN",
        "range" => "CII",
        "grade" => "CIVVI",
        "preference" => "CIII",
        "unit" => "CIN",
        "exclusion" => "V",
        "evaluation_date" => "N",
        "judgment" => "VSV",
        "extent" => "CN",
        "supersession" => "MMMM",
        _ => panic!("unhandled synthetic predicate: {name}"),
    }
}

#[derive(Debug, Clone, Eq, Ord, PartialEq, PartialOrd)]
enum Arg {
    Patient,
    Actual,
    Keep(String),
    Var(usize),
    Id(String, Vec<Arg>),
}
use Arg::*;
type Env = BTreeMap<usize, Arg>;

fn variable(word: &str, next: &mut usize) -> Option<usize> {
    let i = if word == "_" {
        *next
    } else if word.as_bytes()[0].is_ascii_uppercase() {
        usize::from(word.as_bytes()[0] - b'A') + 26 * word[1..].parse::<usize>().unwrap_or(0)
    } else {
        return None;
    };
    assert!(i <= *next, "noncanonical {word}");
    *next = (*next).max(i + 1);
    Some(i)
}
fn letter(i: usize) -> String {
    let name = char::from(b'A' + (i % 26) as u8);
    if i < 26 {
        name.to_string()
    } else {
        format!("{name}{}", i / 26)
    }
}

#[derive(Debug, Clone, Eq, Ord, PartialEq, PartialOrd)]
struct Fact(String, Vec<Arg>);
#[derive(Debug)]
struct Literal {
    fact: Fact,
    numbers: Vec<usize>,
}

impl Literal {
    fn parse(s: &str, next: &mut usize) -> Self {
        let (name, args) = s
            .strip_prefix("guideline_")
            .unwrap()
            .strip_suffix(')')
            .unwrap()
            .split_once('(')
            .unwrap();
        let args = split(args);
        let tags = match name {
            "product" | "quotient" | "satisfies" => &"NNNNNN"[..args.len()],
            _ => sorts(name),
        };
        assert_eq!(args.len(), tags.len());
        let mut numbers = vec![];
        let args = tags
            .bytes()
            .zip(args)
            .map(|(tag, a)| {
                let v = variable(a, next);
                match tag {
                    b'N' => {
                        if let Some(x) = v
                            && !numbers.contains(&x)
                        {
                            numbers.push(x);
                        }
                        Patient
                    }
                    b'C' | b'I' => {
                        if let Some(x) = v {
                            Var(x)
                        } else if a == "actual" {
                            Actual
                        } else if let Some(inner) = a.strip_prefix("'$guideline_id'(") {
                            let (origin, deps) =
                                inner.strip_suffix("])").unwrap().rsplit_once(",[").unwrap();
                            let deps = split(deps)
                                .into_iter()
                                .map(|d| Var(variable(d, next).unwrap()))
                                .collect();
                            Id(origin.into(), deps)
                        } else {
                            Patient
                        }
                    }
                    _ => Keep(a.into()),
                }
            })
            .collect();
        Self {
            fact: Fact(name.into(), args),
            numbers,
        }
    }
    fn builtin(&self) -> bool {
        matches!(self.fact.0.as_str(), "product" | "quotient" | "satisfies")
    }
    fn seeds(&self) -> Vec<Fact> {
        let mut rows = vec![Env::new()];
        let tags = sorts(&self.fact.0);
        for (tag, arg) in tags.bytes().zip(&self.fact.1) {
            match arg {
                Id(..) => return vec![],
                Actual if tag == b'I' => return vec![],
                Var(x) => {
                    let individual = tags
                        .bytes()
                        .zip(&self.fact.1)
                        .any(|(t, v)| t == b'I' && v == arg);
                    let mut more = vec![];
                    for row in &mut rows {
                        if row.contains_key(x) {
                            continue;
                        }
                        if !individual {
                            let mut with_actual = row.clone();
                            with_actual.insert(*x, Actual);
                            more.push(with_actual);
                        }
                        row.insert(*x, Patient);
                    }
                    rows.extend(more);
                }
                _ => {}
            }
        }
        rows.into_iter().map(|env| self.instantiate(&env)).collect()
    }
    fn instantiate(&self, env: &Env) -> Fact {
        let value = |a: &Arg| match a {
            Var(x) => env[x].clone(),
            Id(name, deps) => Id(
                name.clone(),
                deps.iter()
                    .map(|v| {
                        let Var(x) = v else { unreachable!() };
                        match &env[x] {
                            Id(tag, _) => Id(tag.clone(), vec![]),
                            _ => Patient,
                        }
                    })
                    .collect(),
            ),
            _ => a.clone(),
        };
        Fact(self.fact.0.clone(), self.fact.1.iter().map(value).collect())
    }
    fn extend(&self, env: &Env, f: &Fact) -> Option<Env> {
        if self.fact.0 != f.0 {
            return None;
        }
        let mut row = env.clone();
        for (want, got) in self.fact.1.iter().zip(&f.1) {
            match want {
                Var(x) => {
                    if row.entry(*x).or_insert_with(|| got.clone()) != got {
                        return None;
                    }
                }
                _ if want != got => return None,
                _ => {}
            }
        }
        Some(row)
    }
}

#[derive(Debug, Clone, Eq, Ord, PartialEq, PartialOrd)]
struct Site(String, usize);
impl Site {
    fn text(&self) -> String {
        format!("clause({},{})", quote(&self.0), self.1)
    }
}
// Standard term order: item/1 before naf/2, indices numeric. Sites compare the
// unquoted atom, then the ordinal. A list of variable terms compares by index.
#[derive(Debug, Clone, Copy, Eq, Ord, PartialEq, PartialOrd)]
enum Pos {
    Item(usize),
    Naf(usize, usize),
}
impl Pos {
    fn text(self) -> String {
        match self {
            Self::Item(i) => format!("item({i})"),
            Self::Naf(i, j) => format!("naf({i},{j})"),
        }
    }
}
type Goals = Vec<(Pos, Literal)>;
struct Rule {
    site: Site,
    head: Literal,
    positive: Goals,
    negative: Vec<Goals>,
    arith: bool,
}
impl Rule {
    fn parse(site: Site, s: &str) -> Self {
        let (head, body) = s.split_once(" :- ").unwrap_or((s, ""));
        let mut next = 0;
        let head = Literal::parse(head, &mut next);
        let mut positive = vec![];
        let mut negative = vec![];
        let mut arith = false;
        for (i, item) in split(body).into_iter().enumerate() {
            if let Some(gs) = item.strip_prefix("\\+ ") {
                let gs = gs
                    .strip_prefix('(')
                    .map(|q| q.strip_suffix(')').unwrap())
                    .unwrap_or(gs);
                let mut group = vec![];
                for (j, g) in split(gs).into_iter().enumerate() {
                    let lit = Literal::parse(g, &mut next);
                    if !lit.builtin() {
                        group.push((Pos::Naf(i, j), lit));
                    }
                }
                negative.push(group);
            } else {
                let lit = Literal::parse(item, &mut next);
                arith |= matches!(lit.fact.0.as_str(), "product" | "quotient");
                if !lit.builtin() {
                    positive.push((Pos::Item(i), lit));
                }
            }
        }
        Self {
            site,
            head,
            positive,
            negative,
            arith,
        }
    }
}
fn instances(gs: &Goals, start: Env, facts: &BTreeSet<Fact>) -> Vec<Env> {
    let mut rows = vec![start];
    for (_, g) in gs {
        let mut more = vec![];
        for row in &rows {
            more.extend(facts.iter().filter_map(|f| g.extend(row, f)));
        }
        rows = more;
    }
    rows
}

#[derive(Debug, Clone, Eq, Ord, PartialEq, PartialOrd)]
enum Node {
    Atom(Fact),
    Identity(Arg),
}
use Node::*;
#[derive(Debug, Clone, Eq, Ord, PartialEq, PartialOrd)]
struct Link {
    from: Node,
    to: Node,
    site: Site,
    pos: Pos,
    sources: Vec<usize>,
    strict: bool,
}
type Graph = BTreeSet<Link>;

fn graphs(rules: &[Rule]) -> (Graph, Graph) {
    let mut facts = rules
        .iter()
        .flat_map(|r| r.positive.iter().chain(r.negative.iter().flatten()))
        .flat_map(|(_, lit)| lit.seeds())
        .collect::<BTreeSet<_>>();
    loop {
        let before = facts.len();
        for r in rules {
            for env in instances(&r.positive, Env::new(), &facts) {
                facts.insert(r.head.instantiate(&env));
            }
        }
        if facts.len() == before {
            break;
        }
    }
    let (mut signed, mut growth) = (Graph::new(), Graph::new());
    for r in rules {
        for env in instances(&r.positive, Env::new(), &facts) {
            let head = r.head.instantiate(&env);
            let link = |pos: Pos, read: Fact| Link {
                from: Atom(head.clone()),
                to: Atom(read),
                site: r.site.clone(),
                pos,
                sources: vec![],
                strict: matches!(pos, Pos::Naf(..)),
            };
            for (pos, g) in &r.positive {
                let edge = link(*pos, g.instantiate(&env));
                if !r.head.numbers.is_empty() && !g.numbers.is_empty() {
                    growth.insert(Link {
                        sources: g.numbers.clone(),
                        strict: r.arith,
                        ..edge.clone()
                    });
                }
                signed.insert(edge);
            }
            for gs in &r.negative {
                for witness in instances(gs, env.clone(), &facts) {
                    for (pos, g) in gs {
                        signed.insert(link(*pos, g.instantiate(&witness)));
                    }
                }
            }
            // Identity links use the full abstract values, not bare tags. Only
            // the entries inside a value’s Deps list are reduced to bare tags.
            for (arg, built) in r.head.fact.1.iter().zip(&head.1) {
                let Id(_, ds) = arg else { continue };
                for var in ds {
                    let Var(x) = var else { unreachable!() };
                    let source @ Id(..) = &env[x] else { continue };
                    let (pos, _) = r
                        .positive
                        .iter()
                        .find(|(_, g)| g.fact.1.contains(var))
                        .unwrap();
                    growth.insert(Link {
                        from: Identity(built.clone()),
                        to: Identity(source.clone()),
                        site: r.site.clone(),
                        pos: *pos,
                        sources: vec![*x],
                        strict: true,
                    });
                }
            }
        }
    }
    (signed, growth)
}

#[derive(Clone, Eq, Ord, PartialEq, PartialOrd)]
struct Entry(Site, Pos, Option<Site>, Vec<usize>);
impl Entry {
    fn text(&self) -> String {
        let site = self.0.text();
        let position = self.1.text();
        if let Some(next) = &self.2 {
            let sign = match self.1 {
                Pos::Item(_) => "pos",
                Pos::Naf(..) => "neg",
            };
            format!("edge({site},{position},{},{sign})", next.text())
        } else {
            let sources = self
                .3
                .iter()
                .copied()
                .map(letter)
                .collect::<Vec<_>>()
                .join(",");
            format!("step({site},{position},[{sources}])")
        }
    }
}
fn render(path: &[&Link]) -> String {
    let signed = path[0].sources.is_empty();
    let entries = path
        .iter()
        .enumerate()
        .map(|(i, e)| {
            let next = signed.then(|| path[(i + 1) % path.len()].site.clone());
            Entry(e.site.clone(), e.pos, next, e.sources.clone())
        })
        .collect::<Vec<_>>();
    let least = (0..entries.len())
        .map(|i| [&entries[i..], &entries[..i]].concat())
        .min()
        .unwrap();
    let text = least.iter().map(Entry::text).collect::<Vec<_>>().join(",");
    let kind = if signed { "negative" } else { "growth" };
    format!("{kind}_cycle([{text}])")
}

fn cycles(g: &Graph) -> Vec<Row> {
    fn extend<'a>(g: &'a Graph, path: &mut Vec<&'a Link>, out: &mut BTreeSet<String>) {
        let end = &path.last().unwrap().to;
        if end == &path[0].from {
            out.insert(render(path));
            return;
        }
        if path.iter().any(|e| e.from == *end) {
            return;
        }
        for edge in g.iter().filter(|e| e.from == *end) {
            path.push(edge);
            extend(g, path, out);
            path.pop();
        }
    }
    let mut out = BTreeSet::new();
    for edge in g.iter().filter(|e| e.strict) {
        extend(g, &mut vec![edge], &mut out);
    }
    out.iter().map(|d| proof(d)).collect()
}

fn parse(docs: &[Vec<u8>]) -> Vec<Rule> {
    let mut rules = vec![];
    for doc in docs {
        let mut lines = std::str::from_utf8(doc)
            .unwrap()
            .lines()
            .filter(|l| l.starts_with("guideline_"));
        assert_eq!(lines.next(), Some("guideline_schema_version(2)."));
        let id = lines
            .next()
            .unwrap()
            .strip_prefix("guideline_document(")
            .unwrap()
            .split(',')
            .next()
            .unwrap()
            .trim_matches('\'');
        for (i, line) in lines.enumerate() {
            rules.push(Rule::parse(
                Site(id.into(), i + 2),
                line.strip_suffix('.').unwrap(),
            ));
        }
    }
    rules
}

// Deliberately identify every construction at an origin, regardless of Deps.
// Both neighbours in rows.rs must reject this mutant's false witnesses.
pub fn bare_mutant(docs: &[Vec<u8>]) -> Vec<Row> {
    let (_, growth) = graphs(&parse(docs));
    let bare = growth
        .into_iter()
        .map(|mut edge| {
            for endpoint in [&mut edge.from, &mut edge.to] {
                if let Identity(Id(_, deps)) = endpoint {
                    deps.clear();
                }
            }
            edge
        })
        .collect();
    cycles(&bare)
}

pub fn allowed(docs: &[Vec<u8>]) -> Vec<Row> {
    let (signed, growth) = graphs(&parse(docs));
    let neg = cycles(&signed);
    if !neg.is_empty() {
        return neg;
    }
    let steps = cycles(&growth);
    if steps.is_empty() {
        vec![Row::Green]
    } else {
        steps
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Admit,
    Negative,
    Growth,
}
pub fn kind(rows: &[Row]) -> Kind {
    use Kind::*;
    match &rows[0] {
        Row::Green => Admit,
        Row::Proof(line) if line.starts_with("ace_to_pl_error(proof,negative_cycle([") => Negative,
        Row::Proof(line) if line.starts_with("ace_to_pl_error(proof,growth_cycle([") => Growth,
        other => panic!("not a gate row: {other:?}"),
    }
}
pub fn verify(docs: &crate::checker::Files, expected: Kind) -> Result<(), String> {
    let rows = allowed(docs);
    assert_eq!(
        kind(&rows),
        expected,
        "D7 reading disagrees with fixture: {rows:?}"
    );
    crate::support::both(docs, &rows)
}

// Run the unseeded version before trying to load an infinite knowledge
// base through the library. The command sees both versions even on a
// pre-gate seed. Once the gate exists every version goes through both.
pub fn growing(
    dormant: &crate::checker::Files,
    seeded: &crate::checker::Files,
) -> Result<(), String> {
    let rows = allowed(seeded);
    assert_eq!(kind(&rows), Kind::Growth);
    let cmd = crate::support::Manifest::new(seeded).cli(seeded, true);
    let cold = verify(dormant, Kind::Growth);
    let active = crate::support::check(&rows, &cmd);
    if cold.is_err() || active.is_err() {
        return Err(format!("dormant={cold:?}; seeded command={active:?}"));
    }
    crate::support::check(&[cmd], &crate::support::library(seeded))
}
