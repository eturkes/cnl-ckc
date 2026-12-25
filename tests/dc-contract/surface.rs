use super::base::{self, ULEX};
use super::harness::check;
use super::model::{self, Projection, clause, deontic};
use super::support::*;
use proptest::prelude::*;
use std::collections::BTreeMap;
use std::fs;
use std::sync::Mutex;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Clone)]
pub struct Observation {
    pub projection: Projection,
    pub dump: String,
    pub document: Run,
    pub proof: Run,
    pub unscoped: Run,
}
pub fn observations() -> &'static BTreeMap<String, Observation> {
    static OBS: OnceLock<BTreeMap<String, Observation>> = OnceLock::new();
    OBS.get_or_init(|| {
        let work = Scratch::new("observations");
        let comp = compiler();
        let all = model::scenes();
        let next = AtomicUsize::new(0);
        let found = Mutex::new(BTreeMap::new());
        std::thread::scope(|scope| {
            for worker in 0..4 {
                let (comp, all, next, found, dir) = (
                    &comp,
                    &all,
                    &next,
                    &found,
                    work.0.join(format!("w{worker}")),
                );
                scope.spawn(move || {
                    while let Some(s) = all.get(next.fetch_add(1, Ordering::Relaxed)) {
                        let dump = comp.dump(&dir, &s.ace);
                        dump.require_ok(&format!("{} APE DRS", s.name));
                        assert!(
                            dump.stdout.contains("messages([])."),
                            "{}: {}",
                            s.name,
                            dump.stdout
                        );
                        let projection = Projection::from_dump(s.clone(), &dump.stdout);
                        let document = comp.run(&dir, &s.name, "doc", &s.ace, &s.table());
                        let proof = comp.run(&dir, &s.name, "proof", &s.ace, &s.table());
                        let unscoped =
                            comp.run(&dir, &s.name, "doc", &s.ace, &s.unscoped().table());
                        found.lock().unwrap().insert(
                            s.name.clone(),
                            Observation {
                                projection,
                                dump: dump.stdout,
                                document,
                                proof,
                                unscoped,
                            },
                        );
                    }
                });
            }
        });
        found.into_inner().unwrap()
    })
}
pub fn observed(name: &str) -> &'static Observation {
    &observations()[name]
}
fn compare(c: &mut Checks, o: &Observation) {
    c.output(
        &o.document,
        &Run::ok(o.projection.document()),
        &format!("{}/fork", o.projection.scene.name),
    );
    c.output(
        &o.proof,
        &Run::ok(o.projection.proof()),
        &format!("{}/fork-proof", o.projection.scene.name),
    );
}
fn admission(shape: &str, op: &str) {
    let name = format!("dc-{shape}-{op}");
    let o = observed(&name);
    let p = &o.projection;
    let work = Scratch::new(&name);
    install_root(
        &work.0,
        &name,
        &p.scene.ace,
        Some(&p.document()),
        &p.scene.table(),
    );
    let mut c = Checks::default();
    compare(&mut c, o);
    let compiled = native(&work.0, &["compile", "fx"]);
    c.require(
        compiled.success(),
        format!("{name}/ckc compile fx: {}", compiled.describe()),
    );
    let cert = native(&work.0, &["certify", "fx"]);
    c.output(
        &cert,
        &Run::ok("ckc: certify ok fx 1 documents 0 queries\n"),
        &format!("{name}/ckc certify fx"),
    );
    if compiled.success() {
        c.equal(
            &fs::read_to_string(work.0.join(format!("guidelines/fx/pl/{name}.pl"))).unwrap(),
            &p.document(),
            &format!("{name}/CLI=model"),
        );
    }
    c.finish(&name);
}
macro_rules! admission_tests {
    ($($name:ident => ($shape:literal,$op:literal)),+ $(,)?) => { $(#[test] fn $name() { admission($shape,$op); })+ };
}
admission_tests! {
    p1_condition_should => ("condition","should"),
    p1_condition_must => ("condition","must"),
    p1_condition_may => ("condition","may"),
    p1_negated_should => ("negated","should"),
    p1_negated_must => ("negated","must"),
    p1_negated_may => ("negated","may"),
    p1_root_should => ("root","should"),
    p1_root_must => ("root","must"),
    p1_root_may => ("root","may"),
}
#[test]
fn p1_nested_curried_exclusion_and_retired_probe_success() {
    let mut c = Checks::default();
    let work = Scratch::new("p1-more");
    for o in observations().values().filter(|o| {
        [
            "condition-can",
            "negated-can",
            "negative-can",
            "root-can",
            "condition-negative",
            "curried",
            "mixed-arms",
            "exclusion",
        ]
        .iter()
        .any(|s| o.projection.scene.name.starts_with(&format!("dc-{s}-")))
    }) {
        compare(&mut c, o);
        let p = &o.projection;
        let cert = certify_one(
            &work.0,
            &p.scene.name,
            &p.scene.ace,
            &o.dump,
            &p.document(),
            &p.scene.table(),
        );
        c.output(
            &cert,
            &Run::ok(p.proof()),
            &format!("{}/certify-one", p.scene.name),
        );
    }
    c.finish("P1 nested, curried, exclusion, mixed Horn arms");
}
#[test]
fn p1_public_nested_curried_and_split_scenes_compile_and_certify() {
    let mut checks = Checks::default();
    for op in ["should", "must", "may"] {
        let work = Scratch::new("public-additional");
        let names = [
            "condition-can",
            "negated-can",
            "negative-can",
            "root-can",
            "condition-negative",
            "curried",
            "mixed-arms",
        ]
        .map(|shape| format!("dc-{shape}-{op}"));
        let first = &observed(&names[0]).projection;
        install_root(
            &work.0,
            &first.scene.name,
            &first.scene.ace,
            Some(&first.document()),
            &first.scene.table(),
        );
        for name in &names[1..] {
            let p = &observed(name).projection;
            assert_eq!(p.scene.table(), first.scene.table());
            write(
                work.0.join(format!("guidelines/fx/ace/{name}.ace")),
                &p.scene.ace,
            );
            write(
                work.0.join(format!("guidelines/fx/pl/{name}.pl")),
                p.document(),
            );
        }
        let got = native(&work.0, &["compile", "fx"]);
        checks.require(
            got.success(),
            format!(
                "{op}/public compile nested, curried and mixed Horn arms: {}",
                got.describe()
            ),
        );
        checks.output(
            &native(&work.0, &["certify", "fx"]),
            &Run::ok(format!(
                "ckc: certify ok fx {} documents 0 queries\n",
                names.len()
            )),
            &format!("{op}/public certify nested, curried and mixed Horn arms"),
        );
        if got.success() {
            for name in names {
                checks.equal(
                    &fs::read_to_string(work.0.join(format!("guidelines/fx/pl/{name}.pl")))
                        .unwrap(),
                    &observed(&name).projection.document(),
                    &format!("{name}/public product=model"),
                );
            }
        }
    }
    // Exclusion-with-box public aggregate admission belongs to the TA round (DC D7).
    checks.finish("P1 public additional shapes");
}
#[derive(Clone)]
struct Reject {
    name: &'static str,
    ace: &'static str,
    why: &'static str,
    sentence: usize,
    changed: bool,
}
fn rejects() -> Vec<Reject> {
    vec![
        Reject {
            name: "root",
            ace: "It is false that a recommendation applies.\n",
            why: "root",
            sentence: 1,
            changed: false,
        },
        Reject {
            name: "subject-universal",
            ace: "Every recommendation does not apply to a patient.\n",
            why: "subject",
            sentence: 1,
            changed: false,
        },
        Reject {
            name: "subject-no",
            ace: "No recommendation applies to a patient.\n",
            why: "subject",
            sentence: 1,
            changed: false,
        },
        Reject {
            name: "subject-noun",
            ace: "If a patient sleeps then it is false that an opioid-dosage-recommendation applies to the patient.\n",
            why: "subject",
            sentence: 1,
            changed: false,
        },
        Reject {
            name: "consequent-count",
            ace: "If a patient sleeps then it is false that 2 recommendations apply to the patient.\n",
            why: "consequent",
            sentence: 1,
            changed: false,
        },
        Reject {
            name: "consequent-comparison",
            ace: "If a patient sleeps then it is false that exactly 1 recommendation applies to the patient.\n",
            why: "consequent",
            sentence: 1,
            changed: false,
        },
        Reject {
            name: "consequent-extra",
            ace: "If a patient sleeps then it is false that a recommendation applies and sleeps.\n",
            why: "consequent",
            sentence: 1,
            changed: false,
        },
        Reject {
            name: "consequent-extra-top",
            ace: "If a patient sleeps then the patient waits and it is false that a recommendation applies.\n",
            why: "consequent",
            sentence: 1,
            changed: false,
        },
        Reject {
            name: "consequent-property",
            ace: "If a patient sleeps then it is false that a good recommendation applies to the patient.\n",
            why: "consequent",
            sentence: 1,
            changed: false,
        },
        Reject {
            name: "consequent-transitive",
            ace: "If a patient sleeps then it is false that a recommendation applies the patient.\n",
            why: "consequent",
            sentence: 1,
            changed: false,
        },
        Reject {
            name: "consequent-local",
            ace: "If a patient sleeps then it is false that a recommendation applies to a man.\n",
            why: "consequent",
            sentence: 1,
            changed: false,
        },
        Reject {
            name: "order-two",
            ace: "If a patient sleeps then it is false that a recommendation applies to the patient and it is false that a plan applies to the patient.\n",
            why: "consequent",
            sentence: 1,
            changed: false,
        },
        Reject {
            name: "sentence-two",
            ace: "A man sleeps.\nIt is false that a recommendation applies.\n",
            why: "root",
            sentence: 2,
            changed: false,
        },
        Reject {
            name: "order-condition-subject",
            ace: "If a patient should sleep then it is false that an opioid-dosage-recommendation applies to the patient.\n",
            why: "subject",
            sentence: 1,
            changed: true,
        },
        Reject {
            name: "order-negated-subject",
            ace: "If a patient sleeps then it is false that an opioid-dosage-recommendation applies to a man who should wait.\n",
            why: "subject",
            sentence: 1,
            changed: true,
        },
        Reject {
            name: "order-root-deontic",
            ace: "It is false that a recommendation applies and a patient should wait.\n",
            why: "root",
            sentence: 1,
            changed: true,
        },
    ]
}
fn check_rejects(changed: bool) {
    let work = Scratch::new("rejects");
    let comp = compiler();
    let mut c = Checks::default();
    for r in rejects().into_iter().filter(|r| r.changed == changed) {
        let dump = comp.dump(&work.0, r.ace);
        dump.require_ok(r.name);
        c.require(
            dump.stdout.contains("messages([])."),
            format!("{}/parser: {}", r.name, dump.describe()),
        );
        let got = comp.run(
            &work.0,
            r.name,
            "doc",
            r.ace,
            &base::table(Some(model::KEY)),
        );
        c.output(
            &got,
            &Run::err(format!(
                "ace_to_pl_error(unsupported,scope_shape({},{})).\n",
                r.why, r.sentence
            )),
            r.name,
        );
    }
    c.finish(if changed {
        "P1 next surviving reasons"
    } else {
        "P1 surviving reasons + order controls"
    });
}
#[test]
fn p1_retired_reasons_fall_through_to_subject_or_root() {
    check_rejects(true);
}
#[test]
fn p1_surviving_reasons_and_sentence_order_controls() {
    check_rejects(false);
}
#[test]
fn p1_translation_boundary_and_existing_reject_priority_controls() {
    let work = Scratch::new("translation");
    let comp = compiler();
    let mut c = Checks::default();
    for op in ["should", "must", "may", "can"] {
        for scoped in [false, true] {
            let ace = format!(
                "If a man does not provably see a woman who {op} sleep then the man smiles.\n"
            );
            let got = comp.run(
                &work.0,
                "naf-operator",
                "doc",
                &ace,
                &base::table(scoped.then_some(model::KEY)),
            );
            c.output(
                &got,
                &Run::err(format!(
                    "ace_to_pl_error(unsupported,deferred_operator(antecedent,{op},1)).\n"
                )),
                &format!("NAF {op} scoped={scoped}"),
            );
        }
    }
    let got = comp.run(
        &work.0,
        "priority",
        "doc",
        "If a patient should sleep then it is possible that every man waits.\n",
        &base::table(Some(model::KEY)),
    );
    c.output(
        &got,
        &Run::err("ace_to_pl_error(unsupported,operator_scoped_rule(can,1)).\n"),
        "translation before retired scope reason",
    );
    c.finish("P1 translation controls");
}
fn guard_law(o: &Observation) -> Result<(), TestCaseError> {
    prop_assert!(
        o.document.success(),
        "{}: {}",
        o.projection.scene.name,
        o.document.describe()
    );
    let expected = o.projection.groups();
    let actual: Vec<_> = o
        .document
        .stdout
        .lines()
        .filter(|l| {
            l.starts_with("guideline_")
                && !l.starts_with("guideline_document(")
                && !l.starts_with("guideline_schema_version(")
                && !l.starts_with("guideline_supersession(")
        })
        .collect();
    prop_assert_eq!(actual.len(), expected.iter().map(Vec::len).sum::<usize>());
    let mut at = 0;
    for (g, cls) in o.projection.source.groups.iter().zip(expected) {
        let guarded = o.projection.scene.scoped && !o.projection.scene.exclusion && deontic(g);
        for want in cls {
            let line = actual[at];
            at += 1;
            let cl = clause(&model::letterify(line));
            let count = cl.goals.iter().filter(|g| matches!(g, base::Goal::Naf(xs) if xs.iter().any(|t| t.name()=="guideline_exclusion"))).count();
            prop_assert_eq!(
                count,
                usize::from(guarded),
                "{}: {}",
                o.projection.scene.name,
                line
            );
            prop_assert_eq!(cl.guard(), guarded, "{}: {}", o.projection.scene.name, line);
            let rendered = want.render();
            prop_assert_eq!(line, rendered.trim_end());
        }
    }
    Ok(())
}
#[test]
fn p2_membership_guard_placement_property_over_scene_operator_scope_date_domain() {
    let all: Vec<_> = observations().values().collect();
    check(
        128,
        proptest::collection::vec(0usize..all.len(), 1..7),
        |indices| {
            for i in indices {
                guard_law(all[i])?;
            }
            Ok(())
        },
    );
}
#[test]
fn p2_named_condition_should_minimal_guard_counterexample() {
    guard_law(observed("dc-condition-should")).unwrap();
}
#[test]
fn p2_named_nested_can_may_shrunk_membership_counterexample() {
    // Seed 20261112 shrinks the membership property to [2] = this scene.
    guard_law(observed("dc-condition-can-may")).unwrap();
}
#[test]
fn p2_named_condition_should_plus_cat_shrunk_combination_counterexample() {
    // Seed 20261112 shrinks the generated document to (0,0,false,1).
    let work = Scratch::new("combination-pin");
    let comp = compiler();
    let s = model::scene("condition", "should");
    let ace = format!("{}A cat sleeps.\n", s.ace);
    let got = comp.run(&work.0, &s.name, "doc", &ace, &s.table());
    got.require_ok("condition + one independent fact");
    let before = comp.run(&work.0, &s.name, "doc", &ace, &s.unscoped().table());
    before.require_ok("unscoped condition + fact");
    assert_eq!(
        model::erase_scope(&got.stdout, &s.table(), &s.unscoped().table()),
        before.stdout
    );
}
#[test]
fn p2_each_reopened_and_existing_scene_obeys_same_input_relation() {
    let mut c = Checks::default();
    for o in observations()
        .values()
        .filter(|o| o.projection.scene.scoped)
    {
        let p = &o.projection;
        c.require(
            o.document.success(),
            format!("{}/scoped: {}", p.scene.name, o.document.describe()),
        );
        c.output(
            &o.unscoped,
            &Run::ok(p.unscoped().document()),
            &format!("{}/unscoped", p.scene.name),
        );
        if o.document.success() && o.unscoped.success() {
            c.equal(
                &model::erase_scope(
                    &o.document.stdout,
                    &p.scene.table(),
                    &p.scene.unscoped().table(),
                ),
                &o.unscoped.stdout,
                &format!("{}/same-input", p.scene.name),
            );
        }
    }
    c.finish("P2 same input every admitted scene");
}
#[test]
fn p2_unscoped_can_only_and_no_deontic_bytes_controls() {
    let mut c = Checks::default();
    for o in observations()
        .values()
        .filter(|o| !o.projection.scene.dated || !o.projection.scene.changed)
    {
        let p = &o.projection;
        c.output(
            &o.unscoped,
            &Run::ok(p.unscoped().document()),
            &format!("{}/unscoped", p.scene.name),
        );
        if !p.scene.changed {
            compare(&mut c, o);
        }
    }
    // Declared corpus format is the actual current 23-indicator format, not a frozen snapshot.
    c.require(
        base::declarations().lines().count() == 46,
        "23 indicators × 2 declarations",
    );
    c.require(
        !base::without_block(&base::declarations()).contains("guideline_exclusion/1"),
        "positive declaration adapter control",
    );
    c.require(!ULEX.is_empty(), "lexicon custody positive control");
    c.finish("P2 unscoped and nondeontic controls");
}
#[test]
fn p3_superseded_roots_and_condition_only_group_have_date_witnesses() {
    let work = Scratch::new("p3");
    let mut c = Checks::default();
    for o in observations()
        .values()
        .filter(|o| o.projection.scene.dated && o.projection.scene.changed)
    {
        compare(&mut c, o);
        let p = &o.projection;
        let got = certify_one(
            &work.0,
            &p.scene.name,
            &p.scene.ace,
            &o.dump,
            &p.document(),
            &p.scene.table(),
        );
        c.output(
            &got,
            &Run::ok(p.proof()),
            &format!("{}/root or condition witness", p.scene.name),
        );
        c.require(
            p.proof()
                .contains(&format!("guideline_evaluation_date({})", model::DATE - 1)),
            format!("{}/independent Date-1 witness", p.scene.name),
        );
    }
    c.finish("P3 root + condition + exclusion date selection");
}
#[test]
fn p3_superseded_edge_rule_and_no_box_controls() {
    let mut c = Checks::default();
    for o in observations()
        .values()
        .filter(|o| o.projection.scene.dated && !o.projection.scene.changed)
    {
        compare(&mut c, o);
    }
    c.finish("P3 superseded rule controls");
}
#[test]
fn p2_generated_scene_combinations_membership_and_same_input_property() {
    // Generate full documents; a second nondeontic sentence must never inherit the first's guard.
    let work = Scratch::new("generated");
    let comp = compiler();
    check(
        24,
        (0usize..3, 0usize..7, any::<bool>(), 1usize..4),
        |(op, shape, dated, copies)| {
            let op = ["should", "must", "may"][op];
            let shape = [
                "condition",
                "negated",
                "root",
                "consequent",
                "nested",
                "mixed-arms",
                "new-entity",
            ][shape];
            let mut s = model::scene(shape, op);
            s.dated = dated;
            let ace = format!("{}{}", s.ace, "A cat sleeps.\n".repeat(copies));
            let got = comp.run(&work.0, &s.name, "doc", &ace, &s.table());
            prop_assert!(got.success(), "{shape}/{op}: {}", got.describe());
            let baseline = comp.run(&work.0, &s.name, "doc", &ace, &s.unscoped().table());
            prop_assert!(
                baseline.success(),
                "unscoped control: {}",
                baseline.describe()
            );
            prop_assert_eq!(
                model::erase_scope(&got.stdout, &s.table(), &s.unscoped().table()),
                baseline.stdout
            );
            let mut sentence = 0;
            for l in got.stdout.lines() {
                if let Some(n) = l.strip_prefix("% S").and_then(|x| x.split_once(':')) {
                    sentence = n.0.parse::<usize>().unwrap();
                }
                if sentence > 1 && l.starts_with("guideline_") {
                    prop_assert!(
                        !l.contains("guideline_exclusion(") && !l.contains(" :- "),
                        "ordinary sentence inherited guard: {l}"
                    );
                }
            }
            Ok(())
        },
    );
}
