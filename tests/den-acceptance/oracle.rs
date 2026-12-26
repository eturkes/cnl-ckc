// P2/P3/P8. Two projections of one description: ACE condition + schematic goal bag.
// Patient facts come from other bags. The oracle matches records, not extents.
use super::*;
use std::collections::BTreeMap;

type Word = &'static str;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Amount(Word, i32, Word);
const OPS: [(Word, Word); 6] = [
    ("eq", ""),
    ("exactly", "exactly "),
    ("geq", "at least "),
    ("greater", "more than "),
    ("leq", "at most "),
    ("less", "less than "),
];
impl Amount {
    fn words(self) -> String {
        let Self(op, n, noun) = self;
        let prefix = OPS.iter().find(|p| p.0 == op).unwrap().1;
        format!("{prefix}{n} {noun}{}", if n == 1 { "" } else { "s" })
    }
    fn scale(self) -> (Word, i32) {
        match self.2 {
            "minute" => ("second", 60),
            "hour" => ("second", 3600),
            "day" => ("second", 86400),
            "week" => ("second", 604800),
            "year" => ("month", 12),
            noun => (noun, 1),
        }
    }
    fn meets(self, stated: Self, odd: bool) -> bool {
        if self.0 == "eq" {
            return self == stated;
        }
        if self.scale().0 != stated.scale().0 {
            return false;
        }
        // A point or a ray lies in a ray iff its finite end lies in it (allow
        // equal open ends) and it cannot extend out through the other end.
        let (a, b) = if odd { (self, stated) } else { (stated, self) };
        let (x, y) = (a.1 * a.scale().1, b.1 * b.scale().1);
        let lower = |q: Self| matches!(q.0, "eq" | "geq" | "greater");
        match b.0 {
            "exactly" => a.0 == "exactly" && x == y,
            "leq" | "less" => !lower(a) && (x < y || (x == y && (b.0 == "leq" || a.0 == "less"))),
            _ => {
                (lower(a) || a.0 == "exactly")
                    && (x > y || (x == y && (b.0 != "greater" || a.0 == "greater")))
            }
        }
    }
}
#[derive(Clone, Debug)]
enum Item {
    Lit(Word, Word),
    // Entity + cardinality (+ unit) forced together by the common referent.
    Object(Word, Amount),
    Edge(Word, Vec<Item>),
}
use Item::*;
fn object(id: Word, noun: Word) -> Item {
    Object(id, Amount("eq", 1, noun))
}
fn extent(items: &[Item]) -> usize {
    items
        .iter()
        .map(|x| match x {
            Object(_, q) => 2 + usize::from(matches!(q.scale().0, "second" | "month")),
            _ => 1,
        })
        .sum()
}
type Bindings = BTreeMap<Word, Word>;
fn unify(map: &mut Bindings, pattern: Word, value: Word) -> bool {
    if pattern.starts_with(char::is_uppercase) {
        *map.entry(pattern).or_insert(value) == value
    } else {
        pattern == value
    }
}
fn cover(goals: &[Item], facts: &[Item], odd: bool, used: u64, bindings: &Bindings) -> bool {
    let Some((first, rest)) = goals.split_first() else {
        return !odd || used.count_ones() as usize == facts.len();
    };
    facts.iter().enumerate().any(|(i, fact)| {
        let bit = 1u64 << i;
        if odd && used & bit != 0 {
            return false;
        }
        let mut b = bindings.clone();
        let fits = match (first, fact) {
            (Lit(k, x), Lit(l, y)) => {
                k == l
                    && x.split(',')
                        .zip(y.split(','))
                        .all(|(s, t)| unify(&mut b, s, t))
            }
            (Object(x, q), Object(y, s)) => q.meets(*s, odd) && unify(&mut b, x, y),
            // The only shared outer referent here is the actor p. Box locals never escape.
            (Edge(op, x), Edge(o, y)) => {
                op == o && cover(x, y, odd ^ (*op == "-"), 0, &Bindings::new())
            }
            _ => false,
        };
        fits && cover(rest, facts, odd, used | bit, &b)
    })
}
fn matches(goal: &Item, statement: &Item) -> bool {
    cover(
        std::slice::from_ref(goal),
        std::slice::from_ref(statement),
        false,
        0,
        &Bindings::new(),
    )
}
fn render(items: &[Item], ctx: &str, odd: bool, out: &mut String) {
    let name = |x: &str| {
        if x.starts_with(char::is_uppercase) {
            format!("{ctx}{x}")
        } else {
            x.into()
        }
    };
    for (i, item) in items.iter().enumerate().rev() {
        match item {
            Lit(k, fields) => {
                let args = fields.split(',').map(name).collect::<Vec<_>>().join(",");
                writeln!(out, "guideline_{k}({ctx},{args}).").unwrap();
            }
            Object(x, q) => {
                let v = name(x);
                let Amount(op, n, noun) = q;
                writeln!(out, "guideline_entity({ctx},{v},{noun},countable).").unwrap();
                writeln!(out, "guideline_cardinality({ctx},{v},na,{op},{n}).").unwrap();
                if matches!(q.scale().0, "second" | "month") {
                    writeln!(out, "guideline_unit({ctx},{v},{noun}).").unwrap();
                }
            }
            Edge(op, bag) => {
                let child = format!("{ctx}c{i}");
                let deny = odd ^ (*op == "-");
                writeln!(out, "guideline_operator({ctx},{child},{op}).").unwrap();
                if deny {
                    writeln!(out, "guideline_extent({child},{}).", extent(bag)).unwrap();
                }
                render(bag, &child, deny, out);
            }
        }
    }
}
pub(super) fn hash(s: &str) -> String {
    let h = compile_run::sha(s.as_bytes());
    if h.as_bytes()[0].is_ascii_digit() {
        format!("'{h}'")
    } else {
        h
    }
}
struct Book {
    s: Scene,
    rules: Vec<(String, Item)>,
    header: String,
    files: Vec<PathBuf>,
}
impl Book {
    fn new(name: &str, rules: Vec<(String, Item)>) -> Self {
        let s = Scene::new(name);
        s.file("table",format!("{TABLE}unit\tsecond\tsecond\nunit\tminute\tminute\nunit\tmonth\tmonth\nunit\tyear\tyear\n"));
        let mut lex = LEX.to_owned();
        let mut ace = String::new();
        for (i, (clause, _)) in rules.iter().enumerate() {
            writeln!(lex, "iv_finsg(hit{i},hit{i}).").unwrap();
            writeln!(ace, "If there is a man and {clause} then the man hit{i}.").unwrap();
        }
        s.file("lex", lex);
        let pl = s.certified("rules", "doc", &ace);
        // Only the transport declarations come from the target: the pre-unit
        // readers reject a document containing even the new declaration.
        let decl = pl
            .split_once('\n')
            .unwrap()
            .1
            .split_once("guideline_document(")
            .unwrap()
            .0;
        let header = format!(
            "% world.pl compiled from ACE by ace_to_pl; regenerate via ckc compile; do not edit.\n{decl}guideline_document(world,ace_sha256({}),ulex(none),vocabulary(none)).\n% S1: A patient.\n",
            hash("A patient.\n")
        );
        hit_query(&s, false);
        let files = s.manifest(&["rules", "world"]);
        Self {
            s,
            rules,
            header,
            files,
        }
    }
    // The dense matrices have exactly one actor in every condition. Give
    // each statement a different one and ask for (actor,hit) pairs, to grade
    // several independent comparisons in one verified model call.
    fn matrix(&self, cases: &[(String, Item)], checks: &mut Checks) {
        hit_query(&self.s, true);
        for group in cases.chunks(6) {
            let mut facts = String::new();
            let mut hits = Vec::new();
            let mut labels = String::new();
            for (n, (words, statement)) in group.iter().enumerate() {
                writeln!(labels, "p{n}: {words}").unwrap();
                for (i, (_, goal)) in self.rules.iter().enumerate() {
                    if matches(goal, statement) {
                        hits.push(format!("p{n},hit{i}"));
                    }
                }
                let mut record = String::new();
                render(
                    std::slice::from_ref(statement),
                    "actual",
                    false,
                    &mut record,
                );
                writeln!(facts, "guideline_entity(actual,p{n},man,countable).").unwrap();
                writeln!(facts, "guideline_cardinality(actual,p{n},na,eq,1).").unwrap();
                facts.push_str(
                    &record
                        .replace("actualc", &format!("w{n}c"))
                        .replace(",p)", &format!(",p{n})")),
                );
            }
            self.write_world(&facts);
            let result = solutions(hits);
            let goal = "findall(sol([P,L]),(guideline_event(actual,E,L),\
                guideline_arg(actual,E,1,P)),Xs),sort(Xs,Ys),writeln(solutions(Ys)),halt";
            self.s.compare(&self.files, goal, &result, checks, &labels);
        }
    }
    fn write_world(&self, facts: &str) {
        let records = facts
            .split_inclusive('\n')
            .filter(|l| self.header.contains(DECL) || !l.starts_with("guideline_extent("))
            .collect::<String>();
        self.s.file("world.pl", format!("{}{records}", self.header));
    }
    fn check(&self, bag: &[Item], label: &str, checks: &mut Checks) {
        let mut hits = Vec::new();
        for (i, (_, goal)) in self.rules.iter().enumerate() {
            if bag.iter().any(|fact| matches(goal, fact)) {
                hits.push(format!("hit{i}"));
            }
        }
        let mut facts = String::from(
            "guideline_entity(actual,p,man,countable).\nguideline_cardinality(actual,p,na,eq,1).\nguideline_entity(actual,other,woman,countable).\nguideline_cardinality(actual,other,na,eq,1).\n",
        );
        render(bag, "actual", false, &mut facts);
        self.write_world(&facts);
        compare_hits(&self.s, &self.files, hits, label, checks);
    }
}

