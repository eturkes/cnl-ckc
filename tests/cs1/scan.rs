use super::common::*;

// Contract wfc D7 + D10: the guard scan of cs1 D6 is retired. A body that names a should, must or
// may goal beside an exclusion record loads; admission + the static gate decide in its place.

fn attributed_head(id: &str, noun: bool) -> String {
    let r = gid("product", id, 1, "[]");
    if noun {
        format!("guideline_entity(actual,{r},result,countable)")
    } else {
        format!("guideline_event(actual,{r},wait)")
    }
}
fn rule_count(members: &[Member]) -> usize {
    members
        .iter()
        .flat_map(|m| &m.clauses)
        .filter(|s| s.contains(" :- "))
        .count()
}
fn checked(c: &mut Cases, label: &str, members: &[Member], why: Option<&str>) {
    install(c, members);
    c.expect(
        label,
        &["v1", "recursion-check", "m.tsv"],
        why.map_or_else(
            || {
                Out::ok(format!(
                    "ace_to_pl recursion ok {} documents {} rule clauses\n",
                    members.len(),
                    rule_count(members)
                ))
            },
            |why| Out::err(1, format!("ace_to_pl_error(proof,{why}).\n")),
        ),
    );
}
fn body_positions(goal: &str) -> Vec<String> {
    let safe = "guideline_property(actual,p,ready,pos)";
    vec![
        goal.into(),
        format!("{safe}, {goal}"),
        format!("{goal}, {safe}"),
        format!("{safe}, {goal}, {safe}"),
        format!("\\+ {goal}"),
        format!("\\+ ({goal}, {safe})"),
        format!("\\+ ({safe}, {goal})"),
        format!("{safe}, \\+ ({safe}, {goal}, {safe}), {safe}"),
    ]
}
// The document's first clause after its two header records.
fn shape(id: &str) -> String {
    format!("admission(shape,clause({},2))", atom(id))
}

#[test]
fn b4_a_deontic_goal_beside_an_exclusion_loads_at_every_body_position() {
    let mut c = Cases::new("B4-guard-domain");
    let record = Member::raw("exclusion", vec![exclusion("alpha")]);
    for op in ["should", "must", "may", "A"] {
        // A variable stands at no vocabulary position (the shape law).
        let why = (op == "A").then(|| shape("condition"));
        let goal = format!("guideline_operator(actual,ctx,{op})");
        for (i, body) in body_positions(&goal).iter().enumerate() {
            let clause = canonical(&format!(
                "{} :- {body}",
                attributed_head("condition", false)
            ));
            let condition = Member::raw("condition", vec![clause]);
            c.check(
                &format!("op={op}/position={i}/canonical"),
                &document("condition", &condition.clauses),
            );
            checked(
                &mut c,
                &format!("op={op}/position={i}/no-exclusion"),
                std::slice::from_ref(&condition),
                why.as_deref(),
            );
            for reverse in [false, true] {
                let mut members = vec![condition.clone(), record.clone()];
                if reverse {
                    members.reverse();
                }
                checked(
                    &mut c,
                    &format!("op={op}/position={i}/reverse={reverse}"),
                    &members,
                    why.as_deref(),
                );
            }
        }
    }
    c.finish();
}

#[test]
fn b4_other_operators_load_and_the_shape_law_refuses_nested_data() {
    let mut c = Cases::new("B4-negative-controls");
    let record = Member::raw("exclusion", vec![exclusion("alpha")]);
    let mut goals: Vec<_> = [
        ("can", true),
        ("-", true),
        ("other", true),
        ("'Should'", true),
        ("0", false),
        ("[]", false),
        ("should(x)", false),
        ("f(A)", false),
    ]
    .iter()
    .map(|(op, loads)| (format!("guideline_operator(actual,ctx,{op})"), *loads))
    .collect();
    goals.extend([
        ("guideline_event(actual,e,guideline_operator(actual,ctx,should))".into(), false),
        ("guideline_property(actual,p,','(guideline_operator(actual,ctx,must),guideline_operator(actual,ctx,A)),pos)".into(), false),
    ]);
    for (i, (goal, loads)) in goals.iter().enumerate() {
        for (at, body) in body_positions(goal).iter().enumerate() {
            let condition = Member::raw(
                "condition",
                vec![format!("{} :- {body}", attributed_head("condition", false))],
            );
            checked(
                &mut c,
                &format!("goal={i}/position={at}"),
                &[condition, record.clone()],
                (!loads).then(|| shape("condition")).as_deref(),
            );
        }
    }
    c.finish();
}

