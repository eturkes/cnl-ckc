use super::common::*;
use super::memo::{self, Memo, Sample};
use super::{coverage, inventories, par, process};
use ckc_kernel::{EBundle, ECoverage, EDecision, ESrc};
use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};
fn hex(bytes: &[u8]) -> Vec<u8> {
    crate::trust::sha256_hex(bytes).into_bytes()
}
fn display(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}
pub(super) fn derive(g: &inventories::Guideline, c: &ECoverage) -> Result<Vec<EBundle>> {
    let mut bundles = Vec::new();
    for id in &g.docids {
        let ace = hex(&corpus(&g.ace(id), "adjudication")?);
        let (row, payload) = ckc_kernel::contract::check_payload(c, id.as_bytes());
        let row = row.ok_or_else(|| {
            violation(
                "adjudication",
                format!("docid without coverage row bytes: {id}"),
            )
        })?;
        let payload = payload.ok_or_else(|| {
            violation(
                "adjudication",
                format!("docid without region payload: {id}"),
            )
        })?;
        let pl = corpus(&g.pl(id), "adjudication")?;
        if std::str::from_utf8(&pl).is_err() {
            return Err(violation(
                "adjudication",
                format!("compiled document encoding: {id}"),
            ));
        }
        let input = ckc_kernel::contract::check_semantic_input(&pl, id.as_bytes())
            .map_err(|d| violation("adjudication", display(&d)))?;
        let mut b = EBundle {
            docid: id.as_bytes().to_vec(),
            ace,
            cov: hex(&row),
            pay: hex(&payload),
            cl: hex(&input),
            review: vec![],
        };
        b.review = hex(&ckc_kernel::contract::check_bundle_block(&b));
        bundles.push(b);
    }
    Ok(bundles)
}
fn manifest(path: &Path) -> Result<Vec<EBundle>> {
    if path.is_symlink() {
        return Err(violation(
            "adjudication",
            format!("manifest is a symlink: {}", show(path)),
        ));
    }
    if !path.exists() {
        return Err(violation(
            "adjudication",
            format!("manifest missing: {}", show(path)),
        ));
    }
    if !path.is_file() {
        return Err(violation(
            "adjudication",
            format!("manifest is not a regular file: {}", show(path)),
        ));
    }
    let raw = read(path, "adjudication")?;
    let src = match std::str::from_utf8(&raw) {
        Ok(_) => ESrc::Bytes(raw),
        Err(e) => ESrc::Bad(e.valid_up_to()),
    };
    let (rows, problem) = ckc_kernel::contract::check_parse_manifest(&src, show(path).as_bytes());
    for (i, row) in rows.iter().enumerate() {
        if row.review != hex(&ckc_kernel::contract::check_bundle_block(row)) {
            return Err(violation(
                "adjudication",
                format!("manifest row {} review_sha256 self-consistency", i + 3),
            ));
        }
    }
    if let Some(d) = problem {
        return Err(violation("adjudication", display(&d)));
    }
    Ok(rows)
}
const PRE_INEXPRESSIBLE_HEADER: &[u8] = b"# format: id<TAB>file<TAB>page<TAB>section<TAB>status\n# status: ace(<docid>) | restates(<id>) | uncovered(<class>: <one-clause reason>) | pending\n# uncovered classes: heading | process | external | aim | descriptive | notice\n";
fn historical(gid: &str, commit: &str) -> Result<Digests> {
    let scratch = process::Scratch::new()?;
    let archive = Command::new("git")
        .args(["archive", commit, "--", &format!("guidelines/{gid}")])
        .output()
        .map_err(|_| {
            violation(
                "adjudication",
                format!("ledger commit lacks guideline tree: {gid} {commit}"),
            )
        })?;
    if !archive.status.success() {
        return Err(violation(
            "adjudication",
            format!("ledger commit lacks guideline tree: {gid} {commit}"),
        ));
    }
    let mut child = Command::new("tar")
        .args(["-x", "-C"])
        .arg(&scratch.0)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|_| {
            violation(
                "adjudication",
                format!("ledger commit tree extraction failed: {gid} {commit}"),
            )
        })?;
    let mut input = child
        .stdin
        .take()
        .ok_or_else(|| fail("adjudication", "archive stdin missing"))?;
    let writer = std::thread::spawn(move || {
        input.write_all(&archive.stdout).ok();
    });
    let out = child.wait_with_output().map_err(|_| {
        violation(
            "adjudication",
            format!("ledger commit tree extraction failed: {gid} {commit}"),
        )
    })?;
    writer
        .join()
        .map_err(|_| fail("adjudication", "archive writer failed"))?;
    if !out.status.success() {
        return Err(violation(
            "adjudication",
            format!("ledger commit tree extraction failed: {gid} {commit}"),
        ));
    }
    let path = scratch.0.join("guidelines").join(gid);
    // A commit before the `inexpressible` class pinned the older coverage header; its
    // classes are a subset of today's grammar and bundle v2 hashes rows only.
    let ledger = path.join("coverage.tsv");
    if let Ok(bytes) = std::fs::read(&ledger)
        && let Some(rest) = bytes.strip_prefix(PRE_INEXPRESSIBLE_HEADER)
    {
        let header = &PRE_INEXPRESSIBLE_HEADER[..PRE_INEXPRESSIBLE_HEADER.len() - 1];
        std::fs::write(&ledger, [header, b" | inexpressible\n", rest].concat())
            .map_err(|_| fail("adjudication", "historical coverage header upgrade failed"))?;
    }
    let g = inventories::collect(&path)?;
    let c = coverage::check(&g, false)?;
    Ok(derive(&g, &c)?
        .into_iter()
        .map(|b| (b.docid, b.review))
        .collect())
}
// The bundle digests of a guideline at a commit, by document.
type Digests = BTreeMap<Vec<u8>, Vec<u8>>;
// `historical`, or what the memo keeps of it: a commit's bytes never change.
fn attested(memo: Option<&Memo>, gid: &str, commit: &str) -> Result<Digests> {
    let known = memo.and_then(|memo| Some((memo, memo::history_key(gid, commit)?)));
    if let Some((memo, key)) = &known
        && let Some(out) = memo.recall(key, Sample::First)
    {
        return Ok(out
            .split(|b| *b == b'\n')
            .filter_map(|line| {
                let tab = line.iter().position(|b| *b == b'\t')?;
                Some((line[..tab].to_vec(), line[tab + 1..].to_vec()))
            })
            .collect());
    }
    let digests = historical(gid, commit)?;
    if let Some((memo, key)) = known {
        let rows: Vec<_> = digests
            .iter()
            .map(|(docid, digest)| [docid.as_slice(), b"\t", digest, b"\n"].concat())
            .collect();
        memo.record(&key, &rows.concat());
    }
    Ok(digests)
}
// The commits a ledger records, each derived once: one read of HEAD's history admits every commit
// on it, whatever the row count. A failure waits for the first row that names its commit.
struct History {
    memo: Option<Memo>,
    digests: BTreeMap<Vec<u8>, Result<Digests>>,
}
impl History {
    fn read(gid: &str, rows: &[EDecision]) -> Result<Self> {
        let named: BTreeSet<&[u8]> = rows.iter().map(|r| r.commit.as_slice()).collect();
        let line = if named.iter().any(|c| !c.is_empty()) {
            // A repository without a history leaves each row to `on_the_line`.
            git(&["rev-list", "HEAD"]).unwrap_or_default()
        } else {
            vec![]
        };
        let known: Vec<&[u8]> = line
            .split(|b| *b == b'\n')
            .filter(|c| !c.is_empty() && named.contains(c))
            .collect();
        let memo = Memo::open()?;
        let derived = par::map(&known, |c| Ok(attested(memo.as_ref(), gid, &display(c))))?;
        let digests = known.iter().map(|c| c.to_vec()).zip(derived).collect();
        Ok(Self { memo, digests })
    }
    fn at(&mut self, gid: &str, index: usize, row: &EDecision) -> Result<&Digests> {
        let commit = display(&row.commit);
        if !self.digests.contains_key(&row.commit) {
            on_the_line(index, &commit)?;
            let digests = attested(self.memo.as_ref(), gid, &commit);
            self.digests.insert(row.commit.clone(), digests);
        }
        self.digests[&row.commit].as_ref().map_err(Clone::clone)
    }
}
// The site renders from HEAD and records HEAD or an ancestor; a row joined from a colleague's clone
// must name a commit of this line's history too.
fn on_the_line(index: usize, commit: &str) -> Result {
    let exists = Command::new("git")
        .args(["cat-file", "-e", &format!("{commit}^{{commit}}")])
        .output();
    if !exists.is_ok_and(|r| r.status.success()) {
        return Err(violation(
            "adjudication",
            format!("ledger row {index} commit absent from repository: {commit}"),
        ));
    }
    let args = ["merge-base", "--is-ancestor", commit, "HEAD"];
    let ancestry = Command::new("git")
        .args(args)
        .output()
        .map_err(|_| fail("git", "not executable: git"))?;
    match ancestry.status.code() {
        Some(0) => Ok(()),
        Some(1) => Err(violation(
            "adjudication",
            format!("ledger row {index} commit is not HEAD or an ancestor of HEAD: {commit}"),
        )),
        _ => {
            let why = String::from_utf8_lossy(&ancestry.stderr);
            Err(fail(
                "git",
                format!(
                    "{} failed: {}",
                    args.join(" "),
                    why.lines().next().unwrap_or("")
                ),
            ))
        }
    }
}
// The recorded commit is the one the reviewer viewed: its bundle must re-derive to the ledger digest
// even when the digest is current.
fn commit_row(gid: &str, index: usize, row: &EDecision, history: &mut History) -> Result {
    let (docid, commit) = (display(&row.docid), display(&row.commit));
    let old = history
        .at(gid, index, row)?
        .get(&row.docid)
        .filter(|d| !d.is_empty())
        .ok_or_else(|| {
            violation(
                "adjudication",
                format!("ledger row {index} docid absent at recorded commit: {docid} {commit}"),
            )
        })?;
    if *old != row.digest {
        return Err(violation(
            "adjudication",
            format!("ledger row {index} digest mismatch at recorded commit: {docid} {commit}"),
        ));
    }
    Ok(())
}
fn ledger(path: &Path, bundles: &Vec<EBundle>, label: &str, odb: bool) -> Result<Vec<u8>> {
    if path.is_symlink() {
        return Err(violation(
            "adjudication",
            format!("ledger is a symlink: {}", show(path)),
        ));
    }
    if path.exists() && !path.is_file() {
        return Err(violation(
            "adjudication",
            format!("ledger is not a regular file: {}", show(path)),
        ));
    }
    let src = if !path.exists() {
        ESrc::Missing
    } else {
        let bytes = read(path, "adjudication")?;
        match std::str::from_utf8(&bytes) {
            Ok(_) => ESrc::Bytes(bytes),
            Err(e) => ESrc::Bad(e.valid_up_to()),
        }
    };
    let known = bundles.iter().map(|b| b.docid.clone()).collect();
    let (decisions, problem) = ckc_kernel::contract::check_ledger(&src, &known);
    if odb {
        let mut history = History::read(label, &decisions)?;
        for (i, row) in decisions.iter().enumerate() {
            if !row.commit.is_empty() {
                commit_row(label, i + 2, row, &mut history)?;
            }
        }
    }
    // Earlier valid rows retain their commit checks before a later grammar error.
    if let Some(v) = problem {
        return Err(match coverage::verdict(v) {
            Err(e) => e,
            Ok(_) => fail("adjudication", "kernel violation returned success"),
        });
    }
    Ok(ckc_kernel::contract::check_adjudication_meter(
        label.as_bytes(),
        &decisions,
        bundles,
    ))
}
pub(super) fn validate(ledger_path: &Path, manifest_path: &Path, label: &str) -> Result<Vec<u8>> {
    if !valid_docid(label) {
        return Err(fail(
            "usage",
            format!("label must match [a-z0-9-]+: {label}"),
        ));
    }
    ledger(ledger_path, &manifest(manifest_path)?, label, false)
}
pub(super) fn check(g: &inventories::Guideline, c: &ECoverage) -> Result {
    let bundles = derive(g, c)?;
    let derived = ckc_kernel::contract::check_print_manifest(&bundles);
    let path = g.path.join("audit/review-manifest.tsv");
    let hint = format!("; regenerate: ckc review-manifest {}", name(&g.path));
    if path.is_symlink() {
        return Err(violation(
            "adjudication",
            format!("manifest is a symlink: {}", show(&path)),
        ));
    }
    if !path.exists() {
        return Err(violation(
            "adjudication",
            format!("manifest missing: {}{hint}", show(&path)),
        ));
    }
    if !path.is_file() {
        return Err(violation(
            "adjudication",
            format!("manifest is not a regular file: {}", show(&path)),
        ));
    }
    if read(&path, "adjudication")? != derived {
        return Err(violation(
            "adjudication",
            format!("manifest stale: {}{hint}", show(&path)),
        ));
    }
    coverage::meter(&ledger(
        &g.path.join("audit/adjudication.tsv"),
        &bundles,
        &name(&g.path),
        true,
    )?);
    Ok(())
}
