use super::common::*;
use ckc_kernel::EBundle;
use std::fs;
use std::path::Path;

fn fail(category: &str, detail: impl AsRef<str>) -> String {
    format!(
        "ckc: {category}: {}",
        detail.as_ref().replace('\n', "\\n").replace('\r', "\\r")
    )
}
fn regular(path: &Path, category: &str) -> Result<Vec<u8>> {
    if path.is_symlink() {
        return Err(fail(category, format!("is a symlink: {}", path.display())));
    }
    if !path.is_file() {
        return Err(fail(category, format!("missing: {}", path.display())));
    }
    fs::read(path).map_err(|_| fail(category, format!("unreadable {}", path.display())))
}
pub(super) fn derive(root: &Path) -> Result<Vec<EBundle>> {
    let root = root
        .canonicalize()
        .map_err(|_| fail("guideline", format!("not a directory: {}", root.display())))?;
    let ace_dir = root.join("ace");
    if ace_dir.is_symlink() {
        return Err(fail(
            "guideline",
            format!("ace directory is a symlink: {}", ace_dir.display()),
        ));
    }
    if !ace_dir.is_dir() {
        return Err(fail(
            "guideline",
            format!("missing ace directory: {}", ace_dir.display()),
        ));
    }
    let mut ids = Vec::new();
    for path in entries(&ace_dir)? {
        let file = name(&path);
        if path.is_symlink() || !path.is_file() {
            return Err(fail(
                "guideline",
                format!("entry is not a regular file: {file}"),
            ));
        }
        let id = file
            .strip_suffix(".ace")
            .ok_or_else(|| fail("guideline", format!("unsupported ace entry: {file}")))?;
        if !valid_id(id) {
            return Err(fail("docid", format!("invalid document id: {id}")));
        }
        ids.push(id.as_bytes().to_vec());
    }
    if ids.is_empty() {
        return Err(fail(
            "guideline",
            format!("no .ace documents in: {}", ace_dir.display()),
        ));
    }
    let lexicon = root.join("lexicon.ulex");
    if lexicon.is_symlink() {
        return Err(fail(
            "guideline",
            format!("lexicon is a symlink: {}", lexicon.display()),
        ));
    }
    let path = root.join("coverage.tsv");
    let raw = regular(&path, "coverage")?;
    let decoded = std::str::from_utf8(&raw)
        .map_err(|_| fail("coverage", format!("invalid_utf8 {}", path.display())))?;
    let files = crate::check::sources(&root, decoded)
        .map_err(|refused| text(&refused.out).trim().to_owned())?;
    let coverage =
        ckc_kernel::contract::check_coverage(&raw, &ids, &files, root.to_string_lossy().as_bytes())
            .map_err(|v| {
                text(&ckc_kernel::contract::check_render(&v).out)
                    .trim()
                    .to_owned()
            })?;
    let table = root.join("vocabulary.tsv");
    let table = if table.is_symlink() || table.exists() {
        regular(&table, "adjudication")?
    } else {
        vec![]
    };
    let mut bundles = Vec::new();
    for id in ids {
        let docid = text(&id);
        let ace = regular(&ace_dir.join(format!("{docid}.ace")), "adjudication")?;
        let (row, payload) = ckc_kernel::contract::check_payload(&coverage, &id);
        let row = row.ok_or_else(|| {
            fail(
                "adjudication",
                format!("docid without coverage row bytes: {docid}"),
            )
        })?;
        let payload = payload.ok_or_else(|| {
            fail(
                "adjudication",
                format!("docid without region payload: {docid}"),
            )
        })?;
        bundles.push(crate::check::bundle(&id, &ace, &row, &payload, &table));
    }
    Ok(bundles)
}