#[test]
fn b4_no_exclusion_head_blocks_a_deontic_condition() {
    let mut c = Cases::new("B4-activation");
    let condition = Member::raw(
        "condition",
        vec![format!(
            "{} :- guideline_operator(actual,ctx,should)",
            attributed_head("condition", false)
        )],
    );
    for (label, clauses, loads) in [
        ("fact", vec![exclusion("alpha")], true),
        ("unmatched-key", vec![exclusion("other-key")], true),
        ("variable-key", vec!["guideline_exclusion(A)".into()], false),
        (
            "conditional",
            vec![format!(
                "{} :- guideline_event(actual,e,absent)",
                exclusion("alpha")
            )],
            true,
        ),
        (
            "positive-body-only",
            vec![format!(
                "{} :- {}",
                attributed_head("carrier", false),
                exclusion("alpha")
            )],
            true,
        ),
        (
            "naf-body-only",
            vec![format!(
                "{} :- \\+ {}",
                attributed_head("carrier", false),
                exclusion("alpha")
            )],
            true,
        ),
        (
            "nested-head-data",
            vec![format!(
                "guideline_property(actual,{},guideline_exclusion(alpha),pos)",
                gid("product", "carrier", 1, "[]")
            )],
            false,
        ),
    ] {
        let carrier = Member::raw("carrier", clauses);
        checked(
            &mut c,
            label,
            &[condition.clone(), carrier],
            (!loads).then(|| shape("carrier")).as_deref(),
        );
    }
    c.finish();
}

// An exclusion read from a recommendation that the same exclusion guards: the gate refuses the
// loop in both load orders + names it from its least entry on.
#[test]
fn b4_an_exclusion_loop_is_refused_and_left_recursion_keeps_precedence() {
    let mut c = Cases::new("B4-order");
    let guarded = Member::raw(
        "condition",
        vec![format!(
            "guideline_operator(actual,{},should) :- guideline_property(actual,p,ready,pos), \\+ {}",
            gid("context", "condition", 1, "[]"),
            exclusion("alpha")
        )],
    );
    let record = |body: &str| {
        Member::raw(
            "exclusion",
            vec![format!("{} :- {body}", exclusion("alpha"))],
        )
    };
    let head = attributed_head("loop", false);
    let looped = Member::raw("loop", vec![format!("{head} :- {head}")]);
    let outside = Member::raw(
        "outside",
        vec!["guideline_event(actual,e,wait) :- guideline_operator(actual,ctx,A)".into()],
    );
    let refusal = "negative_cycle([edge(clause(condition,2),naf(1,0),clause(exclusion,2),neg),edge(clause(exclusion,2),item(0),clause(condition,2),pos)])";
    for reverse in [false, true] {
        for (label, body, why) in [
            (
                "closed",
                "guideline_operator(actual,A,should)",
                Some(refusal),
            ),
            ("open", "guideline_operator(actual,A,must)", None),
        ] {
            let mut members = vec![guarded.clone(), record(body)];
            if reverse {
                members.reverse();
            }
            checked(&mut c, &format!("{label}/reverse={reverse}"), &members, why);
            members.push(outside.clone());
            checked(
                &mut c,
                &format!("{label}/admission-first/reverse={reverse}"),
                &members,
                Some(&shape("outside")),
            );
            members.push(looped.clone());
            checked(
                &mut c,
                &format!("{label}/left-recursive/reverse={reverse}"),
                &members,
                Some("left_recursive(sentence(loop,1),guideline_event,3)"),
            );
        }
    }
    c.finish();
}
