// Contract pdl as a byte map between page generations, for the oracles that compare a current page
// with frozen pre-pdl bytes (`.agent/archive/migrations/pdl-repin.py` applies the forward map to the
// committed fixtures). Its two sites: a document page's hidden `ledger_sha256` = the digest of the
// document's own ledger rows (before: of the whole ledger file) + the copy of the 409 a changed one
// gets. The map asserts the current value, so it also checks that the page carries that digest.
use sha2::{Digest, Sha256};
use std::path::Path;

pub const FIELD: &str = "name=\"ledger_sha256\" value=\"";
pub const OLD: &str = "Another decision was recorded for this guideline before this one. ";
pub const NEW: &str = "The decisions on this document changed after this page was loaded. ";

pub fn hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

/// The digests of the ledger under `tree` for the document of `route` (`g/<gid>/doc/<id>.html`):
/// the whole file's, its own rows'.
pub fn digests(tree: &Path, route: &str) -> (String, String) {
    let route = route.split('?').next().unwrap().trim_start_matches('/');
    let parts: Vec<&str> = route.split('/').collect();
    let id = parts.get(3).and_then(|name| name.strip_suffix(".html"));
    let id = id.unwrap_or_else(|| panic!("no document route: {route}"));
    let path = tree.join(format!("guidelines/{}/audit/adjudication.tsv", parts[1]));
    match std::fs::read(path) {
        Ok(ledger) => (hex(&ledger), own(&ledger, id)),
        Err(_) => ("absent".into(), "absent".into()),
    }
}

pub fn own(ledger: &[u8], id: &str) -> String {
    let rows: Vec<&[u8]> = ledger
        .split_inclusive(|b| *b == b'\n')
        .filter(|row| row.starts_with(format!("{id}\t").as_bytes()))
        .collect();
    if rows.is_empty() { "absent".into() } else { hex(&rows.concat()) }
}

/// `forward`: pre-pdl page or response bytes → pdl ones; else back. `tree` = the repository as the
/// page read it.
pub fn map(page: &str, forward: bool, tree: &Path, route: &str) -> String {
    let (old, new) = if forward { (OLD, NEW) } else { (NEW, OLD) };
    let Some((head, rest)) = page.split_once(FIELD) else {
        return page.replace(old, new);
    };
    let (value, tail) = rest.split_once('"').expect("quoted value");
    let (whole, own) = digests(tree, route);
    let (from, to) = if forward { (whole, own) } else { (own, whole) };
    assert_eq!(value, from, "pdl: ledger field of {route}");
    format!("{head}{FIELD}{to}\"{tail}")
}
