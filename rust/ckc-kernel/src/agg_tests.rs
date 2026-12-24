// Contract agg P4 + P5: replay bytes vs constructed outcomes and each obligation alone;
// isolation, order, bounds and stage precedence. Fixed seed; no environment variables.
use crate::contract::v1_aggregate_check;
use ckc_spec::replay::ESrc;
use std::collections::BTreeSet;
use std::path::Path;

const SCHEMA: &str = "guideline_schema_version(2)";
const GOOD: &str = "guideline_exclusion(known)";
const BAD: &str = "guideline_exclusion(missing)";
const TOKEN: &str = "guideline_exclusion(token)";
const NEED: &str = "guideline_exclusion(needs)";

struct Ob {
    s: usize,
    k: usize,
    witness: &'static str,
    heads: Vec<&'static str>,
}

fn ob(s: usize, k: usize, heads: &[&'static str]) -> Ob {
    Ob {
        s,
        k,
        witness: "",
        heads: heads.to_vec(),
    }
}

impl Ob {
    fn payload(&self, id: &str, neutral: bool) -> String {
        let heads = if neutral {
            SCHEMA.to_owned()
        } else {
            self.heads.join(",")
        };
        format!(
            "'$guideline_proof'({id},{},variant({}),witness([{}]),prove([{heads}])).\n",
            self.s, self.k, self.witness
        )
    }
}

struct Row {
    id: &'static str,
    pl: String,
    obs: Vec<Ob>,
}

fn row(id: &'static str, obs: Vec<Ob>) -> Row {
    let template = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/cs0/document.pl.in"),
    )
    .unwrap();
    let mut pl = template
        .split_once("% S1:")
        .unwrap()
        .0
        .replacen("@DOC@", id.trim_matches('\''), 1)
        .replace("@DOC@", id);
    // The marker alone does not establish coverage: each sentence needs a loaded identity.
    for s in obs.iter().map(|o| o.s).collect::<BTreeSet<_>>() {
        pl += &format!(
            "% S{s}: Replay probe.\nguideline_event(actual,'$guideline_id'(product,{id},{s},ref(1),[]),wait).\n"
        );
    }
    pl += &format!("{GOOD}.\n{NEED} :- {TOKEN}.\n");
    Row { id, pl, obs }
}

struct Input {
    manifest: ESrc,
    pls: Vec<ESrc>,
    pys: Vec<ESrc>,
}

fn src(text: impl Into<Vec<u8>>) -> ESrc {
    ESrc::Bytes(text.into())
}

impl Input {
    fn new(rows: &[Row], only: Option<usize>) -> Self {
        let mut manifest = String::new();
        let mut pls = vec![];
        let mut pys = vec![];
        let mut i = 0;
        for r in rows {
            let path = r.id.trim_matches('\'');
            manifest += &format!("{path}\tp{path}\n");
            pls.push(src(r.pl.as_bytes()));
            let mut payload = String::new();
            for o in &r.obs {
                payload += &o.payload(r.id, only.is_some_and(|j| j != i));
                i += 1;
            }
            pys.push(src(payload));
        }
        Self {
            manifest: src(manifest),
            pls,
            pys,
        }
    }

    #[track_caller]
    fn expect(&self, rc: u8, out: &str, err: &str) -> String {
        let got = v1_aggregate_check(b"manifest", &self.manifest, &self.pls, &self.pys);
        let text = |b| String::from_utf8(b).unwrap();
        let (stdout, stderr) = (text(got.out), text(got.err));
        assert_eq!((got.rc, stdout.as_str(), stderr.as_str()), (rc, out, err));
        stderr
    }

    #[track_caller]
    fn reject(&self, rc: u8, detail: &str) {
        let class = if rc == 1 { "proof" } else { "check_load" };
        self.expect(rc, "", &format!("ace_to_pl_error({class},{detail}).\n"));
    }
}

#[track_caller]
fn check(rows: &[Row], failed: &[usize]) {
    let mut lines = vec![];
    for r in rows {
        for o in &r.obs {
            lines.push(format!(
                "ace_to_pl_error(proof,obligation_failed({},{},variant({}))).\n",
                r.id, o.s, o.k
            ));
        }
    }
    let meter = format!(
        "ace_to_pl aggregate ok {} documents {} obligations\n",
        rows.len(),
        lines.len()
    );
    let replay = |only, err: &str| {
        let input = Input::new(rows, only);
        if err.is_empty() {
            input.expect(0, &meter, "")
        } else {
            input.expect(1, "", err)
        }
    };
    // Keep the very same keys, witnesses and clause order in each projection.
    let mut alone = String::new();
    for (i, line) in lines.iter().enumerate() {
        alone += &replay(Some(i), if failed.contains(&i) { line } else { "" });
    }
    let expected = failed
        .iter()
        .map(|&i| lines[i].as_str())
        .collect::<String>();
    assert_eq!(replay(None, &expected), alone);
}

