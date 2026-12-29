// The harvest-report reader's entry of `crate::fuzz` (contract fz) + the small tables it merges into.
use super::merge::{Merge, Report};
use super::*;

pub(super) const ORGS: &str =
    "A-one|a|federal|yes|-|GIN; Medscape|2026-08-07 a; 2 index entries -> 2 eligible + 1 excluded
B two|b|federal|unverified|-|-|pending
C three|c|society|unverified|-|-|pending
D four|d|other|no|-|excluded: none|-";
pub(super) const ROWS: &str = "A-one|Alpha (2021)|https://a.example/1|open|queued|-
A-one|Beta (2020)|https://a.example/2|open|unqueued|-
C three|Gamma (2020)|https://c.example/1|open|provisional(year)|-
A-one|Old (2001)|https://a.example/3|unverified|excluded(retired)|-";

pub(super) fn tables(orgs: &str, rows: &str) -> Result<Tables> {
    let line = |cells: &str| format!("|{cells}|\n");
    let table: String = orgs.lines().map(line).collect();
    let head = line(&ORG_HEADER.join("|")) + &line("---|---|---|---|---|---|---");
    let md = format!("# t\n\n## Organizations\n\n{head}{table}\n## Guidelines\n");
    let rows = rows.replace('|', "\t");
    Tables::parse(&md, &format!("{}\n{rows}\n", ROW_HEADER.join("\t")))
}
// A merge that refuses nothing + whose tables the gate accepts writes the same bytes when the same
// report comes again (contract cmp D2).
pub(crate) fn report(b: &[u8]) -> bool {
    let name = "report";
    let Ok(report) = utf8(b.to_vec(), Path::new(name), name).and_then(|t| Report::parse(name, &t))
    else {
        return false;
    };
    let reports = [report];
    let merged = |mut t: Tables| {
        let merge = Merge::of(&mut t, &reports);
        merge.problems.is_empty().then(|| t.texts().ok()).flatten()
    };
    let Some((_, texts)) = tables(ORGS, ROWS).ok().and_then(merged) else {
        return false;
    };
    let again = Tables::parse(&texts[0], &texts[1]).ok().and_then(merged);
    assert!(
        again.is_some_and(|(_, again)| again == texts),
        "merged again"
    );
    true
}
