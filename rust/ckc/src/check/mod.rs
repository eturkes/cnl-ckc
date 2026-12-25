mod agent_law;
mod agent_spec;
mod census;
mod common;
pub(crate) mod compendium;
pub(crate) mod dist;
mod dist_archive;
mod dist_check;
mod dist_probes;
mod fork;
pub(crate) mod front;
mod functors;
mod inventories;
mod projection;
mod text;

mod adjudication;
mod adjudication_fixtures;
pub(crate) mod combination;
mod corpus;
mod coverage;
mod cycle;
mod derived;
mod documents;
mod green;
mod lexicon;
pub(crate) mod memo;
pub(crate) mod par;
pub(crate) mod pipeline;
mod pipeline_emit;
mod pipeline_release;
mod probes;
pub(crate) mod process;
mod queries;
mod query_fixtures;
mod red;
mod release_parts;
pub(crate) mod schema;
pub(crate) use adjudication::bundle;
use common::*;
use std::process::ExitCode;

// The parts of `ckc check` (contract inc D7): the repository's laws + one guideline's own. A gate
// that splits the work names every guideline to the combination part, which refuses a list that
// leaves one out.
pub enum Part<'a> {
    Whole,
    Guideline(&'a str),
    Combination(&'a [String]),
}

fn check(part: Part) -> Result {
    let shared = !matches!(part, Part::Guideline(_));
    if shared {
        fork::check()?;
        probes::docid()?;
        probes::trace_numeric()?;
        probes::wall()?;
        adjudication_fixtures::check()?;
        compendium::check()?;
        agent_spec::check()?;
        agent_law::check()?;
    }
    let plans = inventories::guidelines()?;
    let own: Vec<_> = match part {
        Part::Whole => plans.iter().collect(),
        Part::Guideline(id) => vec![
            plans
                .iter()
                .find(|g| name(&g.path) == id)
                .ok_or_else(|| violation("shards", format!("no such guideline: {id}")))?,
        ],
        Part::Combination(ids) => {
            let ids: Vec<_> = ids.iter().map(String::as_str).collect();
            let all: Vec<_> = plans.iter().map(|g| name(&g.path)).collect();
            if ids != all {
                return Err(violation(
                    "shards",
                    format!(
                        "guidelines named: {}; guidelines present: {}",
                        ids.join(" "),
                        all.join(" ")
                    ),
                ));
            }
            vec![]
        }
    };
    let (red, green) = if shared {
        let probes = (inventories::red()?, inventories::green()?);
        inventories::prolog()?;
        schema::check()?;
        probes
    } else {
        (vec![], vec![])
    };
    for g in &own {
        corpus::check(g)?;
    }
    if shared {
        dist_check::check()?;
    }
    let swipl = process::swipl()?;
    let scratch = process::Scratch::new()?;
    let front = front::Front::open(&scratch, swipl)?;
    for g in &own {
        documents::check(&scratch, &front, g)?;
    }
    let mut proofs = vec![];
    if shared {
        query_fixtures::check(&scratch, &front)?;
        par::map(&red, |probe| red::run(&front, probe))?;
        proofs = par::map(&green, |probe| green::run(&front, probe))?;
    }
    drop(scratch);
    if let Some(memo) = memo::Memo::open()? {
        memo.prune();
    }
    let documents: usize = own.iter().map(|g| g.docids.len()).sum();
    let guidelines = format!("{} guidelines {documents} documents", own.len());
    let probes = format!(
        "{} red probes {} green probes ({} proof)",
        red.len(),
        green.len(),
        proofs.iter().filter(|p| **p).count()
    );
    match part {
        Part::Whole => println!("ckc: check ok {guidelines} {probes}"),
        Part::Guideline(id) => println!("ckc: check guideline ok {id} {documents} documents"),
        Part::Combination(ids) => println!(
            "ckc: check combination ok {} guidelines {probes}",
            ids.len()
        ),
    }
    Ok(())
}
// The shell's one SWI-Prolog mechanism for callers outside `check` (certify): the
// SWIPL | PATH program under the 10.0.2 guard, its runs through the front + the memo.
pub(crate) fn swipl_program() -> std::result::Result<std::path::PathBuf, ExitCode> {
    process::swipl().map_err(|f| emit(Err(f)))
}
pub(crate) fn memo() -> std::result::Result<Option<memo::Memo>, ExitCode> {
    memo::Memo::open().map_err(|f| emit(Err(f)))
}
pub fn run(root: &str, part: Part) -> ExitCode {
    if std::env::set_current_dir(root).is_err() {
        return emit(Err(fail("check", format!("unreadable {root}"))));
    }
    emit(check(part))
}