const PATHS: [Word; 8] = [
    "-", "should-", "-should", "-must", "-may", "-can", "--", "---",
];
fn phrase(path: Word, words: &str, items: Vec<Item>) -> (String, Item) {
    let (prefix, ops): (&str, &[Word]) = match path {
        "-" => ("the man does not", &["-"]),
        "should-" => ("it is recommended that the man does not", &["should", "-"]),
        "-should" => ("it is false that the man should", &["-", "should"]),
        "-must" => ("it is false that the man must", &["-", "must"]),
        "-may" => ("it is false that the man may", &["-", "may"]),
        "-can" => ("the man cannot", &["-", "can"]),
        "--" => ("it is false that the man does not", &["-", "-"]),
        "---" => (
            "it is false that it is false that the man does not",
            &["-", "-", "-"],
        ),
        _ => unreachable!(),
    };
    let (last, others) = ops.split_last().unwrap();
    let mut bag = Edge(last, items);
    for op in others.iter().rev() {
        bag = Edge(op, vec![bag]);
    }
    (format!("{prefix} {words}"), bag)
}
fn meal(path: Word, mask: u8) -> (String, Item) {
    let mut bag = vec![
        Lit("event", "E,eat"),
        Lit("arg", "E,1,p"),
        Lit("arg", "E,2,A"),
        object("A", "apple"),
    ];
    let mut words = String::new();
    if mask & 1 != 0 {
        bag.push(Lit("qualifier", "E,manner,carefully"));
        words.push_str("carefully ");
    }
    if mask & 2 != 0 {
        bag.push(Lit("property", "A,red,pos"));
        words.push_str("eat a red apple");
    } else {
        words.push_str("eat an apple");
    }
    if mask & 4 != 0 {
        bag.extend([object("H", "hospital"), Lit("pp", "E,at,H")]);
        words.push_str(" at a hospital");
    }
    if mask & 8 != 0 {
        bag.extend([
            object("B", "pear"),
            Lit("pp", "E,'instead-of',B"),
            Lit("preference", "E,A,B"),
        ]);
        words.push_str(" instead-of a pear");
    }
    if mask & 16 != 0 {
        bag.extend([
            Object("T", Amount("exactly", 2, "day")),
            Lit("pp", "E,for,T"),
            Lit("interval", "E,duration,T,day,none"),
        ]);
        words.push_str(" for exactly 2 days");
    }
    phrase(path, &words, bag)
}
#[test]
fn p2_differential_detail_subsets() {
    let masks = [0, 1, 2, 4, 8, 16, 3, 5, 12, 19, 31];
    let rules = PATHS
        .into_iter()
        .flat_map(|p| masks.map(|m| meal(p, m)))
        .collect();
    let book = Book::new("details", rules);
    let mut checks = Checks::new("sets x polarity");
    let mut cases = Vec::new();
    for p in PATHS {
        for m in masks {
            let (words, statement) = meal(p, m);
            for n in masks {
                assert_eq!(
                    matches(&meal(p, n).1, &statement),
                    if p == "--" { n & m == n } else { m == n },
                    "{p} {n}/{m}"
                );
            }
            cases.push((words, statement));
        }
    }
    book.matrix(&cases, &mut checks);
    checks.finish();
}
#[test]
fn p8_generated_record_bags() {
    let rules = (0..32).map(|m| meal("-", m)).collect();
    let book = Book::new("bags", rules);
    // A wrong link preserves counts and every predicate multiplicity. A second
    // statement must neither lend its missing detail nor absorb the first one's.
    prop::check(16, (0..32u8, 0..32u8, 0..4u8), |(a, b, edit)| {
        let (_, mut first) = meal("-", a);
        let Edge(_, items) = &mut first else {
            unreachable!()
        };
        let other = meal("-", b).1;
        match edit {
            0 => items[1] = Lit("arg", "E,1,other"),
            1 => items.push(Lit("property", "A,green,pos")),
            2 => items.push(Lit("qualifier", "E,force,strongly")),
            _ => items.reverse(),
        }
        let mut checks = Checks::new("generated bags");
        book.check(
            &[first, other],
            &format!("masks={a},{b},edit={edit}"),
            &mut checks,
        );
        checks.finish();
        Ok(())
    });
}
#[test]
fn p8_stated_and_nested_boxes_are_separate() {
    let event = || vec![Lit("event", "E,eat"), Lit("arg", "E,1,p")];
    let mut rules = vec![
        phrase("-", "eat", event()),
        meal("-", 0),
        meal("-", 1),
        meal("-", 4),
        meal("-", 5),
    ];
    for (words, mut bag) in [
        (
            "give a book",
            vec![object("B", "book"), Lit("arg", "E,2,B")],
        ),
        (
            "give a girl a book",
            vec![
                object("G", "girl"),
                object("B", "book"),
                Lit("arg", "E,2,B"),
                Lit("arg", "E,3,G"),
            ],
        ),
    ] {
        bag.extend([Lit("event", "E,give"), Lit("arg", "E,1,p")]);
        rules.push(phrase("-", words, bag));
    }
    for (verb, op) in [("should drink", "should"), ("does not drink", "-")] {
        for place in [false, true] {
            let mut bag = event();
            let mut sub = vec![Lit("event", "F,drink"), Lit("arg", "F,1,p")];
            if place {
                sub.extend([object("H", "hospital"), Lit("pp", "F,at,H")]);
            }
            bag.push(Edge(op, sub));
            rules.push((
                format!(
                    "it is false that the man eats and {verb}{}",
                    if place { " at a hospital" } else { "" }
                ),
                Edge("-", bag),
            ));
        }
    }
    let repeated = vec![
        object("Boy", "boy"),
        object("Girl", "girl"),
        object("Meal", "meal"),
        Lit("event", "X,eat"),
        Lit("arg", "X,1,Boy"),
        Lit("event", "Y,eat"),
        Lit("arg", "Y,1,Girl"),
        Lit("arg", "Y,2,Meal"),
        Lit("event", "Z,see"),
        Lit("arg", "Z,1,Boy"),
        Lit("arg", "Z,2,Girl"),
    ];
    rules.push((
        "it is false that a boy who eats sees a girl who eats a meal".into(),
        Edge("-", repeated.clone()),
    ));
    let book = Book::new("nested", rules);
    let mut checks = Checks::new("independent scopes");
    for (words, item) in &book.rules {
        book.check(std::slice::from_ref(item), words, &mut checks);
    }
    let mut swapped = repeated;
    swapped[4] = Lit("arg", "X,1,Girl");
    swapped[6] = Lit("arg", "Y,1,Boy");
    book.check(
        &[Edge("-", swapped)],
        "same records but wrong eaters",
        &mut checks,
    );
    book.check(
        &[meal("-", 1).1, meal("-", 4).1],
        "split details",
        &mut checks,
    );
    // Shrunk pair (0,1,0): the unqualified event belongs to someone else.
    book.check(
        &[
            Edge(
                "-",
                vec![
                    object("A", "apple"),
                    Lit("event", "E,eat"),
                    Lit("arg", "E,1,other"),
                    Lit("arg", "E,2,A"),
                ],
            ),
            meal("-", 1).1,
        ],
        "wrong actor and qualified event",
        &mut checks,
    );
    let mut bag = event();
    bag.push(Edge(
        "-",
        vec![Lit("event", "D,drink"), Lit("arg", "D,1,p")],
    ));
    bag.push(Lit("qualifier", "E,manner,carefully"));
    book.check(&[Edge("-", bag)], "odd detail beside even box", &mut checks);
    // Same records except that the subject of the embedded event differs.
    book.check(
        &[Edge(
            "-",
            vec![
                Lit("event", "X,eat"),
                Lit("arg", "X,1,p"),
                Edge(
                    "should",
                    vec![Lit("arg", "Y,1,other"), Lit("event", "Y,drink")],
                ),
            ],
        )],
        "unshared actor",
        &mut checks,
    );
    checks.finish();
}
#[test]
fn p3_e6_bound_matrix() {
    let own = |p, q: Amount| {
        phrase(
            p,
            &format!("own {}", q.words()),
            vec![
                Object("Q", q),
                Lit("event", "E,own"),
                Lit("arg", "E,1,p"),
                Lit("arg", "E,2,Q"),
            ],
        )
    };
    let mut cases = Vec::new();
    let mut rules = Vec::new();
    for p in ["-", "--"] {
        for (op, _) in OPS {
            for n in 1..=3 {
                for noun in ["cat", "day"] {
                    let q = Amount(op, n, noun);
                    rules.push(own(p, q));
                    cases.push(own(p, q));
                }
            }
        }
        for q in [
            Amount("geq", 12, "month"),
            Amount("less", 1, "year"),
            Amount("exactly", 1, "year"),
        ] {
            rules.push(own(p, q));
            cases.push(own(p, q));
        }
        for n in [23, 24, 25, 48] {
            cases.push(own(p, Amount("exactly", n, "hour")));
            cases.push(own(p, Amount("greater", n, "hour")));
        }
        for q in [
            Amount("geq", 1, "week"),
            Amount("less", 1, "month"),
            Amount("eq", 24, "hour"),
            Amount("exactly", 1440, "minute"),
            Amount("geq", 86400, "second"),
            Amount("exactly", 12, "month"),
        ] {
            cases.push(own(p, q));
        }
    }
    let book = Book::new("bounds", rules);
    let mut checks = Checks::new("E6 matrix");
    book.matrix(&cases, &mut checks);
    checks.finish();
}

