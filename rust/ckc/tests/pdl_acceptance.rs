// Contract pdl P1–P8: per-document form history, decision insertion + conflicts across
// real requests, locks and loopback threads. CKC_PDL_TEST_BIN selects a prebuilt ckc.
#![cfg(target_os = "linux")]

#[path = "support/copy_tree.rs"]
mod copy_tree;
#[path = "pdl-acceptance/driver.rs"]
mod driver;
#[path = "../../../tests/frozen-pages/frm.rs"]
mod frm;
#[path = "support/prop.rs"]
mod prop;
#[path = "../../../tests/frozen-pages/rvk.rs"]
mod rvk;
#[path = "../../../tests/frozen-pages/vbd.rs"]
mod vbd;

use driver::{Case, NOW, Server, cli, expect};
use sha2::{Digest, Sha256};
use std::fs;
use std::os::unix::fs::symlink;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

const A: &str = "a-10";
const B: &str = "a-2";
const Z: &str = "z";
const HEADER: &str = "# format: docid<TAB>review_sha256<TAB>ace_commit<TAB>verdict<TAB>reviewer<TAB>date<TAB>comment\n";
const EARLY: &str = "0001-01-01T00:00:00Z";
const LATE: &str = "9999-12-31T23:59:59Z";
const BOTH: [[&str; 2]; 2] = [[A, B], [B, A]];

fn sha(s: &str) -> String {
    Sha256::digest(s.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

// K4 bundle_block over the fixture's component digests, independent of the GET.
fn subject(doc: &str) -> String {
    let manifest = include_str!(
        "../../../tests/ui/green/basic/tree/guidelines/alpha/audit/review-manifest.tsv"
    );
    let fields: Vec<_> = manifest
        .lines()
        .find(|s| s.split_once('\t').is_some_and(|(id, _)| id == doc))
        .unwrap()
        .split('\t')
        .collect();
    let [_, ace, cov, pay, words, review] = fields[..] else {
        panic!("manifest row")
    };
    let hash = sha(&format!(
        "bundle v3 {doc}\nace {ace}\ncoverage {cov}\npayload {pay}\nwords {words}\n"
    ));
    assert_eq!(hash, review);
    hash
}

// The oracle works on complete LF-terminated lines. Equal keys retain *file* order.
fn rows(ledger: &str) -> impl Iterator<Item = &str> {
    ledger.split_inclusive('\n').skip(1)
}

fn digest(ledger: &str, doc: &str) -> String {
    let own: String = rows(ledger)
        .filter(|s| s.split_once('\t').unwrap().0 == doc)
        .collect();
    if own.is_empty() {
        "absent".into()
    } else {
        sha(&own)
    }
}

fn sorted(mut lines: Vec<&str>) -> String {
    lines.sort_by_key(|line| {
        let mut fields = line.split('\t');
        (fields.next().unwrap(), fields.nth(4).unwrap())
    });
    format!("{HEADER}{}", lines.concat())
}

fn insert(ledger: &str, row: &str) -> String {
    sorted(rows(ledger).chain([row]).collect())
}

fn old(doc: &str, when: &str, note: &str) -> String {
    format!("{doc}\t{}\t\trejected\tOld\t{when}\t{note}\n", subject(doc))
}

fn history(doc: &str) -> String {
    let stale = old(doc, NOW, "earlier & naïve ").replace(&subject(doc), &"f".repeat(64));
    format!(
        "{HEADER}{stale}{}{}",
        old(doc, NOW, "tied"),
        old(doc, LATE, "last")
    )
}

fn field<'a>(page: &'a str, name: &str) -> &'a str {
    let open = format!("<input type=\"hidden\" name=\"{name}\" value=\"");
    assert_eq!(page.matches(&open).count(), 1, "{name}");
    page.split_once(&open).unwrap().1.split_once('"').unwrap().0
}

fn decision(doc: &str) -> (&'static str, &'static str) {
    if doc == A {
        ("approved", "Ana")
    } else {
        ("rejected", "Bo")
    }
}

