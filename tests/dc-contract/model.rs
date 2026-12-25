// DC oracle = DRS variants + source flags; no compiler result enters projection or witnesses.
use super::base::{self, Goal, Product, Term, a, c, parse, quote, split, v};
use super::support::sha;
use super::{binding_first, singletons};
use std::collections::BTreeMap;

pub use super::base::KEY;
/// The record that an exclusion derives, as the compiler writes it.
pub fn exclusion() -> String {
    c("guideline_exclusion", vec![a(KEY)]).render()
}
pub const DATE: u32 = 20221229;
pub const URL: &str = "https://example.org/replacement";
pub const CITATION: &str = "Replacement guidance";
#[derive(Clone, Debug)]
pub struct Scene {
    pub name: String,
    pub ace: String,
    pub scoped: bool,
    pub dated: bool,
    pub exclusion: bool,
    pub changed: bool,
}
impl Scene {
    pub fn new(name: &str, ace: &str) -> Self {
        Self {
            name: format!("dc-{name}"),
            ace: format!("{}\n", ace.trim_end()),
            scoped: true,
            dated: false,
            exclusion: false,
            changed: true,
        }
    }
    pub fn table(&self) -> String {
        let mut t = base::table(self.scoped.then_some(KEY));
        if self.dated {
            t.push_str(&format!(
                "supersession\t{}\t{DATE} {URL} {CITATION}\n",
                self.name
            ));
        }
        t
    }
    pub fn unscoped(&self) -> Self {
        Self {
            scoped: false,
            ..self.clone()
        }
    }
}
pub fn scene(shape: &str, op: &str) -> Scene {
    let template = match shape {
        "condition" => "If a man @op@ sleep then the man smiles.",
        "negated" => "If a man waits then it is false that the man @op@ sleep.",
        "root" => "A man @op@ sleep.",
        "condition-can" => "If it is possible that a man @op@ sleep then a woman waits.",
        "negated-can" => {
            "If a man waits then it is possible that it is false that the man @op@ sleep."
        }
        "negative-can" => {
            "If a man waits then it is false that it is possible that the man @op@ sleep."
        }
        "root-can" => "It is possible that a man @op@ sleep.",
        "condition-negative" => "If a man @op@ sleep then it is false that the man must wait.",
        "curried" => "If a man waits then if the man @op@ sleep then the man smiles.",
        "mixed-arms" => "If a man @op@ sleep or a woman waits then a dog sees a cat.",
        "exclusion" => "If a man @op@ sleep then it is false that a recommendation applies.",
        "consequent" => "If a man waits then the man @op@ see a woman.",
        "new-entity" => "If a man waits then a woman @op@ see the man.",
        "nested" => "If a man waits then it is possible that the man @op@ sleep.",
        "split" => "If a man waits or a woman smiles then a dog @op@ see a cat.",
        "nondeontic" => "If a man waits then the man can sleep.",
        "asserted" => "If a man waits then a woman smiles.",
        _ => panic!("scene {shape}"),
    };
    let mut s = Scene::new(&format!("{shape}-{op}"), &template.replace("@op@", op));
    s.exclusion = shape == "exclusion";
    s.changed = !matches!(shape, "nondeontic" | "asserted");
    s
}
pub fn scenes() -> Vec<Scene> {
    let mut out = Vec::new();
    for op in ["should", "must", "may"] {
        for shape in [
            "condition",
            "negated",
            "root",
            "condition-can",
            "negated-can",
            "negative-can",
            "root-can",
            "condition-negative",
            "curried",
            "mixed-arms",
            "exclusion",
            "consequent",
            "new-entity",
            "nested",
            "split",
        ] {
            out.push(scene(shape, op));
        }
        for scoped in [false, true] {
            let mut s = scene("root", op);
            s.scoped = scoped;
            s.dated = true;
            s.name = format!("dc-dated-root-{op}-{scoped}");
            out.push(s);
        }
    }
    for shape in ["nondeontic", "asserted"] {
        let mut s = scene(shape, "can");
        s.changed = false;
        out.push(s.clone());
        s.name.push_str("-dated");
        s.dated = true;
        out.push(s);
    }
    let mut condition = scene("condition", "should").unscoped();
    condition.name = "dc-dated-condition".into();
    condition.dated = true;
    out.push(condition);
    let mut exclusion = scene("exclusion", "must");
    exclusion.name = "dc-dated-exclusion".into();
    exclusion.dated = true;
    out.push(exclusion);
    let mut rule = scene("consequent", "should").unscoped();
    rule.name = "dc-dated-rule-control".into();
    rule.dated = true;
    rule.changed = false;
    out.push(rule);
    out
}
pub fn deontic(g: &base::Group) -> bool {
    let edge = |t: &Term| {
        t.name() == "guideline_operator" && ["should", "must", "may"].contains(&t.args()[2].name())
    };
    g.heads.iter().any(edge) || g.body.iter().any(|b| matches!(b, Goal::Pos(t) if edge(t)))
}
#[derive(Clone, Debug)]
pub struct Clause {
    pub head: Term,
    pub goals: Vec<Goal>,
}
pub fn clause(line: &str) -> Clause {
    let text = line.trim_end_matches('.');
    let (h, body) = text.split_once(" :- ").unwrap_or((text, ""));
    Clause {
        head: parse(h),
        goals: split(body)
            .into_iter()
            .map(|g| {
                if let Some(x) = g.strip_prefix("\\+ ") {
                    let inner = x
                        .strip_prefix('(')
                        .and_then(|x| x.strip_suffix(')'))
                        .unwrap_or(x);
                    Goal::Naf(split(inner).into_iter().map(parse).collect())
                } else {
                    Goal::Pos(parse(g))
                }
            })
            .collect(),
    }
}
impl Clause {
    pub fn render(&self) -> String {
        let mut vars = BTreeMap::new();
        let head = self.head.text(&mut vars);
        let body = self
            .goals
            .iter()
            .map(|g| g.text(&mut vars))
            .collect::<Vec<_>>()
            .join(", ");
        singletons::anonymize(&format!(
            "{head}{}.\n",
            if body.is_empty() {
                String::new()
            } else {
                format!(" :- {body}")
            }
        ))
    }
    pub fn guard(&self) -> bool {
        matches!(self.goals.last(), Some(Goal::Naf(xs)) if xs == &vec![c("guideline_exclusion",vec![a(KEY)])])
    }
}
#[derive(Clone)]
pub struct Projection {
    pub scene: Scene,
    pub source: Product,
}
impl Projection {
    pub fn from_dump(scene: Scene, dump: &str) -> Self {
        let source = Product::from_dump(&scene.name, &scene.ace, dump, true);
        Self { scene, source }
    }
    pub fn groups(&self) -> Vec<Vec<Clause>> {
        self.source
            .groups
            .iter()
            .map(|g| {
                let one = Product {
                    groups: vec![g.clone()],
                    ..self.source.clone()
                };
                // BF precedes both post-passes. Append date then scope after ordering.
                let raw = binding_first::document(&one.clauses(None, false));
                let mut clauses: Vec<_> = raw.lines().map(clause).collect();
                if self.scene.exclusion && self.scene.scoped {
                    let goals = clauses[0].goals.clone();
                    clauses.push(Clause {
                        head: c("guideline_exclusion", vec![a(KEY)]),
                        goals,
                    });
                }
                if deontic(g) {
                    for cl in &mut clauses {
                        if self.scene.dated {
                            cl.goals.extend([
                                Goal::Pos(c("guideline_evaluation_date", vec![v("DCDate")])),
                                Goal::Pos(c(
                                    "guideline_satisfies",
                                    vec![
                                        a("exactly"),
                                        v("DCDate"),
                                        a("less"),
                                        a(&DATE.to_string()),
                                    ],
                                )),
                            ]);
                        }
                        if self.scene.scoped && !self.scene.exclusion {
                            cl.goals
                                .push(Goal::Naf(vec![c("guideline_exclusion", vec![a(KEY)])]));
                        }
                    }
                }
                clauses
            })
            .collect()
    }
    pub fn document(&self) -> String {
        let s = &self.scene;
        // The old scene oracle supplies records + source hashes; DC owns every clause below.
        let baseline = self.source.document(None, false);
        let mut out: String = baseline
            .split_inclusive('\n')
            .take_while(|l| !l.starts_with("% S1:"))
            .collect();
        out = out.replacen(
            &format!("vocabulary(sha256({}))", quote(&sha(base::table(None)))),
            &format!("vocabulary(sha256({}))", quote(&sha(s.table()))),
            1,
        );
        out.push_str(&format!("% S1: {}\n", s.ace.trim_end()));
        for group in self.groups() {
            for cl in group {
                out.push_str(&cl.render());
            }
        }
        if s.dated {
            out.push_str(&format!(
                "guideline_supersession({},1,source({},{}),{DATE}).\n",
                quote(&s.name),
                quote(CITATION),
                quote(URL)
            ));
        }
        out
    }
    pub fn proof(&self) -> String {
        let mut out = String::new();
        for (i, g) in self.source.groups.iter().enumerate() {
            let one = Product {
                groups: vec![g.clone()],
                ..self.source.clone()
            };
            let payload = binding_first::document(&one.proof(None, false));
            let Term::C(n, mut fields) = parse(payload.trim().trim_end_matches('.')) else {
                panic!("proof")
            };
            if self.scene.exclusion && self.scene.scoped {
                let Term::C(_, xs) = &mut fields[4] else {
                    panic!("prove")
                };
                let Term::L(hs) = &mut xs[0] else {
                    panic!("heads")
                };
                hs.push(c("guideline_exclusion", vec![a(KEY)]));
            }
            if self.scene.dated && deontic(g) {
                let Term::C(_, xs) = &mut fields[3] else {
                    panic!("witness")
                };
                let Term::L(facts) = &mut xs[0] else {
                    panic!("facts")
                };
                facts.push(c(
                    "guideline_evaluation_date",
                    vec![a(&(DATE - 1).to_string())],
                ));
            }
            assert_eq!(fields[2], c("variant", vec![a(&(i + 1).to_string())]));
            out.push_str(&format!("{}.\n", c(&n, fields).render()));
        }
        out
    }
    pub fn unscoped(&self) -> Self {
        Self {
            scene: self.scene.unscoped(),
            source: self.source.clone(),
        }
    }
}
// Every `_` is a fresh variable; restore its numbered letter before removing a guard.
pub fn letterify(line: &str) -> String {
    let (mut out, mut vars, mut i, mut quoted) = (String::new(), BTreeMap::new(), 0, false);
    let b = line.as_bytes();
    while i < b.len() {
        let ch = b[i];
        if quoted {
            out.push(char::from(ch));
            if ch == b'\\' && i + 1 < b.len() {
                i += 1;
                out.push(char::from(b[i]));
            } else if ch == b'\'' {
                quoted = false;
            }
            i += 1;
        } else if ch == b'\'' {
            quoted = true;
            out.push('\'');
            i += 1;
        } else if ch.is_ascii_alphanumeric() || ch == b'_' {
            let start = i;
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
                i += 1;
            }
            let token = &line[start..i];
            if ch.is_ascii_uppercase() || ch == b'_' {
                let key = if token == "_" {
                    format!("_at_{start}")
                } else {
                    token.into()
                };
                let next = vars.len();
                let n = *vars.entry(key).or_insert(next);
                let letter = char::from(b'A' + u8::try_from(n % 26).unwrap());
                out.push(letter);
                if n >= 26 {
                    out.push_str(&(n / 26).to_string());
                }
            } else {
                out.push_str(token);
            }
        } else {
            out.push(char::from(ch));
            i += 1;
        }
    }
    out
}
pub fn erase_scope(doc: &str, table: &str, old_table: &str) -> String {
    let mut out = String::new();
    for line in doc.lines() {
        if line.starts_with("guideline_exclusion(") {
            continue;
        }
        if line.starts_with("guideline_")
            && !line.starts_with("guideline_document(")
            && !line.starts_with("guideline_schema_version(")
        {
            let mut cl = clause(&letterify(line));
            cl.goals.retain(|g| !matches!(g, Goal::Naf(xs) if xs.iter().any(|t| t.name() == "guideline_exclusion")));
            out.push_str(&cl.render());
        } else {
            out.push_str(line);
            out.push('\n');
        }
    }
    out.replacen(
        &format!("vocabulary(sha256({}))", quote(&sha(table))),
        &format!("vocabulary(sha256({}))", quote(&sha(old_table))),
        1,
    )
}
pub fn structural(id: &str, clauses: &[&str]) -> String {
    let sentence = if clauses.is_empty() {
        ""
    } else {
        "% S1: A composition fixture.\n"
    };
    format!(
        "% {id}.pl compiled from ACE by ace_to_pl; regenerate via ckc compile; do not edit.\n{}guideline_schema_version(2).\nguideline_document({},ace_sha256({}),ulex(none),vocabulary(none)).\n{sentence}{}",
        base::declarations(),
        quote(id),
        quote(&sha(if clauses.is_empty() {
            ""
        } else {
            "A composition fixture.\n"
        })),
        clauses
            .iter()
            .map(|s| clause(s).render())
            .collect::<String>()
    )
}
pub fn query(goal: &str) -> String {
    format!(
        "% dcq compiled from ACE question by ace_to_pl question mode; do not edit.\n'$guideline_query'(v2,dcq,ace_sha256({}),ulex(none),vocabulary(none)).\n% Q1: Is there a result?\n'$guideline_query_projection'(goal({goal}),answers([])).\n",
        quote(&sha("Is there a result?\n"))
    )
}
pub fn answer(q: &str, yes: bool) -> String {
    format!(
        "% dcq answered against the loaded composition by ckc queries; do not edit.\n'$guideline_answers'(v1,dcq,query_sha256({}),result({})).\n",
        quote(&sha(q)),
        if yes { "yes" } else { "no(finite_failure)" }
    )
}
pub fn trace(q: &str, ans: &str, result: &str) -> String {
    format!(
        "% dcq traced against the loaded composition by ckc queries; do not edit.\n'$guideline_traces'(v1,dcq,query_sha256({}),answers_sha256({}),result({result})).\n",
        quote(&sha(q)),
        quote(&sha(ans))
    )
}
pub fn node(id: &str, line: &str, children: &[String]) -> String {
    let canonical = clause(&letterify(line)).render();
    // Clause digests use the reader's letter form, not its singleton spelling.
    let canonical = letterify(canonical.trim());
    format!(
        "clause(sentence({},1),clause_sha256({}),[{}])",
        quote(id),
        quote(&sha(format!("{canonical}\n"))),
        children.join(",")
    )
}
