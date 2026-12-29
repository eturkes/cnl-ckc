// `ckc compendium merge|probe|apply` (contract cmp): the only writers of the compendium's tables. A report
// = one harvest of organizations' own indexes; what a merge refuses, it prints whole, + writes nothing.
use super::super::text::{fold, strip};
use super::*;
use std::collections::{BTreeMap, BTreeSet};
use std::process::ExitCode;

const USAGE: &str = "usage: ckc compendium merge <report>… | ckc compendium probe <evidence.tsv> [<report> | <organization>…] | ckc compendium apply <evidence.tsv> [<report>]";

// A report: one record a line, cells joined by tabs.
#[derive(Default)]
pub(super) struct Report {
    name: String,
    orgs: Vec<Org>,
    new: Vec<Org>,
    pub(super) rows: Vec<Row>,
}
impl Report {
    pub(super) fn read(path: &str) -> Result<Self> {
        Self::parse(path, &text(Path::new(path), "compendium")?)
    }
    pub(super) fn parse(path: &str, text: &str) -> Result<Self> {
        let mut report = Self {
            name: path.to_owned(),
            ..Self::default()
        };
        for (i, line) in text.lines().enumerate() {
            if strip(line).is_empty() || line.starts_with('#') {
                continue;
            }
            let bad = || violation("compendium", format!("{path}:{}: not a record", i + 1));
            // A refusal prints a record's cells: like the tables, they hold no control character.
            if line.chars().any(|c| c != '\t' && c.is_control()) {
                return Err(bad());
            }
            let mut cells = line.split('\t').map(|c| strip(c).to_owned());
            let kind = cells.next().unwrap_or_default();
            let cells: Vec<String> = cells.collect();
            if cells.iter().any(String::is_empty) {
                return Err(bad());
            }
            // The organization table is Markdown: a cell cannot hold its mark.
            let org = || {
                <Org>::try_from(cells.clone())
                    .ok()
                    .filter(|o| !o.concat().contains('|'))
                    .ok_or_else(bad)
            };
            match kind.as_str() {
                "org" => report.orgs.push(org()?),
                "new-org" => report.new.push(org()?),
                "row" => report
                    .rows
                    .push(cells.clone().try_into().map_err(|_| bad())?),
                _ => return Err(bad()),
            }
        }
        Ok(report)
    }
}

fn dated(sweep: &str) -> bool {
    sweep.starts_with(|c: char| c.is_ascii_digit())
}
fn off_index(r: &Row) -> bool {
    r[5].contains("off-index(")
}
fn issuers(r: &Row) -> BTreeSet<&str> {
    names(&r[0]).collect()
}
// The indexes that carried the row: the marker's, else its issuers' own.
fn indexes(r: &Row) -> BTreeSet<&str> {
    match r[5].split_once("indexed-by=") {
        _ if off_index(r) => BTreeSet::new(),
        Some((_, marked)) => names(marked.split(';').next().unwrap_or("")).collect(),
        None => issuers(r),
    }
}
// One artifact: the same URL, or the same issuers + title.
fn artifact(r: &Row) -> [String; 2] {
    let by: Vec<_> = issuers(r).into_iter().collect();
    [r[2].clone(), format!("{}\t{}", by.join(" + "), fold(&r[1]))]
}
fn in_queue(r: &Row) -> bool {
    ["queued", "in-progress", "done"].contains(&r[4].as_str())
}
fn difference(was: &Row, now: &Row) -> String {
    let cells = ROW_HEADER.iter().zip(was.iter().zip(now));
    cells
        .filter(|(_, (a, b))| a != b)
        .map(|(name, (a, b))| format!("\n  {name}: {a} -> {b}"))
        .collect()
}

