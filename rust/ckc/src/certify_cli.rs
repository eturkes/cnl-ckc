// M6 shell: immutable input snapshots, upstream APE staging, duplicate DRS
// runs, source hashes, verified certification, each certified document payload
// equal to the fork's own proof run (contract ws D8). Derived payloads stay in
// memory.
use crate::check::front::{Arg, BuildFault, Fault, Front, Program, StageFault};
use crate::check::memo::{Memo, Sample, composition_key};
use crate::check::process::{Scratch, WALL};
use ckc_kernel::{EOut, ESrc};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

fn read_text(path: &Path, role: &str) -> Result<Vec<u8>, String> {
    let bytes = fs::read(path).map_err(|_| format!("unreadable({role})."))?;
    std::str::from_utf8(&bytes).map_err(|_| format!("invalid_utf8({role})."))?;
    Ok(bytes)
}

fn optional_ulex(path: &Path) -> Result<Option<Vec<u8>>, String> {
    match fs::read(path) {
        Ok(bytes) => {
            std::str::from_utf8(&bytes).map_err(|_| "invalid_utf8(ulex).".to_owned())?;
            Ok(Some(bytes))
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(_) => Err("unreadable(ulex).".to_owned()),
    }
}

// The guideline's inputs as one run reads them: the fork's front + snapshots of the two tables.
struct Stage {
    front: Front,
    ulex: Option<PathBuf>,
    table: Option<PathBuf>,
    _scratch: Scratch,
}
impl Stage {
    fn new(
        swipl: PathBuf,
        memo: Option<Memo>,
        ulex: Option<&[u8]>,
        table: Option<&[u8]>,
    ) -> Result<Self, String> {
        let scratch =
            Scratch::new_in(&std::env::temp_dir()).map_err(|_| "stage_unavailable.".to_owned())?;
        let snapshot = |name: &str, bytes: Option<&[u8]>, why: &str| {
            let path = scratch.0.join(name);
            bytes
                .map(|b| fs::write(&path, b).map(|()| path))
                .transpose()
                .map_err(|_| why.to_owned())
        };
        Ok(Self {
            ulex: snapshot("lexicon.ulex", ulex, "stage_ulex_failed.")?,
            table: snapshot("vocabulary.tsv", table, "stage_vocabulary_failed.")?,
            front: Front::new(&scratch, swipl, memo).map_err(why)?,
            _scratch: scratch,
        })
    }

    fn run(
        &self,
        program: Program,
        args: &[Arg],
        ace: &[u8],
        sample: Sample,
    ) -> Result<(i32, Vec<u8>), String> {
        match self.front.walled(program, args, ace, WALL, sample) {
            Err(fault) => Err(why(fault)),
            Ok((true, _)) => Err("swipl_timeout.".to_owned()),
            Ok((false, output)) => Ok((output.rc, output.out)),
        }
    }

    fn dump(&self, ace: &[u8], sample: Sample) -> Result<Vec<u8>, String> {
        let mut args = vec![Arg::Tree];
        args.extend(self.ulex.clone().map(Arg::File));
        let (rc, out) = self.run(Program::Dump, &args, ace, sample)?;
        if rc != 0 {
            return Err(format!("driver_failed({rc})."));
        }
        std::str::from_utf8(&out).map_err(|_| "invalid_utf8(dump).")?;
        Ok(out)
    }

    // Contract ws D8: the fork's own proof run over the staged snapshots (c1 D5 argv), an
    // untrusted producer whose payload must equal the certified one. Its stderr stays
    // `ckc check`'s law: a C locale adds source-load warnings, never other payload bytes.
    fn proof(&self, id: &str, ace: &[u8]) -> Result<Vec<u8>, String> {
        let args = [
            Arg::Tree,
            Arg::word(id),
            Arg::slot(self.table.as_deref()),
            Arg::slot(self.ulex.as_deref()),
            Arg::word("proof"),
        ];
        let (rc, out) = self.run(Program::Compiler, &args, ace, Sample::First)?;
        if rc != 0 {
            return Err(format!("fork_failed({rc})."));
        }
        Ok(out)
    }
}
fn why(fault: Fault) -> String {
    match fault {
        Fault::Run(_) | Fault::Stage(StageFault::Build(BuildFault::Spawn { .. })) => {
            "swipl_unavailable."
        }
        Fault::Stage(StageFault::Copy(_)) => "stage_copy_failed.",
        Fault::Stage(StageFault::Clex(_)) => "stage_clex_failed.",
        Fault::Stage(StageFault::Build(BuildFault::Timeout)) => "swipl_timeout.",
        Fault::Stage(StageFault::Build(BuildFault::Grammar { .. })) => "stage_grammar_failed.",
        Fault::Stage(StageFault::Build(BuildFault::Lexicon(_))) => "stage_lexicon_failed.",
    }
    .to_owned()
}

// (raw vocabulary.tsv bytes, its sha256 hex): the annotating projection input (c1 D8).
type Table = (Vec<u8>, Vec<u8>);

fn optional_table(path: &Path) -> Result<Option<Table>, String> {
    match fs::read(path) {
        Ok(raw) => {
            let sha = crate::trust::sha256_hex(&raw).into_bytes();
            Ok(Some((raw, sha)))
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(_) => Err("unreadable(vocabulary).".to_owned()),
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Doc,
    Query,
    // contract ws P6: the walk report of each formula variant
    Walks,
}

fn certify(
    mode: Mode,
    id: &str,
    ace: &[u8],
    usha: Option<&Vec<u8>>,
    table: Option<&Table>,
    dump: &[u8],
    pl: &[u8],
) -> EOut {
    let asha = crate::trust::sha256_hex(ace);
    let traw = table.map(|t| &t.0);
    let tsha = table.map(|t| &t.1);
    if mode == Mode::Walks {
        ckc_kernel::contract::certify_walks(
            ace,
            asha.as_bytes(),
            usha,
            id.as_bytes(),
            dump,
            pl,
            traw,
            tsha,
        )
    } else if mode == Mode::Query {
        ckc_kernel::contract::certify_query(
            ace,
            asha.as_bytes(),
            usha,
            id.as_bytes(),
            dump,
            pl,
            traw,
            tsha,
        )
    } else {
        ckc_kernel::contract::certify_doc(
            ace,
            asha.as_bytes(),
            usha,
            id.as_bytes(),
            dump,
            pl,
            traw,
            tsha,
        )
    }
}

fn reject(id: &str, why: &str) -> ExitCode {
    eprintln!("ckc: certify: {id}: {why}");
    ExitCode::from(1)
}

fn emit(output: EOut) -> ExitCode {
    if std::io::stdout().write_all(&output.out).is_err()
        || std::io::stderr().write_all(&output.err).is_err()
    {
        return ExitCode::from(1);
    }
    ExitCode::from(output.rc)
}

pub(crate) fn name_ok(id: &str) -> bool {
    !id.is_empty()
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

pub fn run_one(args: &[String]) -> ExitCode {
    let mode = match args[0].as_str() {
        "doc" => Mode::Doc,
        "query" => Mode::Query,
        "walks" => Mode::Walks,
        _ => return reject(&args[1], "arguments."),
    };
    let id = &args[1];
    if !name_ok(id) {
        return reject(id, "arguments.");
    }
    let inputs = (|| {
        let ace = read_text(Path::new(&args[2]), "ace")?;
        let ulex = if args[3] == "-" {
            None
        } else {
            Some(read_text(Path::new(&args[3]), "ulex")?)
        };
        let dump = read_text(Path::new(&args[4]), "dump")?;
        let pl = read_text(Path::new(&args[5]), "pl")?;
        let table = match args.get(6) {
            Some(path) => {
                let raw = fs::read(path).map_err(|_| "unreadable(vocabulary).".to_owned())?;
                let sha = crate::trust::sha256_hex(&raw).into_bytes();
                Some((raw, sha))
            }
            None => None,
        };
        Ok::<_, String>((ace, ulex, dump, pl, table))
    })();
    match inputs {
        Err(why) => reject(id, &why),
        Ok((ace, ulex, dump, pl, table)) => {
            let usha = ulex
                .as_ref()
                .map(|u| crate::trust::sha256_hex(u).into_bytes());
            emit(certify(
                mode,
                id,
                &ace,
                usha.as_ref(),
                table.as_ref(),
                &dump,
                &pl,
            ))
        }
    }
}

fn ace_paths(dir: &Path, optional: bool) -> Result<Vec<PathBuf>, String> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) if optional && e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(_) => return Err("unreadable(ace_directory).".to_owned()),
    };
    let mut paths = Vec::new();
    for entry in entries {
        let path = entry.map_err(|_| "unreadable(ace_directory).")?.path();
        if path.extension().is_some_and(|e| e == "ace") {
            paths.push(path);
        }
    }
    paths.sort();
    Ok(paths)
}

struct Artifact {
    query: bool,
    id: String,
    ace: PathBuf,
}

fn order_artifacts(artifacts: &mut [Artifact]) {
    artifacts.sort_by(|a, b| a.query.cmp(&b.query).then_with(|| a.id.cmp(&b.id)));
}

type Certified = Result<(Vec<u8>, EOut), String>;

fn certify_artifact(
    artifact: &Artifact,
    stage: &Stage,
    guideline: &Path,
    usha: Option<&Vec<u8>>,
    table: Option<&Table>,
) -> Certified {
    let ace = read_text(&artifact.ace, "ace")?;
    let pl_dir = if artifact.query { "queries/pl" } else { "pl" };
    let pl = read_text(
        &guideline.join(pl_dir).join(format!("{}.pl", artifact.id)),
        "pl",
    )?;
    let first = stage.dump(&ace, Sample::First)?;
    let second = stage.dump(&ace, Sample::Second)?;
    if first != second {
        return Err("dump_nondeterministic.".to_owned());
    }
    let mode = if artifact.query {
        Mode::Query
    } else {
        Mode::Doc
    };
    let output = certify(mode, &artifact.id, &ace, usha, table, &first, &pl);
    if mode == Mode::Doc && output.rc == 0 && stage.proof(&artifact.id, &ace)? != output.out {
        return Err("fork_payload_mismatch.".to_owned());
    }
    Ok((pl, output))
}

fn certify_parallel(
    artifacts: &[Artifact],
    stage: &Stage,
    guideline: &Path,
    usha: Option<&Vec<u8>>,
    table: Option<&Table>,
) -> Result<Vec<Certified>, String> {
    let workers = thread::available_parallelism()
        .map(usize::from)
        .unwrap_or(1)
        .min(artifacts.len());
    let next = AtomicUsize::new(0);
    thread::scope(|scope| {
        let mut handles = Vec::with_capacity(workers);
        for _ in 0..workers {
            handles.push(
                thread::Builder::new()
                    .spawn_scoped(scope, || {
                        let mut results = Vec::new();
                        loop {
                            let index = next.fetch_add(1, Ordering::Relaxed);
                            let Some(artifact) = artifacts.get(index) else {
                                break;
                            };
                            results.push((
                                index,
                                certify_artifact(artifact, stage, guideline, usha, table),
                            ));
                        }
                        results
                    })
                    .map_err(|_| "worker_unavailable.".to_owned())?,
            );
        }
        let mut results = Vec::with_capacity(artifacts.len());
        for handle in handles {
            results.extend(handle.join().map_err(|_| "worker_failed.".to_owned())?);
        }
        // Preserve sorted document/query order regardless of driver completion order.
        results.sort_unstable_by_key(|(index, _)| *index);
        Ok(results.into_iter().map(|(_, result)| result).collect())
    })
}

// The composition of the certified payloads discharges every obligation: the run `ckc check` starts
// as `v1 aggregate-check` on the same cells, so one memo entry serves both.
fn aggregate(
    memo: Option<&Memo>,
    manifest: String,
    names: &[[String; 2]],
    pls: &Vec<ESrc>,
    payloads: &Vec<ESrc>,
) -> Result<(), String> {
    let key = memo.and_then(|_| {
        let rows: Vec<_> = names
            .iter()
            .zip(pls.iter().zip(payloads))
            .map(|(name, cells)| match cells {
                (ESrc::Bytes(pl), ESrc::Bytes(payload)) => Some([
                    (name[0].as_bytes(), pl.as_slice()),
                    (name[1].as_bytes(), payload.as_slice()),
                ]),
                _ => None,
            })
            .collect::<Option<_>>()?;
        composition_key("aggregate-check", &rows, &[])
    });
    let known = memo.zip(key.as_deref());
    if known.is_some_and(|(memo, key)| memo.recall(key, Sample::First).is_some()) {
        return Ok(());
    }
    let manifest = ESrc::Bytes(manifest.into_bytes());
    let report = ckc_kernel::contract::v1_aggregate_check(b"certify", &manifest, pls, payloads);
    if report.rc != 0 {
        return Err(String::from_utf8_lossy(&report.err)
            .trim_end_matches('\n')
            .to_owned());
    }
    if let Some((memo, key)) = known {
        memo.record(key, &report.out);
    }
    Ok(())
}

pub fn run(id: &str) -> ExitCode {
    if !name_ok(id) {
        return reject(id, "guideline_id.");
    }
    let root = match std::env::current_dir() {
        Ok(root) => root,
        Err(_) => return reject(id, "repository_root."),
    };
    let swipl = match crate::check::swipl_program() {
        Ok(swipl) => swipl,
        Err(rc) => return rc,
    };
    let memo = match crate::check::memo() {
        Ok(memo) => memo,
        Err(rc) => return rc,
    };
    let guideline = root.join("guidelines").join(id);
    let inputs = (|| {
        let docs = ace_paths(&guideline.join("ace"), false)?;
        let queries = ace_paths(&guideline.join("queries"), true)?;
        let ulex = optional_ulex(&guideline.join("lexicon.ulex"))?;
        let retired = guideline.join("temporal.tsv");
        if retired.exists() || retired.is_symlink() {
            return Err("retired_table(temporal.tsv).".to_owned());
        }
        let table = optional_table(&guideline.join("vocabulary.tsv"))?;
        let stage = Stage::new(
            swipl,
            memo.clone(),
            ulex.as_deref(),
            table.as_ref().map(|t| t.0.as_slice()),
        )?;
        Ok::<_, String>((docs, queries, ulex, table, stage))
    })();
    let (docs, queries, ulex, table, stage) = match inputs {
        Ok(inputs) => inputs,
        Err(why) => return reject(id, &why),
    };
    let usha = ulex
        .as_ref()
        .map(|u| crate::trust::sha256_hex(u).into_bytes());
    let mut artifacts = Vec::with_capacity(docs.len() + queries.len());
    for (query, paths) in [(false, &docs), (true, &queries)] {
        for path in paths {
            let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
                return reject(id, "artifact_name.");
            };
            if !name_ok(stem) {
                return reject(id, "artifact_name.");
            }
            artifacts.push(Artifact {
                query,
                id: stem.to_owned(),
                ace: path.clone(),
            });
        }
    }
    order_artifacts(&mut artifacts);
    let results = match certify_parallel(
        &artifacts,
        &stage,
        &guideline,
        usha.as_ref(),
        table.as_ref(),
    ) {
        Ok(results) => results,
        Err(why) => return reject(id, &why),
    };
    let mut manifest = String::new();
    let mut names = Vec::with_capacity(docs.len());
    let mut pls = Vec::with_capacity(docs.len());
    let mut payloads = Vec::with_capacity(docs.len());
    for (artifact, result) in artifacts.iter().zip(results) {
        match result {
            Err(why) => return reject(&artifact.id, &why),
            Ok((_, output)) if output.rc != 0 => return emit(output),
            Ok((pl, output)) if !artifact.query => {
                // One row and two immutable source snapshots satisfy K2's cells_ok.
                let name = [
                    format!("guidelines/{id}/pl/{}.pl", artifact.id),
                    format!("{}.proof", artifact.id),
                ];
                manifest.push_str(&format!("{}\t{}\n", name[0], name[1]));
                names.push(name);
                pls.push(ESrc::Bytes(pl));
                payloads.push(ESrc::Bytes(output.out));
            }
            Ok(_) => {}
        }
    }
    if let Err(why) = aggregate(memo.as_ref(), manifest, &names, &pls, &payloads) {
        return reject("aggregate", &why);
    }
    println!(
        "ckc: certify ok {id} {} documents {} queries",
        docs.len(),
        queries.len()
    );
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jobs_follow_document_id_order_not_filename_order() {
        let mut jobs: Vec<_> = [(true, "z"), (false, "a-child"), (false, "a"), (true, "a")]
            .into_iter()
            .map(|(query, id)| Artifact {
                query,
                id: id.to_owned(),
                ace: PathBuf::from(format!("{id}.ace")),
            })
            .collect();
        order_artifacts(&mut jobs);
        assert_eq!(
            jobs.iter()
                .map(|a| (a.query, a.id.as_str()))
                .collect::<Vec<_>>(),
            [(false, "a"), (false, "a-child"), (true, "a"), (true, "z")]
        );
    }
}
