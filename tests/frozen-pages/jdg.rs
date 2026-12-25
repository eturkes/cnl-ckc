// Contract jdg as a byte map between page generations, for the oracles that compare a current page
// with frozen pre-jdg bytes: the compiled Prolog a document page shows ends its declaration block
// with the pair of `guideline_judgment/3`, so its line count grows by 2. Any other page passes.
const PAIR: &str =
    ":- multifile(guideline_judgment/3).\n:- discontiguous(guideline_judgment/3).\n";
const LINES: &str = "<summary>Compiled Prolog (";

pub fn back(page: &str) -> String {
    let Some((head, tail)) = page.split_once(PAIR) else {
        return page.into();
    };
    assert!(!tail.contains(PAIR), "jdg: one compiled document a page");
    let (front, rest) = head.split_once(LINES).expect("jdg: line count");
    let (count, rest) = rest.split_once(" lines)").expect("jdg: line count");
    let count: usize = count.parse().expect("jdg: line count");
    format!("{front}{LINES}{} lines){rest}{tail}", count - 2)
}
