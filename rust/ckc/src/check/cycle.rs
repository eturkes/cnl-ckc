use super::common::*;
use super::inventories::Guideline;
use std::collections::{BTreeMap, HashMap, VecDeque};
// Formula cycle scan (contracts da2 D9 + da3; corpus.md Dose arithmetic): plain leftmost search
// runs a formula rule's body in written order, and a condition goal whose key (argument 2) is
// still unbound enumerates every clause head it unifies with. When that search can reach a
// clause of the rule's own sentence — a shared verb + noun, a fresh-entity rule whose body
// reads back into the rule, an entity-less time-quantity cardinality — a standard engine
// searches without end and the native engine spends its bound on each failing branch. The
// scan searches the reached clauses breadth-first from each formula body: bound = the variables of
// the goals before the open one; a reached clause of another sentence opens its own body. What lies
// below a clause depends on its head as the goal left it alone, so each such state is opened once:
// the search ends without a depth bound and names a shortest path. Text-level over canonical v1
// lines.
const BUILTINS: [&str; 3] = [
    "guideline_product",
    "guideline_quotient",
    "guideline_satisfies",
];

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum T {
    V(usize),
    A(String),
    N(String),
    C(String, Vec<T>),
}
enum Goal {
    Plain(T),
    Naf(Vec<Goal>),
}
impl Goal {
    // The goal reads a time quantity, a negated condition included.
    fn timed(&self) -> bool {
        match self {
            Goal::Plain(T::C(f, _)) => f == "guideline_unit",
            Goal::Plain(_) => false,
            Goal::Naf(goals) => goals.iter().any(Goal::timed),
        }
    }
}
struct Clause {
    doc: usize,
    line: usize,
    own: Option<(String, String)>,
    head: T,
    body: Vec<Goal>,
    vars: usize,
}
// One compiled document: its path as reported, its id, its text.
pub(super) struct Source {
    pub path: String,
    pub doc: String,
    pub text: String,
}

pub(super) fn check(g: &Guideline) -> Result {
    let sources = g.docids.iter().map(|id| {
        Ok(Source {
            path: format!("guidelines/{}/pl/{id}.pl", name(&g.path)),
            doc: id.clone(),
            text: corpus_text(&g.pl(id), "formula-cycle")?,
        })
    });
    let formulas = scan(&sources.collect::<Result<Vec<_>>>()?)
        .map_err(|why| violation("formula-cycle", why))?;
    println!(
        "ckc: formula-cycles ok {} {formulas} formula clauses",
        name(&g.path)
    );
    Ok(())
}

// The number of formula clauses in a composition none of whose formula conditions reaches its own
// sentence | the first one that does.
pub(super) fn scan(sources: &[Source]) -> std::result::Result<usize, String> {
    let mut clauses = Vec::new();
    for (doc, src) in sources.iter().enumerate() {
        for (n, line) in src.text.split('\n').enumerate() {
            if line.is_empty() || line.starts_with('%') || line.starts_with(":-") {
                continue;
            }
            // A line the reader cannot parse is the canonical-form checks' to report.
            let Some(c) = clause(line) else { continue };
            clauses.push(Clause {
                doc,
                line: n + 1,
                ..c
            });
        }
    }
    let mut search = Search::new(&clauses);
    let mut formulas = 0;
    for (i, c) in clauses.iter().enumerate() {
        let formula = c.body.iter().any(|g| {
            matches!(g, Goal::Plain(T::C(f, a)) if a.len() == 6
                && (f == "guideline_product" || f == "guideline_quotient"))
        });
        if !formula {
            continue;
        }
        formulas += 1;
        let path = &sources[c.doc].path;
        // corpus.md Dose arithmetic: a formula stays out of any rule with a time condition (its
        // converted time quantity counts before its event in written order); kept as a red case.
        if c.body.iter().any(Goal::timed) {
            return Err(format!(
                "{path}:{}: a formula condition holds a time quantity",
                c.line
            ));
        }
        let Some(own) = &c.own else { continue };
        if let Some(steps) = search.cycle(i, own) {
            let at = clauses[steps[steps.len() - 1]].line;
            let mut steps: Vec<String> = steps
                .iter()
                .map(|k| format!("{}:{}", sources[clauses[*k].doc].doc, clauses[*k].line))
                .collect();
            steps.dedup();
            return Err(format!(
                "{path}:{}: a formula condition reaches its own sentence (:{at}) through {}",
                c.line,
                steps.join(" → ")
            ));
        }
    }
    Ok(formulas)
}

