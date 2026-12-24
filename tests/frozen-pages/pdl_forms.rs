// The posted half of `pdl.rs`, for the suites that send frozen forms.
use super::pdl;
use std::path::Path;

pub const POSTED: &str = "&ledger_sha256=";

/// A pre-pdl request argument: a form that carries the whole ledger's digest gets the document's.
pub fn posted(arg: &str, tree: &Path, route: &str) -> String {
    let document = route.starts_with("/g/") && route.contains("/doc/") && route.contains(".html");
    let Some((head, tail)) = arg.split_once(POSTED).filter(|_| document) else {
        return arg.to_owned();
    };
    let (whole, own) = pdl::digests(tree, route);
    match tail.strip_prefix(&whole) {
        Some(rest) => format!("{head}{POSTED}{own}{rest}"),
        None => arg.to_owned(),
    }
}
