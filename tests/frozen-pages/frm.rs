// Contract frm as a byte map between generations of an HTTP answer: its referrer policy header, one line.
// `forward`: pre-frm bytes → frm ones; else back. A page without headers passes unchanged.
const OLD: &str = "\nReferrer-Policy: no-referrer\n";
const NEW: &str = "\nReferrer-Policy: same-origin\n";

pub fn map(answer: &str, forward: bool) -> String {
    let (from, to) = if forward { (OLD, NEW) } else { (NEW, OLD) };
    if answer.starts_with("HTTP ") {
        assert_eq!(answer.matches(from).count(), 1, "frm: referrer policy line");
    }
    answer.replacen(from, to, 1)
}