// Heads per predicate + arity, each with its argument 1 + 3 when an atom or number.
type Index = BTreeMap<(String, usize), Vec<(Option<T>, Option<T>, usize)>>;
fn konst(t: Option<&T>) -> Option<T> {
    match t {
        Some(T::A(a)) => Some(T::A(a.clone())),
        Some(T::N(n)) => Some(T::N(n.clone())),
        _ => None,
    }
}
fn depth(t: &T) -> usize {
    match t {
        T::C(_, a) => 1 + a.iter().map(depth).max().unwrap_or(0),
        _ => 0,
    }
}

// A clause as a goal reached it: its head after unification, variables numbered by first
// occurrence, each marked when a goal before had bound it.
#[derive(Clone, PartialEq, Eq, Hash)]
struct State {
    clause: usize,
    head: T,
    bound: Vec<bool>,
}
struct Search<'a> {
    clauses: &'a [Clause],
    index: Index,
    // The deepest term of the text: a state's subterm nested deeper is widened to a bound variable,
    // which only adds paths and keeps the states finite.
    deepest: usize,
    // Every state met so far under its number, + the states its body opens once computed.
    numbers: HashMap<State, usize>,
    states: Vec<(State, Option<Vec<usize>>)>,
}
impl<'a> Search<'a> {
    fn new(clauses: &'a [Clause]) -> Self {
        let mut index: Index = BTreeMap::new();
        for (i, c) in clauses.iter().enumerate() {
            if let T::C(f, a) = &c.head {
                index.entry((f.clone(), a.len())).or_default().push((
                    konst(a.first()),
                    konst(a.get(2)),
                    i,
                ));
            }
        }
        let terms = clauses.iter().flat_map(|c| {
            let body = c.body.iter().filter_map(|g| match g {
                Goal::Plain(t) => Some(t),
                Goal::Naf(_) => None,
            });
            body.chain([&c.head])
        });
        Search {
            clauses,
            index,
            deepest: terms.map(depth).max().unwrap_or(0),
            numbers: HashMap::new(),
            states: vec![],
        }
    }
    fn number(&mut self, s: State) -> usize {
        let states = &mut self.states;
        *self.numbers.entry(s).or_insert_with_key(|s| {
            states.push((s.clone(), None));
            states.len() - 1
        })
    }
    // A shortest chain of reached clauses from clause `i`'s body to one of the sentence `own`.
    fn cycle(&mut self, i: usize, own: &(String, String)) -> Option<Vec<usize>> {
        let clauses = self.clauses;
        let mut open = Store::new(clauses[i].vars);
        let root = open.state(i, &clauses[i].head, &[], self.deepest);
        let root = self.number(root);
        let mut from = HashMap::from([(root, root)]);
        let mut queue = VecDeque::from([root]);
        while let Some(at) = queue.pop_front() {
            if self.states[at].1.is_none() {
                let next = self.open(&self.states[at].0);
                let next = next.into_iter().map(|s| self.number(s)).collect();
                self.states[at].1 = Some(next);
            }
            for &to in self.states[at].1.iter().flatten() {
                let k = self.states[to].0.clause;
                if clauses[k].own.as_ref() == Some(own) {
                    let mut path = vec![k];
                    let mut at = at;
                    while at != root {
                        path.push(self.states[at].0.clause);
                        at = from[&at];
                    }
                    path.reverse();
                    return Some(path);
                }
                if !clauses[k].body.is_empty() && !from.contains_key(&to) {
                    from.insert(to, at);
                    queue.push_back(to);
                }
            }
        }
        None
    }
    // The clauses that a state's body goals reach, in body + clause order.
    fn open(&self, s: &State) -> Vec<State> {
        let c = &self.clauses[s.clause];
        let mut store = Store::new(c.vars + s.bound.len());
        store.unify(&c.head, &shift(&s.head, c.vars));
        let marked = s.bound.iter().enumerate().filter(|(_, b)| **b);
        let mut bound: Vec<usize> = marked.map(|(v, _)| c.vars + v).collect();
        let mut out = vec![];
        for g in &c.body {
            let Goal::Plain(g) = g else { continue };
            let g = store.deref(g);
            let T::C(f, args) = &g else { continue };
            if !BUILTINS.contains(&f.as_str())
                && let Some(T::V(k)) = args.get(1).map(|k| store.deref(k))
                && !bound.contains(&k)
            {
                self.reach(&g, &mut store, &bound, &mut out);
            }
            store.vars(&g, &mut bound);
        }
        out
    }
    fn reach(&self, g: &T, store: &mut Store, bound: &[usize], out: &mut Vec<State>) {
        let T::C(f, a) = g else { return };
        // Same predicate; a head whose argument 1 or 3 is a constant that clashes with the
        // goal's constant there cannot unify, so it is skipped before the unifier runs.
        let (g1, g3) = (
            konst(a.first().map(|x| store.deref(x)).as_ref()),
            konst(a.get(2).map(|x| store.deref(x)).as_ref()),
        );
        let fits =
            |want: &Option<T>, have: &Option<T>| want.is_none() || have.is_none() || want == have;
        for (h1, h3, k) in self.index.get(&(f.clone(), a.len())).into_iter().flatten() {
            if !fits(&g1, h1) || !fits(&g3, h3) {
                continue;
            }
            let (mark, len) = (store.trail.len(), store.slots.len());
            // A fresh copy of the head: its variables renumbered after the store's end.
            let head = shift(&self.clauses[*k].head, len);
            store.slots.resize(len + self.clauses[*k].vars, None);
            if store.unify(g, &head) {
                out.push(store.state(*k, &head, bound, self.deepest));
            }
            store.undo(mark);
            store.slots.truncate(len);
        }
    }
}

