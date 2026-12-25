// The scale benchmark's entries of `crate::fuzz` (contract fz).
use super::{generate, grade, plan};

pub(crate) fn log(b: &[u8]) -> bool {
    grade::read(&String::from_utf8_lossy(b))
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
    #[test]
    fn a_committed_input_reads_as_each_table() {
        let dir = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../ckc-fuzz/corpus/bench_tables"
        );
        let files = std::fs::read_dir(dir).unwrap();
        let read = files.map(|f| super::formats(&std::fs::read(f.unwrap().path()).unwrap()));
        let any = read.fold([false; 5], |a, b| std::array::from_fn(|i| a[i] | b[i]));
        assert_eq!(any, [true; 5]);
    }
}
