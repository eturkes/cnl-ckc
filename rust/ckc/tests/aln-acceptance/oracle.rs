// Executable reference for ckc-spec/src/align.rs. Canonical group strings are
// exact integer keys even for the long decimal. For a successful model the
// sort key reduces to start: ties necessarily overlap and fail first.
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Validate,
    Resolve,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Plant {
    Clean,
    DropLast,
    LateInsertion,
    LastError,
}

// The UTF-8 byte boundary at each code point + one shared occurrence
// index per needle: the 30,000-row plant asks for one match after another.
struct Text<'a> {
    raw: &'a str,
    bytes: Vec<usize>,
    hits: BTreeMap<&'a str, Vec<usize>>,
}

impl<'a> Text<'a> {
    fn new(raw: &'a str) -> Self {
        let mut bytes: Vec<_> = raw.char_indices().map(|(i, _)| i).collect();
        bytes.push(raw.len());
        Self {
            raw,
            bytes,
            hits: BTreeMap::new(),
        }
    }

    fn locate(
        &mut self,
        pos: &str,
        word: &'a str,
        mode: Mode,
        side: &str,
    ) -> Result<usize, String> {
        let n = pos.parse::<usize>().ok();
        match mode {
            Mode::Validate => {
                let outside = "span out of range";
                let start = n.ok_or(outside)?;
                let end = start.checked_add(word.chars().count()).ok_or(outside)?;
                let hi = *self.bytes.get(end).ok_or(outside)?;
                if &self.raw[self.bytes[start]..hi] != word {
                    return Err("span does not match the text at start".into());
                }
                Ok(start)
            }
            Mode::Resolve => {
                let offsets = self
                    .hits
                    .entry(word)
                    .or_insert_with(|| self.raw.match_indices(word).map(|(i, _)| i).collect());
                let byte = n
                    .and_then(|k| offsets.get(k - 1))
                    .ok_or_else(|| format!("occurrence {pos} of span not found in {side}"))?;
                Ok(self.bytes.binary_search(byte).unwrap())
            }
        }
    }
}

pub struct Span<'a> {
    pub group: &'a str,
    pub start: usize,
    pub end: usize,
    pub word: &'a str,
}

pub struct Table<'a> {
    pub src: Vec<Span<'a>>,
    pub ace: Vec<Span<'a>>,
    order: BTreeMap<&'a str, usize>,
}

fn decimal(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) && (s == "0" || !s.starts_with('0'))
}

fn negative(s: &str) -> bool {
    s.strip_prefix('-').is_some_and(|n| n != "0" && decimal(n))
}

fn parse<'a>(
    mode: Mode,
    line: &'a str,
    src: &mut Text<'a>,
    ace: &mut Text<'a>,
) -> Result<(bool, Span<'a>), String> {
    let fields: Vec<_> = line.split('\t').collect();
    let &[group, side, pos, word] = fields.as_slice() else {
        return Err(match mode {
            Mode::Validate => "expected 4 tab-separated fields",
            Mode::Resolve => "expected group, side, occurrence, span",
        }
        .into());
    };
    if mode == Mode::Resolve && negative(group) {
        return Err("group below 0".into());
    }
    if !decimal(group) {
        return Err("group must be a canonical decimal".into());
    }
    if mode == Mode::Resolve && (negative(pos) || pos == "0") {
        return Err("occurrence below 1".into());
    }
    if !decimal(pos) {
        return Err(match mode {
            Mode::Validate => "start must be a canonical decimal",
            Mode::Resolve => "occurrence must be a canonical decimal",
        }
        .into());
    }
    if word.is_empty() {
        return Err("empty span".into());
    }
    let text = match side {
        "ace" => ace,
        "src" => src,
        _ => return Err("side must be src or ace".into()),
    };
    let start = text.locate(pos, word, mode, side)?;
    Ok((
        side == "ace",
        Span {
            group,
            start,
            end: start + word.chars().count(),
            word,
        },
    ))
}

