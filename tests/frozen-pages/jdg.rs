// Contracts jdg + den as a byte map between page generations, for the oracles that compare a current
// page with frozen pre-jdg bytes: the compiled Prolog a document page shows ends its declaration
// block with the pairs of `guideline_judgment/3` + `guideline_extent/2`, so its line count grows by
// 4. Any other page passes.
const PAIRS: &str =
    ":- multifile(guideline_judgment/3).\n:- discontiguous(guideline_judgment/3).\n:- multifile(guideline_extent/2).\n:- discontiguous(guideline_extent/2).\n";
const LINES: &str = "<summary>Compiled Prolog (";

pub fn back(page: &str) -> String {
    let Some((head, tail)) = page.split_once(PAIRS) else {
        return page.into();
    };
    assert!(!tail.contains(PAIRS), "jdg: one compiled document a page");
    let (front, rest) = head.split_once(LINES).expect("jdg: line count");
    let (count, rest) = rest.split_once(" lines)").expect("jdg: line count");
    let count: usize = count.parse().expect("jdg: line count");
    format!("{front}{LINES}{} lines){rest}{tail}", count - 4)
}