// P1: each pair gets a different actor noun, so another statement in the
// batch cannot supply a missing antecedent. The count is over D2 records.
fn reflexive(table: bool) {
    let mut s = Scene::new(if table { "typed" } else { "bare" });
    let mut cases = vec![
        ("does not eat", 2),
        ("does not eat an apple", 5),
        ("does not give a girl a book", 8),
        ("does not eat a red apple at a hospital", 9),
        ("does not own at most 3 cats", 5),
        ("does not eat a meal that is old and tired", 10),
        ("does not eat a meal that includes a pear", 10),
        ("does not eat 1 tablet with 2 tablets", 8),
        ("cannot eat a meal", 5),
        (
            "does not eat an apple instead-of a pear",
            if table { 9 } else { 8 },
        ),
        (
            "does not wait for at least 3 days",
            if table { 7 } else { 5 },
        ),
        ("is not preferred", if table { 5 } else { 4 }),
        ("is not likely", if table { 5 } else { 4 }),
        (
            "does not eat 2 apples per 1 day",
            if table { 10 } else { 8 },
        ),
        ("does not eat before a meeting", if table { 6 } else { 5 }),
        (
            "does not wait for 2 approximate hours",
            if table { 8 } else { 6 },
        ),
    ];
    if table {
        cases.extend([
            ("does not carefully eat a red apple at a hospital", 10),
            ("does not wait within at most 3 weeks of a visit", 9),
            ("does not eat at an interval of 2 days", 9),
            (
                "does not eat at an interval of 2 days during a window of 1 week of a visit",
                17,
            ),
        ]);
    } else {
        s.table = "-";
        for (words, why) in [
            (
                "carefully eat a red apple at a hospital",
                "modifier_adv(A,carefully,pos)",
            ),
            ("wait within at most 3 weeks of a visit", "relation(A,of,B)"),
            ("eat at an interval of 2 days", "relation(A,of,B)"),
            (
                "eat at an interval of 2 days during a window of 1 week of a visit",
                "relation(A,of,B)",
            ),
        ] {
            for source in [
                format!("A man does not {words}.\n"),
                format!("If a man does not {words} then the man sleeps.\n"),
            ] {
                let out = s.emit("bare", "doc", &source);
                assert!(
                    out.reject("unsupported", Some(&format!("condition_shape({why})"))),
                    "{source}: {}",
                    out.describe()
                );
            }
        }
    }
    let mut lex = LEX.to_owned();
    let mut facts = String::new();
    let mut rules = String::new();
    let mut wanted = Vec::new();
    let mut ns = Vec::new();
    for (i, (verb, n)) in cases.iter().enumerate() {
        writeln!(facts, "A person{i} {verb}.").unwrap();
        writeln!(rules, "If a person{i} {verb} then the person{i} hit{i}.").unwrap();
        if verb.starts_with("cannot") {
            ns.push(1);
        }
        ns.push(*n);
    }
    for path in ["should-", "-should", "-must", "-may", "--", "---"] {
        let i = rules.lines().count();
        let (clause, _) = meal(path, 2);
        let clause = clause.replace("the man", &format!("the person{i}"));
        let mut statement = clause.clone();
        statement[..1].make_ascii_uppercase();
        writeln!(facts, "There is a person{i}.\n{statement}.").unwrap();
        writeln!(
            rules,
            "If there is a person{i} and {clause} then the person{i} hit{i}."
        )
        .unwrap();
        if path != "should-" {
            ns.push(1);
        }
        if path != "--" {
            ns.push(6);
        }
    }
    for i in 0..rules.lines().count() {
        writeln!(
            lex,
            "noun_sg(person{i},person{i},neutr).\niv_finsg(hit{i},hit{i})."
        )
        .unwrap();
        wanted.push(format!("hit{i}"));
    }
    s.file("lex", lex);
    let world = s.certified("world", "doc", &facts);
    let pl = s.certified("rules", "doc", &rules);
    let files = s.manifest(&["rules", "world"]);
    let mut checks = Checks::new("reflexive");
    let counts = world
        .lines()
        .filter(|l| l.starts_with("guideline_extent("))
        .map(|l| {
            l.rsplit_once(',')
                .unwrap()
                .1
                .strip_suffix(").")
                .unwrap()
                .parse::<usize>()
                .unwrap()
        })
        .collect::<Vec<_>>();
    checks.require(
        counts == ns,
        format!("fact extents {counts:?}, expected {ns:?}"),
    );
    checks.require(
        pl.matches("guideline_extent(").count() == ns.len() * 2,
        "two sibling heads per rule",
    );
    checks.require(
        text(s.path().join("rules.proof"))
            .matches("guideline_extent(")
            .count()
            == ns.len(),
        "one extent witness per denied box",
    );
    hit_query(&s, false);
    compare_hits(&s, &files, wanted, "own words", &mut checks);
    checks.finish();
}
#[test]
fn p1_reflexive_table() {
    reflexive(true);
}
#[test]
fn p1_reflexive_bare() {
    reflexive(false);
}

