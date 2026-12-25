use super::base::{Goal, Term, a, c, parse, v};
use super::model::{self, Clause, DATE, KEY, Projection};
use super::support::*;
use super::surface::{observations, observed};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

fn changed_document(
    p: &Projection,
    group: usize,
    at: usize,
    edit: impl FnOnce(&mut Clause),
) -> String {
    let mut gs = p.groups();
    let old = gs[group][at].render();
    edit(&mut gs[group][at]);
    let new = gs[group][at].render();
    assert_ne!(old, new, "mutant changes bytes");
    let doc = p.document();
    assert_eq!(doc.matches(&old).count(), 1, "mutation anchor unique");
    doc.replacen(&old, &new, 1)
}
fn verify_mutant(
    checks: &mut Checks,
    dir: &Path,
    name: &str,
    p: &Projection,
    dump: &str,
    pl: &str,
) {
    write(dir.join("mutant.pl"), pl);
    checks.output(
        &native(dir, &["v1", "check", "mutant.pl"]),
        &Run::ok(""),
        &format!("{name}/canonical reader"),
    );
    checks.output(
        &native(dir, &["v1", "render", "mutant.pl"]),
        &Run::ok(pl),
        &format!("{name}/canonical writer"),
    );
    let got = certify_one(dir, &p.scene.name, &p.scene.ace, dump, pl, &p.scene.table());
    checks.output(
        &got,
        &Run::err(format!("ckc: certify: {}: clauses(1).\n", p.scene.name)),
        name,
    );
}
#[test]
fn p5_certify_one_accepts_every_p1_p2_p3_golden_with_independent_payload() {
    let dir = Scratch::new("goldens");
    let mut checks = Checks::default();
    for o in observations().values() {
        let p = &o.projection;
        let got = certify_one(
            &dir.0,
            &p.scene.name,
            &p.scene.ace,
            &o.dump,
            &p.document(),
            &p.scene.table(),
        );
        checks.output(
            &got,
            &Run::ok(p.proof()),
            &format!("{}/certify-one=model", p.scene.name),
        );
    }
    checks.finish("P5 goldens");
}
#[test]
fn p5_guard_dropped_from_edge_payload_wrapper_entity_root_and_condition_only() {
    let dir = Scratch::new("drop-guards");
    let mut checks = Checks::default();
    let mut classes = std::collections::BTreeSet::new();
    for name in [
        "dc-consequent-should",
        "dc-new-entity-must",
        "dc-nested-may",
        "dc-root-should",
        "dc-condition-must",
    ] {
        let o = observed(name);
        let p = &o.projection;
        for (gi, gs) in p.groups().iter().enumerate() {
            for (at, cl) in gs.iter().enumerate().filter(|(_, cl)| cl.guard()) {
                classes.insert(if name.contains("condition") {
                    "condition-only"
                } else if name.contains("root") {
                    "root"
                } else if cl.head.name() == "guideline_entity" {
                    "entity"
                } else if cl.head.name() == "guideline_operator"
                    && cl.head.args()[2].name() == "can"
                {
                    "wrapper"
                } else if cl.head.name() == "guideline_operator" {
                    "edge"
                } else {
                    "payload"
                });
                let changed = changed_document(p, gi, at, |c| {
                    c.goals.pop();
                });
                verify_mutant(
                    &mut checks,
                    &dir.0,
                    &format!("{name}/group={gi}/clause={at}/drop"),
                    p,
                    &o.dump,
                    &changed,
                );
            }
        }
    }
    checks.require(
        classes.len() == 6,
        format!("all six dropped-guard classes: {classes:?}"),
    );
    checks.finish("P5 dropped guards");
}
#[test]
fn p5_guard_added_to_no_box_exclusion_variant_and_metadata_records() {
    let dir = Scratch::new("added-guards");
    let mut checks = Checks::default();
    for name in [
        "dc-asserted-can",
        "dc-exclusion-should",
        "dc-dated-exclusion",
    ] {
        let o = observed(name);
        let p = &o.projection;
        for (gi, gs) in p.groups().iter().enumerate() {
            for at in 0..gs.len() {
                let changed = changed_document(p, gi, at, |cl| {
                    cl.goals
                        .push(Goal::Naf(vec![c("guideline_exclusion", vec![a(KEY)])]))
                });
                verify_mutant(
                    &mut checks,
                    &dir.0,
                    &format!("{name}/group={gi}/clause={at}/added"),
                    p,
                    &o.dump,
                    &changed,
                );
            }
        }
    }
    let o = observed("dc-dated-root-should-true");
    let p = &o.projection;
    let doc = p.document();
    let line = doc
        .lines()
        .find(|l| l.starts_with("guideline_supersession("))
        .unwrap();
    let changed = doc.replacen(
        line,
        &format!(
            "{} :- \\+ {}.",
            line.trim_end_matches('.'),
            model::exclusion()
        ),
        1,
    );
    verify_mutant(
        &mut checks,
        &dir.0,
        "guard on supersession record",
        p,
        &o.dump,
        &changed,
    );
    checks.finish("P5 added guards + record boundary");
}
#[test]
fn p5_guard_not_last_polarity_key_and_duplicate_are_canonical_refusals() {
    let dir = Scratch::new("guard-shapes");
    let mut checks = Checks::default();
    for name in ["dc-consequent-should", "dc-root-must", "dc-condition-may"] {
        let o = observed(name);
        let p = &o.projection;
        for (gi, gs) in p.groups().iter().enumerate() {
            for (at, clause) in gs.iter().enumerate() {
                for mode in ["polarity", "key", "duplicate", "not-last"] {
                    if mode == "not-last" && clause.goals.len() < 2 {
                        continue;
                    }
                    let changed = changed_document(p, gi, at, |cl| {
                        let guard = cl.goals.pop().unwrap();
                        match mode {
                            "polarity" => cl
                                .goals
                                .push(Goal::Pos(c("guideline_exclusion", vec![a(KEY)]))),
                            "key" => cl
                                .goals
                                .push(Goal::Naf(vec![c("guideline_exclusion", vec![a("other")])])),
                            "duplicate" => cl.goals.extend([guard.clone(), guard]),
                            "not-last" => cl.goals.insert(0, guard),
                            _ => unreachable!(),
                        }
                    });
                    verify_mutant(
                        &mut checks,
                        &dir.0,
                        &format!("{name}/group={gi}/clause={at}/{mode}"),
                        p,
                        &o.dump,
                        &changed,
                    );
                }
            }
        }
    }
    checks.finish("P5 guard ordering + polarity + key + multiplicity");
}
#[test]
fn p5_date_order_comparator_alias_and_dropped_root_date_goals_refuse() {
    let dir = Scratch::new("dates");
    let mut checks = Checks::default();
    for name in [
        "dc-dated-root-should-true",
        "dc-dated-root-must-false",
        "dc-dated-condition",
    ] {
        let o = observed(name);
        let p = &o.projection;
        for (gi, gs) in p.groups().iter().enumerate() {
            for at in 0..gs.len() {
                for mode in ["drop", "less-to-leq", "date-after-scope", "alias"] {
                    if mode == "date-after-scope" && !p.scene.scoped {
                        continue;
                    }
                    if mode == "alias" && name.contains("root") {
                        continue;
                    }
                    let changed = changed_document(p, gi, at, |cl| {
                        let date=cl.goals.iter().position(|g|matches!(g,Goal::Pos(t) if t.name()=="guideline_evaluation_date")).unwrap();
                        match mode {
                            "drop" => {
                                cl.goals.drain(date..date + 2);
                            }
                            "less-to-leq" => {
                                let Goal::Pos(Term::C(_, xs)) = &mut cl.goals[date + 1] else {
                                    panic!("comparison")
                                };
                                xs[2] = a("leq");
                            }
                            "date-after-scope" => {
                                let ds: Vec<_> = cl.goals.drain(date..date + 2).collect();
                                cl.goals.extend(ds);
                            }
                            "alias" => {
                                let substitution =
                                    std::collections::BTreeMap::from([(v("DCDate"), v("A"))]);
                                for g in &mut cl.goals {
                                    if let Goal::Pos(t) = g {
                                        *t = t.sub(&substitution);
                                    }
                                }
                            }
                            _ => unreachable!(),
                        }
                    });
                    verify_mutant(
                        &mut checks,
                        &dir.0,
                        &format!("{name}/group={gi}/clause={at}/{mode}"),
                        p,
                        &o.dump,
                        &changed,
                    );
                }
            }
        }
    }
    checks.finish("P5 date mutants");
}
fn payload_mismatch(name: &str) {
    let o = observed(name);
    let p = &o.projection;
    let dir = Scratch::new("fork-payload");
    install_root(
        &dir.0,
        &p.scene.name,
        &p.scene.ace,
        Some(&p.document()),
        &p.scene.table(),
    );
    let clean = native(&dir.0, &["certify", "fx"]);
    let shim = dir.0.join("swipl-shim");
    let actual = command(Path::new("sh"), &dir.0, &["-c", "command -v swipl"], "");
    actual.require_ok("resolve SWI shim callee");
    let actual = actual.stdout.trim();
    write(
        &shim,
        format!(
            "#!/bin/sh\nlast=\nfor last do :; done\nif [ \"$last\" = proof ]; then\n  '{}' \"$@\" > fork.out\n  rc=$?\n  sed 's/guideline_evaluation_date({})/guideline_evaluation_date({})/g' fork.out\n  rm -f fork.out\n  exit \"$rc\"\nfi\nexec '{}' \"$@\"\n",
            actual,
            DATE - 1,
            DATE - 2,
            actual
        ),
    );
    fs::set_permissions(&shim, fs::Permissions::from_mode(0o700)).unwrap();
    let bad = command_env(
        &program(),
        &dir.0,
        &["certify", "fx"],
        "",
        &[("SWIPL", &shim)],
    );
    let mut checks = Checks::default();
    checks.output(
        &clean,
        &Run::ok("ckc: certify ok fx 1 documents 0 queries\n"),
        "untampered fork",
    );
    checks.output(
        &bad,
        &Run::err(format!("ckc: certify: {name}: fork_payload_mismatch.\n")),
        "altered date witness rejected at payload comparison",
    );
    checks.finish(&format!("P5 fork mismatch {name}"));
}
#[test]
fn p5_fork_payload_mismatch_preserved_control() {
    payload_mismatch("dc-dated-rule-control");
}
#[test]
fn p5_dated_root_altered_witness_payload_refuses() {
    payload_mismatch("dc-dated-root-should-true");
}
#[test]
fn p5_d_e_f_reselection_uses_newly_guarded_smile_and_matches_kernel() {
    let dir = Scratch::new("reselection");
    let comp = compiler();
    let ace = "If a man contains at most 2 cats then the man smiles and the man should sleep.\nIf a man contains exactly 1 cat then it is false that a recommendation applies.\nIf a man contains some cats X and does not provably contain exactly 2 cats and does not provably smile then the man includes some dogs Y and Y = X * 1.5.\n";
    let s = model::Scene::new("reselection", ace);
    let table = s.table();
    let doc = comp.run(&dir.0, &s.name, "doc", ace, &table);
    doc.require_ok("D/E/F product");
    let proof = comp.run(&dir.0, &s.name, "proof", ace, &table);
    proof.require_ok("D/E/F fork proof");
    let dump = comp.dump(&dir.0, ace);
    dump.require_ok("D/E/F DRS");
    let kernel = certify_one(&dir.0, &s.name, ace, &dump.stdout, &doc.stdout, &table);
    kernel.require_ok("D/E/F kernel proof");
    assert_eq!(proof.stdout, kernel.stdout, "fork payload = kernel payload");
    let third = proof
        .stdout
        .lines()
        .map(|l| parse(l.trim_end_matches('.')))
        .find(|p| p.args()[1] == a("3"))
        .unwrap();
    let facts = &third.args()[3].args()[0];
    let heads = &third.args()[4].args()[0];
    let operand = facts
        .args()
        .iter()
        .find(|t| t.name() == "guideline_cardinality" && t.args()[3] == a("exactly"))
        .unwrap()
        .args()[4]
        .clone();
    let result = heads
        .args()
        .iter()
        .find(|t| t.name() == "guideline_cardinality")
        .unwrap()
        .args()[4]
        .clone();
    println!(
        "D/E/F selected operand={} output={}; pre-DC independent pair=(3,rational(9,2)); DC independent pair=(1,rational(3,2))",
        operand.render(),
        result.render()
    );
    assert_eq!(
        (operand, result),
        (a("1"), c("rational", vec![a("3"), a("2")])),
        "D/E/F default 1 wins only when D's smile is guarded by E's exact-1 exclusion"
    );
}