#[test]
fn generated_mixes_match_each_obligation_alone() {
    let ids = ["z", "'1'", "'two-parts'", "d", "b", "a"];
    let keys = [(1, 1), (2, 1), (1, 2), (2, 2), (3, 1)];
    let mut seed = 0x4147_4704u32;
    let mut draw = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed
    };
    let mut counts = (0, 0);
    check(&[], &[]);
    for n in 1..=6 {
        for width in 1..=6 {
            // All rectangles + one ragged composition per document count.
            let widths: Vec<usize> = (0..n)
                .map(|_| {
                    if width <= 5 {
                        width
                    } else {
                        1 + (draw() >> 8) as usize % 5
                    }
                })
                .collect();
            let len = widths.iter().sum::<usize>();
            let all = (1u32 << len) - 1;
            let mut masks: BTreeSet<u32> = if len <= 5 {
                (0..=all).collect()
            } else {
                [
                    0,
                    all,
                    1,
                    1 << (len - 1),
                    3,
                    3 << (len - 2),
                    0x5555_5555 & all,
                    draw() & all,
                ]
                .into()
            };
            // Put a single failure and a failed pair at every offset, including across rows.
            if len == 30 {
                masks.extend((0..len).map(|i| 1 << i));
                masks.extend((0..len - 1).map(|i| 3 << i));
            }
            for mask in masks {
                let failed: Vec<_> = (0..len).filter(|i| mask & (1 << i) != 0).collect();
                let mut i = 0;
                let mut rows = vec![];
                for (&id, &w) in ids.iter().zip(&widths) {
                    let mut obs = vec![];
                    for &(s, k) in keys[..w].iter().rev() {
                        let goal = if failed.contains(&i) { BAD } else { GOOD };
                        obs.push(ob(s, k, &[goal]));
                        i += 1;
                    }
                    rows.push(row(id, obs));
                }
                check(&rows, &failed);
                counts.0 += 1;
                counts.1 += len;
            }
        }
    }
    eprintln!("agg: {} mixes, {} projections", counts.0, counts.1);
}

#[test]
fn heads_witnesses_order_and_self_plants() {
    let mut rows = [
        row(
            "z",
            vec![
                ob(2, 2, &[BAD, GOOD, GOOD]),
                ob(1, 1, &[GOOD, BAD, GOOD]),
                ob(2, 1, &[GOOD, GOOD, BAD]),
                ob(1, 2, &[BAD, GOOD, "guideline_exclusion(other)"]),
                Ob {
                    witness: TOKEN,
                    ..ob(3, 1, &[GOOD, NEED])
                },
            ],
        ),
        row(
            "a",
            vec![
                ob(1, 1, &[NEED]),
                ob(1, 2, &[GOOD]),
                // A failed replay must also withdraw its facts before the next line.
                Ob {
                    witness: TOKEN,
                    ..ob(1, 3, &[NEED, BAD])
                },
                ob(1, 4, &[NEED]),
            ],
        ),
    ];
    // Closed world for these rows: known is a fact; needs follows only from token.
    for reverse in [false, true] {
        if reverse {
            rows.reverse();
        }
        let all: Vec<_> = rows
            .iter()
            .flat_map(|r| r.obs.iter().map(|o| (r.id, o)))
            .collect();
        let reference = |sticky: bool, per_head: bool| {
            let mut token = false;
            let mut failed = vec![];
            for (i, (_, o)) in all.iter().enumerate() {
                token = (sticky && token) || o.witness == TOKEN;
                for &head in &o.heads {
                    if head != GOOD && !(token && head == NEED) {
                        failed.push(i);
                        if !per_head {
                            break;
                        }
                    }
                }
            }
            failed
        };
        let failed = reference(false, false);
        check(&rows, &failed);
        let mut sorted = failed.clone();
        sorted.sort_by_key(|&i| (all[i].0, all[i].1.s, all[i].1.k));
        assert_ne!(failed, failed[..1], "first only");
        assert_ne!(failed, failed[..2], "first two");
        assert_ne!(failed, sorted, "sorted keys");
        assert_ne!(failed, reference(false, true), "one line per bad head");
        assert_ne!(failed, reference(true, false), "sticky witnesses");
    }
}

#[test]
fn a_fact_in_another_document_ends_a_negation() {
    let allowed = "guideline_exclusion(allowed)";
    let mut rule = row(
        "r",
        vec![ob(1, 1, &[BAD]), ob(1, 2, &[allowed]), ob(1, 3, &[BAD])],
    );
    rule.pl += &format!("{allowed} :- \\+ {TOKEN}.\n");
    check(std::slice::from_ref(&rule), &[0, 2]);
    let mut fact = row("f", vec![ob(1, 1, &[TOKEN])]);
    fact.pl += &format!("{TOKEN}.\n");
    let mut rows = [rule, fact];
    check(&rows, &[0, 1, 2]);
    rows.reverse();
    check(&rows, &[1, 2, 3]);
}

