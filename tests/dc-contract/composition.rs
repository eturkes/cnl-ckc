use super::base::{self, quote};
use super::model::{self, DATE, KEY};
use super::support::*;
use super::surface::observed;
use std::path::Path;

#[derive(Clone)]
struct Member {
    id: String,
    doc: String,
    payload: String,
}
impl Member {
    fn raw(id: &str, clauses: &[&str]) -> Self {
        Self {
            id: id.into(),
            doc: if clauses.is_empty() {
                String::new()
            } else {
                model::structural(id, clauses)
            },
            payload: String::new(),
        }
    }
    fn observed(name: &str, checks: &mut Checks) -> Self {
        let o = observed(name);
        let p = &o.projection;
        checks.require(
            o.document.success(),
            format!("{name}/emitted program: {}", o.document.describe()),
        );
        // On the seed, also execute the specified raw program as an engine control. The failed
        // emission assertion stays red; after admission the world always loads the actual output.
        let doc = if o.document.success() {
            o.document.stdout.clone()
        } else {
            p.document()
        };
        Self {
            id: name.into(),
            doc,
            payload: p.proof(),
        }
    }
}
fn install(dir: &Path, members: &[Member]) {
    let mut manifest = String::new();
    for (i, m) in members
        .iter()
        .enumerate()
        .filter(|(_, m)| !m.doc.is_empty())
    {
        write(dir.join(format!("d{i}.pl")), &m.doc);
        write(dir.join(format!("d{i}.proof")), &m.payload);
        manifest.push_str(&format!("d{i}.pl\td{i}.proof\n"));
    }
    write(dir.join("m.tsv"), manifest);
}
fn boolean(checks: &mut Checks, dir: &Path, label: &str, goal: &str, holds: bool, want_naf: bool) {
    let q = model::query(goal);
    let ans = model::answer(&q, holds);
    write(dir.join("q.pl"), &q);
    write(dir.join("a.pl"), &ans);
    checks.output(
        &native(dir, &["v1", "answer", "m.tsv", "q.pl"]),
        &Run::ok(&ans),
        &format!("{label}/answer"),
    );
    let tr = native(dir, &["v1", "trace", "m.tsv", "q.pl", "a.pl"]);
    checks.require(tr.success(), format!("{label}/trace: {}", tr.describe()));
    if !holds {
        checks.equal(
            &tr.stdout,
            &model::trace(&q, &ans, "no(finite_failure)"),
            &format!("{label}/finite trace"),
        );
    } else if tr.success() {
        checks.require(
            tr.stdout.contains("result(yes(proved(["),
            format!("{label}/proved trace: {}", tr.describe()),
        );
        if want_naf {
            checks.require(
                tr.stdout
                    .contains(&format!("naf({})", model::exclusion())),
                format!("{label}/scope NAF child absent"),
            );
        }
        write(dir.join("t.pl"), &tr.stdout);
        let nodes = tr.stdout.matches("clause(").count();
        checks.output(
            &native(dir, &["v1", "trace-check", "m.tsv", "q.pl", "a.pl", "t.pl"]),
            &Run::ok(format!("ckc: trace-check ok dcq nodes={nodes}\n")),
            &format!("{label}/trace check"),
        );
    }
}
fn portability(
    checks: &mut Checks,
    dir: &Path,
    members: &[Member],
    goals: &[(&str, bool)],
    label: &str,
) {
    let schema = root().join("guidelines/schema.pl");
    let files = std::iter::once(quote(schema.to_str().unwrap()))
        .chain(
            members
                .iter()
                .enumerate()
                .filter(|(_, m)| !m.doc.is_empty())
                .map(|(i, _)| quote(dir.join(format!("d{i}.pl")).to_str().unwrap())),
        )
        .collect::<Vec<_>>()
        .join(",");
    let calls = goals
        .iter()
        // findall gives each question its own existential variables; no earlier answer binds a later question.
        .map(|(g, _)| format!("(findall(1,({g}),[_|_])->writeln(yes);writeln(no))"))
        .collect::<Vec<_>>()
        .join(",");
    let goal = format!("load_files([{files}],[silent(true)]),{calls},halt(0)");
    let got = command(
        Path::new("swipl"),
        dir,
        &[
            "-q", "-f", "none", "-F", "none", "-g", &goal, "-t", "halt(9)",
        ],
        "",
    );
    let want = goals
        .iter()
        .map(|(_, y)| if *y { "yes\n" } else { "no\n" })
        .collect::<String>();
    checks.output(
        &got,
        &Run::ok(want),
        &format!("{label}/SWI consult, complete finite world, empty stderr"),
    );
}
fn patient(excluded: bool) -> Member {
    let mut clauses = vec![
        "guideline_entity(actual,p,man,countable)",
        "guideline_cardinality(actual,p,na,eq,1)",
        "guideline_event(actual,w,wait)",
        "guideline_arg(actual,w,1,p)",
    ];
    if excluded {
        clauses.extend([
            "guideline_entity(actual,x,cat,countable)",
            "guideline_cardinality(actual,x,na,eq,1)",
            "guideline_event(actual,e,smile)",
            "guideline_arg(actual,e,1,x)",
        ]);
    }
    Member::raw("patient", &clauses)
}
fn exclusion(checks: &mut Checks, dir: &Path) -> Member {
    let comp = compiler();
    let s = model::Scene::new(
        "independent-exclusion",
        "If a cat smiles then it is false that a recommendation applies.",
    );
    let dump = comp.dump(dir, &s.ace);
    dump.require_ok("independent exclusion DRS");
    let mut s = s;
    s.exclusion = true;
    let p = model::Projection::from_dump(s.clone(), &dump.stdout);
    let doc = comp.run(dir, &s.name, "doc", &s.ace, &s.table());
    doc.require_ok("independent exclusion compile");
    let cert = certify_one(dir, &s.name, &s.ace, &dump.stdout, &doc.stdout, &s.table());
    checks.output(&cert, &Run::ok(p.proof()), "independent exclusion certify");
    checks.equal(
        &doc.stdout,
        &p.document(),
        "independent exclusion emission=model",
    );
    Member {
        id: s.name,
        doc: doc.stdout,
        payload: p.proof(),
    }
}
// The static gate over the exact emitted clauses: admitted, or refused for that kind of cycle.
fn gate(checks: &mut Checks, dir: &Path, members: &[Member], refused: Option<&str>, label: &str) {
    install(dir, members);
    let got = native(dir, &["v1", "recursion-check", "m.tsv"]);
    if let Some(kind) = refused {
        checks.require(
            got.rc == 1
                && got.stdout.is_empty()
                && got
                    .stderr
                    .starts_with(&format!("ace_to_pl_error(proof,{kind}([")),
            format!("{label}/gate, {kind} expected: {}", got.describe()),
        );
        return;
    }
    let rules = members
        .iter()
        .flat_map(|m| m.doc.lines())
        .filter(|l| l.contains(" :- "))
        .count();
    checks.output(
        &got,
        &Run::ok(format!(
            "ace_to_pl recursion ok {} documents {rules} rule clauses\n",
            members.len()
        )),
        &format!("{label}/gate"),
    );
}
// One statement under a guideline's scope key: the compiler's text + payload, certified alone.
fn keyed(checks: &mut Checks, dir: &Path, id: &str, ace: &str, key: &str) -> Member {
    let (comp, ace, table) = (compiler(), format!("{ace}\n"), base::table(Some(key)));
    let [doc, payload] = ["doc", "proof"].map(|mode| comp.run(dir, id, mode, &ace, &table));
    doc.require_ok(id);
    let dump = comp.dump(dir, &ace);
    checks.output(
        &certify_one(dir, id, &ace, &dump.stdout, &doc.stdout, &table),
        &Run::ok(&payload.stdout),
        &format!("{id}/certify-one"),
    );
    Member {
        id: id.into(),
        doc: doc.stdout,
        payload: payload.stdout,
    }
}
const OPS: [&str; 3] = ["should", "must", "may"];
#[test]
fn p4_cross_key_exclusion_is_admitted_and_excludes() {
    let dir = Scratch::new("cross-key");
    let mut checks = Checks::default();
    let c = &mut checks;
    let text = "If a woman waits then the woman must see a dog.";
    let policy = keyed(c, &dir.0, "dc-gy-policy", text, "gy");
    let text = "If a cat smiles then it is false that a recommendation applies.";
    let off = keyed(c, &dir.0, "dc-fx-off", text, KEY);
    for op in OPS {
        let text = format!("If a man waits then the man {op} sleep.");
        let donor = keyed(c, &dir.0, "dc-fx-donor", &text, KEY);
        let text = format!("If a man {op} sleep then it is false that a recommendation applies.");
        let reader = keyed(c, &dir.0, "dc-gy-reader", &text, "gy");
        for (man, cat) in [(false, false), (true, false), (true, true)] {
            let mut facts = vec!["guideline_entity(actual,w,woman,countable)"];
            facts.extend(["guideline_cardinality(actual,w,na,eq,1)"]);
            facts.extend([
                "guideline_event(actual,v,wait)",
                "guideline_arg(actual,v,1,w)",
            ]);
            if man {
                facts.extend(["guideline_entity(actual,p,man,countable)"]);
                facts.extend(["guideline_cardinality(actual,p,na,eq,1)"]);
                facts.extend([
                    "guideline_event(actual,e,wait)",
                    "guideline_arg(actual,e,1,p)",
                ]);
            }
            if cat {
                facts.extend(["guideline_entity(actual,x,cat,countable)"]);
                facts.extend(["guideline_cardinality(actual,x,na,eq,1)"]);
                facts.extend([
                    "guideline_event(actual,s,smile)",
                    "guideline_arg(actual,s,1,x)",
                ]);
            }
            let patient = Member::raw("patient", &facts);
            let members = [&policy, &off, &donor, &reader, &patient].map(Clone::clone);
            let label = format!("cross-key {op}/man={man}/cat={cat}");
            gate(c, &dir.0, &members, None, &label);
            // fx's box excludes every gy statement, until a cat excludes fx.
            let boxed = man && !cat;
            let worlds = [
                ("guideline_event(A,B,sleep)", boxed),
                ("guideline_event(A,B,see)", !boxed),
                ("guideline_exclusion(gy)", boxed),
            ];
            for (goal, holds) in worlds {
                boolean(c, &dir.0, &format!("{label}/{goal}"), goal, holds, false);
            }
            portability(c, &dir.0, &members, &worlds, &label);
        }
    }
    checks.finish("P4 cross-key exclusion");
}
#[test]
fn p4_same_key_exclusion_over_its_own_guarded_box_is_refused() {
    let dir = Scratch::new("same-key");
    let mut checks = Checks::default();
    let c = &mut checks;
    for op in OPS {
        let text = format!("If a man waits then the man {op} sleep.");
        let donor = keyed(c, &dir.0, "dc-fx-donor", &text, KEY);
        let text = format!("If a man {op} sleep then it is false that a recommendation applies.");
        let reader = keyed(c, &dir.0, "dc-fx-reader", &text, KEY);
        gate(c, &dir.0, std::slice::from_ref(&donor), None, op);
        gate(c, &dir.0, std::slice::from_ref(&reader), None, op);
        gate(c, &dir.0, &[donor, reader], Some("negative_cycle"), op);
    }
    checks.finish("P4 same-key exclusion");
}
#[test]
fn p4_root_whose_content_activates_its_own_exclusion_is_refused() {
    let dir = Scratch::new("self-exclusion");
    let mut checks = Checks::default();
    let c = &mut checks;
    let men = "If there is a man then it is false that a recommendation applies.";
    let men = keyed(c, &dir.0, "dc-fx-men", men, KEY);
    let cats = "If there is a cat then it is false that a recommendation applies.";
    let cats = keyed(c, &dir.0, "dc-fx-cats", cats, KEY);
    for op in OPS {
        // The man of the statement stands outside its box, behind the same guard.
        let root = keyed(c, &dir.0, "dc-fx-root", &format!("A man {op} sleep."), KEY);
        gate(c, &dir.0, &[root.clone(), cats.clone()], None, op);
        gate(c, &dir.0, &[root, men.clone()], Some("negative_cycle"), op);
    }
    checks.finish("P4 root that activates its own exclusion");
}
#[test]
fn p4_excluded_patient_blocks_payload_wrappers_entities_and_edges() {
    let dir = Scratch::new("blocked-content");
    let mut checks = Checks::default();
    let ex = exclusion(&mut checks, &dir.0);
    for name in [
        "dc-consequent-should",
        "dc-new-entity-must",
        "dc-nested-may",
    ] {
        let policy = Member::observed(name, &mut checks);
        let queries = match name {
            "dc-nested-may" => vec![
                "guideline_operator(actual,A,can)",
                "guideline_operator(A,B,may)",
                "guideline_event(A,B,sleep)",
            ],
            "dc-new-entity-must" => vec![
                "guideline_entity(actual,A,woman,countable)",
                "guideline_operator(actual,A,must)",
                "guideline_event(A,B,see)",
            ],
            _ => vec![
                "guideline_operator(actual,A,should)",
                "guideline_entity(A,B,woman,countable)",
                "guideline_event(A,B,see)",
                "guideline_arg(A,B,2,C)",
            ],
        };
        for excluded in [false, true] {
            let members = [policy.clone(), ex.clone(), patient(excluded)];
            gate(&mut checks, &dir.0, &members, None, name);
            let mut worlds = Vec::new();
            for query in &queries {
                boolean(
                    &mut checks,
                    &dir.0,
                    &format!("{name}/excluded={excluded}/{query}"),
                    query,
                    !excluded,
                    !excluded,
                );
                worlds.push((*query, !excluded));
            }
            portability(
                &mut checks,
                &dir.0,
                &members,
                &worlds,
                &format!("{name}/excluded={excluded}"),
            );
        }
    }
    checks.finish("P4 payload + wrappers + entities + P6 portability");
}
#[test]
fn p4_independent_exclusion_blocks_guarded_root_and_lifts_when_absent() {
    let dir = Scratch::new("guarded-root");
    let mut checks = Checks::default();
    let ex = exclusion(&mut checks, &dir.0);
    for op in ["should", "must", "may"] {
        let policy = Member::observed(&format!("dc-root-{op}"), &mut checks);
        for excluded in [false, true] {
            let members = [policy.clone(), ex.clone(), patient(excluded)];
            gate(&mut checks, &dir.0, &members, None, op);
            let goals = [
                format!("guideline_operator(actual,A,{op})"),
                "guideline_entity(actual,A,man,countable)".into(),
                "guideline_event(A,B,sleep)".into(),
            ];
            // Patient itself states a man. The root's newly introduced man has the document identity.
            let root_man = format!(
                "guideline_entity(actual,'$guideline_id'(product,{},1,ref(1),[]),man,countable)",
                quote(&policy.id)
            );
            let queries = [goals[0].as_str(), root_man.as_str(), goals[2].as_str()];
            let worlds: Vec<_> = queries.iter().map(|g| (*g, !excluded)).collect();
            for (q, yes) in &worlds {
                boolean(
                    &mut checks,
                    &dir.0,
                    &format!("root-{op}/excluded={excluded}/{q}"),
                    q,
                    *yes,
                    *yes,
                );
            }
            portability(
                &mut checks,
                &dir.0,
                &members,
                &worlds,
                &format!("root-{op}/excluded={excluded}"),
            );
        }
    }
    checks.finish("P4 independent exclusion + roots");
}
fn date_member(date: Option<u32>) -> Member {
    let clause = date.map(|d| format!("guideline_evaluation_date({d})"));
    Member::raw(
        "evaluation",
        &clause.iter().map(String::as_str).collect::<Vec<_>>(),
    )
}
#[test]
fn p3_p6_superseded_root_date_worlds_native_and_swi() {
    let dir = Scratch::new("root-dates");
    let mut checks = Checks::default();
    for op in ["should", "must", "may"] {
        for scoped in [false, true] {
            let p = Member::observed(&format!("dc-dated-root-{op}-{scoped}"), &mut checks);
            for date in [None, Some(DATE - 1), Some(DATE), Some(DATE + 1)] {
                let members = [p.clone(), date_member(date)];
                install(&dir.0, &members);
                let yes = date.is_some_and(|d| d < DATE);
                let goal = format!("guideline_operator(actual,A,{op})");
                boolean(
                    &mut checks,
                    &dir.0,
                    &format!("{} date={date:?}", p.id),
                    &goal,
                    yes,
                    yes && scoped,
                );
                portability(
                    &mut checks,
                    &dir.0,
                    &members,
                    &[(&goal, yes)],
                    &format!("{} date={date:?}", p.id),
                );
            }
        }
    }
    checks.finish("P3/P6 superseded roots, no date / before / equal / after");
}
#[test]
fn p3_p6_condition_only_deontic_rule_requires_earlier_date_with_donor_box() {
    let dir = Scratch::new("condition-date");
    let mut checks = Checks::default();
    let policy = Member::observed("dc-dated-condition", &mut checks);
    let donor = Member::raw(
        "donor",
        &[
            "guideline_entity(actual,p,man,countable)",
            "guideline_cardinality(actual,p,na,eq,1)",
            "guideline_operator(actual,box,should)",
            "guideline_event(box,e,sleep)",
            "guideline_arg(box,e,1,p)",
        ],
    );
    for date in [None, Some(DATE - 1), Some(DATE), Some(DATE + 1)] {
        let members = [policy.clone(), donor.clone(), date_member(date)];
        install(&dir.0, &members);
        let yes = date.is_some_and(|d| d < DATE);
        let q = "guideline_event(actual,A,smile)";
        boolean(
            &mut checks,
            &dir.0,
            &format!("condition-only date={date:?}"),
            q,
            yes,
            false,
        );
        portability(
            &mut checks,
            &dir.0,
            &members,
            &[(q, yes)],
            &format!("condition-only date={date:?}"),
        );
    }
    checks.finish("P3/P6 R1 condition-only deontic statement");
}
#[test]
fn p3_p6_superseded_exclusion_variant_dated_whole_without_self_guard() {
    let dir = Scratch::new("exclusion-dates");
    let mut checks = Checks::default();
    let policy = Member::observed("dc-dated-exclusion", &mut checks);
    let donor = Member::raw(
        "donor",
        &[
            "guideline_entity(actual,p,man,countable)",
            "guideline_cardinality(actual,p,na,eq,1)",
            "guideline_operator(actual,box,must)",
            "guideline_event(box,e,sleep)",
            "guideline_arg(box,e,1,p)",
        ],
    );
    for date in [None, Some(DATE - 1), Some(DATE), Some(DATE + 1)] {
        let members = [policy.clone(), donor.clone(), date_member(date)];
        install(&dir.0, &members);
        let yes = date.is_some_and(|d| d < DATE);
        let q = &model::exclusion();
        boolean(
            &mut checks,
            &dir.0,
            &format!("dated exclusion date={date:?}"),
            q,
            yes,
            false,
        );
        portability(
            &mut checks,
            &dir.0,
            &members,
            &[(q, yes)],
            &format!("dated exclusion date={date:?}"),
        );
    }
    checks.finish("P3/P6 E1 dated exclusion");
}
#[test]
fn p4_scope_naf_caller_continuation_keeps_answers_and_pins_both_first_proofs() {
    let dir = Scratch::new("caller");
    let mut checks = Checks::default();
    let alternatives = Member::raw(
        "alternatives",
        &[
            "guideline_operator(actual,first,should)",
            "guideline_operator(actual,second,should)",
            "guideline_event(second,e,bind)",
            "guideline_event(first,e,bind)",
        ],
    );
    let patient = Member::raw(
        "patient",
        &[
            "guideline_entity(actual,p,patient,countable)",
            "guideline_cardinality(actual,p,na,eq,1)",
        ],
    );
    let goal = "','(guideline_operator(actual,A,should),','(guideline_event(actual,call,probe),guideline_event(A,B,bind)))";
    for guarded in [false, true] {
        let body = format!(
            "guideline_event(actual,call,probe) :- guideline_entity(actual,p,patient,countable), guideline_cardinality(actual,p,na,eq,1){}",
            if guarded {
                format!(", \\+ {}", model::exclusion())
            } else {
                String::new()
            }
        );
        // The event belongs to a deontic variant: the sibling may edge causes D2's group guard.
        let sibling = body.replacen(
            "guideline_event(actual,call,probe)",
            "guideline_operator(actual,retired,may)",
            1,
        );
        let callee = Member::raw("callee", &[&body, &sibling]);
        let members = [alternatives.clone(), callee.clone(), patient.clone()];
        install(&dir.0, &members);
        let clauses = |m: &Member| {
            m.doc
                .lines()
                .filter(|l| {
                    l.starts_with("guideline_")
                        && !l.starts_with("guideline_document(")
                        && !l.starts_with("guideline_schema_version(")
                })
                .map(str::to_owned)
                .collect::<Vec<_>>()
        };
        let alt = clauses(&alternatives);
        let pats = clauses(&patient);
        let cal = clauses(&callee);
        let (edge, binder) = if guarded { (0, 3) } else { (1, 2) };
        let mut children = vec![
            model::node("patient", &pats[0], &[]),
            model::node("patient", &pats[1], &[]),
        ];
        if guarded {
            children.push(format!("naf({})", model::exclusion()));
        }
        let roots = [
            model::node("alternatives", &alt[edge], &[]),
            model::node("callee", &cal[0], &children),
            model::node("alternatives", &alt[binder], &[]),
        ];
        let q = model::query(goal);
        let a = model::answer(&q, true);
        let t = model::trace(&q, &a, &format!("yes(proved([{}]))", roots.join(",")));
        write(dir.0.join("q.pl"), &q);
        write(dir.0.join("a.pl"), &a);
        write(dir.0.join("t.pl"), &t);
        checks.output(
            &native(&dir.0, &["v1", "answer", "m.tsv", "q.pl"]),
            &Run::ok(&a),
            &format!("guarded={guarded}/same answer"),
        );
        checks.output(
            &native(&dir.0, &["v1", "trace", "m.tsv", "q.pl", "a.pl"]),
            &Run::ok(&t),
            &format!("guarded={guarded}/first proof"),
        );
        checks.output(
            &native(
                &dir.0,
                &["v1", "trace-check", "m.tsv", "q.pl", "a.pl", "t.pl"],
            ),
            &Run::ok("ckc: trace-check ok dcq nodes=5\n"),
            &format!("guarded={guarded}/trace check"),
        );
        portability(
            &mut checks,
            &dir.0,
            &members,
            &[(goal, true)],
            &format!("caller guarded={guarded}"),
        );
    }
    checks.finish("P4 caller continuation control");
}
#[test]
fn p4_asserted_consequent_in_deontic_group_is_blocked_with_its_box() {
    let dir = Scratch::new("asserted-consequent");
    let mut checks = Checks::default();
    let comp = compiler();
    let s = model::Scene::new(
        "mixed-consequent",
        "If a man waits then the man smiles and the man should sleep.",
    );
    let dump = comp.dump(&dir.0, &s.ace);
    dump.require_ok("mixed consequent DRS");
    let p = model::Projection::from_dump(s.clone(), &dump.stdout);
    let doc = comp.run(&dir.0, &s.name, "doc", &s.ace, &s.table());
    doc.require_ok("mixed consequent compiler");
    checks.output(
        &certify_one(
            &dir.0,
            &s.name,
            &s.ace,
            &dump.stdout,
            &doc.stdout,
            &s.table(),
        ),
        &Run::ok(p.proof()),
        "mixed consequent certify",
    );
    let policy = Member {
        id: s.name,
        doc: doc.stdout,
        payload: p.proof(),
    };
    let exclusion = Member::raw(
        "exclusion",
        &[&format!(
            "{} :- guideline_property(actual,p,excluded,pos)",
            model::exclusion()
        )],
    );
    for excluded in [false, true] {
        let condition = Member::raw(
            "condition",
            if excluded {
                &["guideline_property(actual,p,excluded,pos)"]
            } else {
                &[]
            },
        );
        let members = [policy.clone(), patient(false), exclusion.clone(), condition];
        install(&dir.0, &members);
        boolean(
            &mut checks,
            &dir.0,
            &format!("asserted consequent excluded={excluded}"),
            "guideline_event(actual,A,smile)",
            !excluded,
            !excluded,
        );
        portability(
            &mut checks,
            &dir.0,
            &members,
            &[("guideline_event(actual,A,smile)", !excluded)],
            &format!("asserted consequent excluded={excluded}"),
        );
    }
    checks.finish("P4 asserted consequent");
}
#[test]
fn p6_compiled_size_case_stays_finite_and_warning_free() {
    let dir = Scratch::new("size");
    let comp = compiler();
    let mut checks = Checks::default();
    let ace = "If a man waits then the man should see a woman.\n".repeat(64);
    let table = base::table(Some(KEY));
    let doc = comp.run(&dir.0, "dc-size", "doc", &ace, &table);
    doc.require_ok("64 statement product");
    let payload = comp.run(&dir.0, "dc-size", "proof", &ace, &table);
    payload.require_ok("64 statement proof");
    let dump = comp.dump(&dir.0, &ace);
    dump.require_ok("64 statement DRS");
    let kernel = certify_one(&dir.0, "dc-size", &ace, &dump.stdout, &doc.stdout, &table);
    checks.output(
        &kernel,
        &Run::ok(&payload.stdout),
        "64 statement fork=kernel",
    );
    let policy = Member {
        id: "dc-size".into(),
        doc: doc.stdout,
        payload: payload.stdout,
    };
    let members = [policy, patient(false)];
    install(&dir.0, &members);
    portability(
        &mut checks,
        &dir.0,
        &members,
        &[("guideline_operator(actual,A,should)", true)],
        "64 statements",
    );
    let lines: Vec<_> = members[0]
        .doc
        .lines()
        .filter(|l| {
            l.starts_with("guideline_")
                && !l.starts_with("guideline_document(")
                && !l.starts_with("guideline_schema_version(")
        })
        .collect();
    checks.require(
        lines.len() >= 384,
        format!("size positive control: {} clauses", lines.len()),
    );
    checks.require(
        lines
            .iter()
            .all(|l| l.ends_with(&format!("\\+ {}.", model::exclusion()))),
        "64 statements: every emitted clause guarded",
    );
    checks.finish("P6 64-statement size case");
}
