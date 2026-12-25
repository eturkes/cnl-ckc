// Contract vbd as a byte map of a page or an answer back to the generation before: the review digests,
// the ledger digests + the commit ids over them (`vbd.tsv`, which `vbd-repin.py` writes with the live
// fixtures), two page sentences + the fault of the failed derivation.
const COPY: [(&str, &str); 3] = [
    (
        "The document or its source changed after ",
        "The document, its source or the meaning of one of its words changed after ",
    ),
    (
        "ckc: adjudication: compiled document lacks final newline: a_10",
        "ckc: guideline: unsupported ace entry: notes.txt",
    ),
    ("semantic_clause_sha256", "word_rows_sha256"),
];

pub fn back(text: &str) -> String {
    let pairs = include_str!("vbd.tsv").lines().skip(1);
    let pairs = pairs.map(|row| row.split_once('\t').unwrap());
    let step = |out: String, (old, new): (&str, &str)| out.replace(new, old);
    COPY.into_iter().chain(pairs).fold(text.to_owned(), step)
}
