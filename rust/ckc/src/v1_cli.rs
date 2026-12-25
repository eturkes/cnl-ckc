// ckc v1 <check|render> <pl>: K1 shell seam (contract m5u2 R9/R10/R19).
// Shell owns io + the text's encoding (UTF-8 without a hidden control: `display`); the verified
// kernel owns acceptance.
// Reject envelope = one stderr line, stdout empty, rc2 (R9); render rc0
// echoes the input bytes exactly — check + echo, never a formatter (R19).
use ckc_kernel::{EOut, ERow, ESrc, contract};
use std::ffi::OsStr;
use std::io::Write;
use std::os::unix::ffi::OsStrExt;
use std::process::ExitCode;

fn reject(line: u64, col: u64) -> ExitCode {
    eprintln!("ace_to_pl_error(check_load,noncanonical({line},{col})).");
    ExitCode::from(2)
}

// The first offset the text is refused at: the shell's + the kernel's own, whichever comes first.
pub(crate) fn refused_at(bytes: &[u8]) -> Option<usize> {
    let kernel = match contract::v1_check(bytes) {
        ckc_kernel::EV1Verdict::Ok => None,
        ckc_kernel::EV1Verdict::Reject { at } => Some(at),
    };
    crate::display::fault(bytes).into_iter().chain(kernel).min()
}

// 1-based line + byte column of the offset `at`; R9 keeps the position outside the theorems,
// pinned by fixtures.
pub(crate) fn line_col(bytes: &[u8], at: usize) -> (u64, u64) {
    let line = 1 + bytes[..at].iter().filter(|&&b| b == 0x0A).count() as u64;
    let col = 1 + bytes[..at].iter().rev().take_while(|&&b| b != 0x0A).count() as u64;
    (line, col)
}

fn run_file(mode: &str, path: &str) -> ExitCode {
    // R18 on direct arguments too: only a regular file is read (a FIFO without
    // a writer would block the open; a device reads as content).
    let regular = std::fs::metadata(path).is_ok_and(|m| m.is_file());
    let bytes = match regular.then(|| std::fs::read(path)) {
        Some(Ok(b)) => b,
        _ => {
            // R1 SWI-authored open-error class: pinned deterministic detail.
            eprintln!("ace_to_pl_error(check_load,unreadable).");
            return ExitCode::from(2);
        }
    };
    match refused_at(&bytes) {
        Some(at) => {
            let (l, c) = line_col(&bytes, at);
            reject(l, c)
        }
        None => {
            if mode == "render" {
                crate::say(&bytes);
            }
            ExitCode::SUCCESS
        }
    }
}

// One shell read = one ESrc (R24a): a path that is not a regular file or
// fails to read is Missing (R18); a text `display` refuses is Bad at that byte.
pub(crate) fn src_of(b: Vec<u8>) -> ESrc {
    match crate::display::fault(&b) {
        Some(at) => ESrc::Bad(at),
        None => ESrc::Bytes(b),
    }
}
// A review file: a reviewer's own words, whose law is the kernel's alone.
pub(crate) fn review_src(b: Vec<u8>) -> ESrc {
    match std::str::from_utf8(&b) {
        Err(e) => ESrc::Bad(e.valid_up_to()),
        Ok(_) => ESrc::Bytes(b),
    }
}
fn regular(path: &[u8]) -> Option<Vec<u8>> {
    let p = OsStr::from_bytes(path);
    let file = std::fs::metadata(p).is_ok_and(|m| m.is_file());
    file.then(|| std::fs::read(p).ok()).flatten()
}
// A payload cell, where the command asks only that its file is readable.
pub(crate) fn read_unparsed(path: &[u8]) -> ESrc {
    regular(path).map_or(ESrc::Missing, src_of)
}
pub(crate) fn read_src(path: &[u8]) -> ESrc {
    let Some(bytes) = regular(path) else {
        return ESrc::Missing;
    };
    // The kernel's refusal of a Bad text names its place alone, or calls it no UTF-8.
    if let Some((at, c)) = crate::display::hidden(&bytes) {
        eprintln!(
            "ckc: hidden control U+{:04X} at byte {at} of {:?}",
            c as u32,
            OsStr::from_bytes(path)
        );
    }
    src_of(bytes)
}

// A composition as read: the manifest + one source per cell of its rows (R24), the precondition of
// the kernel's composition modes.
pub(crate) struct Cells {
    pub m: ESrc,
    pub rows: Vec<ERow>,
    pub pls: Vec<ESrc>,
    pub pys: Vec<ESrc>,
}
pub(crate) fn cells(mpath: &str, payload: fn(&[u8]) -> ESrc) -> Result<Cells, EOut> {
    let m = read_src(mpath.as_bytes());
    let rows = contract::v1_manifest(mpath.as_bytes(), &m)?;
    let pls = rows.iter().map(|r| read_src(&r.pl)).collect();
    let pys = rows.iter().map(|r| payload(&r.payload)).collect();
    Ok(Cells { m, rows, pls, pys })
}

