// Each oracle record drives the same comparisons on the public load, on the internal
// seam, and (the firing controls) with a planted checker in place of wf_call.
use super::{
    EAsk, ESrc,
    checker::{self, Files, Outcome, indeterminate, refused},
    model::{self, Predicate, Program, Term},
    oracle, reference as r,
};
use std::sync::OnceLock;

pub type Check = Result<(), String>;

pub fn check(p: &Program, facts: &Files, expected: &oracle::Outcome) -> Check {
    let doc = r::document(p);
    let mut warm = checker::open(&vec![doc]).map_err(|o| format!("load: {o:?}"))?;
    grade(p, expected, |ask| warm(&vec![], facts, ask))
}

fn grade(
    p: &Program,
    expected: &oracle::Outcome,
    mut invoke: impl FnMut(&EAsk) -> Outcome,
) -> Check {
    let mut expect = |which: &str, ask: EAsk, want: Outcome| {
        let got = invoke(&ask);
        if got == want {
            Ok(())
        } else {
            Err(format!("{which}: {got:?}, expected {want:?}"))
        }
    };
    let doc = r::doc(p);
    let m = &expected.truth;
    let n = m.len();
    let lines = r::lines(m, &doc);
    let list = lines.concat().into_bytes();
    let op = &questions()[0];
    let x = Term::Var(0);
    let rows = r::answer_oracle(
        m,
        &[r::pos(Predicate::R, x.clone())],
        std::slice::from_ref(&x),
        &doc,
    );
    if !expected.undefined.is_empty() {
        // All completions between lower and upper, including each stable model (NC2:
        // exactly p or exactly q), plus two byte strings outside that interval.
        for mask in 0..1usize << expected.undefined.len() {
            let mut candidate = m.clone();
            for (i, f) in expected.undefined.iter().enumerate() {
                if mask & (1 << i) != 0 {
                    candidate.insert(f.clone());
                }
            }
            expect(
                "completion",
                EAsk::Model(r::lines(&candidate, &doc).concat().into_bytes()),
                unsettled(),
            )?;
        }
        for bytes in [vec![], vec![0xff]] {
            expect("undefined", EAsk::Model(bytes), unsettled())?;
        }
        return expect("undefined answer", op.ask(&rows), unsettled());
    }
    expect("model", EAsk::Model(list.clone()), Outcome::Verified(n))?;
    for (name, bytes) in edits(&lines, p.index) {
        let line = first_difference(&list, &bytes);
        expect(
            name,
            EAsk::Model(bytes),
            refused(&format!("model(line({line}))")),
        )?;
    }
    expect("operator", op.ask(&rows), Outcome::Verified(n))?;
    // D has two distinct rows in every member of the domain, including those where
    // the operator answer is empty. Its second row can itself be an identity.
    let domain = &questions()[1];
    let mut values = m
        .iter()
        .filter(|f| f.predicate == Predicate::D)
        .map(|f| f.args[0].render(&doc));
    let a = values.next().unwrap();
    let b = values.next().unwrap();
    assert_eq!(a, "a");
    assert!(values.next().is_none());
    let right = format!("solutions([sol([{a}]),sol([{b}])])");
    expect("domain", domain.ask(&right), Outcome::Verified(n))?;
    let second = refused("answers(line(2))");
    for (label, result) in [
        ("wrong result", "solutions([])".to_owned()),
        (
            "out of order",
            format!("solutions([sol([{b}]),sol([{a}])])"),
        ),
        (
            "duplicate",
            format!("solutions([sol([{a}]),sol([{a}]),sol([{b}])])"),
        ),
    ] {
        expect(label, domain.ask(&result), second.clone())?;
    }
    expect(
        "wrong qsha",
        domain.bytes(r::answers(op.sha, &right)),
        second,
    )?;
    let mut wrong = r::answers(domain.sha, &right);
    wrong[2] = b'r';
    expect(
        "wrong qid comment",
        domain.bytes(wrong),
        refused("answers(line(1))"),
    )?;
    let test = if rows == "solutions([])" {
        "no(finite_failure)"
    } else {
        "yes"
    };
    expect("yes/no", questions()[3].ask(test), Outcome::Verified(n))?;
    let v = Term::Var(1);
    let goal = model::Goal::Positive(model::literal(Predicate::V, vec![x.clone(), v.clone()]));
    let result = r::answer_oracle(m, &[goal], &[x.clone(), v], &doc);
    expect("numeric", questions()[4].ask(&result), Outcome::Verified(n))?;
    // Two schema goals share a variable; the row names it first, the goals last.
    let y = Term::Var(1);
    let edge = model::literal(Predicate::E, vec![x.clone(), y.clone()]);
    let goals = [model::Goal::Positive(edge), r::pos(Predicate::P, y.clone())];
    let result = r::answer_oracle(m, &goals, &[y, x], &doc);
    expect("join", questions()[8].ask(&result), Outcome::Verified(n))?;
    expect(
        "computed",
        questions()[2].ask("solutions([sol([rational(1,3),exactly])])"),
        Outcome::Verified(n),
    )
}