fn submitted(doc: &str, head: &str, date: &str) -> String {
    let (verdict, name) = decision(doc);
    format!(
        "{doc}\t{}\t{head}\t{verdict}\t{name}\t{date}\tA + B & C\n",
        subject(doc)
    )
}

// Post the actual form, including the rendered ledger value. A bad GET must not
// prevent the old program from reaching the write path in the red replay.
fn form(page: &str, doc: &str, head: &str) -> String {
    let (verdict, name) = decision(doc);
    let review = field(page, "review_sha256");
    assert_eq!(review, subject(doc));
    assert_eq!(field(page, "commit"), head);
    let ledger = field(page, "ledger_sha256");
    let csrf = field(page, "csrf");
    format!(
        "verdict={verdict}&reviewer={name}&comment=A+%2B+B+%26+C&review_sha256={review}&ledger_sha256={ledger}&csrf={csrf}&commit={head}"
    )
}

#[track_caller]
fn ledger_eq(case: &Case, expected: &str) {
    assert_eq!(case.bytes(), expected);
    case.clean();
}

fn in_turn(case: &Case, before: &str, order: [&str; 2]) {
    if !before.is_empty() {
        case.install(before.as_bytes());
    }
    let pages = order.map(|id| case.get(id));
    let mut expected = before.to_string();
    for (id, page) in order.into_iter().zip(&pages) {
        let raw = cli(&mut case.post(id, &form(page, id, &case.head)));
        expect(&raw, 303);
        expected = insert(&expected, &submitted(id, &case.head, NOW));
        ledger_eq(case, &expected);
    }
    for (id, page) in order.into_iter().zip(pages) {
        assert_eq!(field(&page, "ledger_sha256"), digest(before, id));
    }
}

#[test]
fn p1_two_documents_in_both_orders() {
    let other = insert("", &old(Z, EARLY, "a-10"));
    let both = insert(
        &insert(&history(A), &old(B, EARLY, "")),
        &old(Z, LATE, "tail"),
    );
    for before in ["", &other, &both, HEADER] {
        for order in BOTH {
            in_turn(&Case::committed(), before, order);
        }
    }
}

#[test]
fn p1_generated_histories_keep_all_rows_and_ties() {
    let case = Case::new("green/basic");
    let entries = proptest::collection::vec((0..3usize, 0..3usize, 0..4usize), 0..13);
    prop::check(12, (entries, 0..2usize), |(entries, order)| {
        let lines: Vec<_> = entries
            .iter()
            .map(|&(id, date, note)| {
                old(
                    [A, B, Z][id],
                    [EARLY, NOW, LATE][date],
                    ["", "#", " a-2 ", "a-10 + Ω"][note],
                )
            })
            .collect();
        let before = sorted(lines.iter().map(String::as_str).collect());
        in_turn(&case, &before, BOTH[order]);
        Ok(())
    });
}

#[test]
fn p1_oracle_rejects_append_and_duplicate() {
    let tail = old(Z, NOW, "tail");
    let before = history(A) + &tail;
    let row = submitted(A, "", NOW);
    let expected = insert(&before, &row);
    let case = Case::new("green/basic");
    case.install(expected.as_bytes());
    ledger_eq(&case, &expected);
    // Use the P1 comparison, changing only the reference ledger.
    for planted in [before + &row, expected.clone() + &tail] {
        assert!(std::panic::catch_unwind(|| ledger_eq(&case, &planted)).is_err());
    }
}

fn changes(doc: &str) -> Vec<(String, String)> {
    let full = history(doc);
    let short = full.replacen(rows(&full).next().unwrap(), "", 1);
    let single = insert("", &old(doc, EARLY, "only"));
    let flipped = format!(
        "{HEADER}{}{}{}",
        rows(&full).nth(1).unwrap(),
        rows(&full).next().unwrap(),
        rows(&full).nth(2).unwrap()
    );
    vec![
        (short.clone(), full.clone()),
        (full.clone(), full.replace("naïve", "naive")),
        (full.clone(), short),
        (full, flipped),
        (HEADER.into(), single.clone()),
        (single, HEADER.into()),
    ]
}