#[test]
fn depth_cut_inside_negation_stops_before_a_later_fact() {
    let blocked = "guideline_exclusion(blocked)";
    let spin = "guideline_exclusion(spin)";
    let mut rule = row(
        "r",
        vec![ob(1, 1, &[BAD]), ob(1, 2, &[blocked]), ob(1, 3, &[spin])],
    );
    rule.pl += &format!("{blocked} :- \\+ {spin}.\n{spin} :- {spin}.\n");
    let mut fact = row("f", vec![ob(1, 1, &[GOOD])]);
    fact.pl += &format!("{blocked}.\n");
    let mut rows = [rule, fact];
    check(&rows, &[0, 1, 2]);
    rows.reverse();
    check(&rows, &[1, 3]);
}

#[test]
fn step_budget_is_per_head_and_depends_on_clause_order() {
    // Two choices at each level then a missing fact: 3 dispatches per interior node,
    // 1 per leaf, plus entry, fallback and solution = 4 * 2^n steps to the first proof.
    let slow = "guideline_exclusion(slow)";
    let choice = "guideline_exclusion(choice)";
    for n in [17, 18] {
        let mut rule = row(
            "r",
            vec![ob(1, 1, &[BAD]), ob(2, 1, &[slow, slow]), ob(3, 1, &[BAD])],
        );
        let choices = format!("{choice}, ").repeat(n);
        rule.pl += &format!("{choice}.\n{choice}.\n{slow} :- {choices}{BAD}.\n");
        let mut fact = row("f", vec![ob(1, 1, &[GOOD])]);
        fact.pl += &format!("{slow}.\n");
        let mut rows = [rule, fact];
        check(&rows, if n == 17 { &[0, 2] } else { &[0, 1, 2] });
        rows.reverse();
        check(&rows, &[1, 3]);
    }
}

const INVALID_UTF8: &str =
    "error(syntax_error(invalid_utf8),context(:(ace_to_pl,/(read_utf8_input,3)),byte_offset(3)))";

fn faults() -> [Row; 3] {
    ["z", "b", "a"].map(|id| row(id, vec![ob(1, 1, &[BAD])]))
}

#[test]
fn manifest_and_document_faults_precede_replay() {
    // Without a readable manifest the binding takes zero cells.
    let mut absent = Input::new(&[], None);
    absent.manifest = ESrc::Missing;
    absent.reject(2, "unreadable");
    absent.manifest = ESrc::Bad(3);
    absent.reject(2, INVALID_UTF8);

    let rows = faults();
    let base = || Input::new(&rows, None);
    for (manifest, detail) in [
        (src("z\tpz\nb\tpb\na\tpa"), "missing_final_newline"),
        (src("z\tpz\nb\tpb\nbroken\n"), "line(broken)"),
    ] {
        let mut input = base();
        input.manifest = manifest;
        input.reject(2, &format!("error(aggregate_manifest({detail}),context(:(ace_to_pl,/(aggregate_read_manifest,3)),manifest))"));
    }
    let mut input = base();
    input.pys[2] = ESrc::Missing;
    input.reject(2, "error(aggregate_manifest(unreadable(pa)),context(:(ace_to_pl,/(aggregate_read_manifest,3)),manifest))");
    input.pls[2] = ESrc::Missing;
    input.reject(2, "error(aggregate_manifest(unreadable(a)),context(:(ace_to_pl,/(aggregate_read_manifest,3)),manifest))");
    for bad in [ESrc::Bad(3), src(rows[2].pl.trim_end())] {
        let mut input = base();
        input.pls[2] = bad;
        input.reject(2, "noncanonical(a)");
    }
    // One distinct path loaded twice vs two paths with one document id.
    let mut input = base();
    input.pls[2] = src(rows[0].pl.as_bytes());
    input.reject(1, "document_records(3,2)");
    input.manifest = src("z\tpz\nb\tpb\nz\tpz\n");
    input.pys[2] = src(rows[0].obs[0].payload("z", false));
    input.reject(1, "document_records(3,2)");
}

#[test]
fn payload_key_and_coverage_faults_precede_replay() {
    let rows = faults();
    let line = |s, k, goal| ob(s, k, &[goal]).payload("a", false);
    let valid = line(1, 1, BAD);
    let empty = ob(1, 1, &[]).payload("a", false);
    for (fault, rc, detail) in [
        (ESrc::Bad(3), 2, INVALID_UTF8),
        (src(valid.trim_end()), 2, "payload_term(pa)"),
        (src(line(1, 1, "A")), 2, "payload_term(pa)"),
        (
            src(valid.clone() + &empty),
            1,
            "empty_obligation(a,1,variant(1))",
        ),
        (
            src(valid.repeat(2)),
            1,
            "duplicate_obligation(a,1,variant(1))",
        ),
        (
            src(line(1, 3, BAD) + &valid),
            1,
            "variant_sequence(a,1,[1,3])",
        ),
        (src(line(1, 2, BAD)), 1, "variant_sequence(a,1,[2])"),
        (src(line(1, 0, BAD)), 1, "variant_sequence(a,1,[0])"),
        (src(""), 1, "missing_obligation(a,1)"),
        (src(line(2, 1, BAD)), 1, "missing_obligation(a,1)"),
        (src(line(2, 1, BAD) + &valid), 1, "extra_obligation(a,2)"),
    ] {
        let mut input = Input::new(&rows, None);
        input.pys[2] = fault;
        input.reject(rc, detail);
    }
}