fn unsettled() -> Outcome {
    indeterminate("internal(unsettled)")
}

pub fn first_difference(expected: &[u8], given: &[u8]) -> usize {
    assert_ne!(expected, given, "inert list edit");
    1 + expected
        .iter()
        .zip(given)
        .take_while(|(a, b)| a == b)
        .filter(|(a, _)| **a == b'\n')
        .count()
}

fn edits(lines: &[String], selector: usize) -> Vec<(&'static str, Vec<u8>)> {
    let mut trials = vec![];
    let at = selector % lines.len();
    let mut changed = lines.to_vec();
    changed.remove(at);
    trials.push(("drop", changed.concat().into_bytes()));
    changed.insert(at, lines[at].clone());
    changed.insert(at, lines[at].clone());
    trials.push(("duplicate", changed.concat().into_bytes()));
    changed.remove(at);
    changed.swap(at, (at + 1) % lines.len());
    trials.push(("swap", changed.concat().into_bytes()));
    let original = lines.concat();
    let mut changed = original.as_bytes().to_vec();
    changed.extend_from_slice(b"foreign(b).\n");
    trials.push(("foreign", changed));
    let mut changed = original.as_bytes().to_vec();
    changed[selector % original.len()] ^= 1;
    trials.push(("flip", changed));
    trials.push((
        "missing LF",
        original.as_bytes()[..original.len() - 1].to_vec(),
    ));
    trials.push(("CRLF", original.replace('\n', "\r\n").into_bytes()));
    trials.push(("suffix", [original.as_bytes(), b" \0"].concat()));
    trials.push(("invalid UTF-8", [original.as_bytes(), b"\xff"].concat()));
    trials.push(("spelling", original.replacen('(', "( ", 1).into_bytes()));
    // A two-valued program has no second stable model. This one belongs to the
    // neighbour with a fresh, otherwise unmentioned unit (arity 1 sorts first).
    trials.push((
        "other stable list",
        [b"guideline_exclusion(fresh).\n", original.as_bytes()].concat(),
    ));
    trials
}

