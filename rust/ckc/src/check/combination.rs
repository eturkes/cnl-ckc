use super::common::*;
use super::cycle::{self, Source};
use super::derived;
use ckc_kernel::{EOut, ESrc, contract};
use std::collections::BTreeMap;
use std::path::Path;
use std::process::ExitCode;
// `ckc v1 combination-check <manifest>` (contract cmb): what a guideline's own green leaves open about
// a set of documents from several guidelines. The kernel judges the clauses; the two text scans
// report. Every check runs, one line per result: `ok` | `refused` (no patient's answers can be
// computed over the set) | `found` (the union changes what one guideline states alone: a report,
// because negation as failure makes some of these correct).
struct Report {
    out: String,
    clean: bool,
}
impl Report {
    fn ok(&mut self, line: &str) {
        self.out += &format!("ckc: {line}\n");
    }
    fn red(&mut self, line: String) {
        self.clean = false;
        self.ok(&line);
    }
}

pub(crate) fn run(manifest: &str) -> ExitCode {
    let mut report = Report {
        out: String::new(),
        clean: true,
    };
    emit(check(manifest, &mut report).and_then(|()| {
        crate::stdout_all(report.out.as_bytes()).map_err(|e| fail("stdout", e.to_string()))?;
        report.clean.then_some(()).ok_or(Failure {
            rc: 1,
            out: vec![],
            err: vec![],
        })
    }))
}

fn check(manifest: &str, report: &mut Report) -> Result {
    let mpath = manifest.as_bytes();
    let m = crate::v1_cli::read_src(mpath);
    let rows = contract::v1_manifest(mpath, &m).map_err(unusable)?;
    let read = |cell: &Vec<u8>| crate::v1_cli::read_src(cell);
    let pls: Vec<ESrc> = rows.iter().map(|r| read(&r.pl)).collect();
    let pys: Vec<ESrc> = rows.iter().map(|r| read(&r.payload)).collect();
    // One pl + one payload source per row: the kernel functions' precondition.
    judged(
        contract::v1_recursion_check(mpath, &m, &pls, &pys),
        "recursion",
        |why| !why.is_empty(),
        "refused",
        report,
    )?;
    judged(
        contract::v1_aggregate_check(mpath, &m, &pls, &pys),
        "aggregate",
        |why| why.starts_with("obligation_failed("),
        "found",
        report,
    )?;
    let sources = rows.iter().zip(&pls).map(|(row, src)| {
        let ESrc::Bytes(bytes) = src else { return None };
        let text = std::str::from_utf8(bytes).ok()?.to_owned();
        Some(Source {
            path: String::from_utf8(row.pl.clone()).ok()?,
            doc: derived::document(&text)?.to_owned(),
            text,
        })
    });
    let sources: Vec<Source> = sources
        .collect::<Option<_>>()
        .ok_or_else(|| fail("combination", "a document's path is not valid UTF-8"))?;
    match cycle::scan(&sources) {
        Ok(formulas) => report.ok(&format!("formula-cycles ok {formulas} formula clauses")),
        Err(why) => report.red(format!("formula-cycles found {why}")),
    }
    entities(&sources, report)
}

// A kernel verdict: `ok` | `<word> <why>`, a line each, where `reported` holds for every one; any
// other refusal = an input that no check can read.
fn judged(
    o: EOut,
    check: &str,
    reported: fn(&str) -> bool,
    word: &str,
    report: &mut Report,
) -> Result {
    if o.rc == 0 {
        let text = String::from_utf8_lossy(&o.out).into_owned();
        report.ok(text.trim_end().trim_start_matches("ace_to_pl "));
        return Ok(());
    }
    let err = String::from_utf8_lossy(&o.err);
    let lines = err.split_inclusive('\n').map(|line| {
        let why = line.strip_prefix("ace_to_pl_error(proof,")?;
        why.strip_suffix(").\n").filter(|why| reported(why))
    });
    match lines.collect::<Option<Vec<_>>>() {
        Some(whys) if !whys.is_empty() => {
            for why in whys {
                report.red(format!("{check} {word} {why}"));
            }
            Ok(())
        }
        _ => Err(unusable(o)),
    }
}
fn unusable(o: EOut) -> Failure {
    Failure {
        // 3 = the static gate reached a limit: no verdict.
        rc: o.rc.max(2),
        out: vec![],
        err: o.err,
    }
}

// The guideline a document belongs to: `<guideline>/pl/<document>.pl`, else its own directory.
fn group(path: &str) -> &Path {
    let dir = Path::new(path).parent().unwrap_or(Path::new(""));
    match dir.parent() {
        Some(guideline) if dir.ends_with("pl") => guideline,
        _ => dir,
    }
}

// Each entity that a document makes, per guideline whose conditions read its noun. A row of the
// maker's own table rules its own guideline's readers alone.
fn entities(sources: &[Source], report: &mut Report) -> Result {
    let mut scan = derived::Scan::default();
    let mut groups: BTreeMap<&str, &Path> = BTreeMap::new();
    let mut ruled = BTreeMap::new();
    for s in sources {
        let of = group(&s.path);
        groups.insert(&s.doc, of);
        scan.add(&s.doc, &s.text);
        if !ruled.contains_key(of) {
            let rows = derived::table(of).map_err(|e| Failure {
                rc: 2,
                out: vec![],
                err: e.out,
            })?;
            ruled.insert(of, rows);
        }
    }
    let mut clean = true;
    for e in &scan.made {
        let Some(own) = groups.get(e.0.as_str()) else {
            continue;
        };
        let mut readers: BTreeMap<&Path, usize> = BTreeMap::new();
        for id in scan.readers(e) {
            *readers.entry(groups[id]).or_default() += 1;
        }
        if ruled[own].contains_key(e) {
            readers.remove(own);
        }
        for (by, n) in readers {
            clean = false;
            report.red(format!(
                "derived-entities found {} S{} {}: documents of {} that read it: {n}",
                e.0,
                e.1,
                e.2,
                show(by)
            ));
        }
    }
    if clean {
        report.ok("derived-entities ok");
    }
    Ok(())
}
