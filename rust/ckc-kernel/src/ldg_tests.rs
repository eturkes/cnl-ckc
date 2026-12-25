// Contract ldg P1/P3/P4: scalar oracle against the ledger + form, first refusal and exact ledger diagnostics. No variables.
use crate::contract::{check_ledger, check_render, ui_post_outcome, ui_posted_commit};
use crate::{EBundle, EPostDocument, EPostGuideline, EPostOutcome, EPostState, ERequest, ESrc};

const HEADER: &str = "# format: docid<TAB>review_sha256<TAB>ace_commit<TAB>verdict<TAB>reviewer<TAB>date<TAB>comment\n";
const DIGEST: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";
const DATE: &str = "2024-02-29T12:34:56Z";
const CONTEXTS: [(&str, &str); 2] = [("", ""), ("é →", "法 €")];

// The reference counts Unicode scalars; no lead/continuation-byte logic.
fn hidden(c: char) -> bool {
    matches!(c, '\u{80}'..='\u{9f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

fn samples() -> impl Iterator<Item = char> {
    ('\0'..=' ')
        .chain('\u{7e}'..='\u{a0}')
        .chain('\u{200b}'..='\u{200f}')
        .chain('\u{2028}'..='\u{202f}')
        .chain('\u{2065}'..='\u{206a}')
        .chain([
            '\u{ad}',
            'é',
            'א',
            'ی',
            '→',
            '法',
            '€',
            '\u{e0001}',
            char::MAX,
        ])
}

#[test]
fn p1_reference_distinguishes_narrow_and_wide_plants() {
    assert_eq!(samples().filter(|&c| hidden(c)).count(), 41);
    let plants: [fn(char) -> bool; 7] = [
        |c| ('\u{80}'..='\u{9f}').contains(&c),
        |c| hidden(c) && c >= '\u{202a}',
        |c| hidden(c) && c != '\u{9f}',
        |c| hidden(c) && c != '\u{202e}',
        |c| hidden(c) && c != '\u{2069}',
        |c| hidden(c) || c == '\u{a0}',
        |c| hidden(c) || c == '\u{200e}',
    ];
    for plant in plants {
        assert!(samples().any(|c| plant(c) != hidden(c)));
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Field {
    Reviewer,
    Comment,
}
use Field::*;

impl Field {
    fn pair(self, text: &str) -> (&str, &str) {
        match self {
            Reviewer => (text, "ok"),
            Comment => ("Ana", text),
        }
    }

    fn name(self) -> &'static str {
        match self {
            Reviewer => "reviewer",
            Comment => "comment",
        }
    }
}

fn row(name: &str, comment: &str) -> String {
    format!("z\t{DIGEST}\t{COMMIT}\tapproved\t{name}\t{DATE}\t{comment}\n")
}

fn ledger(bytes: Vec<u8>, known: &Vec<Vec<u8>>) -> (usize, Option<String>) {
    let (rows, issue) = check_ledger(&ESrc::Bytes(bytes), known);
    let message = issue.map(|v| {
        let r = check_render(&v);
        assert_eq!(r.rc, 1);
        String::from_utf8(r.out).unwrap()
    });
    (rows.len(), message)
}

// Split by field and context so the test runner can schedule the four full
// scalar sweeps separately. Only the subject scalar varies within a sweep.
fn every_scalar(field: Field, (left, right): (&str, &str)) {
    let known = vec![b"z".to_vec()];
    let text = format!("{left}@{right}");
    let (name, note) = field.pair(&text);
    let template = format!("{HEADER}{}", row(name, note));
    let (head, tail) = template.split_once('@').unwrap();
    let mut n = 0;
    for c in (' '..=char::MAX).filter(|&c| c != '\u{7f}') {
        n += 1;
        let input = format!("{head}{c}{tail}");
        let expected = if hidden(c) {
            (
                0,
                Some(format!(
                    "ckc: adjudication: ledger row 2 {}\n",
                    field.name()
                )),
            )
        } else {
            (1, None)
        };
        assert_eq!(
            ledger(input.into_bytes(), &known),
            expected,
            "{field:?} {c:?}"
        );
    }
    assert_eq!(n, 0x110000 - 0x800 - 33);
}

#[test]
fn p1_reviewer_every_scalar() {
    every_scalar(Reviewer, CONTEXTS[0]);
}
#[test]
fn p1_reviewer_every_scalar_between_neighbors() {
    every_scalar(Reviewer, CONTEXTS[1]);
}
#[test]
fn p1_comment_every_scalar() {
    every_scalar(Comment, CONTEXTS[0]);
}
#[test]
fn p1_comment_every_scalar_between_neighbors() {
    every_scalar(Comment, CONTEXTS[1]);
}

#[test]
fn p4_first_bad_row_matches_del_after_a_valid_prefix() {
    let known = vec![b"z".to_vec()];
    let prefix = format!("{HEADER}{}", row("Ana", ""));
    for field in [Reviewer, Comment] {
        let at = |c| {
            let text = format!("é→{c}法€");
            let (name, note) = field.pair(&text);
            let data = format!("{prefix}{}{}", row(name, note), row("", ""));
            ledger(data.into_bytes(), &known)
        };
        let control = at('\u{7f}');
        assert_eq!(
            control,
            (
                1,
                Some(format!(
                    "ckc: adjudication: ledger row 3 {}\n",
                    field.name()
                ))
            )
        );
        for c in samples().filter(|&c| hidden(c)) {
            assert_eq!(at(c), control, "{field:?} {c:?}");
        }
    }
}

// L1 is total on library bytes too. Neither truncation nor a continuation byte
// alone is a match. A complete pattern still counts after a non-UTF-8 byte.
#[test]
fn p1_ledger_non_utf8_is_a_byte_law() {
    let known = vec![b"z".to_vec()];
    for field in [Reviewer, Comment] {
        let (name, note) = field.pair("@");
        let template = format!("{HEADER}{}", row(name, note));
        let (a, b) = template.split_once('@').unwrap();
        for c in samples().filter(|&c| hidden(c)) {
            let mut buf = [0; 4];
            let pattern = c.encode_utf8(&mut buf).as_bytes();
            for i in 0..=pattern.len() {
                let input = [a.as_bytes(), &[0xff], &pattern[..i], b.as_bytes()].concat();
                let expected = if i == pattern.len() {
                    (
                        0,
                        Some(format!(
                            "ckc: adjudication: ledger row 2 {}\n",
                            field.name()
                        )),
                    )
                } else {
                    (1, None)
                };
                assert_eq!(
                    ledger(input, &known),
                    expected,
                    "{field:?} {c:?} prefix {i}"
                );
            }
            assert_eq!(
                ledger([a.as_bytes(), &pattern[1..], b.as_bytes()].concat(), &known),
                (1, None)
            );
        }
    }
}

fn state() -> EPostState {
    let bundle = EBundle {
        docid: b"z".to_vec(),
        ace: vec![],
        cov: vec![],
        pay: vec![],
        voc: vec![],
        review: DIGEST.into(),
    };
    let doc = EPostDocument {
        docid: b"z".to_vec(),
        render_error: None,
        decided: b"absent".to_vec(),
        at_commit: Some((COMMIT.into(), DIGEST.into())),
    };
    EPostState {
        port: 1234,
        token: b"yes".to_vec(),
        session: vec![],
        now: DATE.into(),
        commit: COMMIT.into(),
        models: Ok(vec![EPostGuideline {
            gid: b"g".to_vec(),
            documents: vec![doc],
            fresh: Ok(vec![bundle]),
            ledger: ESrc::Missing,
            ledger_digest: b"absent".to_vec(),
        }]),
    }
}

fn post(name: &str, note: &str) -> ERequest {
    ERequest {
        method: b"POST".to_vec(), path: b"/g/g/doc/z.html".to_vec(),
        host: b"127.0.0.1:1234".to_vec(), origin: Some(b"http://127.0.0.1:1234".to_vec()),
        cookie: None, content_type: b"application/x-www-form-urlencoded".to_vec(),
        body: Some(format!("verdict=approved&reviewer={name}&comment={note}&review_sha256={DIGEST}&ledger_sha256=absent&commit={COMMIT}&csrf=yes").into_bytes()),
    }
}

const NAME: &str = "The reviewer name is empty, or it holds a tab or a hidden control character. The decision was not recorded. Go back to the document page, type the name again, and submit the decision again.";
const NOTE: &str = "The comment holds a line break, a tab or a hidden control character. The decision was not recorded. Go back to the document page, type the comment again on one line, and submit the decision again.";
const OTHER: &str = "The submitted form was not valid. Go back to the document page, reload it, and submit the decision again.";
const DENIED: &str = "The request was refused. Open the document page again from this site and submit the decision again.";

#[track_caller]
fn refusal(outcome: EPostOutcome, detail: &str) {
    let EPostOutcome::Refused(r) = outcome else {
        panic!("expected refusal: {detail}")
    };
    let (status, copy) = match detail {
        "origin not allowed" | "invalid csrf token" => (403, DENIED),
        "invalid reviewer" => (400, NAME),
        "invalid comment" => (400, NOTE),
        _ => (400, OTHER),
    };
    let html = String::from_utf8(r.body).unwrap();
    assert_eq!(r.status, status, "{detail}");
    assert!(r.allow.is_empty() && r.location.is_empty() && r.set_cookie.is_empty());
    let fragment = format!("<p>{copy}</p>\n<!-- ui: verdict: {detail} -->");
    assert!(
        html.contains(&fragment),
        "expected {fragment}, got {:?}",
        html.split_once("<main").map(|(_, tail)| tail)
    );
}

#[test]
fn p1_form_raw_and_percent_encoded() {
    let s = state();
    for c in samples() {
        for (left, right) in CONTEXTS {
            let text = format!("{left}{c}{right}");
            let encoded: String = text.bytes().map(|b| format!("%{b:02x}")).collect();
            for value in [&text, &encoded] {
                for field in [Reviewer, Comment] {
                    let (name, note) = field.pair(value);
                    let req = post(name, note);
                    let commit = ui_posted_commit(req.body.as_ref().unwrap());
                    let outcome = ui_post_outcome(&req, &s);
                    if c < ' ' || c == '\x7f' || hidden(c) {
                        assert!(commit.is_none(), "{field:?} {value:?}");
                        refusal(outcome, &format!("invalid {}", field.name()));
                    } else {
                        assert_eq!(
                            commit.as_deref(),
                            Some(COMMIT.as_bytes()),
                            "{field:?} {value:?}"
                        );
                        let EPostOutcome::Prepared {
                            candidate,
                            response,
                            ..
                        } = outcome
                        else {
                            panic!("{field:?} {value:?}")
                        };
                        let (name, note) = field.pair(&text);
                        assert_eq!(response.status, 303);
                        assert_eq!(candidate, format!("{HEADER}{}", row(name, note)).as_bytes());
                    }
                }
            }
        }
    }
}

// The array, not field order in the body, defines the first fault. Missing
// body excludes faults inside that body. Include it against both outer guards.
#[test]
fn p3_first_fault_for_every_pair() {
    const ORDER: [&str; 16] = [
        "origin not allowed",
        "unsupported content type",
        "missing body",
        "body not decodable",
        "body not parseable",
        "missing field csrf",
        "duplicate field reviewer",
        "unknown field ui: verdict: invalid reviewer",
        "unknown field ui: verdict: invalid comment",
        "invalid verdict",
        "invalid reviewer",
        "invalid comment",
        "invalid review_sha256",
        "invalid ledger_sha256",
        "invalid commit",
        "invalid csrf token",
    ];
    let s = state();
    for (i, &first) in ORDER.iter().enumerate() {
        for &second in &ORDER[i..] {
            if first == "missing body" && second != first {
                continue;
            }
            let has = |fault: &str| first == fault || second == fault;
            let mut req = post("Ana", "ok");
            if has("origin not allowed") {
                req.origin = Some(b"null".to_vec());
            }
            if has("unsupported content type") {
                req.content_type.clear();
            }
            let mut body = String::from_utf8(req.body.take().unwrap()).unwrap();
            for (fault, from, to) in [
                ("invalid verdict", "verdict=approved", "verdict=no"),
                ("invalid reviewer", "reviewer=Ana", "reviewer=%C2%9B"),
                ("invalid comment", "comment=ok", "comment=\u{2069}"),
                ("invalid review_sha256", DIGEST, "a"),
                (
                    "invalid ledger_sha256",
                    "ledger_sha256=absent",
                    "ledger_sha256=A",
                ),
                ("invalid commit", COMMIT, "a"),
                ("invalid csrf token", "csrf=yes", "csrf=no"),
            ] {
                if has(fault) {
                    assert!(body.contains(from));
                    body = body.replace(from, to);
                }
            }
            if has("missing field csrf") {
                body.truncate(body.find("&csrf=").unwrap());
            }
            if has("duplicate field reviewer") {
                body.push_str("&reviewer=Bob");
            }
            for field in ["reviewer", "comment"] {
                let key = format!("ui: verdict: invalid {field}");
                if has(&format!("unknown field {key}")) {
                    body.push_str(&format!("&{}=x", key.replace(' ', "+")));
                }
            }
            if has("body not parseable") {
                body.push_str("&broken=%ff");
            }
            let mut bytes = body.into_bytes();
            if has("body not decodable") {
                bytes.push(0xff);
            }
            if !has("missing body") {
                req.body = Some(bytes);
            }
            refusal(ui_post_outcome(&req, &s), first);
        }
    }
}
