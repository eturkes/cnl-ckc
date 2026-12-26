// Whole denials (contract den) applied to compiled-document text, for suites whose
// expectations predate them; a text-level reading of D1-D3, independent of the compiler and
// the specification. Input = the order of the sentence (before contract bf orders a body).
// An operator box under an odd number of `-` states its extent right after its edge: the
// records that stand in it, the entity a converted time quantity leaves out included. A
// statement gains one clause per such box, a body or a witness list one goal. All other
// bytes stay the input's.
use std::collections::BTreeMap;

const BUILTINS: [&str; 3] = [
    "guideline_satisfies(",
    "guideline_product(",
    "guideline_quotient(",
];

pub fn document(text: &str) -> String {
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let mut out = String::new();
    let mut at = 0;
    while at < lines.len() {
        let Some((_, body, nl)) = clause(lines[at]) else {
            out.push_str(&payload(lines[at]).unwrap_or_else(|| lines[at].to_owned()));
            at += 1;
            continue;
        };
        // One statement variant = the clauses in a row that share one body.
        let shared = rename(body);
        let end = (at..lines.len())
            .find(|&i| clause(lines[i]).is_none_or(|(_, b, _)| rename(b) != shared))
            .unwrap_or(lines.len());
        let group: Vec<_> = lines[at..end].iter().map(|l| clause(l).unwrap()).collect();
        let heads: Vec<String> = group.iter().map(|(h, ..)| rename(h)).collect();
        let stated = extents(&heads.iter().map(String::as_str).collect::<Vec<_>>());
        for (i, (head, body, _)) in group.iter().enumerate() {
            let body = match body.is_empty() {
                true => String::new(),
                false => format!(" :- {}", with_extents(&split(body, ',')).join(", ")),
            };
            out.push_str(&format!("{}.{nl}", rename(&format!("{head}{body}"))));
            if let Some(n) = stated.get(&i) {
                let head = format!("guideline_extent({},{n})", args(head)[1]);
                out.push_str(&format!("{}.{nl}", rename(&format!("{head}{body}"))));
            }
        }
        at = end;
    }
    out
}

// Head, body ("" for a fact) + line end of a schema clause that states content.
fn clause(line: &str) -> Option<(&str, &str, &str)> {
    let (text, nl) = line.strip_suffix('\n').map_or((line, ""), |t| (t, "\n"));
    let text = text.strip_suffix('.')?;
    let content = text.starts_with("guideline_")
        && !text.starts_with("guideline_schema_version(")
        && !text.starts_with("guideline_document(");
    let (head, body) = text.split_once(" :- ").unwrap_or((text, ""));
    content.then_some((head, body, nl))
}

// A proof payload: its witness facts + the heads it proves.
fn payload(line: &str) -> Option<String> {
    let mut out = line
        .starts_with("'$guideline_proof'(")
        .then(|| line.to_owned())?;
    for list in ["witness([", "prove(["] {
        let open = out.find(list)? + list.len() - 1;
        let close = closing(&out, open);
        let facts = with_extents(&split(&out[open + 1..close], ',')).join(",");
        out.replace_range(open + 1..close, &facts);
    }
    Some(out)
}

fn with_extents(literals: &[&str]) -> Vec<String> {
    let stated = extents(literals);
    let mut out = Vec::new();
    for (i, l) in literals.iter().enumerate() {
        out.push((*l).to_owned());
        if let Some(n) = stated.get(&i) {
            out.push(format!("guideline_extent({},{n})", args(l)[1]));
        }
    }
    out
}

