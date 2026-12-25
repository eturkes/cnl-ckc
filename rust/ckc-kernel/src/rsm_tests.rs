// Contract rsm P9 + P5: prepared pages against ui.rs, index composition and
// time per doubling of the guideline + one document. No variables.
use crate::contract::{
    ui_guideline, ui_index_row, ui_prepare, ui_render_document, ui_render_guideline,
    ui_render_index, ui_render_records,
};
use crate::{
    EBundle, ECoverage, ECoverageRow, EDocument, EEvidence, EGuideline, ESrc, EStatus, Prepared,
};
use std::collections::BTreeSet;
use std::time::Duration;

fn s(bytes: &[u8]) -> &str {
    std::str::from_utf8(bytes).unwrap()
}
fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}
fn digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit())
}
fn trim(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c))
}
fn human_section(raw: &str) -> String {
    let mut parts = raw
        .split('>')
        .map(trim)
        .filter(|x| !x.is_empty())
        .map(str::to_owned)
        .collect::<Vec<_>>();
    if let Some((head, n)) = parts.first().and_then(|p| p.split_once(' '))
        && digits(n)
    {
        match head {
            "Rec" => parts[0] = format!("Recommendation {n}"),
            "BOX" if parts.len() > 1 => {
                parts.remove(0);
            }
            _ => (),
        }
    }
    parts.join(" > ")
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Reading {
    Spec,
    LastRow,
    PrintedSection,
    DropEarlier,
}

fn ace_row<'a>(g: &'a EGuideline, id: &[u8], reading: Reading) -> Option<&'a ECoverageRow> {
    let mut rows = g
        .coverage
        .rows
        .iter()
        .filter(|r| matches!(&r.status, EStatus::Ace(d) if d == id));
    if reading == Reading::LastRow {
        rows.next_back()
    } else {
        rows.next()
    }
}
fn field<'a>(g: &'a EGuideline, id: &[u8], n: usize, reading: Reading) -> &'a str {
    let Some(row) = ace_row(g, id, reading) else {
        return "";
    };
    let line = s(&row.line);
    line.strip_suffix('\n')
        .unwrap_or(line)
        .split('\t')
        .nth(n)
        .unwrap_or_default()
}
fn document_title(g: &EGuideline, id: &[u8], reading: Reading) -> String {
    let raw = field(g, id, 3, reading);
    let base = human_section(raw);
    if base.is_empty() {
        return s(id).into();
    }
    let count = g
        .documents
        .iter()
        .filter(|d| {
            let other = field(g, &d.bundle.docid, 3, reading);
            if reading == Reading::PrintedSection {
                human_section(other) == base
            } else {
                other == raw
            }
        })
        .count();
    if count < 2 {
        return base;
    }
    let region = field(g, id, 0, reading);
    let last = region.rsplit('-').next().unwrap();
    let p = trim(field(g, id, 2, reading));
    let page = p.strip_prefix('p').unwrap_or(p);
    if digits(page) && digits(last) {
        // dec_of is unbounded; preserve the page spelling, normalize only the passage.
        let suffix = last.trim_start_matches('0');
        let passage = if suffix.is_empty() { "0" } else { suffix };
        format!("{base}, page {page}, passage {passage}")
    } else {
        format!("{base} ({region})")
    }
}

// One evidence file. Alternate lookup by locator and by ordinal in the generator.
fn payload<'a>(g: &'a EGuideline, id: &[u8]) -> &'a str {
    let Some(row) = ace_row(g, id, Reading::Spec) else {
        return "";
    };
    let ev = &g.coverage.evidence[0];
    if ev.locators.is_empty() {
        let i = g.coverage.rows.iter().position(|r| r.id == row.id).unwrap();
        s(&ev.ordinal[i])
    } else {
        s(&ev
            .payloads
            .iter()
            .find(|(key, _)| *key == row.id)
            .unwrap()
            .1[0])
    }
}