fn conflict(raw: &str) {
    expect(raw, 409);
    assert!(raw.contains("<!-- ui: verdict: ledger changed -->"));
}

#[test]
fn p2_same_document_over_http() {
    let case = Case::committed();
    let site = Server::start(&case);
    for (before, after) in changes(A) {
        case.install(before.as_bytes());
        let body = form(&site.get(A), A, &case.head);
        case.install(after.as_bytes());
        conflict(&site.post(A, &body).receive());
        ledger_eq(&case, &after);
    }
}

fn under_lock(case: &Case, change: impl FnOnce()) -> String {
    let body = form(&case.get(A), A, &case.head);
    let held = case.hold();
    let pending = case.queue(A, &body);
    held.wait(&pending, 1);
    change();
    drop(held.unlink());
    pending.receive()
}

#[test]
fn p3_other_document_while_queued() {
    let case = Case::committed();
    for (before, after) in changes(B) {
        let own = old(A, NOW, "prior A");
        case.install(insert(&before, &own).as_bytes());
        let changed = insert(&after, &own);
        let raw = under_lock(&case, || case.install(changed.as_bytes()));
        expect(&raw, 303);
        ledger_eq(&case, &insert(&changed, &submitted(A, &case.head, NOW)));
    }
}

#[test]
fn p3_same_document_while_queued() {
    let case = Case::committed();
    for (before, after) in changes(A) {
        case.install(before.as_bytes());
        conflict(&under_lock(&case, || case.install(after.as_bytes())));
        ledger_eq(&case, &after);
    }
}

// D5: a wait spans the entire decision, including the ancestor check.
#[test]
fn p3_head_rewritten_while_queued() {
    let case = Case::committed();
    let raw = under_lock(&case, || {
        case.git(&["commit", "--amend", "-qm", "new root"]);
        assert_ne!(case.head, case.git(&["rev-parse", "HEAD"]));
    });
    expect(&raw, 409);
    assert!(raw.contains("<!-- ui: verdict: commit does not hold the reviewed bundle -->"));
    assert!(!case.ledger().try_exists().unwrap());
    case.clean();
}

#[test]
fn p4_invalid_ledger_after_wait() {
    let valid = insert("", &old(B, NOW, "other"));
    let wrong_order = format!("{valid}{}", old(A, NOW, "out of order"));
    let mut bad_encoding = valid.as_bytes().to_vec();
    let end = bad_encoding.len();
    bad_encoding[end - 2] = 0xff;
    for bytes in [wrong_order.as_bytes(), &bad_encoding] {
        let case = Case::committed();
        expect(&under_lock(&case, || case.install(bytes)), 500);
        assert_eq!(fs::read(case.ledger()).unwrap(), bytes);
        case.clean();
    }
    let case = Case::committed();
    let target = case.audit.join("target.tsv");
    fs::write(&target, &valid).unwrap();
    expect(
        &under_lock(&case, || symlink(&target, case.ledger()).unwrap()),
        500,
    );
    assert_eq!(fs::read_link(case.ledger()).unwrap(), target);
    ledger_eq(&case, &valid);
    let case = Case::committed();
    let marker = case.ledger().join("keep");
    expect(
        &under_lock(&case, || {
            fs::create_dir(case.ledger()).unwrap();
            fs::write(&marker, &valid).unwrap();
        }),
        500,
    );
    assert!(case.ledger().symlink_metadata().unwrap().is_dir());
    assert_eq!(fs::read_dir(case.ledger()).unwrap().count(), 1);
    assert_eq!(fs::read_to_string(marker).unwrap(), valid);
    case.clean();
}