#[derive(Default)]
struct Store {
    slots: Vec<Option<T>>,
    trail: Vec<usize>,
}
impl Store {
    fn new(vars: usize) -> Self {
        Store {
            slots: vec![None; vars],
            trail: vec![],
        }
    }
    fn state(&mut self, clause: usize, head: &T, bound: &[usize], deepest: usize) -> State {
        let (mut names, mut marks) = (vec![], vec![]);
        let head = self.canon(head, bound, deepest, &mut names, &mut marks);
        State {
            clause,
            head,
            bound: marks,
        }
    }
    fn canon(
        &self,
        t: &T,
        bound: &[usize],
        room: usize,
        names: &mut Vec<Option<usize>>,
        marks: &mut Vec<bool>,
    ) -> T {
        match self.deref(t) {
            T::V(v) => {
                let known = names.iter().position(|x| *x == Some(v));
                T::V(known.unwrap_or_else(|| {
                    names.push(Some(v));
                    marks.push(bound.contains(&v));
                    names.len() - 1
                }))
            }
            T::C(_, _) if room == 0 => {
                names.push(None);
                marks.push(true);
                T::V(names.len() - 1)
            }
            T::C(f, a) => {
                let of = |x: &T| self.canon(x, bound, room - 1, names, marks);
                T::C(f, a.iter().map(of).collect())
            }
            t => t,
        }
    }
    fn deref(&self, t: &T) -> T {
        let mut t = t.clone();
        while let T::V(v) = t {
            match &self.slots[v] {
                Some(b) => t = b.clone(),
                None => return T::V(v),
            }
        }
        t
    }
    fn vars(&self, t: &T, out: &mut Vec<usize>) {
        match self.deref(t) {
            T::V(v) => out.push(v),
            T::C(_, a) => a.iter().for_each(|x| self.vars(x, out)),
            _ => {}
        }
    }
    fn occurs(&self, v: usize, t: &T) -> bool {
        match self.deref(t) {
            T::V(w) => v == w,
            T::C(_, a) => a.iter().any(|x| self.occurs(v, x)),
            _ => false,
        }
    }
    fn unify(&mut self, a: &T, b: &T) -> bool {
        match (self.deref(a), self.deref(b)) {
            (T::V(x), T::V(y)) if x == y => true,
            (T::V(x), t) | (t, T::V(x)) => {
                if self.occurs(x, &t) {
                    return false;
                }
                self.slots[x] = Some(t);
                self.trail.push(x);
                true
            }
            (T::C(f, xs), T::C(g, ys)) => {
                f == g && xs.len() == ys.len() && xs.iter().zip(&ys).all(|(x, y)| self.unify(x, y))
            }
            (x, y) => x == y,
        }
    }
    fn undo(&mut self, mark: usize) {
        for v in self.trail.drain(mark..) {
            self.slots[v] = None;
        }
    }
}

