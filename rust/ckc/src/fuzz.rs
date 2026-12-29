// The byte-level readers of untrusted + hand-written input, one entry each over the reader's own
// bytes (contract fz). `cargo-fuzz` targets (`rust/ckc-fuzz`) + the replay suite (`tests/readers.rs`)
// drive them; no command does, so the linker drops them from the program. An entry fails where its
// reader panics, exhausts its stack or memory, or breaks the law the entry states; it answers whether
// the input passed the entry's readers (`bench_tables`: one of its formats; `bench_log`, whose log reader
// refuses nothing: the run's end was read), so a committed input can show that the entry is in reach.
use crate::v1_cli::src_of;
use crate::{bench, ui};
use ckc_kernel::{ECoverage, EFileSrc, ESrc, EV1Verdict, EVerdict, contract};

pub type Reader = fn(&[u8]) -> bool;
pub const READERS: [(&str, Reader); 12] = [
    ("answers", answers),
    ("bench_log", bench::fuzz::log),
    ("bench_tables", bench::fuzz::tables),
    ("composition", composition),
    ("coverage", coverage),
    ("form", ui::fuzz::form),
    ("ledger", ledger),
    ("manifest", manifest),
    ("prolog", prolog),
    ("report", crate::check::compendium::fuzz::report),
    ("request", |b| ui::fuzz::read(b).is_some()),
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
// The evidence file of the coverage seeds.
const EVIDENCE: &[u8] = b"identify the 4 payloads below\n[r1 | p1]\none\n[r2 | p2]\ntwo\n[r3 | p2]\nthree\n[r4 | p3]\nfour\n";
// A coverage ledger with a row of each status: the supersession law reads its rows.
const COVERAGE: &[u8] = include_bytes!("../../ckc-fuzz/corpus/coverage/statuses");
// The line between the parts of an input that stands for several files.
const PART: &[u8] = b"%%%%\n";

fn source(bytes: &[u8]) -> ESrc {
    src_of(bytes.to_vec())
}
fn prolog(b: &[u8]) -> bool {
    let accepts = |b: &[u8]| matches!(contract::v1_check(b), EV1Verdict::Ok);
    let accepted = accepts(b);
    if accepted {
        assert!(accepts(&contract::v1_read(b)), "read text refused");
    }
    accepted
}
fn composition(b: &[u8]) -> bool {
    contract::v1_manifest(b"manifest.tsv", &source(b)).is_ok_and(|rows| !rows.is_empty())
}
// An answers file, then a trace file: both readers run behind the composition's own load.
fn answers(b: &[u8]) -> bool {
    let cut = b.windows(PART.len()).position(|w| w == PART);
    let (answers, traces) = cut.map_or((b, &b[..0]), |at| (&b[..at], &b[at + PART.len()..]));
    let (m, q) = (source(b"doc.pl\tpayload.pl\n"), source(QUESTION));
    let (pls, payloads) = (vec![source(DOCUMENT)], vec![source(b"")]);
    let sha = |b: &[u8]| crate::trust::sha256_hex(b).into_bytes();
    let given = source(answers);
    let Ok(run) =
        contract::v1_trace_open(b"m.tsv", &m, &pls, &payloads, &q, &sha(QUESTION), &given)
    else {
        return false;
    };
    let lines = contract::v1_trace_lines(&run);
    let digests = lines.iter().map(|l| sha(l)).collect();
    let own = sha(answers);
    contract::v1_trace_check(run, &own, &source(traces), &digests).rc == 0
}
fn covered(b: &[u8]) -> Result<ECoverage, EVerdict> {
    let files = vec![(b"source/a.txt".to_vec(), EFileSrc::Bytes(EVIDENCE.to_vec()))];
    contract::check_coverage(b, &vec![b"d".to_vec()], &files, b"guidelines/a")
}
fn coverage(b: &[u8]) -> bool {
    ui::fuzz::coverage(b) & covered(b).is_ok()
}
fn vocabulary(b: &[u8]) -> bool {
    // Both laws report what they read: the second one reads a guideline's own table alone, by its
    // path, + says nothing about a table without a superseded passage.
    let passes = |v: EVerdict| {
        let report = contract::check_render(&v);
        report.rc == 0 && !report.out.is_empty()
    };
    let name = b"guidelines/a/vocabulary.tsv";
    passes(contract::check_vocabulary(name, b))
        & covered(COVERAGE).is_ok_and(|c| passes(contract::check_supersession(name, b, &c)))
}
fn manifest(b: &[u8]) -> bool {
    let site = ui::fuzz::manifest(b);
    let (rows, issue) = contract::check_parse_manifest(&source(b), b"manifest.tsv");
    if issue.is_none() {
        assert_eq!(contract::check_print_manifest(&rows), b, "manifest reprint");
    }
    site && issue.is_none()
}
fn ledger(b: &[u8]) -> bool {
    let ids = vec![b"d".to_vec(), b"e".to_vec()];
    // The law of its characters is the kernel's own, past the UTF-8 check.
    let source = || crate::v1_cli::review_src(b.to_vec());
    let (rows, issue) = contract::check_ledger(&source(), &ids);
    match issue {
        Some(issue) => {
            let _ = contract::check_render(&issue);
            false
        }
        None => {
            let own = contract::ui_own_rows(&source(), &ids);
            assert!(rows.is_empty() || own.iter().any(|r| !r.is_empty()), "rows");
            !rows.is_empty()
        }
    }
}