const LABELS: [&str; 5] = [
    "Approved",
    "Rejected",
    "Contested",
    "Outdated",
    "Unreviewed",
];
const CLASSES: [&str; 5] = ["approved", "rejected", "contested", "stale", "unreviewed"];
struct Vote {
    id: String,
    digest: String,
    approved: bool,
    name: &'static str,
    date: String,
    comment: &'static str,
}
impl Vote {
    fn current(&self, g: &EGuideline) -> bool {
        g.documents.iter().any(|d| {
            d.bundle.docid == self.id.as_bytes() && d.bundle.review == self.digest.as_bytes()
        })
    }
    fn record(&self, g: &EGuideline) -> String {
        let verdict = LABELS[usize::from(!self.approved)];
        let name = esc(self.name);
        let date = self.date.replace('T', " ").replace('Z', " UTC");
        let version = if self.current(g) {
            "Current"
        } else {
            "Earlier"
        };
        let comment = if self.comment.is_empty() {
            "Not given".into()
        } else {
            esc(self.comment)
        };
        format!(
            "<tr><td>{verdict}</td><td>{name}</td><td>{date}</td><td>{version}</td><td>{comment}</td></tr>"
        )
    }
}

#[derive(Default)]
struct Tally {
    yes: usize,
    no: usize,
    old: usize,
}
impl Tally {
    fn state(&self) -> usize {
        match (self.yes > 0, self.no > 0, self.old > 0) {
            (true, false, _) => 0,
            (false, true, _) => 1,
            (true, true, _) => 2,
            (_, _, true) => 3,
            _ => 4,
        }
    }
    fn chip(&self) -> String {
        let i = self.state();
        format!(
            r#"<span class="chip chip-{}">{}</span>"#,
            CLASSES[i], LABELS[i]
        )
    }
    fn parts(&self) -> Vec<String> {
        [(self.yes, "approved"), (self.no, "rejected")]
            .into_iter()
            .filter(|(n, _)| *n > 0)
            .map(|(n, label)| format!("{n} {label}"))
            .collect()
    }
    fn cell(&self, reading: Reading) -> String {
        let mut parts = self.parts();
        if self.old > 0 && reading != Reading::DropEarlier {
            parts.push(format!("{} earlier", self.old));
        }
        if parts.is_empty() {
            "None".into()
        } else {
            parts.join(", ")
        }
    }
    fn text(&self) -> String {
        let parts = self.parts();
        let mut out = if !parts.is_empty() {
            format!("Decisions on this version: {}.", parts.join(" and "))
        } else if self.old > 0 {
            "No decision is recorded on this version.".into()
        } else {
            "No decision is recorded.".into()
        };
        if self.old > 0 {
            out.push_str(&format!(" Decisions on earlier versions: {}.", self.old));
        }
        out
    }
}

