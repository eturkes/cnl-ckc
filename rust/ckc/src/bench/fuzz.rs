// The scale benchmark's entries of `crate::fuzz` (contract fz).
use super::{generate, grade, plan};

pub(crate) fn log(b: &[u8]) {
    grade::read(&String::from_utf8_lossy(b));
}
// Every table of `bench/sb`: series rows with their calls, the annex tables, a run manifest.
pub(crate) fn tables(b: &[u8]) {
    let text = String::from_utf8_lossy(b);
    for row in plan::rows(&text) {
        let _ = plan::calls(row.last().unwrap_or(&""));
    }
    for columns in [2, 9, 14] {
        let _ = generate::cells(&text, columns, "annex");
    }
    let _ = generate::pairs_of(&text);
}
