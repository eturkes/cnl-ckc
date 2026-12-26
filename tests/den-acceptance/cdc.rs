// CDC's printed bodies are flat positive records, comparison calls and a final
// exclusion guard. Keep the reader narrow: another shape needs its own witness.
use super::*;
use std::collections::{BTreeMap, BTreeSet};

#[test]
fn p0_samples_recompile_certify_and_replay() {
    let s = Scene::new("samples");
    s.file("lex", text(fixture().join("lexicon.ulex")));
    s.file("table", text(fixture().join("vocabulary.tsv")));
    let mut checks = Checks::new("CDC samples");
    for suffix in ["rec01", "rec05-imp22", "s37-13"] {
        let id = format!("cdc2022-opioid-{suffix}");
        let ace = text(fixture().join(format!("ace/{id}.ace")));
        let pl = s.certified(&id, "doc", &ace);
        let pinned = text(fixture().join(format!("pl/{id}.pl")));
        // An external compiler can precede the corpus migration. Compare
        // against those older pins modulo exactly the D3 additions. In the
        // suite's own repository the products must match byte for byte.
        let comparable = if root() != repo() && !pinned.contains(DECL) {
            let mut bare = String::new();
            for line in pl
                .replace(DECL, "")
                .lines()
                .filter(|l| !l.starts_with("guideline_extent("))
            {
                if let Some((head, body)) = line.split_once(" :- ") {
                    let body = body
                        .strip_suffix('.')
                        .unwrap()
                        .split(", ")
                        .filter(|g| !g.starts_with("guideline_extent("))
                        .collect::<Vec<_>>()
                        .join(", ");
                    writeln!(bare, "{head} :- {body}.").unwrap();
                } else {
                    writeln!(bare, "{line}").unwrap();
                }
            }
            bare
        } else {
            pl.clone()
        };
        checks.require(
            pinned == comparable,
            format!("{id}: {}", difference(&pinned, &comparable)),
        );
        checks.require(
            pl.contains(DECL) && pl.contains("guideline_extent("),
            format!("{id}: missing extent"),
        );
        let payload = text(s.path().join(format!("{id}.proof")));
        checks.require(
            payload.contains("guideline_extent("),
            format!("{id}: missing extent witness"),
        );
    }
    checks.finish();
}

fn patient(body: &str) -> Option<(String, String)> {
    let mut records = Vec::new();
    let mut values = BTreeMap::new();
    let mut boxes = BTreeMap::new();
    for goal in body.split(", ") {
        if goal.starts_with(r"\+ guideline_exclusion(") {
            continue;
        }
        let (name, arguments) = goal.strip_suffix(')').unwrap().split_once('(').unwrap();
        let args = arguments.split(',').collect::<Vec<_>>();
        match (name, args.as_slice()) {
            ("guideline_operator", [outer, inner, op]) => {
                boxes.insert(*inner, (*outer, *op));
            }
            ("guideline_satisfies", ["exactly", date, "less", cut]) => {
                values.insert(*date, (cut.parse::<u32>().unwrap() - 1).to_string());
                continue;
            }
            ("guideline_satisfies", [op, n, "geq", k]) => {
                values.insert(*op, "exactly".to_owned());
                values.insert(*n, k.to_string());
                continue;
            }
            ("guideline_satisfies", _) => panic!("new CDC comparison: {goal}"),
            ("guideline_extent", _) => continue,
            _ => {}
        }
        assert!(
            !arguments.contains(['(', ')']) && !args.contains(&"_"),
            "{goal}"
        );
        records.push((name, args));
    }
    let value = |v: &str| {
        values.get(v).cloned().unwrap_or_else(|| {
            if v.starts_with(char::is_uppercase) {
                format!("person{v}")
            } else {
                v.into()
            }
        })
    };
    let mut extents = Vec::new();
    for inner in boxes.keys() {
        let (mut odd, mut at) = (false, *inner);
        while at != "actual" {
            let (parent, op) = boxes[at];
            odd ^= op == "-";
            at = parent;
        }
        if odd {
            let count = records.iter().filter(|(_, args)| args[0] == *inner).count();
            assert!(count > 0);
            extents.push(format!("guideline_extent({},{count})", value(inner)));
        }
    }
    if extents.is_empty() {
        return None;
    }
    let facts = records
        .into_iter()
        .map(|(name, args)| {
            let args = args.into_iter().map(value).collect::<Vec<_>>().join(",");
            format!("{name}({args})")
        })
        .collect::<Vec<_>>()
        .join(",");
    Some((facts, extents.join(",")))
}

#[test]
fn p1_cdc_each_clause_on_its_own_facts_and_without_extent() {
    let s = Scene::new("cdc");
    s.file("lex", text(fixture().join("lexicon.ulex")));
    s.file("table", text(fixture().join("vocabulary.tsv")));
    let mut cases = String::new();
    let mut ids = BTreeSet::new();
    let mut extent_heads = 0;
    for file in fs::read_dir(fixture().join("pl")).unwrap() {
        let path = file.unwrap().path();
        // Use the printed corpus only to find the inputs, then grade fresh clauses.
        let pinned = text(&path);
        if !pinned.lines().any(|line| {
            line.split_once(" :- ")
                .is_some_and(|(_, b)| b.contains("guideline_operator(") && b.contains(",-)"))
        }) {
            continue;
        }
        let name = path.file_stem().unwrap().to_str().unwrap();
        let ace = text(fixture().join(format!("ace/{name}.ace")));
        let doc = ok(s.emit(name, "doc", &ace));
        for (i, line) in doc.lines().enumerate() {
            let Some((head, body)) = line.strip_suffix('.').and_then(|s| s.split_once(" :- "))
            else {
                continue;
            };
            if !body.contains("guideline_operator(") || !body.contains(",-)") {
                continue;
            }
            let (facts, extents) = patient(body).unwrap();
            let id = format!("{}:{}", path.file_name().unwrap().to_str().unwrap(), i + 1);
            writeln!(cases, "case('{id}',{head},({body}),[{facts}],[{extents}]).").unwrap();
            assert!(ids.insert(id));
            extent_heads += usize::from(head.starts_with("guideline_extent("));
        }
    }
    let originals = ids.len() - extent_heads;
    assert!(originals >= 470, "only {originals} original denied clauses");
    s.file("cases", cases);
    // Rename the head predicate only: no other rule, sibling or patient can
    // supply the answer, even when the target predicate occurs in the body.
    let goal=consult_goal(s.path(),&[root().join("guidelines/schema.pl")],
        "dynamic(guideline_exclusion/1),dynamic(guideline_extent/2),open(cases,read,S),repeat,read(S,C),
         (C==end_of_file -> close(S),halt ; C=case(N,H,B,F,E),
           assertz((probe(H):-B),R),maplist(assertz,F,Fs),maplist(assertz,E,Es),
           (once(probe(X)),ground(X) -> true ; writeln(missed(N))),maplist(erase,Es),
           (probe(_) -> writeln(unsealed(N)) ; true),maplist(erase,Fs),erase(R),writeln(N),fail)");
    let rows = swi(s.path(), &goal);
    let failures = rows.lines().filter(|s| !ids.remove(*s)).collect::<Vec<_>>();
    eprintln!(
        "{originals} original + {extent_heads} extent clauses x2, {} missed with facts, {} fired without extent",
        rows.matches("missed(").count(),
        rows.matches("unsealed(").count()
    );
    assert!(
        ids.is_empty() && failures.is_empty(),
        "missing: {ids:?}, first failures: {:?}",
        failures.iter().take(5).collect::<Vec<_>>()
    );
}