fn shift(t: &T, base: usize) -> T {
    match t {
        T::V(v) => T::V(v + base),
        T::C(f, a) => T::C(f.clone(), a.iter().map(|x| shift(x, base)).collect()),
        x => x.clone(),
    }
}

// ---- canonical v1 clause reader (one line) ----
struct P<'a> {
    s: &'a [u8],
    i: usize,
    names: BTreeMap<String, usize>,
    vars: usize,
}
fn clause(line: &str) -> Option<Clause> {
    let mut p = P {
        s: line.as_bytes(),
        i: 0,
        names: BTreeMap::new(),
        vars: 0,
    };
    let head = p.term()?;
    let mut body = Vec::new();
    if p.eat(" :- ") {
        loop {
            body.push(p.goal()?);
            if !p.eat(", ") {
                break;
            }
        }
    }
    p.eat(".").then_some(())?;
    (p.i == p.s.len()).then_some(())?;
    let own = own(&head);
    Some(Clause {
        doc: 0,
        line: 0,
        own,
        head,
        body,
        vars: p.vars,
    })
}
fn own(head: &T) -> Option<(String, String)> {
    fn find(t: &T) -> Option<(String, String)> {
        match t {
            T::C(f, a) if f == "$guideline_id" && a.len() == 5 => match (&a[1], &a[2]) {
                (T::A(d), T::N(s)) => Some((d.clone(), s.clone())),
                _ => None,
            },
            T::C(_, a) => a.iter().find_map(find),
            _ => None,
        }
    }
    find(head)
}
impl P<'_> {
    fn eat(&mut self, t: &str) -> bool {
        let ok = self.s[self.i..].starts_with(t.as_bytes());
        if ok {
            self.i += t.len();
        }
        ok
    }
    fn goal(&mut self) -> Option<Goal> {
        if self.eat("\\+ ") {
            let mut goals = Vec::new();
            if self.eat("(") {
                loop {
                    goals.push(self.goal()?);
                    if !self.eat(", ") {
                        break;
                    }
                }
                self.eat(")").then_some(())?;
            } else {
                goals.push(Goal::Plain(self.term()?));
            }
            return Some(Goal::Naf(goals));
        }
        Some(Goal::Plain(self.term()?))
    }
    fn term(&mut self) -> Option<T> {
        let c = *self.s.get(self.i)?;
        if c == b'[' {
            self.i += 1;
            let mut items = Vec::new();
            if !self.eat("]") {
                loop {
                    items.push(self.term()?);
                    if !self.eat(",") {
                        break;
                    }
                }
                let tail = if self.eat("|") {
                    self.term()?
                } else {
                    T::A("[]".into())
                };
                self.eat("]").then_some(())?;
                return Some(
                    items
                        .into_iter()
                        .rev()
                        .fold(tail, |t, h| T::C(".".into(), vec![h, t])),
                );
            }
            return Some(T::A("[]".into()));
        }
        if c == b'_' || c.is_ascii_uppercase() {
            let n = self.ident();
            let name = String::from_utf8_lossy(&self.s[self.i - n..self.i]).into_owned();
            if name == "_" {
                self.vars += 1;
                return Some(T::V(self.vars - 1));
            }
            let next = self.vars;
            let v = *self.names.entry(name).or_insert(next);
            if v == next {
                self.vars += 1;
            }
            return Some(T::V(v));
        }
        if c.is_ascii_digit()
            || (c == b'-' && self.s.get(self.i + 1).is_some_and(u8::is_ascii_digit))
        {
            let start = self.i;
            self.i += 1;
            while self
                .s
                .get(self.i)
                .is_some_and(|b| b.is_ascii_digit() || *b == b'.')
            {
                self.i += 1;
            }
            return Some(T::N(
                String::from_utf8_lossy(&self.s[start..self.i]).into_owned(),
            ));
        }
        let name = self.atom()?;
        if self.eat("(") {
            let mut args = Vec::new();
            loop {
                args.push(self.term()?);
                if !self.eat(",") {
                    break;
                }
            }
            self.eat(")").then_some(())?;
            return Some(T::C(name, args));
        }
        Some(T::A(name))
    }
    fn ident(&mut self) -> usize {
        let start = self.i;
        while self
            .s
            .get(self.i)
            .is_some_and(|b| b.is_ascii_alphanumeric() || *b == b'_')
        {
            self.i += 1;
        }
        self.i - start
    }
    fn atom(&mut self) -> Option<String> {
        if self.eat("'") {
            let mut out = Vec::new();
            loop {
                match *self.s.get(self.i)? {
                    b'\\' => {
                        out.push(*self.s.get(self.i + 1)?);
                        self.i += 2;
                    }
                    b'\'' => {
                        self.i += 1;
                        return String::from_utf8(out).ok();
                    }
                    b => {
                        out.push(b);
                        self.i += 1;
                    }
                }
            }
        }
        let c = *self.s.get(self.i)?;
        if c.is_ascii_lowercase() {
            let n = self.ident();
            return Some(String::from_utf8_lossy(&self.s[self.i - n..self.i]).into_owned());
        }
        // symbol-char atoms of the canonical writer (`=`, `<`, `-`, …) up to a delimiter
        let start = self.i;
        while self
            .s
            .get(self.i)
            .is_some_and(|b| b"+-*/\\^<>=~:.?@#&$".contains(b))
        {
            self.i += 1;
        }
        (self.i > start).then(|| String::from_utf8_lossy(&self.s[start..self.i]).into_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Sentence 1 = a formula rule over q0; clause i reads q(i-1)'s key and opens q(i); the last one
    // reads the formula's own head back (`closed`) or a predicate without clauses: `edges` steps
    // from the formula's body to its own sentence.
    fn chain(edges: usize, closed: bool) -> Source {
        let id = |s: usize, dep: &str| format!("'$guideline_id'(product,d,{s},ref(1),[{dep}])");
        let mut text = format!(
            "guideline_cardinality(actual,{},B,na,geq,1) :- q0(actual,A,B), guideline_product(B,na,2,na,C,na).\n",
            id(1, "A")
        );
        for i in 1..edges {
            let next = if i + 1 < edges {
                format!("q{i}(actual,A,_)")
            } else if closed {
                "guideline_cardinality(actual,A,_,na,geq,1)".to_owned()
            } else {
                "nothing(actual,A,_)".to_owned()
            };
            text += &format!("q{}(actual,{},b) :- {next}.\n", i - 1, id(i + 1, "A"));
        }
        Source {
            path: "d.pl".into(),
            doc: "d".into(),
            text,
        }
    }
    fn plant(text: &str) -> Source {
        Source {
            path: "p.pl".into(),
            doc: "p".into(),
            text: text.into(),
        }
    }
    fn line(r: std::result::Result<usize, String>) -> String {
        r.map_or_else(|why| why, |n| format!("ok {n}"))
    }

    // corpus.md Dose arithmetic: the clause's own condition or one under `does not provably`.
    #[test]
    fn a_time_condition_is_found_under_a_negation_too() {
        let unit = "guideline_unit(actual,A,week)";
        for (goal, found) in [
            (unit.to_owned(), true),
            (format!("\\+ {unit}"), true),
            (format!("\\+ (q0(actual,A,B), {unit})"), true),
            (format!("\\+ (q0(actual,A,B), \\+ ({unit}, r(A)))"), true),
            ("\\+ (q0(actual,A,B), r(A))".to_owned(), false),
        ] {
            let text = format!(
                "guideline_cardinality(actual,'$guideline_id'(product,p,1,ref(1),[A]),C,na,geq,1) :- q1(actual,A,B), {goal}, guideline_product(B,na,2,na,C,na).\n"
            );
            let want = match found {
                true => "p.pl:1: a formula condition holds a time quantity",
                false => "ok 1",
            };
            assert_eq!(line(scan(&[plant(&text)])), want, "{goal}");
        }
    }
    #[test]
    fn a_cycle_of_any_length_is_found() {
        for edges in [2, 6, 7, 12, 3000] {
            let steps: Vec<String> = (2..=edges).chain([1]).map(|l| format!("d:{l}")).collect();
            assert_eq!(
                line(scan(&[chain(edges, true)])),
                format!(
                    "d.pl:1: a formula condition reaches its own sentence (:1) through {}",
                    steps.join(" → ")
                ),
                "{edges} edges"
            );
            assert_eq!(line(scan(&[chain(edges, false)])), "ok 1", "{edges} edges");
        }
    }
    // The clauses that close it stand in another document; alone each document passes.
    #[test]
    fn a_cycle_through_another_document_is_found() {
        let whole = chain(7, true).text;
        let (a, b): (Vec<&str>, Vec<&str>) = whole.lines().partition(|l| !l.starts_with("q3("));
        let parts = || [plant(&(a.join("\n") + "\n")), plant(&(b.join("\n") + "\n"))];
        let [first, second] = parts();
        assert_eq!(line(scan(&[first])), "ok 1");
        assert_eq!(line(scan(&[second])), "ok 0");
        assert!(line(scan(&parts())).contains("reaches its own sentence"));
    }
    // A clause whose body hands on a larger term opens a new state each time: the widening ends the
    // search, and a cycle past the growth is still found.
    #[test]
    fn growing_terms_end_the_search() {
        let grow = "q0(actual,'$guideline_id'(product,p,2,ref(1),[A]),W) :- q0(actual,A,s(W)).\n";
        let deep = "q0(actual,'$guideline_id'(product,p,3,ref(1),[A]),s(s(s(s(s(s(s(s(_))))))))) :- guideline_cardinality(actual,A,_,na,geq,1).\n";
        let formula = "guideline_cardinality(actual,'$guideline_id'(product,p,1,ref(1),[A]),B,na,geq,1) :- q0(actual,A,B), guideline_product(B,na,2,na,C,na).\n";
        assert_eq!(line(scan(&[plant(&format!("{formula}{grow}"))])), "ok 1");
        let open = line(scan(&[plant(&format!("{formula}{grow}{deep}"))]));
        assert!(open.contains("reaches its own sentence"), "{open}");
    }
}
