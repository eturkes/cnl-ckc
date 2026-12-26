// rvk E6: a cell decomposition of the dense line, independent of the emitted built-ins.
use super::*;
use compile_run::sha;
use std::fmt::Write;

const BOUNDS: [(&str, &str); 6] = [
    ("exactly", "exactly "),
    ("geq", "at least "),
    ("greater", "more than "),
    ("leq", "at most "),
    ("less", "less than "),
    ("eq", ""),
];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Bound(&'static str, i32);
impl Bound {
    fn contains(self, twice: i32) -> bool {
        let endpoint = 2 * self.1;
        match self.0 {
            "exactly" => twice == endpoint,
            "geq" | "eq" => twice >= endpoint,
            "greater" => twice > endpoint,
            "leq" => twice <= endpoint,
            "less" => twice < endpoint,
            _ => unreachable!(),
        }
    }
    fn implies(self, other: Self) -> bool {
        // Endpoints, the midpoint and a point in each unbounded interval suffice:
        // membership cannot change inside any open cell between consecutive endpoints.
        let (x, y) = (self.1, other.1);
        [2 * x, 2 * y, x + y, 2 * x.min(y) - 1, 2 * x.max(y) + 1]
            .into_iter()
            .all(|t| !self.contains(t) || other.contains(t))
    }
}
fn bounds() -> impl Iterator<Item = Bound> {
    BOUNDS
        .into_iter()
        .flat_map(|(op, _)| (1..=3).map(move |n| Bound(op, n)))
}
fn rules(unit: &str) -> (String, String) {
    let mut ace = String::new();
    let mut lex = String::new();
    for (i, Bound(_, n)) in bounds().enumerate() {
        let b = format!(
            "{}{n} {unit}{}",
            BOUNDS[i / 3].1,
            if n == 1 { "" } else { "s" }
        );
        for (which, condition) in [
            ("positive", format!("a man owns {b}")),
            ("negative", format!("a man does not own {b}")),
            (
                "twice",
                format!("there is a man and it is false that the man does not own {b}"),
            ),
            ("naf", format!("a man does not provably own {b}")),
            ("split", format!("a man does not own {b} or sees {b}")),
        ] {
            writeln!(ace, "If {condition} then the man {which}{i}.").unwrap();
            writeln!(lex, "iv_finsg({which}{i},{which}{i}).").unwrap();
        }
    }
    (ace, lex)
}
#[derive(Clone, Copy, Debug)]
struct World {
    verb: &'static str,
    depth: usize,
    unit: &'static str,
    stated: Bound,
}
impl World {
    fn facts(self) -> String {
        // Borrow only the protocol's constant declaration block, never a rule or a witness.
        let declarations = include_str!("../certify-one/doc/pl.txt.in")
            .split_once('\n')
            .unwrap()
            .1
            .split_once("guideline_document(")
            .unwrap()
            .0;
        let digest = hash("A patient.\n");
        let mut out = format!(
            "% world.pl compiled from ACE by ace_to_pl; regenerate via ckc compile; do not edit.\n{declarations}guideline_document(world,ace_sha256({digest}),ulex(none),vocabulary(none)).\n% S1: A patient.\nguideline_entity(actual,p,man,countable).\nguideline_cardinality(actual,p,na,eq,1).\n"
        );
        // The box under one negation states its records (contract den D2): the inner edge or the content.
        let timed = usize::from(self.unit != "cat");
        let records = [0, 5 + timed, 1][self.depth];
        let mut c = "actual";
        for inner in ["first", "second"].into_iter().take(self.depth) {
            writeln!(out, "guideline_operator({c},{inner},-).").unwrap();
            c = inner;
        }
        if records > 0 {
            writeln!(out, "guideline_extent(first,{records}).").unwrap();
        }
        let Bound(op, n) = self.stated;
        let u = self.unit;
        writeln!(
            out,
            "guideline_entity({c},q,{u},countable).\nguideline_cardinality({c},q,na,{op},{n})."
        )
        .unwrap();
        if u != "cat" {
            writeln!(out, "guideline_unit({c},q,{u}).").unwrap();
        }
        writeln!(
            out,
            "guideline_event({c},a,{}).\nguideline_arg({c},a,1,p).\nguideline_arg({c},a,2,q).",
            self.verb
        )
        .unwrap();
        out
    }
    fn matches(self, bound: Bound) -> bool {
        if self.unit == "month" {
            return false;
        }
        if bound.0 == "eq" {
            return self.unit != "hour" && self.stated == bound;
        }
        let to_hours = if self.unit == "hour" { 24 } else { 1 };
        let test = Bound(bound.0, bound.1 * to_hours);
        if self.depth % 2 == 1 {
            test.implies(self.stated)
        } else {
            self.stated.implies(test)
        }
    }
    fn results(self) -> Vec<String> {
        let mut hits = Vec::new();
        if self.depth == 0 {
            hits.push(self.verb.to_owned());
        }
        for (i, bound) in bounds().enumerate() {
            let hit = self.matches(bound);
            if self.verb == "own" && hit {
                hits.push(format!(
                    "{}{i}",
                    ["positive", "negative", "twice"][self.depth]
                ));
            }
            if self.verb != "own" || self.depth != 0 || !hit {
                hits.push(format!("naf{i}"));
            }
            if hit && (self.verb == "see" || self.depth == 1) {
                hits.push(format!("split{i}"));
            }
        }
        hits.sort();
        hits
    }
}
fn hash(s: &str) -> String {
    let h = sha(s.as_bytes());
    if h.as_bytes()[0].is_ascii_digit() {
        format!("'{h}'")
    } else {
        h
    }
}
fn worlds(unit: &'static str) -> Vec<World> {
    let mut worlds = Vec::new();
    for (verb, depth) in [("own", 0), ("own", 1), ("own", 2), ("see", 0)] {
        worlds.extend(bounds().chain([Bound("geq", 5)]).map(|stated| World {
            verb,
            depth,
            unit,
            stated,
        }));
        if unit == "day" {
            worlds.push(World {
                verb,
                depth,
                unit: "month",
                stated: Bound("geq", 1),
            });
            for stated in [
                Bound("exactly", 48),
                Bound("greater", 23),
                Bound("eq", 24),
                Bound("leq", 49),
            ] {
                worlds.push(World {
                    verb,
                    depth,
                    unit: "hour",
                    stated,
                });
            }
        }
    }
    worlds
}
fn differential(unit: &'static str) {
    // A fresh noun in the head would derive a cardinality inside the NAF search.
    let (ace, lex) = rules(unit);
    let s = Scene::new(unit, TIME, &lex);
    let dir = s.path();
    let pl = s.green("doc", &ace);
    write(&dir.join("rules.pl"), &pl);
    let query = format!(
        "% hits compiled from ACE question by ace_to_pl question mode; do not edit.\n'$guideline_query'(v2,hits,ace_sha256({}),ulex(none),vocabulary(none)).\n% Q1: What happens?\n'$guideline_query_projection'(goal(guideline_event(actual,A,B)),answers([answer(B,wh(what))])).\n",
        hash("What happens?\n")
    );
    write(&dir.join("q.pl"), &query);
    let digest = hash(&query);
    let mut checks = Checks::new("E6 differential");
    let worlds = worlds(unit);
    // One file per patient, never two patients in one composition. v1 answer reads only
    // the clauses, not the payloads; SWI removes one file before it loads the next.
    write(&dir.join("empty"), "");
    for (i, w) in worlds.iter().enumerate() {
        write(&dir.join(format!("world{i}.pl")), w.facts());
        write(
            &dir.join("manifest"),
            format!("rules.pl\tempty\nworld{i}.pl\tempty\n"),
        );
        let answer = ok(native(dir, &["v1", "answer", "manifest", "q.pl"]));
        let sol = w
            .results()
            .iter()
            .map(|x| format!("sol([{x}])"))
            .collect::<Vec<_>>()
            .join(",");
        let expected = format!(
            "% hits answered against the loaded composition by ckc queries; do not edit.\n'$guideline_answers'(v1,hits,query_sha256({digest}),result(solutions([{sol}]))).\n"
        );
        checks.require(
            answer == expected,
            format!("v1 {w:?}: {}", compile_run::difference(&expected, &answer)),
        );
    }
    let goal = consult_goal(
        dir,
        &[root().join("guidelines/schema.pl"), dir.join("rules.pl")],
        &format!(
            "forall(between(0,{},N),(format(atom(F),'world~d.pl',[N]),consult(F),findall(L,guideline_event(actual,_,L),Xs),sort(Xs,Ys),writeln(Ys),unload_file(F))),halt",
            worlds.len() - 1
        ),
    );
    let rows = swi(dir, &goal);
    assert_eq!(rows.lines().count(), worlds.len());
    for (w, actual) in worlds.iter().zip(rows.lines()) {
        let expected = format!("[{}]", w.results().join(","));
        checks.require(
            actual == expected,
            format!("SWI {w:?}: expected {expected}, got {actual}"),
        );
    }
    checks.finish();
}
#[test]
fn p2_dense_sets_count() {
    differential("cat");
}
#[test]
fn p2_dense_sets_time() {
    differential("day");
}
#[test]
fn p2_modal_paths_questions_and_consequents() {
    let s = Scene::new("modal", TIME, "");
    let mut checks = Checks::new("E6 operators");
    let mut ace = String::new();
    for op in ["can", "should", "must", "may"] {
        writeln!(
            ace,
            "If it is false that a man {op} own at least 2 cats then a dog sleeps."
        )
        .unwrap();
        writeln!(ace, "If a man {op} own at least 2 cats then a dog sleeps.").unwrap();
    }
    let pl = s.green("doc", &ace);
    let paths = pl
        .lines()
        .filter(|l| l.starts_with("guideline_event("))
        .collect::<Vec<_>>();
    assert_eq!(paths.len(), 8);
    for (i, clause) in paths.iter().enumerate() {
        let (bindings, call) = clause.split_once("guideline_satisfies(").unwrap();
        let args = call.split_once(')').unwrap().0;
        let reversed = i % 2 == 0;
        let variables = if reversed {
            args.strip_prefix("geq,2,")
        } else {
            args.strip_suffix(",geq,2")
        };
        checks.require(
            variables.is_some_and(|v| bindings.contains(&format!(",na,{v})"))),
            *clause,
        );
    }
    let question = s.green("query", "Does a man own at least 2 cats?\n");
    checks.require(
        question.contains("guideline_satisfies(") && question.contains(",geq,2)"),
        question,
    );
    let negative = s.call("query", "Does a man not own at least 2 cats?\n");
    checks.require(
        refuses(
            &negative,
            "unsupported,query_unsupported(classical_negation,1)",
        ),
        negative.describe(),
    );
    let head = s.green(
        "doc",
        "If a man sleeps then the man does not own at least 2 cats.\n",
    );
    checks.require(
        head.contains(",na,geq,2) :- ") && !head.contains("guideline_satisfies("),
        head,
    );
    checks.finish();
}

#[test]
fn p2_plain_in_bound_slot_means_at_least() {
    let dir = Dir::new("alias");
    let check = |n: i32| {
        let mut goals = Vec::new();
        for (sign, _) in BOUNDS {
            for b in [n - 1, n, n + 1] {
                for op in ["eq", "geq"] {
                    for unit in ["", ",day"] {
                        let g = format!("guideline_satisfies({sign},{n}{unit},{op},{b}{unit})");
                        if Bound(sign, n).implies(Bound("geq", b)) {
                            goals.push(format!("({g} -> true ; writeln(missed({g})))"));
                        } else {
                            goals.push(format!("({g} -> writeln(unexpected({g})) ; true)"));
                        }
                    }
                }
            }
        }
        let goal = consult_goal(
            &dir.0,
            &[root().join("guidelines/schema.pl")],
            &format!("{},writeln(ok),halt", goals.join(",")),
        );
        let rows = swi(&dir.0, &goal);
        proptest::prop_assert_eq!(rows, "ok\n");
        Ok(())
    };
    check(0).unwrap();
    prop::check(12, -1000..=1000i32, check);
}
