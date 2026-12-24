use super::common::*;
use super::front::{Arg, Front, Program};
use super::memo::Sample;
use super::{inventories, inventories::Guideline, par, pipeline, process, queries, text};
use std::path::{Path, PathBuf};
pub(super) fn compile(
    front: &Front,
    g: &Guideline,
    id: &str,
    proof: bool,
    sample: Sample,
) -> Result<Vec<u8>> {
    let bytes = read(&g.ace(id), "guideline")?;
    // c1 D5: `<tree> <docid> <vocabulary|-> <ulex|-> [proof]`.
    let mut args = vec![
        Arg::Tree,
        Arg::word(id),
        Arg::slot(g.vocabulary.as_deref()),
        Arg::slot(g.lexicon.as_deref()),
    ];
    if proof {
        args.push(Arg::word("proof"));
    }
    let out = front.bounded(
        Program::Compiler,
        &args,
        &bytes,
        &format!("compile {id}"),
        sample,
    )?;
    if out.rc != 0 {
        return Err(out.relay());
    }
    if !out.err.is_empty() {
        return Err(fail(
            "compiler-stderr",
            format!("non-empty stderr for document: {id}"),
        ));
    }
    if out.out.is_empty() {
        return Err(fail(
            "compiler-stdout",
            format!("empty stdout for document: {id}"),
        ));
    }
    if !out.out.ends_with(b"\n") {
        return Err(fail(
            "compiler-stdout",
            format!("missing final newline for document: {id}"),
        ));
    }
    Ok(out.out)
}
pub(super) fn load(path: &Path) -> Result {
    let bytes = read(path, "check-load")?;
    let utf8 = std::str::from_utf8(&bytes).err().map(|e| e.valid_up_to());
    let at = match ckc_kernel::contract::v1_check(&bytes) {
        ckc_kernel::EV1Verdict::Ok => None,
        ckc_kernel::EV1Verdict::Reject { at } => Some(at),
    };
    if let Some(at) = utf8.into_iter().chain(at).min() {
        let prefix = &bytes[..at];
        let line = 1 + prefix.iter().filter(|b| **b == b'\n').count();
        let column = 1 + prefix.iter().rev().take_while(|b| **b != b'\n').count();
        return Err(Failure {
            rc: 2,
            out: vec![],
            err: format!("ace_to_pl_error(check_load,noncanonical({line},{column})).\n")
                .into_bytes(),
        });
    }
    Ok(())
}
pub(super) fn write_manifest(path: &Path, pairs: &[(PathBuf, PathBuf)]) -> Result {
    process::write(
        path,
        pairs
            .iter()
            .map(|(pl, payload)| format!("{}\t{}\n", show(pl), show(payload)))
            .collect::<String>()
            .as_bytes(),
    )
}
pub(super) fn aggregate(mode: &str, path: &Path, count: usize) -> Result<String> {
    let out = queries::kernel(
        mode,
        &[path],
        "swipl-timeout",
        &format!("{mode} exceeded {}s wall clock", process::WALL.as_secs()),
        Sample::First,
    )?;
    if out.rc != 0 {
        return Err(out.relay());
    }
    let (category, suffix) = if mode == "aggregate-check" {
        ("aggregate", " obligations\n")
    } else {
        ("recursion", " rule clauses\n")
    };
    if !out.err.is_empty() {
        return Err(fail(
            &format!("{category}-stderr"),
            format!("non-empty stderr for manifest: {}", show(path)),
        ));
    }
    let text = String::from_utf8_lossy(&out.out).into_owned();
    if !text.starts_with(&format!("ace_to_pl {category} ok {count} documents "))
        || !text.ends_with(suffix)
    {
        return Err(violation(
            &format!("{category}-report"),
            format!("unexpected report: {}", text::strip(&text)),
        ));
    }
    Ok(text)
}
// One document's checks, in order; its proof payload lands in `payload_dir`.
fn document(
    front: &Front,
    g: &Guideline,
    payload_dir: &Path,
    id: &str,
) -> Result<(PathBuf, PathBuf)> {
    let first = compile(front, g, id, false, Sample::First)?;
    let second = compile(front, g, id, false, Sample::Second)?;
    if first != second {
        return Err(violation(
            "determinism",
            format!("two compiles differ for document: {id}"),
        ));
    }
    let committed = g.pl(id);
    if first != read(&committed, "stale")? {
        return Err(violation(
            "stale",
            format!(
                "committed pl differs from fresh compile: {}",
                show(&committed)
            ),
        ));
    }
    let first = compile(front, g, id, true, Sample::First)?;
    let second = compile(front, g, id, true, Sample::Second)?;
    if first != second {
        return Err(violation(
            "determinism",
            format!("two proof runs differ for document: {id}"),
        ));
    }
    let payload = payload_dir.join(format!("{id}.proof"));
    process::write(&payload, &first)?;
    load(&committed)?;
    Ok((committed, payload))
}
// `ckc obligations <guideline-id> <dir>`: each document's checked proof payload + the aggregate
// manifest that joins them to the committed documents, for a combination of guidelines (contract cmb).
pub(super) fn obligations(gid: &str, dir: &str) -> Result {
    let g = inventories::collect(&pipeline::guideline_path(gid, false)?)?;
    let dir = Path::new(dir);
    let refused = |e: std::io::Error| fail("obligations", format!("{}: {e}", show(dir)));
    if !dir.is_dir() {
        std::fs::create_dir_all(dir).map_err(refused)?;
    } else if std::fs::read_dir(dir).map_err(refused)?.next().is_some() {
        return Err(fail("obligations", format!("not empty: {}", show(dir))));
    }
    let scratch = process::Scratch::new()?;
    let front = Front::open(&scratch, process::swipl()?)?;
    let pairs = par::map(&g.docids, |id| document(&front, &g, dir, id))?;
    write_manifest(&dir.join("manifest"), &pairs)?;
    println!("ckc: obligations ok {gid} {} documents", pairs.len());
    Ok(())
}
pub(super) fn check(scratch: &process::Scratch, front: &Front, g: &Guideline) -> Result {
    let payload_dir = scratch.0.join("payloads");
    if !payload_dir.is_dir() {
        std::fs::create_dir(&payload_dir).map_err(|e| fail("scratch", e.to_string()))?;
    }
    let pairs = par::map(&g.docids, |id| document(front, g, &payload_dir, id))?;
    let manifest_ids: Vec<String> = pairs
        .iter()
        .map(|(p, _)| name(p).strip_suffix(".pl").unwrap_or("").to_owned())
        .collect();
    if manifest_ids != g.docids {
        return Err(violation(
            "aggregate-totality",
            format!(
                "manifest documents differ from corpus documents: {}",
                show(&g.path)
            ),
        ));
    }
    let forward = scratch.0.join("manifest-forward");
    write_manifest(&forward, &pairs)?;
    let reverse = scratch.0.join("manifest-reverse");
    // The compositions + the questions share the workers. An aggregate failure ends the part; the
    // other two wait for the order comparison, which a sequential run makes before them.
    let parts = [
        Part::Forward,
        Part::Reverse,
        Part::Recursion,
        Part::Questions,
    ];
    let mut reports = par::map(&parts, |part| match part {
        Part::Forward => Ok(Ok(aggregate("aggregate-check", &forward, pairs.len())?)),
        Part::Reverse => {
            let reversed: Vec<_> = pairs.iter().rev().cloned().collect();
            write_manifest(&reverse, &reversed)?;
            Ok(Ok(aggregate("aggregate-check", &reverse, pairs.len())?))
        }
        Part::Recursion => Ok(aggregate("recursion-check", &forward, pairs.len())
            .map(|report| format!("ckc: {}", text::strip(&report)))),
        Part::Questions => Ok(queries::validate(
            scratch,
            front,
            &g.path,
            g.lexicon.as_deref(),
            g.vocabulary.as_deref(),
        )
        .map(|counts| {
            let id = name(&g.path);
            format!("{}\n{}", counts.query_meter(&id), counts.trace_meter(&id))
        })),
    })?
    .into_iter();
    if reports.next().transpose()? != reports.next().transpose()? {
        return Err(violation(
            "aggregate-order",
            "forward and reverse manifests disagree",
        ));
    }
    for report in reports {
        println!("{}", report?);
    }
    Ok(())
}
enum Part {
    Forward,
    Reverse,
    Recursion,
    Questions,
}
