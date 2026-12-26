use super::common::*;
use super::text::{decimal, fold, space, strip};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

pub(crate) mod merge;
mod probe;
mod sources;

const MD: &str = ".agent/compendium.md";
const TSV: &str = ".agent/compendium.tsv";
const ORG_HEADER: [&str; 7] = [
    "org",
    "abbrev",
    "class",
    "CPGs",
    "index URL",
    "enum sources",
    "swept",
];
const ROW_HEADER: [&str; 6] = ["org", "title (year)", "URL", "access", "status", "notes"];
type Org = [String; 7];
type Row = [String; 6];

const CLASSES: [&str; 3] = ["federal", "society", "other"];
const CPGS: [&str; 3] = ["yes", "unverified", "no"];
fn dollar(s: &str) -> &str {
    s.strip_suffix('\n').unwrap_or(s)
}
fn balanced(s: &str, prefix: &str) -> bool {
    let Some(inner) = dollar(s)
        .strip_prefix(prefix)
        .and_then(|s| s.strip_prefix('('))
        .and_then(|s| s.strip_suffix(')'))
    else {
        return false;
    };
    let mut open = false;
    for c in inner.chars() {
        match c {
            '(' if !open => open = true,
            ')' if open => open = false,
            '(' | ')' => return false,
            _ => (),
        }
    }
    !open
}
fn access(s: &str) -> bool {
    let s = dollar(s);
    if ["open", "unverified"].contains(&s) {
        return true;
    }
    ["paywalled(", "login("].iter().any(|p| {
        s.strip_prefix(p)
            .and_then(|s| s.strip_suffix(')'))
            .is_some_and(|s| !s.is_empty() && !s.contains(')'))
    })
}
fn status(s: &str) -> bool {
    ["unqueued", "queued", "in-progress", "done"].contains(&dollar(s))
        || ["provisional", "blocked", "excluded"]
            .iter()
            .any(|p| balanced(s, p))
}
fn four(cs: &[char]) -> Option<i32> {
    if cs.len() != 4 {
        return None;
    }
    cs.iter()
        .try_fold(0, |n, c| decimal(*c).map(|d| n * 10 + d as i32))
}
fn year(s: &str) -> Option<i32> {
    let s = s.trim_end_matches(space).strip_suffix(')')?;
    let (_, part) = s.rsplit_once('(')?;
    let chars: Vec<char> = part.chars().collect();
    if chars.len() < 4 {
        return None;
    }
    let year = four(&chars[..4])?;
    let rest: String = chars[4..].iter().collect();
    if rest.is_empty() {
        return Some(year);
    }
    let rest = rest
        .strip_prefix(';')?
        .trim_start_matches(space)
        .strip_prefix("pub")?
        .trim_start_matches(space);
    four(&rest.chars().collect::<Vec<_>>())?;
    Some(year)
}
fn swept(s: &str) -> bool {
    if ["pending", "-"].contains(&dollar(s)) || balanced(s, "blocked") {
        return true;
    }
    let c: Vec<char> = dollar(s).chars().collect();
    c.len() >= 12
        && c[4] == '-'
        && c[7] == '-'
        && c[10] == ' '
        && c[..4]
            .iter()
            .chain(&c[5..7])
            .chain(&c[8..10])
            .all(|c| decimal(*c).is_some())
        && !c[11..].contains(&'\n')
}
// A swept org's manifest `…; <n> index entries -> <e> eligible + <x> excluded` → what follows the
// entries (a report's cell ends there), then (e, x).
const ENTRIES: &str = " index entries";
fn after_entries(s: &str) -> Option<&str> {
    let (sweep, rest) = s.rsplit_once(ENTRIES)?;
    let (_, n) = sweep.rsplit_once("; ")?;
    n.parse::<usize>().ok().map(|_| rest)
}
fn manifest(s: &str) -> Option<(usize, usize)> {
    let counts = after_entries(s)?.strip_prefix(" -> ")?;
    let (e, rest) = counts.split_once(" eligible + ")?;
    let x = rest.strip_suffix(" excluded")?;
    Some((e.parse().ok()?, x.parse().ok()?))
}
fn read_compendium(path: &str) -> Result<String> {
    let p = Path::new(path);
    if p.is_symlink() {
        return Err(fail("compendium", format!("is a symlink: {path}")));
    }
    if !p.is_file() {
        return Err(fail("compendium", format!("missing: {path}")));
    }
    // Path.read_text uses universal newline conversion.
    Ok(text(p, "compendium")?
        .replace("\r\n", "\n")
        .replace('\r', "\n"))
}

