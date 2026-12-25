// The byte-level readers of untrusted + hand-written input, one entry each over the reader's own
// bytes (contract fz). `cargo-fuzz` targets (`rust/ckc-fuzz`) + the replay suite (`tests/readers.rs`)
// drive them; no command does, so the linker drops them from the program. An entry fails where its
// reader panics, exhausts its stack or memory, or breaks the law the entry states.
use crate::v1_cli::src_of;
use crate::{bench, ui};
use ckc_kernel::{EFileSrc, ESrc, EV1Verdict, contract};

pub type Reader = fn(&[u8]);
pub const READERS: [(&str, Reader); 11] = [
    ("answers", answers),
    ("bench_log", bench::fuzz::log),
    ("bench_tables", bench::fuzz::tables),
    ("composition", composition),
    ("coverage", coverage),
    ("form", ui::fuzz::form),
    ("ledger", ledger),
    ("manifest", manifest),
    ("prolog", prolog),
    ("request", |b| drop(ui::fuzz::read(b))),
    ("vocabulary", vocabulary),
];

pub fn run(name: &str, bytes: &[u8]) {
    let (_, reader) = READERS.iter().find(|(n, _)| *n == name).expect(name);
    reader(bytes);
}
// The control of `just fuzz`: the request reader with a panic behind a signed-in POST that it accepts
// with its body + a control byte in its path.
pub fn planted(b: &[u8]) {
    if let Some(request) = ui::fuzz::read(b)
        && request.body.is_some()
    {
        assert!(!request.path.iter().any(u8::is_ascii_control), "planted");
    }
}

// The one fixed composition of the `answers` entry: a document of one fact + its question.
const DOCUMENT: &[u8] = include_bytes!("../../../tests/v1/t-c813/doc.pl.in");
const QUESTION: &[u8] = include_bytes!("../../../tests/v1/t-c813/query.pl.in");
// The line between the parts of an input that stands for several files.
const PART: &[u8] = b"%%%%\n";

fn source(bytes: &[u8]) -> ESrc {
    src_of(bytes.to_vec())
}
fn prolog(b: &[u8]) {
    let accepts = |b: &[u8]| matches!(contract::v1_check(b), EV1Verdict::Ok);
    if accepts(b) {
        let text = contract::v1_read(b);
        assert!(accepts(&text), "read text refused");
    }
}
fn composition(b: &[u8]) {
    let _ = contract::v1_manifest(b"manifest.tsv", &source(b));
}
// An answers file, then a trace file: both readers run behind the composition's own load.
fn answers(b: &[u8]) {
    let cut = b.windows(PART.len()).position(|w| w == PART);
    let (answers, traces) = cut.map_or((b, &b[..0]), |at| (&b[..at], &b[at + PART.len()..]));
    let (m, q) = (source(b"doc.pl\tpayload.pl\n"), source(QUESTION));
    let (pls, payloads) = (vec![source(DOCUMENT)], vec![source(b"")]);
    let sha = |b: &[u8]| crate::trust::sha256_hex(b).into_bytes();
    let given = source(answers);
    if let Ok(run) =
        contract::v1_trace_open(b"m.tsv", &m, &pls, &payloads, &q, &sha(QUESTION), &given)
    {
        let lines = contract::v1_trace_lines(&run);
        let digests = lines.iter().map(|l| sha(l)).collect();
        let own = sha(answers);
        let _ = contract::v1_trace_check(run, &own, &source(traces), &digests);
    }
}
fn coverage(b: &[u8]) {
    ui::fuzz::coverage(b);
    let files = vec![(b"source/a.txt".to_vec(), EFileSrc::Bytes(b"text".to_vec()))];
    let _ = contract::check_coverage(b, &vec![b"d".to_vec()], &files, b"guidelines/a");
}
fn vocabulary(b: &[u8]) {
    let _ = contract::check_render(&contract::check_vocabulary(b"vocabulary.tsv", b));
    let row = b"r\tsource/a.txt\t1\t-\tace(d)\n";
    let files = vec![(b"source/a.txt".to_vec(), EFileSrc::Bytes(b"text".to_vec()))];
    if let Ok(c) = contract::check_coverage(row, &vec![b"d".to_vec()], &files, b"g") {
        let _ = contract::check_supersession(b"vocabulary.tsv", b, &c);
    }
}
fn manifest(b: &[u8]) {
    ui::fuzz::manifest(b);
    let (rows, issue) = contract::check_parse_manifest(&source(b), b"manifest.tsv");
    if issue.is_none() {
        assert_eq!(contract::check_print_manifest(&rows), b, "manifest reprint");
    }
}
fn ledger(b: &[u8]) {
    let ids = vec![b"d".to_vec(), b"e".to_vec()];
    // The law of its characters is the kernel's own, past the UTF-8 check.
    let source = || crate::v1_cli::review_src(b.to_vec());
    let (rows, issue) = contract::check_ledger(&source(), &ids);
    match issue {
        Some(issue) => drop(contract::check_render(&issue)),
        None => {
            let own = contract::ui_own_rows(&source(), &ids);
            assert!(rows.is_empty() || own.iter().any(|r| !r.is_empty()), "rows");
        }
    }
}