#[test]
fn p5_wrong_history_or_bad_grammar() {
    let case = Case::new("red/verdict-ok-append");
    let ledger = case.bytes();
    for (doc, wrong, status) in [
        (B, digest(&ledger, A), 409),
        (B, "absent".into(), 409),
        (B, "a".repeat(63), 400),
        (B, "A".repeat(64), 400),
        (B, "a".repeat(65), 400),
        (B, sha(&ledger), 409),
    ] {
        assert_ne!(wrong, digest(&ledger, doc));
        let page = case.get(doc);
        let form = form(&page, doc, "").replace(
            &format!("ledger_sha256={}", field(&page, "ledger_sha256")),
            &format!("ledger_sha256={wrong}"),
        );
        let raw = cli(&mut case.post(doc, &form));
        if status == 409 {
            conflict(&raw);
        } else {
            expect(&raw, 400);
            assert!(raw.contains("<!-- ui: verdict: invalid ledger_sha256 -->"));
        }
        ledger_eq(&case, &ledger);
    }
    let ledger = history(A);
    case.install(ledger.as_bytes());
    let page = case.get(B);
    assert_eq!(field(&page, "ledger_sha256"), "absent");
    let body = form(&page, B, "").replace(
        "ledger_sha256=absent",
        &format!("ledger_sha256={}", sha("")),
    );
    conflict(&cli(&mut case.post(B, &body)));
    ledger_eq(&case, &ledger);
}

#[test]
fn p6_other_decision_changes_only_the_reviewer_names() {
    for initial in [HEADER.to_owned(), insert("", &old(A, EARLY, "keep"))] {
        let case = Case::committed();
        case.install(initial.as_bytes());
        let before = case.get(A);
        let raw = cli(&mut case.post(B, &form(&case.get(B), B, &case.head)));
        expect(&raw, 303);
        ledger_eq(&case, &insert(&initial, &submitted(B, &case.head, NOW)));
        let name = if initial == HEADER { "" } else { "Old" };
        let expected = before
            .replace(
                &format!("list=\"reviewer-names\" value=\"{name}\""),
                "list=\"reviewer-names\" value=\"Bo\"",
            )
            .replace(
                "<datalist id=\"reviewer-names\">",
                "<datalist id=\"reviewer-names\"><option value=\"Bo\"></option>",
            );
        assert_ne!(before, expected);
        let after = case.get(A);
        assert_eq!(field(&after, "ledger_sha256"), digest(&initial, A));
        assert_eq!(sha(&after), sha(&expected));
    }
}

// Pins = 024bb16e tests/ui/green/verdicts/golden/g/alpha/doc/contested.html +
// red/verdict-{origin/port,subject-drift/post,cas-conflict/second}.stdout.golden.
// Reverse only the contract's deltas, so a simultaneous re-pin cannot mask drift.
#[test]
fn p7_fixture_page_changes_only_the_hidden_value() {
    let case = Case::new("green/verdicts");
    let ledger = case.bytes();
    let raw = cli(&mut case.request("GET", "contested"));
    expect(&raw, 200);
    let page = raw.split_once("\n\n").unwrap().1;
    let value = field(page, "ledger_sha256");
    assert_eq!(value, digest(&ledger, "contested"));
    let pinned = sha(&vbd::back(&ledger));
    let baseline = vbd::back(&rvk::map(page, false).replace(
        &format!("name=\"ledger_sha256\" value=\"{value}\""),
        &format!("name=\"ledger_sha256\" value=\"{pinned}\""),
    ));
    assert_eq!(
        sha(&baseline),
        "f5a3ba4ba04c5d48faa9957627017db83aea1d3a208a231fa996d3c49b24a015"
    );
}

#[test]
fn p7_origin_and_subject_precede_ledger() {
    let case = Case::committed();
    let body = form(&case.get(B), B, &case.head);
    let stale = insert("", &old(B, NOW, "now stale"));
    case.install(stale.as_bytes());
    let origin = cli(case
        .post(B, &body)
        .args(["--header", "Origin:http://127.0.0.1:1"]));
    expect(&origin, 403);
    assert_eq!(
        sha(&frm::map(&rvk::map(&origin, false), false)),
        "5788a056fef393581d86268fcde98cec663e90834cd4c4b9346524939af1a9f1"
    );
    ledger_eq(&case, &stale);
    case.change_subject();
    assert_ne!(field(&case.get(B), "review_sha256"), subject(B));
    let changed = cli(&mut case.post(B, &body));
    expect(&changed, 409);
    assert_eq!(
        sha(&vbd::back(&frm::map(&rvk::map(&changed, false), false))),
        "6b459205407c8636395ea59bd76c871a814920491c2bf3f69cfd76f1d59fe077"
    );
    ledger_eq(&case, &stale);
}

