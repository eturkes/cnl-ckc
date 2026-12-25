// The scale benchmark's entries of `crate::fuzz` (contract fz).
use super::{generate, grade, plan};

pub(crate) fn log(b: &[u8]) -> bool {
    grade::ends(&String::from_utf8_lossy(b)).contains(&true)
}
// The tables of `bench/sb`, each a format of its own: an input is one of them.
pub(crate) fn tables(b: &[u8]) -> bool {
    formats(b).contains(&true)
}
// A run manifest, series rows with their calls, the annex tables by their columns.
fn formats(b: &[u8]) -> [bool; 5] {
    let text = String::from_utf8_lossy(b);
    let call = |row: Vec<&str>| plan::calls(row.last().unwrap_or(&"")).is_ok();
    let annex = |columns| generate::cells(&text, columns, "annex").is_ok();
    let series = plan::rows(&text).map(call).fold(false, |a, b| a | b);
    [
        generate::pairs_of(&text).is_ok(),
        series,
        annex(2),
        annex(9),
        annex(14),
    ]
}

#[cfg(test)]
mod tests {
    // What some committed input of the entry reads as.
    fn any<const N: usize>(entry: &str, read: impl Fn(&[u8]) -> [bool; N]) -> [bool; N] {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../ckc-fuzz/corpus");
        let files = std::fs::read_dir(std::path::Path::new(dir).join(entry)).unwrap();
        files
            .map(|f| read(&std::fs::read(f.unwrap().path()).unwrap()))
            .fold([false; N], |a, b| std::array::from_fn(|i| a[i] | b[i]))
    }
    #[test]
    fn a_committed_input_reads_as_each_table() {
        assert_eq!(any("bench_tables", super::formats), [true; 5]);
    }
    #[test]
    fn a_committed_input_holds_each_end_of_a_run() {
        let ends = |b: &[u8]| super::grade::ends(&String::from_utf8_lossy(b));
        assert_eq!(any("bench_log", ends), [true; 2]);
    }
}