// The extent of each denied box, by the position of its edge.
fn extents<'a>(literals: &[&'a str]) -> BTreeMap<usize, usize> {
    let records: Vec<Option<Vec<&'a str>>> = literals
        .iter()
        .map(|&l| {
            let record = l.starts_with("guideline_") && !BUILTINS.iter().any(|b| l.starts_with(b));
            record.then(|| args(l))
        })
        .collect();
    let edge = |i: usize| literals[i].starts_with("guideline_operator(");
    let denied = |mut b: &'a str| {
        let mut odd = false;
        while b != "actual" {
            let i = (0..literals.len())
                .find(|&i| edge(i) && records[i].as_ref().unwrap()[1] == b)
                .expect("each box has an edge");
            let r = records[i].as_ref().unwrap();
            odd ^= r[2] == "-";
            b = r[0];
        }
        odd
    };
    let mut out = BTreeMap::new();
    for i in (0..literals.len()).filter(|&i| edge(i)) {
        let b = records[i].as_ref().unwrap()[1];
        if !denied(b) {
            continue;
        }
        let standing = || {
            literals
                .iter()
                .zip(&records)
                .filter_map(|(l, r)| r.as_ref().filter(|r| r[0] == b).map(|r| (*l, r)))
        };
        let named =
            |x: &str| standing().any(|(l, r)| l.starts_with("guideline_entity(") && r[1] == x);
        let left_out = standing()
            .filter(|(l, r)| l.starts_with("guideline_cardinality(") && !named(r[1]))
            .count();
        out.insert(i, standing().count() + left_out);
    }
    out
}

fn args(literal: &str) -> Vec<&str> {
    let open = literal.find('(').expect("literal");
    split(&literal[open + 1..closing(literal, open)], ',')
}

// Top-level parts of `text` split at `sep`, outside quoted atoms and brackets.
pub fn split(text: &str, sep: char) -> Vec<&str> {
    let (mut depth, mut quoted, mut escaped, mut start) = (0i32, false, false, 0);
    let mut parts = Vec::new();
    for (i, c) in text.char_indices() {
        if escaped {
            escaped = false;
        } else if quoted {
            match c {
                '\\' => escaped = true,
                '\'' => quoted = false,
                _ => {}
            }
        } else {
            match c {
                '\'' => quoted = true,
                '(' | '[' => depth += 1,
                ')' | ']' => depth -= 1,
                _ if c == sep && depth == 0 => {
                    parts.push(text[start..i].trim());
                    start = i + c.len_utf8();
                }
                _ => {}
            }
        }
    }
    parts.push(text[start..].trim());
    parts
}

// The variable tokens of a clause text (outside quoted atoms), in order.
pub fn clause_vars(text: &str) -> Vec<(usize, usize)> {
    let b = text.as_bytes();
    let (mut out, mut i, mut quoted) = (Vec::new(), 0, false);
    while i < b.len() {
        let c = b[i];
        if quoted {
            if c == b'\\' {
                i += 1;
            } else if c == b'\'' {
                quoted = false;
            }
            i += 1;
        } else if c == b'\'' {
            quoted = true;
            i += 1;
        } else if (c.is_ascii_uppercase() || c == b'_')
            && (i == 0 || !(b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_'))
        {
            let start = i;
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
                i += 1;
            }
            out.push((start, i));
        } else {
            i += 1;
        }
    }
    out
}

// The byte index of the bracket closing the one that opens at `open`, outside quoted atoms.
pub fn closing(text: &str, open: usize) -> usize {
    let (mut depth, mut quoted, mut escaped) = (0i32, false, false);
    for (i, c) in text[open..].char_indices() {
        if escaped {
            escaped = false;
        } else if quoted {
            match c {
                '\\' => escaped = true,
                '\'' => quoted = false,
                _ => {}
            }
        } else {
            match c {
                '\'' => quoted = true,
                '(' | '[' => depth += 1,
                ')' | ']' => {
                    depth -= 1;
                    if depth == 0 {
                        return open + i;
                    }
                }
                _ => {}
            }
        }
    }
    panic!("unbalanced: {text}")
}

// Variables renamed A, B, …, Z, A1, … in first-occurrence order, as numbervars/3 names them.
pub fn rename(text: &str) -> String {
    let mut names: BTreeMap<&str, String> = BTreeMap::new();
    let (mut out, mut last) = (String::with_capacity(text.len()), 0);
    for (a, b) in clause_vars(text) {
        out.push_str(&text[last..a]);
        let next = names.len();
        out.push_str(names.entry(&text[a..b]).or_insert_with(|| {
            let letter = char::from(b'A' + (next % 26) as u8);
            match next / 26 {
                0 => letter.to_string(),
                n => format!("{letter}{n}"),
            }
        }));
        last = b;
    }
    out.push_str(&text[last..]);
    out
}