#[test]
fn p7_ledger_conflict_changes_only_the_copy() {
    let case = Case::new("green/basic");
    let body = form(&case.get(A), A, "");
    let changed = history(A);
    case.install(changed.as_bytes());
    let raw = cli(&mut case.post(A, &body));
    conflict(&raw);
    ledger_eq(&case, &changed);
    let new = "The decisions on this document changed after this page was loaded. The decision was not recorded. Open the document page again and check the current state.";
    assert_eq!(raw.matches(new).count(), 1);
    let baseline = raw.replace(
        "The decisions on this document changed after this page was loaded.",
        "Another decision was recorded for this guideline before this one.",
    );
    assert_eq!(
        sha(&frm::map(&rvk::map(&baseline, false), false)),
        "6acd08a3defbb1280ea7ba0aed890c03c027cc0f55dabb1c79e3a9f3a1fb0b52"
    );
}

fn seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

// Only the CLI takes --now. For HTTP, enumerate all UTC seconds during the requests;
// no unvalidated timestamp from the output can enter the reference ledger.
fn live_row(case: &Case, doc: &str, start: u64) -> String {
    let end = seconds();
    assert!(end - start < 90);
    let ledger = case.bytes();
    for t in start..=end {
        let when =
            cli(Command::new("date").args(["-u", "-d", &format!("@{t}"), "+%Y-%m-%dT%H:%M:%SZ"]));
        let row = submitted(doc, &case.head, when.trim());
        if rows(&ledger).any(|r| r == row) {
            return row;
        }
    }
    panic!("no submitted {doc} row with a timestamp between {start} and {end}");
}

#[test]
fn p1_two_pages_over_http() {
    let case = Case::committed();
    let site = Server::start(&case);
    let pages = [A, B].map(|id| site.get(id));
    let start = seconds();
    let mut expected = String::new();
    for (id, page) in [A, B].into_iter().zip(pages) {
        expect(&site.post(id, &form(&page, id, &case.head)).receive(), 303);
        expected = insert(&expected, &live_row(&case, id, start));
        ledger_eq(&case, &expected);
    }
}

fn together(case: &Case, site: Option<&Server>) {
    let before = insert("", &old(Z, EARLY, "untouched"));
    for force_order in [false, true] {
        for [one, two] in BOTH {
            case.install(before.as_bytes());
            let page = |id| site.map_or_else(|| case.get(id), |s| s.get(id));
            let bodies = [one, two].map(|id| form(&page(id), id, &case.head));
            let send = |id, body| site.map_or_else(|| case.queue(id, body), |s| s.post(id, body));
            let submitted_row = |id, start| {
                if site.is_some() {
                    live_row(case, id, start)
                } else {
                    submitted(id, &case.head, NOW)
                }
            };
            let start = seconds();
            let lock = case.hold();
            let second = send(two, &bodies[1]);
            lock.wait(&second, 1);
            // Same-inode contention exercises the genuine race. Then pin each winner
            // by delaying the other on the now-orphaned first inode (ui_lock).
            let (lock, orphan) = if force_order {
                let orphan = lock.unlink();
                (case.hold(), Some(orphan))
            } else {
                (lock, None)
            };
            let first = send(one, &bodies[0]);
            lock.wait(&first, if !force_order && site.is_some() { 2 } else { 1 });
            drop(lock.unlink());
            let raw = first.receive();
            if force_order {
                expect(&raw, 303);
                assert_eq!(case.bytes(), insert(&before, &submitted_row(one, start)));
            }
            drop(orphan);
            let next = second.receive();
            expect(&raw, 303);
            expect(&next, 303);
            let first = insert(&before, &submitted_row(one, start));
            ledger_eq(case, &insert(&first, &submitted_row(two, start)));
        }
    }
}

#[test]
fn p8_two_request_processes() {
    together(&Case::committed(), None);
}

#[test]
fn p8_two_connections_to_one_server() {
    let case = Case::committed();
    let server = Server::start(&case);
    together(&case, Some(&server));
}