struct Case {
    g: EGuideline,
    votes: Vec<Vote>,
}
impl Case {
    fn history<'a>(&'a self, id: &'a [u8]) -> impl DoubleEndedIterator<Item = &'a Vote> {
        self.votes.iter().filter(move |v| v.id.as_bytes() == id)
    }
    fn tally(&self, id: &[u8]) -> Tally {
        let mut t = Tally::default();
        for v in self.history(id) {
            if !v.current(&self.g) {
                t.old += 1;
            } else if v.approved {
                t.yes += 1;
            } else {
                t.no += 1;
            }
        }
        t
    }
    fn reviewed(&self) -> BTreeSet<&[u8]> {
        self.votes.iter().map(|v| v.id.as_bytes()).collect()
    }
    fn counts(&self) -> [usize; 5] {
        // class_count counts distinct reviewed ids; unreviewed subtracts them
        // from the number of bundles, including when two bundles have one id.
        let ids = self.reviewed();
        let mut counts = [0; 5];
        counts[4] = self.g.documents.len() - ids.len();
        for id in ids {
            counts[self.tally(id).state()] += 1;
        }
        counts
    }
    fn summary(&self) -> String {
        let n = self.votes.len();
        let k = self.g.documents.len();
        let plural = |x| if x == 1 { "" } else { "s" };
        if n == 0 {
            format!(
                "No decisions are recorded for the {k} document{} in this guideline.",
                plural(k)
            )
        } else {
            format!(
                "Reviewers recorded {n} decision{} on {} of {k} document{}.",
                plural(n),
                self.reviewed().len(),
                plural(k)
            )
        }
    }
    fn title(&self) -> String {
        let readme = self.g.readme.as_deref().unwrap_or_default();
        esc(s(readme)
            .lines()
            .filter_map(|l| l.strip_prefix("# "))
            .map(trim)
            .find(|l| !l.is_empty())
            .unwrap_or(s(&self.g.gid)))
    }
    fn index_row(&self) -> String {
        let counts = self.counts().map(|n| format!("<td>{n}</td>")).concat();
        format!(
            r#"<tr><td><a href="g/{}/index.html">{}</a></td><td>{}</td><td>{}</td>{counts}</tr>"#,
            s(&self.g.gid),
            self.title(),
            self.g.documents.len(),
            self.g.coverage.rows.len()
        )
    }
    fn status_rows(&self) -> String {
        let rows = &self.g.coverage.rows;
        let coverage = [
            rows.len(),
            rows.iter()
                .filter(|r| matches!(r.status, EStatus::Ace(_)))
                .count(),
            rows.iter()
                .filter(|r| matches!(r.status, EStatus::Pending))
                .count(),
        ];
        ["Passages", "With ACE", "Pending"]
            .into_iter()
            .chain(LABELS)
            .zip(coverage.into_iter().chain(self.counts()))
            .map(|(label, n)| format!("<tr><td>{label}</td><td>{n}</td></tr>"))
            .collect::<Vec<_>>()
            .join("\n")
    }
    fn doc_rows(&self, reading: Reading) -> String {
        self.g
            .documents
            .iter()
            .map(|d| {
                let id = &d.bundle.docid;
                let title = esc(&document_title(&self.g, id, reading));
                let region = esc(field(&self.g, id, 0, reading));
                let link = format!(r#"<a href="doc/{}.html">{title}</a>"#, s(id));
                let t = self.tally(id);
                let chip = t.chip();
                let votes = t.cell(reading);
                format!("<tr><td>{link}</td><td>{chip}</td><td>{votes}</td><td>{region}</td></tr>")
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
    fn check_guideline(&self, p: &Prepared) {
        let bytes = ui_render_guideline(p);
        let html = s(&bytes);
        assert!(html.contains(&format!(
            "<h1>{}</h1>\n<p>{} <a href=\"records.html\">All decision records</a></p>",
            self.title(),
            self.summary()
        )));
        let bodies = tables(html);
        assert_eq!(bodies.len(), 3);
        assert_eq!(bodies[0], self.status_rows());
        assert_eq!(bodies[1], self.doc_rows(Reading::Spec));
    }
    fn check_records(&self, p: &Prepared) {
        let bytes = ui_render_records(p);
        let html = s(&bytes);
        let suffix = if self.votes.is_empty() {
            ""
        } else {
            " The newest decision for each document is first."
        };
        assert!(html.contains(&format!("<p>{}{suffix}</p>", self.summary())));
        let sections: Vec<_> = html
            .split("<section id=\"")
            .skip(1)
            .map(|x| x.split_once("</section>").unwrap().0)
            .collect();
        let ids: Vec<_> = self
            .g
            .documents
            .iter()
            .map(|d| &d.bundle.docid)
            .filter(|id| self.history(id).next().is_some())
            .collect();
        assert_eq!(sections.len(), ids.len());
        for (section, id) in sections.into_iter().zip(ids) {
            let title = esc(&document_title(&self.g, id, Reading::Spec));
            let name = s(id);
            assert!(section.starts_with(&format!(
                "record-{name}\">\n<h2><a href=\"doc/{name}.html\">{title}</a></h2>\n"
            )));
            let rows = self
                .history(id)
                .rev()
                .map(|v| v.record(&self.g))
                .collect::<Vec<_>>()
                .join("\n");
            assert_eq!(tables(section), [rows]);
        }
    }
    fn check_document(&self, p: &Prepared, d: &EDocument, expected: &EDocument) {
        let bytes = ui_render_document(p, d, b"before", b"after", b"token", b"commit");
        let html = s(&bytes);
        let id = &expected.bundle.docid;
        let name = s(id);
        let title = esc(&document_title(&self.g, id, Reading::Spec));
        let t = self.tally(id);
        let region = esc(field(&self.g, id, 0, Reading::Spec));
        let fragment = if t.state() == 4 {
            String::new()
        } else {
            format!("#record-{name}")
        };
        let mut header = format!("<h2>{title} {}</h2>\n", t.chip());
        if !region.is_empty() {
            header.push_str(&format!("<p class=\"provenance\"><span>Passage {region}</span> <a href=\"../source/x.txt\">Source text</a></p>\n"));
        }
        header.push_str(&format!(
            r#"<p>{} <a href="../records.html{fragment}">All decision records</a></p>"#,
            t.text()
        ));
        assert!(html.contains(&header), "{name}: {header}");
        assert!(html.contains(&format!("<title>{title}</title>")));
        assert_eq!(html.contains(r#"<section class="stale">"#), t.state() == 3);
        let mut src = esc(payload(&self.g, id));
        let mut ace = esc(s(&expected.ace));
        if expected.alignment.is_some() {
            let mark = r#"<mark class="t0">Word</mark>"#;
            src = src.replacen("Word", mark, 1);
            ace = ace.replacen("Word", mark, 1);
        }
        let prose = html
            .split(r#"<pre class="prose">"#)
            .skip(1)
            .map(|part| part.split_once("</pre>").unwrap().0)
            .collect::<Vec<_>>();
        assert_eq!(prose, [src, ace], "{name}");
        assert!(html.contains(&format!("<pre>{}</pre>", esc(s(&expected.pl)))));
        for (key, value) in [
            ("review_sha256", s(&expected.bundle.review)),
            ("ledger_sha256", s(&expected.decided)),
            ("csrf", "token"),
            ("commit", "commit"),
        ] {
            assert_eq!(
                html.matches(&format!(
                    r#"<input type="hidden" name="{key}" value="{value}">"#
                ))
                .count(),
                1,
                "{name}: {key}"
            );
        }
        assert!(html.contains(r#"<a href="before.html">Previous document</a> <a href="../index.html">Guideline index</a> <a href="after.html">Next document</a>"#));
    }
}
fn tables(page: &str) -> Vec<&str> {
    page.split("<tbody>")
        .skip(1)
        .map(|b| b.split_once("</tbody>").unwrap().0)
        .collect()
}

fn document(id: &str, serial: usize) -> EDocument {
    let digest = |offset| format!("{:064x}", serial * 10 + offset).into_bytes();
    EDocument {
        bundle: EBundle {
            docid: id.as_bytes().to_vec(),
            ace: digest(1),
            cov: digest(2),
            pay: digest(3),
            voc: digest(4),
            review: digest(5),
        },
        ace: format!("Word{serial} <extra> & detail.").into_bytes(),
        pl: format!("clause({serial}, '<&>').\n").into_bytes(),
        alignment: None,
        decided: digest(6),
    }
}

fn row(doc: &str, region: &str, page: &str, section: &str) -> ECoverageRow {
    ECoverageRow {
        id: region.as_bytes().to_vec(),
        file: b"source/x.txt".to_vec(),
        line: format!("{region}\tsource/x.txt\t{page}\t{section}\tace({doc})\n").into_bytes(),
        status: EStatus::Ace(doc.as_bytes().to_vec()),
    }
}

fn empty(gid: &str) -> EGuideline {
    EGuideline {
        gid: gid.as_bytes().to_vec(),
        readme: None,
        documents: vec![],
        ledger: ESrc::Missing,
        source_names: vec![b"x.txt".to_vec()],
        vocabulary: None,
        coverage: ECoverage {
            rows: vec![],
            files: vec![],
            evidence: vec![],
        },
    }
}

fn shuffle<T>(v: &mut [T], state: &mut u32) {
    for i in (1..v.len()).rev() {
        *state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        v.swap(i, (*state >> 8) as usize % (i + 1));
    }
}

// The ledger is emitted from the oracle records, never parsed back from a page.
fn ledger(votes: &[Vote]) -> ESrc {
    let mut body = String::from(
        "# format: docid<TAB>review_sha256<TAB>ace_commit<TAB>verdict<TAB>reviewer<TAB>date<TAB>comment\n",
    );
    for v in votes {
        let verdict = if v.approved { "approved" } else { "rejected" };
        body.push_str(&format!(
            "{}\t{}\t\t{verdict}\t{}\t{}\t{}\n",
            v.id, v.digest, v.name, v.date, v.comment
        ));
    }
    ESrc::Bytes(body.into_bytes())
}

fn sample(seed: usize) -> Case {
    let mut g = empty(["g", "g-2", "g-10", "h"][seed % 4]);
    if !seed.is_multiple_of(3) {
        g.readme =
            Some(format!("## Ignore\n#   \n#  Sample & <{seed}>   \n# Later\n").into_bytes());
    }
    let mut state = 0x5253_4d09 ^ (seed as u32).wrapping_mul(0x9e37_79b9);
    let n = match seed {
        0 => 0,
        1..=3 => 1,
        _ => 13 + seed % 9,
    };
    let sections = [
        "Rec 007 > Scope & detail",
        "BOX 2 > Topic",
        "BOX 2",
        " Rec  2 > Intro ",
        "Rec 3x",
        "BOX 7 > > Topic > tail",
        " > ",
        "Rec 8",
        "BOX Ⅵ > Advice",
        "A > BOX 2",
        "Rec 42 > <Test> ",
    ];
    let pages = [
        " p009 ",
        "7",
        "p",
        "pp2",
        "P3",
        "p0",
        "\u{2002}p7 ",
        "",
        "p１２",
    ];
    let endings = [
        "0000",
        "008",
        "x4",
        "",
        "1-02",
        "٢",
        "0001234567890123456789012345678901234567890",
    ];
    for i in 0..n {
        let name = format!("d{i}");
        g.documents.push(document(&name, i));
        // Docid without an ACE row.
        if i == 6 {
            continue;
        }
        let section = match i {
            0 | 1 => sections[seed % sections.len()],
            2 => "Rec 17 > Match",
            3 => "Recommendation 17>Match",
            4 => "",
            5 => "Duplicate docid",
            7 => " >> ",
            8 => "BOX 1 > Unique",
            9 => "BOX 09",
            10 => "Rec 12",
            11 => "Rec 1 > A & B",
            12 => "X",
            _ => sections[(seed + i) % sections.len()],
        };
        let region = format!("r{i}-{}", endings[(seed + i) % endings.len()]);
        g.coverage.rows.push(row(
            &name,
            &region,
            pages[(seed + i) % pages.len()],
            section,
        ));
    }
    if n > 1 {
        g.documents.push(document("d5", 105));
        g.coverage
            .rows
            .push(row("d8", "later-03", "11", "Other title"));
        g.coverage.rows.push(row(
            "foreign",
            "only-03",
            "p9",
            if seed.is_multiple_of(3) {
                "Rec 12"
            } else {
                sections[seed % sections.len()]
            },
        ));
        // Field 0 is page copy. The evidence key is the row's typed id.
        let x = g
            .coverage
            .rows
            .iter_mut()
            .find(|r| matches!(&r.status,EStatus::Ace(id) if id == b"d12"))
            .unwrap();
        x.id = b"lookup-key".to_vec();
        x.line = b"display\tsource/x.txt\tp2\n".to_vec();
        let mut pending = row("d6", "pending", "1", "Not a document");
        pending.status = EStatus::Pending;
        g.coverage.rows.push(pending);
        shuffle(&mut g.coverage.rows, &mut state);
        shuffle(&mut g.documents, &mut state);
    }
    let rows = &g.coverage.rows;
    let mut ev = EEvidence {
        census: rows.len().to_string().into_bytes(),
        locators: vec![],
        ordinal: vec![],
        payloads: vec![],
    };
    for (i, r) in rows.iter().enumerate() {
        let payload = format!("Word | {i}: {} <&>", s(&r.id)).into_bytes();
        if seed.is_multiple_of(2) {
            ev.ordinal.push(payload);
        } else {
            ev.locators.push(r.id.clone());
            ev.payloads.push((r.id.clone(), vec![payload]));
        }
    }
    ev.payloads.reverse();
    g.coverage.files.push(b"source/x.txt".to_vec());
    g.coverage.evidence.push(ev);
    let mut votes = vec![];
    for i in 0..n {
        let id = format!("d{i}");
        let ratings: &[(usize, bool)] = if seed == 1 || seed.is_multiple_of(11) {
            &[]
        } else if seed == 2 {
            &[(i, true)]
        } else if seed == 3 {
            &[(900, false)]
        } else if i == 5 {
            &[(105, true), (i, false), (905, true)]
        } else {
            match (i + seed) % 6 {
                0 => &[],
                1 => &[(i, true)],
                2 => &[(i, false), (i, false)],
                3 => &[(900, true), (901, false)],
                4 => &[(i, true), (i, false)],
                _ => &[(900, true), (i, false), (901, false), (i, false), (i, true)],
            }
        };
        for (j, &(serial, approved)) in ratings.iter().enumerate() {
            votes.push(Vote {
                id: id.clone(),
                digest: format!("{:064x}", 10 * serial + 5),
                approved,
                name: ["A & B", "Zed", "Éva"][j % 3],
                date: format!("2026-01-02T03:04:{:02}Z", j / 2),
                comment: if j % 2 == 0 { "" } else { "Check <later>" },
            });
        }
    }
    votes.sort_by(|a, b| a.id.cmp(&b.id));
    if seed > 1 {
        g.ledger = ledger(&votes);
        if seed.is_multiple_of(13) {
            // ledger yields the valid prefix only; a later valid row stays out.
            let ESrc::Bytes(bytes) = &mut g.ledger else {
                unreachable!()
            };
            let last = bytes
                .strip_suffix(b"\n")
                .unwrap()
                .iter()
                .rposition(|&b| b == b'\n')
                .unwrap();
            bytes.splice(last + 1..last + 1, b"malformed\n".iter().copied());
            votes.pop().unwrap();
        } else if seed.is_multiple_of(17) {
            g.ledger = ESrc::Bad(0);
            votes.clear();
        }
    }
    Case { g, votes }
}

#[test]
fn generated_titles_rows_and_records() {
    for seed in 0..96 {
        let c = sample(seed);
        let p = ui_prepare(sample(seed).g);
        let saved = ui_guideline(&p);
        assert_eq!(saved.gid, c.g.gid);
        assert_eq!(saved.documents.len(), c.g.documents.len());
        assert_eq!(saved.coverage.rows.len(), c.g.coverage.rows.len());
        c.check_guideline(&p);
        c.check_records(&p);
        let index = ui_render_index(&vec![&ui_index_row(&p)]);
        assert_eq!(tables(s(&index)), [c.index_row()], "sample {seed}");
        for (actual, expected) in saved.documents.iter().zip(&c.g.documents) {
            assert_eq!(actual.bundle.docid, expected.bundle.docid);
            c.check_document(&p, actual, expected);
        }
    }
}

#[test]
fn foreign_body_and_guideline_passage() {
    for seed in 4..36 {
        let c = sample(seed);
        let p = ui_prepare(sample(seed).g);
        // d5 has two resident bodies (both current by id + digest), d8 two
        // coverage rows; foreign has only a row, missing has neither.
        for id in ["missing", "foreign", "d5", "d6", "d8"] {
            let mut d = document(id, 1000 + seed);
            if ace_row(&c.g, id.as_bytes(), Reading::Spec).is_some() {
                d.alignment = Some(b"7\tsrc\t0\tWord\n7\tace\t0\tWord\n".to_vec());
            }
            c.check_document(&p, &d, &d);
        }
    }
}

#[test]
fn self_plants_disagree() {
    let c = sample(5);
    let p = ui_prepare(sample(5).g);
    let html = ui_render_guideline(&p);
    let rows = tables(s(&html))[1];
    assert_eq!(rows, c.doc_rows(Reading::Spec));
    for plant in [
        Reading::LastRow,
        Reading::PrintedSection,
        Reading::DropEarlier,
    ] {
        assert!(rows != c.doc_rows(plant), "survived plant {plant:?}");
    }
}

#[test]
fn arbitrary_index_sequences() {
    // Freeze the frame outside the one tbody independently of ui_render_index.
    let golden = "../../tests/ui/green/multi-guideline-order/golden/index.html";
    let golden = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(golden);
    let frame = std::fs::read_to_string(golden).unwrap();
    let (prefix, rest) = frame.split_once("<tbody>").unwrap();
    let (_, suffix) = rest.split_once("</tbody>").unwrap();
    let samples = [0, 1, 2, 3, 4, 5, 9, 12, 18, 21];
    let rows = samples.map(|seed| ui_index_row(&ui_prepare(sample(seed).g)));
    let expected = samples.map(|seed| sample(seed).index_row());
    let mut state = 0x5253_4d02;
    for n in (0..=24).chain([31, 32, 33, 63, 64, 65]) {
        let mut order: Vec<_> = (0..n).map(|i| i % rows.len()).collect();
        for _ in 0..4 {
            let refs = order.iter().map(|&i| &rows[i]).collect();
            let actual = ui_render_index(&refs);
            let body = order
                .iter()
                .map(|&i| expected[i].as_str())
                .collect::<Vec<_>>()
                .join("\n");
            assert!(
                s(&actual) == format!("{prefix}<tbody>{body}</tbody>{suffix}"),
                "index {order:?}"
            );
            shuffle(&mut order, &mut state);
        }
    }
}

// This thread's time on a CPU, so the wait for one on a loaded host counts nowhere.
fn on_cpu() -> Duration {
    let stat = std::fs::read_to_string("/proc/thread-self/schedstat").unwrap();
    Duration::from_nanos(stat.split(' ').next().unwrap().parse().unwrap())
}
fn timed(n: usize, shared: bool) -> Duration {
    let mut g = empty("measure");
    for i in 0..n {
        let id = format!("d{i:05}");
        let region = format!("r-{i:05}");
        let section = format!("Section {:05}", if shared { 0 } else { i });
        g.documents.push(document(&id, i));
        g.coverage.rows.push(row(&id, &region, "p10", &section));
    }
    let start = on_cpu();
    let p = ui_prepare(g);
    let page = ui_render_guideline(&p);
    let d = &ui_guideline(&p).documents[n - 1];
    let detail = ui_render_document(&p, d, b"", b"", b"", b"");
    let elapsed = on_cpu() - start;
    assert_eq!(s(&page).matches(r#"<a href="doc/"#).count(), n);
    let last = if shared {
        format!("Section 00000, page 10, passage {}", n - 1)
    } else {
        format!("Section {:05}", n - 1)
    };
    assert!(s(&detail).contains(&format!("<title>{last}</title>")));
    elapsed
}

#[test]
fn guideline_and_document_time() {
    for shared in [true, false] {
        timed(1000, shared);
        // The best of each size: another load on the host's memory only adds time, so more rounds
        // bring linear work to its ratio of 2 + leave quadratic work at 4.
        let mut best = [Duration::MAX; 3];
        for round in 1..=10 {
            for (best, n) in best.iter_mut().zip([4000, 8000, 16000]) {
                *best = timed(n, shared).min(*best);
            }
            eprintln!("rsm shared={shared} round={round} n=4000/8000/16000 {best:?}");
            if round >= 3 && best.windows(2).all(|w| w[1] <= w[0].mul_f64(2.8)) {
                break;
            }
            assert!(round < 10, "rsm shared={shared} exceeded 2.8x: {best:?}");
        }
    }
}
