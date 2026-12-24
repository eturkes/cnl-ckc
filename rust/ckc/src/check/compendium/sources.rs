// Identity + independence of organizations (compendium.md § Protocol 1): who owns each enumeration
// source, which names are one body. Data first, the rules below.
use super::super::common::*;
use super::super::text::{fold, strip};
use std::collections::{BTreeMap, BTreeSet};

// A source label's first words → the owner of its dataset; every NLM property = one owner.
const OWNERS: [(&str, &str); 23] = [
    ("PubMed", "NLM"),
    ("PMC", "NLM"),
    ("NCBI Bookshelf", "NLM"),
    ("Crossref", "Crossref"),
    ("DOI", "Crossref"),
    ("GovInfo", "GPO"),
    ("AMA HOD", "AMA"),
    ("AMA SSS", "AMA"),
    ("CMSS", "CMSS"),
    ("AOA", "AOA"),
    ("NCRDSCB", "ADA"),
    ("ANA", "ANA"),
    ("JCPP", "JCPP"),
    ("APTA", "APTA"),
    ("ABMS", "ABMS"),
    ("GC-publishers", "Guideline Central"),
    ("AAFP-PG", "AAFP"),
    ("ChoosingWisely", "Choosing Wisely"),
    ("National Academies/NCBI", "NASEM"),
    ("JAMA", "JAMA"),
    ("Immunize.org", "Immunize.org"),
    ("GIN", "GIN"),
    ("Medscape", "Medscape"),
];
// Labels that the issuer controls or that name no directory: they never count.
const NEVER: [&str; 4] = [
    "official index",
    "major-issuer supplement",
    "WPSI-program",
    "HIV.gov treatment-guideline updates",
];
// A listing proves nothing about the organization that keeps it, nor about a unit of that organization;
// a member of a third party's roster stays independent of it.
const KEEPERS: [(&str, &str); 7] = [
    ("AMA HOD roster", "American Medical Association"),
    ("AMA SSS roster", "American Medical Association"),
    (
        "AOA specialty-college directory",
        "American Osteopathic Association",
    ),
    (
        "NCRDSCB recognized specialties",
        "American Dental Association",
    ),
    (
        "ANA organizational affiliates",
        "American Nurses Association",
    ),
    (
        "APTA sections/academies",
        "American Physical Therapy Association",
    ),
    ("AAFP-PG", "American Academy of Family Physicians"),
];
// Two bodies whose names read as one: each pair = a ruling, with its reason.
const DISTINCT: [(&str, &str); 1] = [(
    // Separately incorporated; the Foundation develops + publishes the guidelines.
    "American Academy of Otolaryngology\u{2013}Head and Neck Surgery",
    "American Academy of Otolaryngology\u{2013}Head and Neck Surgery Foundation",
)];

fn keeps(keeper: &str, org: &str) -> bool {
    keeper == org || keeper == "American Physical Therapy Association" && org.starts_with("APTA ")
}
fn starts(s: &str, words: &str) -> bool {
    s.strip_prefix(words)
        .is_some_and(|rest| !rest.starts_with(char::is_alphabetic))
}
// A bibliographic source names its record, so that the claim is checkable from the file alone.
fn has_id(s: &str) -> bool {
    let digits = |mark: &str, least: usize| {
        s.match_indices(mark).any(|(i, _)| {
            let rest = &s[i + mark.len()..];
            rest.bytes().take_while(u8::is_ascii_digit).count() >= least
        })
    };
    digits("PMID ", 1)
        || digits("PMC", 1)
        || digits("NBK", 1)
        || digits("10.", 4)
        || s.strip_prefix("GovInfo ").is_some_and(|id| !id.is_empty())
}

pub(super) fn check(org: &str, cpgs: &str, cell: &str) -> Result {
    let refuse = |detail: String| Err(violation("compendium-source", detail));
    if cpgs == "no" {
        return if cell.starts_with("excluded: ") {
            Ok(())
        } else {
            refuse(format!("CPGs=no needs `excluded: <reason>`: {org}"))
        };
    }
    let mut owners = BTreeSet::new();
    for source in cell.split(';').map(strip) {
        if ["", "-"].contains(&source) || NEVER.contains(&source) {
            continue;
        }
        let Some((label, owner)) = OWNERS.iter().find(|(label, _)| starts(source, label)) else {
            return refuse(format!("no known owner for source `{source}`: {org}"));
        };
        if ["NLM", "Crossref", "GPO"].contains(owner) && !has_id(source) {
            return refuse(format!("{label} source without an identifier: {org}"));
        }
        if !KEEPERS
            .iter()
            .any(|(listing, keeper)| *listing == source && keeps(keeper, org))
        {
            owners.insert(*owner);
        }
    }
    if cpgs == "yes" && owners.len() < 2 {
        return refuse(format!(
            "CPGs=yes needs two independent sources, holds {}: {org}",
            owners.len()
        ));
    }
    Ok(())
}

// A name without case, dash form, punctuation, `of | for | the` + a closing `Foundation | Inc |
// Incorporated`: one body written two ways has one key.
fn key(name: &str) -> String {
    let folded = fold(name);
    let mut words: Vec<&str> = folded
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !["", "of", "for", "the"].contains(w))
        .collect();
    while words.len() > 1
        && ["foundation", "inc", "incorporated"].contains(words.last().unwrap_or(&""))
    {
        words.pop();
    }
    words.join(" ")
}
pub(super) fn distinct<'a>(names: impl Iterator<Item = &'a str>) -> Result {
    let mut seen: BTreeMap<String, &str> = BTreeMap::new();
    for name in names {
        if let Some(other) = seen.insert(key(name), name)
            && !DISTINCT.contains(&(other, name))
        {
            return Err(violation(
                "compendium-org",
                format!("one organization under two names: {other} || {name}"),
            ));
        }
    }
    Ok(())
}
