use super::common::*;
use super::inventories::Guideline;
use ckc_kernel::{ECoverage, EFileSrc, EVerdict};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

fn file_source(path: &Path) -> Result<EFileSrc> {
    if path.is_symlink() {
        return Ok(EFileSrc::Symlink);
    }
    if !path.is_file() {
        return Ok(EFileSrc::Missing);
    }
    Ok(match std::fs::read(path) {
        Err(_) => EFileSrc::Unreadable,
        Ok(b) => match std::str::from_utf8(&b) {
            Ok(text) => {
                visible(text, path, "coverage")?;
                EFileSrc::Bytes(b)
            }
            Err(e) => EFileSrc::Bad(e.valid_up_to()),
        },
    })
}
// The kernel counts a file's regions under its spelling → a second spelling of one file would open a
// second census.
fn plain(file: &str) -> bool {
    !file.split('/').any(|part| part.is_empty() || part == ".")
}
pub(super) fn verdict(v: EVerdict) -> Result<Vec<u8>> {
    let rendered = ckc_kernel::contract::check_render(&v);
    if rendered.rc == 0 {
        Ok(rendered.out)
    } else {
        Err(Failure {
            rc: rendered.rc,
            out: rendered.out,
            err: vec![],
        })
    }
}
// Each file under `source/` that a coverage row names, once.
pub(crate) fn sources(root: &Path, table: &str) -> Result<Vec<(Vec<u8>, EFileSrc)>> {
    let mut seen = BTreeSet::new();
    let mut files = vec![];
    for line in table.split('\n').filter(|s| !s.starts_with('#')) {
        let fields: Vec<&str> = line.split('\t').collect();
        let [_, f, _, _, _] = fields[..] else {
            continue;
        };
        if f.starts_with("source/") && !f.contains("..") && seen.insert(f) {
            if !plain(f) {
                return Err(violation(
                    "coverage",
                    format!("file not plainly spelled: {f}"),
                ));
            }
            files.push((f.as_bytes().to_vec(), file_source(&root.join(f))?));
        }
    }
    Ok(files)
}
pub(super) fn check(g: &Guideline, emit: bool) -> Result<ECoverage> {
    let path = g.path.join("coverage.tsv");
    let text = corpus_text(&path, "coverage")?;
    let files = sources(&g.path, &text)?;
    let ids = g.docids.iter().map(|s| s.as_bytes().to_vec()).collect();
    let root = show(&g.path);
    let c = ckc_kernel::contract::check_coverage(text.as_bytes(), &ids, &files, root.as_bytes())
        .map_err(|v| match verdict(v) {
            Err(e) => e,
            Ok(_) => fail("coverage", "kernel violation returned success"),
        })?;
    if emit {
        crate::say(&ckc_kernel::contract::check_coverage_meter(
            name(&g.path).as_bytes(),
            &c,
        ));
    }
    Ok(c)
}
pub(super) fn statuses(c: &ECoverage) -> BTreeMap<String, String> {
    c.rows
        .iter()
        .map(|r| {
            let id = String::from_utf8_lossy(&r.id).into_owned();
            let raw = r.line.strip_suffix(b"\n").unwrap_or(&r.line);
            let status = raw.rsplit(|b| *b == b'\t').next().unwrap_or_default();
            (id, String::from_utf8_lossy(status).into_owned())
        })
        .collect()
}
