// Contract ldg as a byte map between generations of a refused decision: the page of an invalid name or
// comment says what to change. `forward`: pre-ldg bytes → ldg ones; else back.
const OLD: &str = "The submitted form was not valid. Go back to the document page, reload it, and submit the decision again.";
const NEW: [(&str, &str); 2] = [
    ("reviewer", "The reviewer name is empty, or it holds a tab or a hidden control character. The decision was not recorded. Go back to the document page, type the name again, and submit the decision again."),
    ("comment", "The comment holds a line break, a tab or a hidden control character. The decision was not recorded. Go back to the document page, type the comment again on one line, and submit the decision again."),
];

pub fn map(page: &str, forward: bool) -> String {
    let mut page = page.to_owned();
    for (field, copy) in NEW {
        let site = |copy| format!("<p>{copy}</p>\n<!-- ui: verdict: invalid {field} -->");
        let (old, new) = (site(OLD), site(copy));
        let (from, to) = if forward { (old, new) } else { (new, old) };
        page = page.replace(&from, &to);
    }
    page
}

/// The frozen answer that stands for `file`: a C1 control in the name was no fault before ldg, + now gets
/// the answer of its sibling with DEL.
pub fn twin(file: &str) -> &str {
    match file {
        "c1-valid.stdout.golden" => "reviewer-del.stdout.golden",
        other => other,
    }
}