pub fn read<'a>(
    mode: Mode,
    input: &'a str,
    src: &'a str,
    ace: &'a str,
    plant: Plant,
) -> Result<Table<'a>, String> {
    let body = input.strip_suffix('\n').ok_or(match mode {
        Mode::Validate => "missing trailing newline",
        Mode::Resolve => "input lacks final newline",
    })?;
    if body.is_empty() {
        return Err(match mode {
            Mode::Validate => "empty file",
            Mode::Resolve => "empty input",
        }
        .into());
    }
    let mut src = Text::new(src);
    let mut ace = Text::new(ace);
    let mut table = Table {
        src: vec![],
        ace: vec![],
        order: BTreeMap::new(),
    };
    let mut error = None;
    let mut rows = body.split('\n').peekable();
    let mut n = 0;
    while let Some(line) = rows.next() {
        if plant == Plant::DropLast && rows.peek().is_none() {
            break;
        }
        n += 1;
        match parse(mode, line, &mut src, &mut ace) {
            Ok((true, span)) => table.ace.push(span),
            Ok((false, span)) => table.src.push(span),
            Err(e) => {
                error = Some(format!("row {n}: {e}"));
                if plant != Plant::LastError {
                    break;
                }
            }
        }
    }
    if let Some(e) = error {
        return Err(e);
    }
    let groups = |spans: &[Span<'a>]| spans.iter().map(|s| s.group).collect::<BTreeSet<_>>();
    if groups(&table.src) != groups(&table.ace) {
        return Err("every group needs both a src span and an ace span".into());
    }
    let mut sides = [("src", &mut table.src), ("ace", &mut table.ace)];
    if mode == Mode::Resolve {
        sides.reverse();
    }
    for (side, spans) in sides {
        spans.sort_unstable_by_key(|s| s.start);
        if let Some(pair) = spans.windows(2).find(|p| p[0].end > p[1].start) {
            let mut detail = format!("overlapping {side} spans");
            if mode == Mode::Resolve {
                write!(detail, " at offset {}", pair[1].start).unwrap();
            }
            return Err(detail);
        }
    }
    if plant == Plant::LateInsertion && table.ace.len() >= 3 {
        let second = table.ace.remove(1);
        table.ace.insert(2, second);
    }
    for span in &table.ace {
        let next = table.order.len();
        table.order.entry(span.group).or_insert(next);
    }
    Ok(table)
}

impl Table<'_> {
    pub fn model(&self) -> String {
        let mut out = format!("ok count={}", self.order.len());
        for (side, spans) in [("src", &self.src), ("ace", &self.ace)] {
            write!(out, " {side}=").unwrap();
            for (i, s) in spans.iter().enumerate() {
                if i != 0 {
                    out.push(',');
                }
                write!(out, "{}:{}:{}", s.start, s.end, self.order[s.group]).unwrap();
            }
        }
        out.push('\n');
        out
    }

    pub fn draft(&self) -> (String, String) {
        let mut rows = String::new();
        for (side, spans) in [("ace", &self.ace), ("src", &self.src)] {
            for s in spans {
                writeln!(rows, "{}\t{side}\t{}\t{}", s.group, s.start, s.word).unwrap();
            }
        }
        (
            format!(
                "ckc: align doc groups {} spans {}\n",
                self.order.len(),
                self.src.len() + self.ace.len()
            ),
            rows,
        )
    }

    // P3's texts are fully covered ASCII letters, no gaps or escaping.
    // ui.rs marked_html uses plain marks from display index 48 on.
    pub fn marked(&self) -> [String; 2] {
        [&self.src, &self.ace].map(|spans| {
            let mut out = String::new();
            for s in spans {
                let i = self.order[s.group];
                if i < 48 {
                    write!(out, "<mark class=\"t{i}\">").unwrap();
                } else {
                    out.push_str("<mark>");
                }
                out.push_str(s.word);
                out.push_str("</mark>");
            }
            out
        })
    }
}