// The file orders (compendium.md § Queue promotion): file order = priority order.
fn org_key(o: &Org) -> (usize, usize, String) {
    let place = |list: &[&str], cell: &str| list.iter().position(|s| *s == cell).unwrap_or(9);
    (place(&CLASSES, &o[2]), place(&CPGS, &o[3]), fold(&o[0]))
}
fn row_key(r: &Row, class: usize) -> (bool, usize, String, i32, String) {
    let y = year(&r[1]).unwrap_or(0);
    (r[3] != "open", class, fold(&r[0]), -y, fold(&r[1]))
}
// A catalog address names a web page: curl, which `probe` hands it to, reads a local file or another
// kind of server as readily.
fn web(url: &str) -> bool {
    url.starts_with("http://") || url.starts_with("https://")
}
// The organizations a cell joins with ` + `: a row's issuers, the indexes of its `indexed-by=` marker.
fn names(cell: &str) -> impl Iterator<Item = &str> {
    cell.split('+').map(strip)
}

// The compendium's two tables: the organizations of `compendium.md`, the guideline rows of the TSV file.
struct Tables {
    // The markdown around the organization table.
    before: String,
    after: String,
    orgs: Vec<Org>,
    rows: Vec<Row>,
}

impl Tables {
    fn parse(md: &str, tsv: &str) -> Result<Self> {
        let org_table = |detail: String| violation("compendium-org-table", detail);
        let (head, tail) = ("\n## Organizations\n", "\n## Guidelines\n");
        let Some((before, rest)) = md.split_once(head) else {
            return Err(org_table(format!(
                "missing `## Organizations` section in {MD}"
            )));
        };
        let (section, after) = rest.split_once(tail).unwrap_or((rest, ""));
        let mut seen_header = false;
        let mut orgs = vec![];
        for line in section.split('\n').map(strip) {
            if line.is_empty() {
                continue;
            }
            // The section is rewritten from its rows alone: a line that is no row would go.
            let inner = line.strip_prefix('|').and_then(|s| s.strip_suffix('|'));
            let inner = inner.ok_or_else(|| org_table(format!("line is no table row: {line}")))?;
            let cells: Vec<String> = inner.split('|').map(|c| strip(c).to_owned()).collect();
            if !seen_header {
                if cells != ORG_HEADER {
                    return Err(org_table("organization table header mismatch".into()));
                }
                seen_header = true;
            } else if !cells.concat().chars().all(|c| c == '-') {
                let org = cells
                    .try_into()
                    .map_err(|_| org_table(format!("organization row without 7 cells: {line}")))?;
                orgs.push(org);
            }
        }
        if !seen_header {
            return Err(org_table(
                "organization table absent - no header row found".into(),
            ));
        }
        if orgs.is_empty() {
            return Err(org_table("organization table holds no rows".into()));
        }
        let mut lines = tsv.split('\n');
        if lines.next() != Some(&ROW_HEADER.join("\t")) {
            return Err(violation(
                "compendium-tsv",
                format!("first line of {TSV} is not the 6-column header"),
            ));
        }
        let rows = lines
            .filter(|s| !s.is_empty())
            .map(|line| {
                let cells: Vec<String> = line.split('\t').map(str::to_owned).collect();
                cells.try_into().map_err(|cells: Vec<String>| {
                    violation(
                        "compendium-tsv",
                        format!("row without 6 cells starting: {}", cells[0]),
                    )
                })
            })
            .collect::<Result<_>>()?;
        Ok(Self {
            before: format!("{before}{head}"),
            after: format!("{tail}{after}"),
            orgs,
            rows,
        })
    }
    fn load() -> Result<Self> {
        Self::parse(&read_compendium(MD)?, &read_compendium(TSV)?)
    }
    fn classes(&self) -> BTreeMap<&str, usize> {
        self.orgs
            .iter()
            .map(|o| (o[0].as_str(), org_key(o).0))
            .collect()
    }
    // The first broken law, else the terminal meter.
    fn validate(&self) -> Result<String> {
        let mut cpgs_of = BTreeMap::new();
        let mut sweeps = BTreeMap::new();
        let mut remaining = 0;
        let refuse = |detail: String| Err(violation("compendium-org", detail));
        for o in &self.orgs {
            let [org, _, class, cpgs, _, source, sweep] = o;
            if org.is_empty() {
                return refuse("empty org cell in organization row".into());
            }
            if class.is_empty() {
                return refuse(format!("empty class cell for: {org}"));
            }
            if cpgs.is_empty() {
                return refuse(format!("empty CPGs cell for: {org}"));
            }
            if !CLASSES.contains(&class.as_str()) {
                return refuse(format!("bad class `{class}` for: {org}"));
            }
            if !CPGS.contains(&cpgs.as_str()) {
                return refuse(format!("bad CPGs `{cpgs}` for: {org}"));
            }
            if cpgs_of.insert(org.as_str(), cpgs.as_str()).is_some() {
                return refuse(format!("duplicate organization row: {org}"));
            }
            if !swept(sweep) {
                return refuse(format!("bad swept `{sweep}` for: {org}"));
            }
            sources::check(org, cpgs, source)?;
            if let Some(counts) = manifest(sweep) {
                sweeps.insert(org.as_str(), counts);
            } else if sweep.contains(ENTRIES) {
                // A manifest that no count can be read from would go unchecked.
                return refuse(format!("bad sweep manifest `{sweep}` for: {org}"));
            }
            if cpgs != "no" && ["pending", "-"].contains(&sweep.as_str()) {
                remaining += 1;
            }
        }
        sources::distinct(cpgs_of.keys().copied())?;
        if let Some(p) = self
            .orgs
            .windows(2)
            .find(|p| org_key(&p[1]) < org_key(&p[0]))
        {
            return Err(violation(
                "compendium-org-order",
                format!(
                    "organization order violates class -> CPGs -> alpha at: {}",
                    p[1][0]
                ),
            ));
        }
        let (rows, provisional) = self.validate_rows(&cpgs_of, &sweeps)?;
        Ok(format!(
            "compendium ok {} organizations {} rows; terminal remaining: orgs={remaining} rows={rows} provisional={provisional}",
            self.orgs.len(),
            self.rows.len(),
        ))
    }
    // The unfinished rows, the provisional ones.
    fn validate_rows(
        &self,
        cpgs_of: &BTreeMap<&str, &str>,
        sweeps: &BTreeMap<&str, (usize, usize)>,
    ) -> Result<(usize, usize)> {
        let refuse = |detail: String| Err(violation("compendium-row", detail));
        let classes = self.classes();
        let (mut active, mut remaining, mut provisional) = (0, 0, 0);
        let (mut seen, mut urls, mut keys) = (BTreeSet::new(), BTreeMap::new(), vec![]);
        for r in &self.rows {
            let [org, title, url, a, s, notes] = r;
            if !access(a) {
                return refuse(format!("bad access `{a}` for: {title}"));
            }
            if !status(s) {
                return refuse(format!("bad status `{s}` for: {title}"));
            }
            if year(title).is_none() {
                return refuse(format!("title lacks terminal (year): {title}"));
            }
            if org.is_empty() {
                return refuse(format!("empty org cell for: {title}"));
            }
            if url.is_empty() {
                return refuse(format!("empty URL cell for: {title}"));
            }
            if !web(url) {
                return refuse(format!("URL lacks http(s) scheme: {url}"));
            }
            if ["guestAccessKey", "accessKey=", "token="]
                .iter()
                .any(|s| url.contains(s))
            {
                return refuse(format!("capability-token URL: {url}"));
            }
            if ["queued", "in-progress"].contains(&s.as_str()) {
                active += 1;
            }
            let prov = s.starts_with("provisional(");
            let excluded = s.starts_with("excluded(");
            // compendium.md § Organizations: every named issuer (co-issuance = issuance) holds
            // an organization row, and an eligible row names no issuer ruled `CPGs=no`.
            for issuer in names(org) {
                let detail = match cpgs_of.get(issuer) {
                    None => "issuer holds no organization row",
                    Some(&"no") if !excluded => "eligible row names CPGs=no issuer",
                    _ => continue,
                };
                return Err(violation(
                    "compendium-issuer",
                    format!("{detail}: {issuer} ({title})"),
                ));
            }
            if a == "unverified" && !(prov || excluded) {
                return refuse(format!(
                    "unverified access must be provisional(...) or excluded(...): {title}"
                ));
            }
            if s == "unqueued" && notes.contains("unresolved") {
                return refuse(format!("unresolved row must not be unqueued: {title}"));
            }
            if s != "done" && !s.starts_with("blocked(") && !excluded {
                remaining += 1;
            }
            if prov {
                provisional += 1;
            }
            let folded = fold(title);
            if !seen.insert((folded.clone(), url)) {
                return Err(violation(
                    "compendium-dup",
                    format!("duplicate guideline row: {title}"),
                ));
            }
            if urls.get(url).is_some_and(|t| t != &folded) {
                return Err(violation(
                    "compendium-dup",
                    format!("URL shared by two rows: {url}"),
                ));
            }
            urls.insert(url, folded);
            keys.push((row_key(r, classes[names(org).next().unwrap_or("")]), title));
        }
        // A sweep manifest's <e> + <x> count the org's rows (co-issuance = issuance), so the
        // provenance claim cannot drift from the table (compendium.md § Organizations).
        let counts = self.counts();
        for (org, claimed) in sweeps {
            let held = counts.get(org).copied().unwrap_or_default();
            if *claimed != held {
                return Err(violation(
                    "compendium-sweep",
                    format!(
                        "{org}: manifest {} eligible + {} excluded, rows {} + {}",
                        claimed.0, claimed.1, held.0, held.1
                    ),
                ));
            }
        }
        if active > 1 {
            return Err(violation(
                "compendium-active",
                format!("{active} rows queued|in-progress (max 1)"),
            ));
        }
        if let Some(p) = keys.windows(2).find(|p| p[1].0 < p[0].0) {
            return Err(violation(
                "compendium-row-order",
                format!(
                    "guideline order violates access -> class -> org -> year desc -> title at: {}",
                    p[1].1
                ),
            ));
        }
        Ok((remaining, provisional))
    }
    // Each issuer's rows, a co-issued one counted for each: (eligible, excluded).
    fn counts(&self) -> BTreeMap<&str, (usize, usize)> {
        let mut counts: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
        for r in &self.rows {
            for issuer in names(&r[0]) {
                let n = counts.entry(issuer).or_default();
                if r[4].starts_with("excluded(") {
                    n.1 += 1
                } else {
                    n.0 += 1
                }
            }
        }
        counts
    }
    // Both tables in file order, every dated manifest counted from the rows, then the law of
    // `ckc check` over the texts: what a command writes, the gate accepts.
    fn store(mut self) -> Result<String> {
        self.orgs.sort_by_cached_key(org_key);
        let classes: BTreeMap<String, usize> = self
            .classes()
            .into_iter()
            .map(|(o, c)| (o.to_owned(), c))
            .collect();
        self.rows.sort_by_cached_key(|r| {
            let first = names(&r[0]).next().unwrap_or("");
            row_key(r, classes.get(first).copied().unwrap_or(9))
        });
        let counts: BTreeMap<String, (usize, usize)> = self
            .counts()
            .into_iter()
            .map(|(o, n)| (o.to_owned(), n))
            .collect();
        for o in &mut self.orgs {
            if let Some((sweep, _)) = o[6].split_once(ENTRIES) {
                let (e, x) = counts.get(&o[0]).copied().unwrap_or_default();
                o[6] = format!("{sweep}{ENTRIES} -> {e} eligible + {x} excluded");
            }
        }
        let line = |cells: &[&str]| format!("| {} |\n", cells.join(" | "));
        let mut md = format!(
            "{}\n{}|{}\n",
            self.before,
            line(&ORG_HEADER),
            "---|".repeat(ORG_HEADER.len())
        );
        for o in &self.orgs {
            md.push_str(&line(&o.each_ref().map(String::as_str)));
        }
        md.push_str(&self.after);
        let mut tsv = format!("{}\n", ROW_HEADER.join("\t"));
        for r in &self.rows {
            tsv.push_str(&r.join("\t"));
            tsv.push('\n');
        }
        let meter = Self::parse(&md, &tsv)?.validate()?;
        for (path, bytes) in [(MD, md), (TSV, tsv)] {
            if std::fs::read(path).ok().as_deref() != Some(bytes.as_bytes()) {
                std::fs::write(path, bytes)
                    .map_err(|e| fail("compendium", format!("{path}: {e}")))?;
            }
        }
        Ok(meter)
    }
}
pub(super) fn check() -> Result {
    println!("ckc: {}", Tables::load()?.validate()?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_grammar_of_each_marked_cell() {
        for (cell, access_, status_, swept_) in [
            ("open", true, false, false),
            ("unverified", true, false, false),
            ("paywalled(a gate)", true, false, false),
            ("login(a (b)", true, false, false),
            ("login()", false, false, false),
            ("paywalled(a) b)", false, false, false),
            ("closed", false, false, false),
            ("done", false, true, false),
            ("in-progress", false, true, false),
            ("excluded(a (b) c)", false, true, false),
            ("excluded(a (b (c)) d)", false, false, false),
            ("excluded(a) b(c)", false, false, false),
            ("excluded(a (b)", false, false, false),
            ("excluded(a (b (c) d)", false, false, false),
            ("provisional", false, false, false),
            ("blocked(no index)", false, true, true),
            ("-", false, false, true),
            ("pending", false, false, true),
            ("2026-08-07 a", false, false, true),
            ("2026-08-07 ", false, false, false),
            ("2026+08-07 a", false, false, false),
            ("2026-08+07 a", false, false, false),
            ("2026-08-07+a", false, false, false),
            ("2026-08-x7 a", false, false, false),
            ("2026-08-07 a\nb", false, false, false),
        ] {
            assert_eq!(
                (access(cell), status(cell), swept(cell)),
                (access_, status_, swept_),
                "{cell:?}"
            );
        }
        let counts = "2026-08-07 a; 9 index entries -> 12 eligible + 3 excluded";
        assert_eq!(manifest(counts), Some((12, 3)));
        assert_eq!(manifest("2026-08-07 a; 9 index entries"), None);
        assert_eq!(after_entries("2026-08-07 a; 9 index entries"), Some(""));
        assert_eq!(manifest(&counts.replace('9', "unknown")), None);
        assert_eq!(after_entries("2026-08-07 a 9 index entries"), None);
    }

    const ORGS: &str = "A-one|a|federal|yes|-|GIN; Medscape|2026-08-07 a; 2 index entries -> 2 eligible + 1 excluded
B two|b|federal|unverified|-|-|pending
C three|c|society|unverified|-|-|pending
D four|d|other|no|-|excluded: none|-";
    const ROWS: &str = "A-one|Alpha (2021)|https://a.example/1|open|queued|-
A-one|Beta (2020)|https://a.example/2|open|unqueued|-
C three|Gamma (2020)|https://c.example/1|open|provisional(year)|-
A-one|Old (2001)|https://a.example/3|unverified|excluded(retired)|-";

    // The law over the small tables above, some text of them exchanged.
    fn law(edits: &[(&str, &str)]) -> String {
        let (mut orgs, mut rows) = (ORGS.to_owned(), ROWS.to_owned());
        for (old, new) in edits {
            assert!(orgs.contains(old) || rows.contains(old), "{old}");
            orgs = orgs.replace(old, new);
            rows = rows.replace(old, new);
        }
        let line = |cells: &str| format!("|{cells}|\n");
        let table: String = orgs.lines().map(line).collect();
        let head = line(&ORG_HEADER.join("|")) + &line("---|---|---|---|---|---|---");
        let md = format!("# t\n\n## Organizations\n\n{head}{table}\n## Guidelines\n");
        let rows = rows.replace('|', "\t");
        let tsv = format!("{}\n{rows}\n", ROW_HEADER.join("\t"));
        Tables::parse(&md, &tsv)
            .and_then(|t| t.validate())
            .unwrap_or_else(|e| String::from_utf8(e.out).unwrap())
    }

    #[test]
    fn each_law_of_the_tables_refuses_its_case() {
        assert_eq!(
            law(&[]),
            "compendium ok 4 organizations 4 rows; terminal remaining: orgs=2 rows=3 provisional=1"
        );
        let beta = "A-one|Beta (2020)|https://a.example/2|open|unqueued|-";
        for (old, new, want) in [
            // One title at two addresses = two artifacts.
            ("Alpha (2021)", "Beta (2020)", "compendium ok"),
            ("A-one|a|federal", "A-one|a|society", "organization order"),
            ("C three|c", "A ONE|c", "one organization under two names"),
            (
                beta,
                "A-one|Beta (2020)|https://a.example/2|open|in-progress|-",
                "2 rows queued|in-progress",
            ),
            (
                "C three|Gamma",
                "E five|Gamma",
                "holds no organization row: E five",
            ),
            (
                "C three|Gamma",
                "C three + D four|Gamma",
                "names CPGs=no issuer: D four",
            ),
            ("A-one|Old", "A-one + D four|Old", "compendium ok"),
            (
                beta,
                "A-one|Beta (2020)|https://a.example/2|open|unqueued|year unresolved",
                "must not be unqueued",
            ),
            (
                "provisional(year)|-",
                "provisional(year)|unresolved",
                "compendium ok",
            ),
            ("a.example/2", "a.example/1", "URL shared by two rows"),
            (
                "Beta (2020)|https://a.example/2",
                "Alpha (2021)|https://a.example/1",
                "duplicate guideline row",
            ),
            ("Alpha (2021)", "Alpha (2019)", "guideline order"),
            ("+ 1 excluded", "+ 2 excluded", "rows 2 + 1"),
            ("; 2 index", "; unknown index", "bad sweep manifest"),
            ("; 2 index", " 2 index", "bad sweep manifest"),
            (" -> 2 eligible + 1 excluded", "", "bad sweep manifest"),
            (
                "; 2 index entries -> 2 eligible + 1 excluded",
                "",
                "compendium ok",
            ),
        ] {
            let said = law(&[(old, new)]);
            assert!(said.contains(want), "{new}: {said}");
        }
    }
}