// ckc-kernel has no hashing dependency. The public suite recomputes every digest
// over these same raw bytes before crediting the frozen questions.
pub struct Question {
    pub raw: Vec<u8>,
    pub sha: &'static str,
}
impl Question {
    fn bytes(&self, bytes: Vec<u8>) -> EAsk {
        EAsk::Answers(
            ESrc::Bytes(self.raw.clone()),
            self.sha.as_bytes().to_vec(),
            bytes,
        )
    }
    pub fn ask(&self, result: &str) -> EAsk {
        self.bytes(r::answers(self.sha, result))
    }
}
pub fn questions() -> &'static [Question; 10] {
    static Q: OnceLock<[Question; 10]> = OnceLock::new();
    Q.get_or_init(|| {
        [
            (
                "guideline_operator(actual,A,should)",
                "[answer(A,wh(what))]",
                "55310b08836242edbeaca6ef495c92396371d9e361aa88505a146701b70f9d71",
            ),
            (
                "guideline_entity(actual,A,domain,countable)",
                "[answer(A,wh(what))]",
                "734e04aded9e5cab07aab84cd10c740bdd835296b2ec3a56521c7e0296789fa9",
            ),
            (
                "guideline_quotient(exactly,1,exactly,3,A,B)",
                "[answer(B,wh(what)),answer(A,wh(what))]",
                "899491879473e88f000a2f99f15b4edf10eb3fd6a58841297834c7211b3dea34",
            ),
            (
                "guideline_operator(actual,A,should)",
                "[]",
                "2ac2d53cda827f54ae5cdc79863b2fd1cfc4c849b03936a059f18bbdee3f2f94",
            ),
            (
                "guideline_cardinality(actual,result,na,A,B)",
                "[answer(A,wh(what)),answer(B,wh(what))]",
                "6a0961d5c9127f4a743f4b2138ac53a5b12d3539f7014898ab70497bb4749076",
            ),
            (
                "guideline_event(actual,'$guideline_id'(product,k,1,A,[]),p)",
                "[answer(A,wh(what))]",
                "afc5cacbf88c6c97a328102d1c61f4e9234bbdf5813a9af77d5049a75f23a7b4",
            ),
            (
                "guideline_event(actual,'$guideline_id'(product,k,1,ref(1),A),p)",
                "[answer(A,wh(what))]",
                "3f248acb400106819fe806e8305c464e0384864a66e18dbf38df3b571d6e4667",
            ),
            (
                "guideline_event(actual,'$guideline_id'(product,k,1,ref(2),A),q)",
                "[answer(A,wh(what))]",
                "56e3008a116b1736c02da61be38d4bcaffdeddbe1582d34bbf30f37b08952953",
            ),
            (
                "','(guideline_preference(actual,e,A,B),guideline_entity(actual,B,p,countable))",
                "[answer(B,wh(what)),answer(A,wh(what))]",
                "6243932d8b972edbbfdcaf07b52ce59e435a253cc174782c2cd8f27cff3b9453",
            ),
            (
                "','(guideline_event(actual,A,v),guideline_event(actual,A,w))",
                "[]",
                "97573e5e58378483e05cc997726b5f1e73c6c0fb8d812601f1e235627f733717",
            ),
        ]
        .map(|(g, rows, sha)| Question {
            raw: r::query_text(g, rows),
            sha,
        })
    })
}

#[test]
fn p2_r4_bind_slot_and_dependency_list() {
    let docs = vec![r::raw_document(
        "k",
        &[
            "guideline_event(actual,'$guideline_id'(product,k,1,ref(1),[]),p)",
            "guideline_event(actual,'$guideline_id'(product,k,1,ref(2),[X]),q) :- guideline_event(actual,X,p)",
        ],
    )];
    let mut warm = checker::open(&docs).unwrap();
    for (q, want) in questions()[5..].iter().zip([
        "solutions([sol([ref(1)])])",
        "solutions([sol([[]])])",
        "solutions([sol([['$guideline_id'(product,k,1,ref(1),[])]])])",
    ]) {
        assert_eq!(warm(&vec![], &vec![], &q.ask(want)), Outcome::Verified(4));
    }
}

#[test]
fn p2_join_rows_in_their_own_order() {
    let docs = vec![r::raw_document(
        "k",
        &[
            "guideline_preference(actual,e,a,b)",
            "guideline_preference(actual,e,b,a)",
            "guideline_entity(actual,b,p,countable)",
        ],
    )];
    let mut warm = checker::open(&docs).unwrap();
    let q = &questions()[8];
    for (result, want) in [
        ("solutions([sol([b,a])])", Outcome::Verified(5)),
        ("solutions([sol([a,b])])", refused("answers(line(2))")),
        (
            "solutions([sol([a,b]),sol([b,a])])",
            refused("answers(line(2))"),
        ),
    ] {
        assert_eq!(warm(&vec![], &vec![], &q.ask(result)), want, "{result}");
    }
}

pub fn controls() {
    let p = Program::new("control", 0, &[model::atom("a"), model::atom("b")]);
    let expected = oracle::evaluate(&p);
    let all = |_: &EAsk| Outcome::Verified(expected.truth.len());
    let refusal = |_: &EAsk| refused("model(line(1))");
    let model = grade(&p, &expected, all).unwrap_err();
    assert!(model.starts_with("drop: Verified"), "{model}");
    let no = grade(&p, &expected, refusal).unwrap_err();
    assert!(no.starts_with("model: Refused"), "{no}");
    let exact = r::lines(&expected.truth, &r::doc(&p)).concat().into_bytes();
    let answers = grade(&p, &expected, |ask| match ask {
        EAsk::Model(b) if *b != exact => {
            refused(&format!("model(line({}))", first_difference(&exact, b)))
        }
        _ => all(ask),
    })
    .unwrap_err();
    assert!(answers.starts_with("wrong result: Verified"), "{answers}");
    eprintln!("controls fired: accept-all at drop + wrong result, refuse-all at correct list");
}
