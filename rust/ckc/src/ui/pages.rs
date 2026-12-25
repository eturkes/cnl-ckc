use super::chrome::{self, COMMIT_BASE, SCOPE};
use super::common::*;
use super::corpus::Corpus;
use super::intake::{self, Loaded};
use ckc_kernel::IndexRow;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

fn hrefs(page: &str) -> Vec<&str> {
    page.split("<a ")
        .skip(1)
        .filter_map(|part| {
            part.split('>')
                .next()?
                .split_once("href=\"")?
                .1
                .split('"')
                .next()
        })
        .collect()
}
// The page or file of the site that a link names, seen from `page`.
fn resolve(page: &str, path: &str) -> String {
    let mut parts = page.split('/').collect::<Vec<_>>();
    parts.pop();
    for part in path.split('/') {
        if part == ".." {
            if parts.pop().is_none() {
                return String::new();
            }
        } else if part != "." {
            parts.push(part);
        }
    }
    parts.join("/")
}
// The static site, one guideline a worker + one page at a time (contract rsm D4).

// A fault keeps the place it had when the whole site was loaded, then rendered, then linked, then
// compared, however the workers meet it: the lowest place answers, of two at one place the first.
// LOAD (guideline), DOCUMENT (guideline, document), LINK (0 = the root index, else guideline + 1;
// page), AGAIN (a second load that fails, guideline), PAGE (the path's bytes), WRITE.
const LOAD: u8 = 1;
const DOCUMENT: u8 = 2;
const LINK: u8 = 3;
const AGAIN: u8 = 4;
const PAGE: u8 = 5;
const WRITE: u8 = 6;
type Place = (u8, usize, usize, String);
#[derive(Default)]
struct Faults(Option<(Place, String)>);
impl Faults {
    fn note(&mut self, phase: u8, at: usize, sub: usize, path: &str, text: String) {
        let place = (phase, at, sub, path.to_owned());
        if self.0.as_ref().is_none_or(|(p, _)| place < *p) {
            self.0 = Some((place, text));
        }
    }
}
// What a guideline leaves behind once its pages are through: its index row for each round.
struct Part {
    rows: Vec<IndexRow>,
    meter: String,
    pages: usize,
    faults: Faults,
}
// The pages of a guideline: its index, its documents, its records.
fn page_count(l: &Loaded) -> usize {
    l.guideline().documents.len() + 2
}
fn page_name(l: &Loaded, k: usize) -> String {
    let g = l.guideline();
    let gid = text(&g.gid);
    match k.checked_sub(1).map(|i| g.documents.get(i)) {
        None => format!("g/{gid}/index.html"),
        Some(Some(d)) => format!("g/{gid}/doc/{}.html", text(&d.bundle.docid)),
        Some(None) => format!("g/{gid}/records.html"),
    }
}
fn page(l: &Loaded, k: usize, commit: &[u8]) -> Vec<u8> {
    if k == 0 {
        ckc_kernel::contract::ui_render_guideline(&l.prepared)
    } else if k <= l.guideline().documents.len() {
        l.document_page(k - 1, b"", commit)
    } else {
        ckc_kernel::contract::ui_render_records(&l.prepared)
    }
}
fn assets(l: &Loaded) -> Vec<String> {
    let g = l.guideline();
    let dir = format!("g/{}/source/", text(&g.gid));
    let name = |n: &Vec<u8>| format!("{dir}{}", text(n));
    g.source_names.iter().map(name).collect()
}
fn names(l: &Loaded) -> BTreeSet<String> {
    let pages = (0..page_count(l)).map(|k| page_name(l, k));
    pages.chain(assets(l)).collect()
}
// The ids of a page's elements, each with its count.
type Ids = BTreeMap<String, usize>;
fn ids_of(page: &str) -> Ids {
    let mut ids = Ids::new();
    some_tag(page, |_, attributes| {
        for (_, id) in attributes.iter().filter(|(name, _)| *name == "id") {
            *ids.entry((*id).to_owned()).or_default() += 1;
        }
        false
    });
    ids
}
// The first link of a page to a page or file that the site does not have, or to an element that
// its page does not hold exactly once (`count` = how often another page of the site holds an id).
fn dangling(
    rel: &str,
    body: &str,
    known: impl Fn(&str) -> bool,
    mut count: impl FnMut(&str, &str) -> usize,
) -> Option<String> {
    let own = ids_of(body);
    let mut fails = |href: &str| {
        let (path, id) = href.split_once('#').unwrap_or((href, ""));
        let to = if href.starts_with('#') {
            rel.to_owned()
        } else {
            resolve(rel, path)
        };
        if to != rel && !known(&to) {
            return true;
        }
        let held = match (id, to == rel) {
            ("", _) => 1,
            (_, true) => own.get(id).copied().unwrap_or(0),
            _ => count(&to, id),
        };
        held != 1
    };
    hrefs(body)
        .into_iter()
        .filter(|href| !href.starts_with("https://"))
        .find(|href| fails(href))
        .map(|href| format!("ui: viewmodel: dangling href {rel} {href}"))
}
type Loader<'a> = &'a (dyn Fn(usize, &str) -> Result<Loaded> + Sync);
// Where a render goes: each page as it stands, then the files beside a guideline's pages.
struct Sink<'a> {
    page: &'a (dyn Fn(&str, &[u8]) -> Result<()> + Sync),
    files: &'a (dyn Fn(&Loaded) -> Result<()> + Sync),
}
// One guideline: `rounds` independent loads, each page rendered from each of them.
fn part(at: usize, gid: &str, load: Loader, rounds: usize, commit: &[u8], sink: &Sink) -> Part {
    let mut out = Part {
        rows: Vec::new(),
        meter: String::new(),
        pages: 0,
        faults: Faults::default(),
    };
    let mut loads = Vec::new();
    for round in 0..rounds {
        let phase = |first| if round == 0 { first } else { AGAIN };
        let loaded = match load(round, gid) {
            Ok(loaded) => loaded,
            Err(e) => {
                out.faults.note(phase(LOAD), at, 0, "", e);
                return out;
            }
        };
        if let Some((i, e)) = loaded
            .errors
            .iter()
            .enumerate()
            .find_map(|(i, e)| e.as_ref().map(|e| (i + 1, e)))
        {
            out.faults.note(phase(DOCUMENT), at, i, "", e.clone());
            return out;
        }
        out.rows
            .push(ckc_kernel::contract::ui_index_row(&loaded.prepared));
        loads.push(loaded);
    }
    let Some((first, others)) = loads.split_first() else {
        return out;
    };
    let known = names(first);
    if others.iter().any(|l| names(l) != known) {
        let text = "ui: render not byte-stable: tree".to_owned();
        out.faults.note(PAGE, 0, 0, "", text);
        return out;
    }
    let g = first.guideline();
    let sources = source_hrefs(g.vocabulary.as_deref());
    let mut targets = BTreeMap::new();
    for k in 0..page_count(first) {
        let rel = page_name(first, k);
        let bytes = page(first, k, commit);
        let body = text(&bytes);
        let linked = |to: &str| to == "index.html" || known.contains(to);
        let count = |to: &str, id: &str| {
            let of = |k| ids_of(&text(&page(first, k, commit)));
            let k = (0..page_count(first)).find(|k| page_name(first, *k) == to);
            let ids = targets
                .entry(to.to_owned())
                .or_insert_with(|| k.map_or_else(Ids::new, of));
            ids.get(id).copied().unwrap_or(0)
        };
        if let Some(e) = dangling(&rel, &body, linked, count) {
            out.faults.note(LINK, at + 1, k, "", e);
            return out;
        }
        if others.iter().any(|l| page(l, k, commit) != bytes) {
            let text = format!("ui: render not byte-stable: {rel}");
            out.faults.note(PAGE, 0, 0, &rel, text);
        }
        if rounds > 1
            && let Some(e) = violation(&rel, &body, &sources)
        {
            out.faults.note(PAGE, 0, 0, &rel, e);
        }
        if let Err(e) = (sink.page)(&rel, &bytes) {
            out.faults.note(WRITE, at, k, "", e);
            return out;
        }
    }
    if let Err(e) = (sink.files)(first) {
        out.faults.note(WRITE, at, usize::MAX, "", e);
    }
    out.pages = page_count(first);
    out.meter = format!(
        "ui: {} docs={} regions={} pages={}",
        text(&g.gid),
        g.documents.len(),
        g.coverage.rows.len(),
        out.pages
    );
    out
}
fn violation(rel: &str, body: &str, sources: &BTreeSet<String>) -> Option<String> {
    match invariant(body, sources) {
        Ok(None) => None,
        Ok(Some(problem)) => Some(format!("ui: page invariant failed: {rel} {problem}")),
        Err(e) => Some(e),
    }
}
// The whole site through `rounds` renders; its meter lines, or the fault that answers for it.
fn site(
    ids: &[String],
    rounds: usize,
    commit: &[u8],
    load: Loader,
    sink: &Sink,
) -> Result<Vec<String>> {
    let parts = each(ids, |at, gid| part(at, gid, load, rounds, commit, sink))?;
    let mut faults = Faults::default();
    let rel = "index.html";
    let index = |round: usize| {
        let rows: Option<Vec<_>> = parts.iter().map(|p| p.rows.get(round)).collect();
        rows.map(|rows| ckc_kernel::contract::ui_render_index(&rows))
    };
    if let Some(bytes) = index(0) {
        let body = text(&bytes);
        let linked =
            |to: &str| to == rel || ids.iter().any(|gid| *to == format!("g/{gid}/index.html"));
        if let Some(e) = dangling(rel, &body, linked, |_, _| 0) {
            faults.note(LINK, 0, 0, "", e);
        }
        if (1..rounds).any(|round| index(round).is_some_and(|other| other != bytes)) {
            let text = format!("ui: render not byte-stable: {rel}");
            faults.note(PAGE, 0, 0, rel, text);
        }
        if rounds > 1
            && let Some(e) = violation(rel, &body, &BTreeSet::new())
        {
            faults.note(PAGE, 0, 0, rel, e);
        }
        if let Err(e) = (sink.page)(rel, &bytes) {
            faults.note(WRITE, usize::MAX, 0, "", e);
        }
    }
    let mut meters = Vec::new();
    let mut pages = 1;
    for part in parts {
        if let Some((place, text)) = part.faults.0
            && faults.0.as_ref().is_none_or(|(p, _)| place < *p)
        {
            faults.0 = Some((place, text));
        }
        pages += part.pages;
        meters.push(part.meter);
    }
    if let Some((_, text)) = faults.0 {
        return Err(text);
    }
    meters.push(format!("ui: ok {} guidelines {pages} pages", ids.len()));
    Ok(meters)
}
pub(super) fn destination_blocked(path: &Path) -> bool {
    if path.is_symlink() {
        return true;
    }
    if path.is_dir() {
        return fs::read_dir(path).map_or(true, |mut it| it.next().is_some());
    }
    path.exists()
}
// Everything a render writes until its site stands: `.partial` in the destination, which a killed
// run leaves behind; a failed one takes it + each directory it made with it.
struct Draft {
    dir: PathBuf,
    made: Option<PathBuf>,
    done: bool,
}
impl Draft {
    fn new(dest: &Path) -> Self {
        let absent = |p: &&Path| !p.as_os_str().is_empty() && !p.exists();
        Self {
            dir: dest.join(".partial"),
            made: dest
                .ancestors()
                .take_while(absent)
                .last()
                .map(Path::to_owned),
            done: false,
        }
    }
    fn publish(mut self, dest: &Path) -> Result<()> {
        for path in entries(&self.dir)? {
            let to = dest.join(name(&path));
            fs::rename(&path, &to).map_err(|e| format!("ui: render: {}: {e}", to.display()))?;
        }
        fs::remove_dir(&self.dir)
            .map_err(|e| format!("ui: render: {}: {e}", self.dir.display()))?;
        self.done = true;
        Ok(())
    }
}
impl Drop for Draft {
    fn drop(&mut self) {
        if !self.done {
            let _ = fs::remove_dir_all(self.made.as_ref().unwrap_or(&self.dir));
        }
    }
}
pub(super) fn render(root: &Path, dest: &Path) -> Result<()> {
    let corpus = Corpus::committed(root)?;
    let draft = Draft::new(dest);
    let write = |rel: &str, put: &dyn Fn(&Path) -> std::io::Result<()>| {
        let path = draft.dir.join(rel);
        fs::create_dir_all(path.parent().ok_or("ui: render: missing parent")?)
            .and_then(|()| put(&path))
            .map_err(|e| format!("ui: render: {}: {e}", dest.join(rel).display()))
    };
    let meters = site(
        &corpus.ids,
        1,
        corpus.commit.as_bytes(),
        &|_, gid| intake::load(&corpus, gid),
        &Sink {
            page: &|rel, bytes| write(rel, &|to| fs::write(to, bytes)),
            files: &|loaded| {
                for (rel, name) in assets(loaded).iter().zip(&loaded.guideline().source_names) {
                    let from = loaded.stage.dir.join("source").join(text(name));
                    write(rel, &|to| fs::copy(&from, to).map(|_| ()))?;
                }
                Ok(())
            },
        },
    )?;
    draft.publish(dest)?;
    meters.iter().for_each(|line| println!("{line}"));
    Ok(())
}
fn strip_between(s: &str, open: &str, close: &str) -> String {
    let mut parts = s.split(open);
    let mut out = parts.next().unwrap_or("").to_owned();
    for part in parts {
        if let Some((_, tail)) = part.split_once(close) {
            out.push_str(tail);
        }
    }
    out
}
fn visible(s: &str) -> String {
    let s = strip_between(s, "<style>", "</style>");
    let s = strip_between(&s, "<script>", "</script>");
    let s = strip_between(&s, "<pre", "</pre>");
    let s = strip_between(&s, "<!--", "-->");
    let mut parts = s.split('<');
    let mut out = vec![parts.next().unwrap_or("")];
    for part in parts {
        if let Some((_, tail)) = part.split_once('>') {
            out.push(tail);
        }
    }
    let joined = out.join(" ");
    let mut decoded = String::new();
    let mut rest = joined.as_str();
    while let Some((before, tail)) = rest.split_once('&') {
        decoded.push_str(before);
        if let Some((entity, after)) = tail.split_once(';') {
            let value = match entity {
                "amp" => Some('&'),
                "lt" => Some('<'),
                "gt" => Some('>'),
                "quot" => Some('"'),
                "#x27" | "#39" => Some('\''),
                _ => None,
            };
            if let Some(value) = value {
                decoded.push(value);
                rest = after;
                continue;
            }
        }
        decoded.push('&');
        rest = tail;
    }
    decoded.push_str(rest);
    decoded
}
fn word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}
fn has_functor(s: &str) -> bool {
    ["ace(", "restates(", "uncovered("].iter().any(|needle| {
        s.match_indices(needle)
            .any(|(i, _)| s[..i].chars().next_back().is_none_or(|c| !word(c)))
    })
}
// A reviewer's name + comment are data (contract ldg): the cells of a record row that hold
// them leave the copy scan, whose words are the program's.
fn without_reviewer_text(page: &str) -> String {
    let mut parts = page.split("<table class=\"records\">");
    let mut out = parts.next().unwrap_or("").to_owned();
    for part in parts {
        let (table, tail) = part.split_once("</table>").unwrap_or((part, ""));
        for row in table.split("<tr>") {
            // Cells: decision, name, date, version, comment; part 0 stands before the first one.
            let cells = row.split("<td>").enumerate();
            out.extend(cells.filter(|(at, _)| ![2, 5].contains(at)).map(|(_, c)| c));
        }
        out.push_str(tail);
    }
    out
}
fn visible_violation(s: &str) -> Option<&'static str> {
    let lower = s.to_lowercase();
    if lower.contains("sha256") {
        return Some("copy-sha256");
    }
    if lower.contains("bundle differs") {
        return Some("copy-bundle-differs");
    }
    if s.split(|c: char| !c.is_ascii_hexdigit())
        .any(|run| run.len() >= 16 && run.bytes().any(|b| b.is_ascii_digit()))
    {
        return Some("copy-hex");
    }
    if has_functor(s) {
        return Some("copy-functor");
    }
    if s.split(|c: char| !word(c)).any(|run| {
        (7..=15).contains(&run.len())
            && run
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            && run.bytes().any(|b| b.is_ascii_digit())
            && run.bytes().any(|b| (b'a'..=b'f').contains(&b))
    }) {
        return Some("copy-short-hex");
    }
    None
}
// The name of a tag + its attributes, each with its value: corpus text and quoted attribute
// values are data.
fn tag_parts(tag: &str) -> (&str, Vec<(&str, &str)>) {
    let mut attributes = vec![];
    let tag = tag.trim_start();
    let end = tag
        .find(|c: char| !c.is_ascii_alphanumeric() && c != '-')
        .unwrap_or(tag.len());
    let (element, mut rest) = tag.split_at(end);
    while !rest.trim_start().is_empty() {
        rest = rest.trim_start();
        let end = rest
            .find(|c: char| c.is_ascii_whitespace() || c == '=')
            .unwrap_or(rest.len());
        if end == 0 || rest.starts_with('/') {
            break;
        }
        let (name, tail) = rest.split_at(end);
        rest = tail.trim_start();
        let mut value = "";
        if let Some(tail) = rest.strip_prefix('=') {
            let tail = tail.trim_start();
            (value, rest) = match tail.chars().next() {
                Some(quote @ ('\'' | '"')) => {
                    tail[1..].split_once(quote).unwrap_or((&tail[1..], ""))
                }
                _ => tail.split_at(tail.find(char::is_whitespace).unwrap_or(tail.len())),
            };
        }
        attributes.push((name, value));
    }
    (element, attributes)
}
fn some_tag(page: &str, mut found: impl FnMut(&str, &[(&str, &str)]) -> bool) -> bool {
    let page = strip_between(page, "<style>", "</style>");
    let page = strip_between(&page, "<script>", "</script>");
    let page = strip_between(&page, "<!--", "-->");
    page.split('<')
        .skip(1)
        .filter_map(|p| p.split_once('>'))
        .map(|(tag, _)| tag_parts(tag))
        .any(|(element, attributes)| found(element, &attributes))
}
fn has(attributes: &[(&str, &str)], name: &str) -> bool {
    let mut names = attributes.iter().map(|(n, _)| n);
    names.any(|n| n.eq_ignore_ascii_case(name))
}
fn resource_reference(page: &str) -> bool {
    let loads = ["img", "link", "iframe", "object"];
    some_tag(page, |element, attributes| {
        loads.iter().any(|name| element.eq_ignore_ascii_case(name)) || has(attributes, "src")
    })
}
// contract sup4 D6: a source link = the attribute-escaped url of a `supersession` or
// `superseded` row of the page's own guideline table (the intake already checked its grammar).
fn source_hrefs(table: Option<&[u8]>) -> BTreeSet<String> {
    let Some(table) = table else {
        return BTreeSet::new();
    };
    text(table)
        .lines()
        .filter_map(|line| {
            let mut f = line.split('\t');
            let (kind, _, value) = (f.next()?, f.next()?, f.next()?);
            (f.next().is_none() && matches!(kind, "supersession" | "superseded"))
                .then(|| value.get(9..)?.split(' ').next())
                .flatten()
        })
        .map(|url| {
            url.replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;")
                .replace('"', "&quot;")
                .replace('\'', "&#x27;")
        })
        .filter(|url| !url.starts_with(COMMIT_BASE))
        .collect()
}
// Every off-site anchor href = a commit link or one of the page guideline's source links.
// Anchors, not substrings: text escaping keeps `"`, so a citation can spell `href="http`.
fn external_ok(page: &str, sources: &BTreeSet<String>) -> bool {
    hrefs(page)
        .into_iter()
        .filter(|href| href.starts_with("http"))
        .all(|href| href.starts_with(COMMIT_BASE) || sources.contains(href))
}
fn invariant(page: &str, sources: &BTreeSet<String>) -> Result<Option<&'static str>> {
    for (needle, count, label) in [
        ("<!doctype html>", 1, "doctype"),
        ("<html lang=\"en\">", 1, "html-lang"),
        ("<h1", 1, "h1"),
        ("<main id=\"main\">", 1, "main"),
        (
            "<a class=\"skip\" href=\"#main\">Skip to content</a>",
            1,
            "skip",
        ),
        ("<style>", 1, "style"),
    ] {
        if page.matches(needle).count() != count {
            return Ok(Some(label));
        }
    }
    if !page.contains("<nav") {
        return Ok(Some("nav"));
    }
    let canonical = chrome::canonical()?;
    let scripts = page.matches(&canonical.script).count();
    if page.matches("<script").count() != scripts || scripts > 1 {
        return Ok(Some("script"));
    }
    for (name, label) in [("tabindex", "tabindex"), ("style", "inline-style")] {
        if some_tag(page, |_, attributes| has(attributes, name)) || canonical.script.contains(name)
        {
            return Ok(Some(label));
        }
    }
    if !external_ok(page, sources) {
        return Ok(Some("external-href"));
    }
    if resource_reference(page) {
        return Ok(Some("external-resource"));
    }
    if page.matches(SCOPE).count() != 1 {
        return Ok(Some("scope-line"));
    }
    if !page.contains(&format!("<style>{}</style>", canonical.css)) {
        return Ok(Some("palette"));
    }
    Ok(visible_violation(&visible(&without_reviewer_text(page))))
}
pub(super) fn check(root: &Path) -> Result<()> {
    let corpus = Corpus::worktree(root)?;
    let meters = site(
        &corpus.ids,
        2,
        b"",
        &|_, gid| intake::load(&corpus, gid),
        &Sink {
            page: &|_, _| Ok(()),
            files: &|_| Ok(()),
        },
    )?;
    meters.iter().for_each(|line| println!("{line}"));
    println!("ui: check ok");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ckc_kernel::{
        EBundle, ECoverage, ECoverageRow, EDocument, EEvidence, EGuideline, ESrc, EStatus,
    };

    const TABLE: &[u8] = b"# format: kind\tlemma\tvalue\nsupersession\tdoc\t20221229 https://a.test/?x=1&y='z' Act, section 1\nsuperseded\tR1\t20221229 https://github.com/eturkes/cnl-ckc/commit/abc Note\nunit\tday\tday\n";

    #[test]
    fn source_links_pass_and_foreign_links_fire() {
        let sources = source_hrefs(Some(TABLE));
        assert_eq!(
            sources.iter().collect::<Vec<_>>(),
            ["https://a.test/?x=1&amp;y=&#x27;z&#x27;"]
        );
        let cited = "<a href=\"https://a.test/?x=1&amp;y=&#x27;z&#x27;\">Act, section 1</a>";
        let commit = "<a href=\"https://github.com/eturkes/cnl-ckc/commit/abc\">v</a>";
        let foreign = "<a href=\"https://b.test/\">Elsewhere</a>";
        let quoted = "<p>Act quoting href=\"https://b.test/\" as text</p>";
        assert!(external_ok(cited, &sources));
        assert!(!external_ok(&format!("{cited}{commit}"), &BTreeSet::new()));
        assert!(external_ok(commit, &BTreeSet::new()));
        assert!(external_ok(quoted, &BTreeSet::new()));
        assert!(!external_ok(foreign, &sources));
        assert!(!external_ok(&format!("{cited}{foreign}"), &sources));
        assert!(!external_ok(cited, &source_hrefs(None)));
    }

    fn href_fired(verdict: Result<Option<&'static str>>) -> bool {
        matches!(verdict, Ok(Some(label)) if label.ends_with("-href"))
    }

    const QUOTING: &[u8] = b"# format: kind\tlemma\tvalue\nsupersession\tx\t20221229 https://a.test/act Act quoting href=\"https://b.test/\" as text\n";
    fn sample() -> EGuideline {
        EGuideline {
            gid: b"x".to_vec(),
            readme: None,
            coverage: ECoverage {
                rows: vec![ECoverageRow {
                    id: b"x".to_vec(),
                    file: b"source/x.txt".to_vec(),
                    status: EStatus::Ace(b"x".to_vec()),
                    line: b"x\tsource/x.txt\tp1\tx\tace(x)\n".to_vec(),
                }],
                files: vec![b"source/x.txt".to_vec()],
                evidence: vec![EEvidence {
                    census: b"1".to_vec(),
                    locators: vec![b"x".to_vec()],
                    payloads: vec![(b"x".to_vec(), vec![b"x".to_vec()])],
                    ordinal: Vec::new(),
                }],
            },
            documents: vec![EDocument {
                bundle: EBundle {
                    docid: b"x".to_vec(),
                    ace: Vec::new(),
                    cov: Vec::new(),
                    pay: Vec::new(),
                    voc: Vec::new(),
                    review: Vec::new(),
                },
                ace: b"x".to_vec(),
                pl: Vec::new(),
                alignment: None,
                decided: b"absent".to_vec(),
            }],
            ledger: ESrc::Missing,
            source_names: Vec::new(),
            vocabulary: Some(QUOTING.to_vec()),
        }
    }

    // The whole page invariant over a kernel-rendered page whose citation spells an href.
    #[test]
    fn rendered_source_link_passes_the_page_invariant() {
        let p = ckc_kernel::contract::ui_prepare(sample());
        let g = ckc_kernel::contract::ui_guideline(&p);
        let page = text(&ckc_kernel::contract::ui_render_document(
            &p,
            &g.documents[0],
            b"",
            b"",
            b"",
            b"",
        ));
        assert!(page.contains(
            "<a href=\"https://a.test/act\">Act quoting href=\"https://b.test/\" as text</a>"
        ));
        let sources = source_hrefs(g.vocabulary.as_deref());
        assert_eq!(invariant(&page, &sources).unwrap(), None);
        let planted = page.replacen("</main>", "<a href=\"https://b.test/\">x</a></main>", 1);
        assert!(href_fired(invariant(&planted, &sources)));
        assert!(href_fired(invariant(&page, &BTreeSet::new())));
    }

    // Attributes + the program's copy fire; the same words from a reviewer or in a value pass.
    #[test]
    fn a_word_fires_as_markup_or_copy_and_passes_as_data() {
        const WORDS: &str = "SHA256 0123456789abcdef a1b2c3d ace(x) style=APA tabindex=0";
        let mut g = sample();
        g.ledger = ESrc::Bytes(
            format!("# format: docid<TAB>review_sha256<TAB>ace_commit<TAB>verdict<TAB>reviewer<TAB>date<TAB>comment\nx\t{}\t\tapproved\t{WORDS}\t2026-01-01T00:00:00Z\t{WORDS}\n", "0".repeat(64))
                .into_bytes(),
        );
        let p = ckc_kernel::contract::ui_prepare(g);
        let page = text(&ckc_kernel::contract::ui_render_records(&p));
        let verdict = |page: &str| invariant(page, &BTreeSet::new()).unwrap();
        assert_eq!(page.matches(WORDS).count(), 2);
        assert_eq!(verdict(&page), None);
        for (planted, label) in [
            ("<td>SHA256</td>", "copy-sha256"),
            ("<p title=\"style=x tabindex=0\">x</p>", ""),
            ("<p tabindex=\"0\">x</p>", "tabindex"),
            ("<p class=\"y\" STYLE='color: red'>x</p>", "inline-style"),
            ("<p style>x</p>", "inline-style"),
        ] {
            let page = page.replacen("</main>", &format!("{planted}</main>"), 1);
            assert_eq!(verdict(&page).unwrap_or_default(), label, "{planted}");
        }
        // The decision, date + version cells stay the program's.
        let page = page.replacen("<td>Approved</td>", "<td>Approved SHA256</td>", 1);
        assert_eq!(verdict(&page), Some("copy-sha256"));
    }

    // A link names a page or file of the site and, after `#`, one element of that page.
    #[test]
    fn a_link_names_one_element_of_its_page() {
        let known = |to: &str| to == "g/x/records.html" || to == "g/x/doc/x.html";
        let count = |to: &str, id: &str| usize::from(to == "g/x/records.html" && id == "record-x");
        let verdict = |body: &str| dangling("g/x/doc/x.html", body, known, count);
        let link = |href: &str| format!("<main id=\"main\"><a href=\"{href}\">x</a></main>");
        for good in [
            "#main",
            "x.html#main",
            "../records.html",
            "../records.html#record-x",
            "#",
        ] {
            assert_eq!(verdict(&link(good)), None, "{good}");
        }
        for bad in [
            "#x",
            "x.html#x",
            "../records.html#record-y",
            "../records.html#main",
            "y.html",
            "../index.html#main",
            "",
        ] {
            let want = format!("ui: viewmodel: dangling href g/x/doc/x.html {bad}");
            assert_eq!(verdict(&link(bad)), Some(want), "{bad:?}");
        }
        let twice = format!("{}<p id='main'>x</p>", link("#main"));
        assert!(verdict(&twice).is_some());
        let as_text = format!("{}<p title='id=\"main\"'>id=\"main\"</p>", link("#main"));
        assert_eq!(verdict(&as_text), None);
    }

    // Two rounds over a loader whose second one differs by `change` (contract rsm P4).
    fn rounds(change: impl Fn(&mut EGuideline) + Sync) -> Result<Vec<String>> {
        let corpus = Corpus {
            root: PathBuf::new(),
            commit: String::new(),
            ids: vec!["x".to_owned()],
        };
        let load = |round: usize, gid: &str| {
            let mut g = sample();
            g.source_names = vec![b"a.pdf".to_vec(), b"x.txt".to_vec()];
            if round == 1 {
                change(&mut g);
            }
            Ok(Loaded {
                stage: corpus.stage(gid)?,
                errors: g.documents.iter().map(|_| None).collect(),
                prepared: ckc_kernel::contract::ui_prepare(g),
            })
        };
        let sink = Sink {
            page: &|_, _| Ok(()),
            files: &|_| Ok(()),
        };
        site(&corpus.ids, 2, b"", &load, &sink)
    }

    #[test]
    fn a_second_round_that_differs_fails() {
        let differs = |rel: &str| Err(format!("ui: render not byte-stable: {rel}"));
        assert_eq!(
            rounds(|_| ()),
            Ok(vec![
                "ui: x docs=1 regions=1 pages=3".to_owned(),
                "ui: ok 1 guidelines 4 pages".to_owned()
            ])
        );
        assert_eq!(
            rounds(|g| g.documents[0].ace.push(b'y')),
            differs("g/x/doc/x.html")
        );
        assert_eq!(
            rounds(|g| g.coverage.rows[0].line = b"x\tsource/x.txt\tp1\tz\tace(x)\n".to_vec()),
            differs("g/x/doc/x.html")
        );
        assert_eq!(rounds(|g| drop(g.source_names.pop())), differs("tree"));
        assert_eq!(rounds(|g| drop(g.documents.pop())), differs("tree"));
        assert_eq!(rounds(|g| g.gid = b"y".to_vec()), differs("tree"));
    }

    // The lowest place answers, whatever comes first.
    #[test]
    fn faults_keep_the_order_of_a_whole_site() {
        let mut faults = Faults::default();
        for (phase, at, sub, path, text) in [
            (PAGE, 0, 0, "g/b/doc/x.html", "page b"),
            (PAGE, 0, 0, "g/a/index.html", "page a"),
            (LINK, 2, 0, "", "link b"),
            (LINK, 1, 7, "", "link a"),
            (LINK, 0, 0, "", "root link"),
            (DOCUMENT, 0, 3, "", "document"),
            (LOAD, 9, 0, "", "load"),
        ] {
            faults.note(phase, at, sub, path, text.to_owned());
            assert_eq!(faults.0.as_ref().map(|(_, t)| t.as_str()), Some(text));
        }
        faults.note(LOAD, 10, 0, "", "later".to_owned());
        assert_eq!(faults.0.map(|(_, t)| t).as_deref(), Some("load"));
    }
}