pub(crate) fn emit(o: EOut) -> ExitCode {
    crate::say(&o.out);
    std::io::stderr().write_all(&o.err).ok();
    ExitCode::from(o.rc)
}

pub(crate) fn sha_of(s: &ESrc) -> String {
    match s {
        ESrc::Bytes(b) => crate::trust::sha256_hex(b),
        _ => String::new(),
    }
}

// Trace modes (K3): the kernel names the clause lines to hash, the shell
// hashes them (R3) and hands the digests back with the query/answers digests.
fn run_trace(mpath: &str, query: &str, answers: &str, trace: Option<&str>) -> Result<EOut, EOut> {
    let mp = mpath.as_bytes();
    let Cells { m, pls, pys, .. } = cells(mpath, read_unparsed)?;
    let qs = read_src(query.as_bytes());
    let qsha = sha_of(&qs);
    let ans = read_src(answers.as_bytes());
    let asha = sha_of(&ans);
    let run = contract::v1_trace_open(mp, &m, &pls, &pys, &qs, qsha.as_bytes(), &ans)?;
    let digests: Vec<Vec<u8>> = contract::v1_trace_lines(&run)
        .iter()
        .map(|l| crate::trust::sha256_hex(l).into_bytes())
        .collect();
    Ok(match trace {
        None => contract::v1_trace(run, asha.as_bytes(), &digests),
        Some(t) => {
            let ts = read_src(t.as_bytes());
            contract::v1_trace_check(run, asha.as_bytes(), &ts, &digests)
        }
    })
}

// Composition modes: the kernel owns every verdict byte; the shell reads
// the manifest, one ESrc per manifest cell, and the query (R24).
fn run_mode(mode: &str, mpath: &str, query: Option<&str>) -> Result<EOut, EOut> {
    let mp = mpath.as_bytes();
    let aggregate = mode == "aggregate-check";
    let payload = if aggregate { read_src } else { read_unparsed };
    let Cells { m, pls, pys, .. } = cells(mpath, payload)?;
    Ok(match query {
        Some(q) => {
            let qs = read_src(q.as_bytes());
            let qsha = sha_of(&qs);
            contract::v1_answer(mp, &m, &pls, &pys, &qs, qsha.as_bytes())
        }
        None if aggregate => contract::v1_aggregate_check(mp, &m, &pls, &pys),
        None => contract::v1_recursion_check(mp, &m, &pls, &pys),
    })
}

pub fn run(args: &[String]) -> ExitCode {
    let done = |ended: Result<EOut, EOut>| emit(ended.unwrap_or_else(|refused| refused));
    match args {
        [mode, path] if mode == "check" || mode == "render" => run_file(mode, path),
        [mode, m] if mode == "aggregate-check" || mode == "recursion-check" => {
            done(run_mode(mode, m, None))
        }
        [mode, m] if mode == "combination-check" => crate::check::combination::run(m),
        [mode, m, q] if mode == "answer" => done(run_mode(mode, m, Some(q))),
        [mode, m, q, a] if mode == "trace" => done(run_trace(m, q, a, None)),
        [mode, m, q, a, t] if mode == "trace-check" => done(run_trace(m, q, a, Some(t))),
        [mode, m] if mode == "model" => crate::model_cli::model(m, None),
        [mode, m, q] if mode == "model" => crate::model_cli::model(m, Some(q)),
        [mode, m, list] if mode == "model-check" => crate::model_cli::check(m, list),
        _ => {
            eprintln!(
                "usage: ckc v1 <check|render> <pl> | ckc v1 <aggregate-check|recursion-check|combination-check> <manifest> | ckc v1 answer <manifest> <query.pl> | ckc v1 trace <manifest> <query.pl> <answers.pl> | ckc v1 trace-check <manifest> <query.pl> <answers.pl> <traces.pl> | ckc v1 model <manifest> [<query.pl>] | ckc v1 model-check <manifest> <model>"
            );
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::refused_at;

    // Contract rvk S3: a file cut short is refused where it ends, whatever it was in the middle of.
    #[test]
    fn a_cut_file_is_refused_at_its_end() {
        let guideline = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../guidelines/cdc-2022-opioid"
        );
        for file in [
            "pl/cdc2022-opioid-rec05-imp14.pl",
            "queries/pl/tablet-use-spacing.pl",
            "queries/answers/tablet-use-spacing.pl",
            "queries/traces/evidence-type-1-recommendation.pl",
        ] {
            let bytes = std::fs::read(format!("{guideline}/{file}")).unwrap();
            assert_eq!(refused_at(&bytes), None, "{file}");
            let mut shorter = 0;
            for end in 0..bytes.len() {
                match refused_at(&bytes[..end]) {
                    Some(at) => assert_eq!(at, end, "{file}"),
                    // A document that ends after an earlier clause is a document.
                    None => shorter += 1,
                }
            }
            assert_eq!(shorter > 0, file.starts_with("pl/"), "{file}: {shorter}");
        }
    }
}