fn hit_query(s: &Scene, actor: bool) {
    let (question, goal, answers) = if actor {
        (
            "Who does what?",
            "','(guideline_event(actual,A,B),guideline_arg(actual,A,1,C))",
            "answer(C,wh(who)),answer(B,wh(what))",
        )
    } else {
        (
            "What happens?",
            "guideline_event(actual,A,B)",
            "answer(B,wh(what))",
        )
    };
    let digest = hash(&format!("{question}\n"));
    let projection = format!(
        "% hits compiled from ACE question by ace_to_pl question mode; do not edit.\n\
        '$guideline_query'(v2,hits,ace_sha256({digest}),ulex(none),vocabulary(none)).\n\
        % Q1: {question}\n\
        '$guideline_query_projection'(goal({goal}),answers([{answers}])).\n"
    );
    s.file("q.pl", projection);
}
fn solutions(mut hits: Vec<String>) -> String {
    // Sort atoms, not rendered terms (hit1 precedes hit10).
    hits.sort();
    let rows = hits
        .iter()
        .map(|h| format!("sol([{h}])"))
        .collect::<Vec<_>>()
        .join(",");
    format!("solutions([{rows}])")
}
fn compare_hits(s: &Scene, files: &[PathBuf], hits: Vec<String>, label: &str, checks: &mut Checks) {
    s.compare(
        files,
        "findall(sol([L]),guideline_event(actual,_,L),Xs),sort(Xs,Ys),writeln(solutions(Ys)),halt",
        &solutions(hits),
        checks,
        label,
    );
}