#[derive(Default)]
pub(super) struct Merge {
    notes: Vec<String>,
    pub(super) problems: Vec<String>,
}
impl Merge {
    pub(super) fn of(t: &mut Tables, reports: &[Report]) -> Self {
        let mut merge = Self::default();
        let swept = merge.orgs(t, reports);
        merge.rows(t, reports, &swept);
        merge
    }
    // The organizations first, because a row's place + standing follow from the sweeps.
    fn orgs(&mut self, t: &mut Tables, reports: &[Report]) -> BTreeSet<String> {
        let mut place: BTreeMap<String, usize> = BTreeMap::new();
        for (i, o) in t.orgs.iter().enumerate() {
            place.insert(o[0].clone(), i);
        }
        let (mut swept, mut owner) = (BTreeSet::new(), BTreeMap::new());
        for report in reports {
            let records = report.new.iter().map(|o| (o, true));
            for (o, new) in records.chain(report.orgs.iter().map(|o| (o, false))) {
                let [org, .., sweep] = o;
                let mut refuse = |why: &str| {
                    self.problems.push(format!("{}: {why}: {org}", report.name));
                };
                if let Some(other) = owner.insert(org.clone(), &report.name) {
                    refuse(&format!("the organization has a record in {other} too"));
                } else if dated(sweep) && after_entries(sweep).is_none() {
                    refuse("a dated sweep without `; <n> index entries`");
                } else {
                    match (place.get(org), new) {
                        (None, false) => refuse("no such organization"),
                        (None, true) => {
                            place.insert(org.clone(), t.orgs.len());
                            t.orgs.push(o.clone());
                        }
                        (Some(&i), true) if same(&t.orgs[i], o) => (),
                        (Some(_), true) => refuse("the organization has another row already"),
                        (Some(&i), false) => t.orgs[i] = o.clone(),
                    }
                }
                if dated(sweep) {
                    swept.insert(org.clone());
                }
            }
        }
        swept
    }
    fn rows(&mut self, t: &mut Tables, reports: &[Report], swept: &BTreeSet<String>) {
        let is_swept = |org: &&str| swept.contains(*org);
        // Two reports that carry one artifact give one row, so they must agree.
        let mut incoming: Vec<(&str, &Row)> = vec![];
        let mut carried: BTreeMap<String, usize> = BTreeMap::new();
        for report in reports {
            for r in &report.rows {
                let from = if off_index(r) { issuers(r) } else { indexes(r) };
                if !from.iter().any(is_swept) {
                    let why = "no sweep of this merge carries the row";
                    self.problems
                        .push(format!("{}: {why}: {} ({})", report.name, r[1], r[0]));
                    continue;
                }
                let keys = artifact(r);
                match keys.iter().find_map(|k| carried.get(k)) {
                    Some(&i) if incoming[i].1 == r => (),
                    Some(&i) => {
                        let (name, other) = incoming[i];
                        let detail = difference(other, r);
                        self.problems.push(format!(
                            "{name} + {}: two rows for one artifact: {}{detail}",
                            report.name, r[1]
                        ));
                    }
                    None => {
                        carried.extend(keys.map(|k| (k, incoming.len())));
                        incoming.push((&report.name, r));
                    }
                }
            }
        }
        // A sweep is total for its index: the rows it no longer carries go.
        let before = t.rows.len();
        t.rows.retain(|r| {
            let from = indexes(r);
            in_queue(r) || from.is_empty() || !from.iter().all(is_swept)
        });
        let gone = before - t.rows.len();
        let mut kept: BTreeMap<String, BTreeSet<usize>> = BTreeMap::new();
        for (i, r) in t.rows.iter().enumerate() {
            for key in artifact(r) {
                kept.entry(key).or_default().insert(i);
            }
        }
        let (mut added, mut taken) = (0, BTreeSet::new());
        for (name, r) in incoming {
            let keys = artifact(r);
            let met: BTreeSet<usize> = keys
                .iter()
                .filter_map(|k| kept.get(k))
                .flatten()
                .copied()
                .collect();
            let exact = met.iter().find(|i| t.rows[**i] == *r);
            let Some(&i) = exact.or(met.first()) else {
                t.rows.push(r.clone());
                added += 1;
                continue;
            };
            // Its URL can be one row's + its title another's: replacing either leaves the other to
            // meet the same report again.
            if exact.is_none() && met.len() > 1 {
                let rows = met
                    .iter()
                    .map(|i| format!("\n  {}", t.rows[*i][..3].join(" | ")));
                self.problems.push(format!(
                    "{name}: one row for several kept rows: {} ({}){}",
                    r[1],
                    r[2],
                    rows.collect::<String>()
                ));
                continue;
            }
            let old = &t.rows[i];
            let detail = difference(old, r);
            if !taken.insert(i) {
                self.problems.push(format!(
                    "{name}: a second row for the artifact: {}{detail}",
                    old[1]
                ));
                continue;
            }
            if old == r {
                continue;
            }
            if in_queue(old) {
                self.notes.push(format!(
                    "kept the row of the queue, {name} differs: {}{detail}",
                    old[1]
                ));
                continue;
            }
            let from = if off_index(r) { issuers(r) } else { indexes(r) };
            let (held, by) = (indexes(old), issuers(old));
            let standing = from
                .iter()
                .any(|o| is_swept(o) && (held.contains(o) || by.contains(o)));
            if standing || by.is_subset(&issuers(r)) {
                self.notes
                    .push(format!("replaced by {name}: {}{detail}", old[1]));
                t.rows[i] = r.clone();
            } else {
                self.problems.push(format!(
                    "{name}: another organization's row stands for the artifact: {}{detail}",
                    old[1]
                ));
            }
        }
        self.notes.push(format!(
            "{} organizations swept, {gone} rows out, {added} rows in",
            swept.len()
        ));
    }
}
// The merge writes a manifest's counts itself, so a replayed record differs from its row in them alone.
fn same(a: &Org, b: &Org) -> bool {
    let sweep = |o: &Org| {
        o[6].split_once(ENTRIES)
            .map_or(o[6].clone(), |(s, _)| s.into())
    };
    a[..6] == b[..6] && sweep(a) == sweep(b)
}

fn merge(paths: &[String]) -> Result {
    let mut t = Tables::load()?;
    t.validate()?;
    let reports = paths
        .iter()
        .map(|p| Report::read(p))
        .collect::<Result<Vec<_>>>()?;
    let merge = Merge::of(&mut t, &reports);
    finish(t, merge.notes, merge.problems)
}
pub(super) fn finish(t: Tables, notes: Vec<String>, problems: Vec<String>) -> Result {
    for note in notes {
        println!("ckc: compendium: {note}");
    }
    if !problems.is_empty() {
        for problem in &problems {
            println!("ckc: compendium: refused: {problem}");
        }
        let detail = format!("{} refusals, nothing written", problems.len());
        return Err(violation("compendium", detail));
    }
    println!("ckc: {}", t.store()?);
    Ok(())
}

pub(crate) fn run(args: &[String]) -> ExitCode {
    emit(match args {
        [verb, paths @ ..] if verb == "merge" && !paths.is_empty() => merge(paths),
        [verb, evidence, rest @ ..] if verb == "probe" => probe::probe(evidence, rest),
        [verb, evidence] if verb == "apply" => probe::apply(evidence, None),
        [verb, evidence, report] if verb == "apply" => probe::apply(evidence, Some(report)),
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    })
}
