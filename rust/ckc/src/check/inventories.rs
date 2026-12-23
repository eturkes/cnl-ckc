use super::common::*;
use super::text::lines;
use std::path::{Path, PathBuf};

pub(super) struct Guideline {
    pub path: PathBuf,
    pub docids: Vec<String>,
    pub lexicon: Option<PathBuf>,
    // c1 D4: present ⇒ every document + question compiles with typed annotations.
    pub vocabulary: Option<PathBuf>,
}
impl Guideline {
    pub fn ace(&self, id: &str) -> PathBuf {
        self.path.join("ace").join(format!("{id}.ace"))
    }
    pub fn pl(&self, id: &str) -> PathBuf {
        self.path.join("pl").join(format!("{id}.pl"))
    }
}
fn source(path: &Path) -> Result {
    let root = show(path);
    let readme = path.join("README.md");
    if readme.is_symlink() {
        return Err(violation(
            "source-record",
            format!("README.md is a symlink under: {root}"),
        ));
    }
    if !readme.is_file() {
        return Err(violation(
            "source-record",
            format!("missing README.md under: {root}"),
        ));
    }
    let src = path.join("source");
    if src.is_symlink() {
        return Err(violation(
            "source-record",
            format!("source is a symlink under: {root}"),
        ));
    }
    if !src.is_dir() {
        return Err(violation(
            "source-record",
            format!("missing source directory under: {root}"),
        ));
    }
    let mut count = 0;
    for p in entries(&src, "source-record")? {
        if p.is_symlink() {
            return Err(violation(
                "source-record",
                format!("symlink under source: {}", name(&p)),
            ));
        }
        if p.is_file() {
            count += 1;
        }
    }
    if count == 0 {
        return Err(violation(
            "source-record",
            format!("no source files under: {root}"),
        ));
    }
    Ok(())
}
pub(super) fn collect(path: &Path) -> Result<Guideline> {
    let ace = path.join("ace");
    if ace.is_symlink() {
        return Err(fail(
            "guideline",
            format!("ace directory is a symlink: {}", show(&ace)),
        ));
    }
    if !ace.is_dir() {
        return Err(fail(
            "guideline",
            format!("missing ace directory: {}", show(&ace)),
        ));
    }
    let mut docids = vec![];
    for p in entries(&ace, "guideline")? {
        let n = name(&p);
        if !p.is_file() || p.is_symlink() {
            return Err(fail(
                "guideline",
                format!("entry is not a regular file: {n}"),
            ));
        }
        let Some(id) = n.strip_suffix(".ace") else {
            return Err(fail("guideline", format!("unsupported ace entry: {n}")));
        };
        if !valid_docid(id) {
            return Err(fail("docid", format!("invalid document id: {id}")));
        }
        docids.push(id.to_owned());
    }
    if docids.is_empty() {
        return Err(fail(
            "guideline",
            format!("no .ace documents in: {}", show(&ace)),
        ));
    }
    docids.sort();
    let lexicon = path.join("lexicon.ulex");
    if lexicon.is_symlink() {
        return Err(fail(
            "guideline",
            format!("lexicon is a symlink: {}", show(&lexicon)),
        ));
    }
    let lexicon = lexicon.is_file().then_some(lexicon);
    retired_table(path)?;
    let vocabulary = path.join("vocabulary.tsv");
    if vocabulary.is_symlink() || (vocabulary.exists() && !vocabulary.is_file()) {
        return Err(fail(
            "guideline",
            format!(
                "vocabulary.tsv is not a regular file: {}",
                show(&vocabulary)
            ),
        ));
    }
    let vocabulary = vocabulary.is_file().then_some(vocabulary);
    Ok(Guideline {
        path: path.to_owned(),
        docids,
        lexicon,
        vocabulary,
    })
}
// c1 D4: the pre-c1 table name is refused, so no command reads such a guideline as
// table-free.
pub(crate) fn retired_table(guideline: &Path) -> Result {
    let old = guideline.join("temporal.tsv");
    if old.exists() || old.is_symlink() {
        return Err(fail(
            "guideline",
            format!(
                "retired table name: {} (rename to vocabulary.tsv)",
                show(&old)
            ),
        ));
    }
    Ok(())
}
fn derived(g: &Guideline, subdir: &str, suffix: &str) -> Result {
    let p = g.path.join(subdir);
    if p.is_symlink() {
        return Err(violation(
            &format!("{subdir}-dir"),
            format!("is a symlink: {}", show(&p)),
        ));
    }
    if !p.is_dir() {
        return Err(violation(&format!("missing-{subdir}"), show(&p)));
    }
    let mut actual = vec![];
    for p in entries(&p, &format!("{subdir}-entry"))? {
        let n = name(&p);
        if !p.is_file() || p.is_symlink() {
            return Err(violation(
                &format!("{subdir}-entry"),
                format!("not a regular file: {n}"),
            ));
        }
        actual.push(n);
    }
    let mut expected: Vec<String> = g.docids.iter().map(|id| format!("{id}.{suffix}")).collect();
    expected.sort();
    if actual != expected {
        return Err(violation(
            &format!("{subdir}-inventory"),
            format!("committed {subdir}/ does not match ace/ document set"),
        ));
    }
    Ok(())
}
pub(super) fn guidelines() -> Result<Vec<Guideline>> {
    let root = Path::new("guidelines");
    if root.is_symlink() {
        return Err(fail("guidelines", "guidelines directory is a symlink"));
    }
    if !root.is_dir() {
        return Err(fail("guidelines", "missing guidelines directory"));
    }
    let mut plans = vec![];
    for p in entries(root, "guidelines")? {
        let n = name(&p);
        // nt1 D10: the one common member; its own check (`schema.rs`) owns its law.
        if n == super::schema::FILE && !p.is_symlink() && p.is_file() {
            continue;
        }
        if p.is_symlink() {
            return Err(violation("guideline-entry", format!("symlink: {n}")));
        }
        if !p.is_dir() {
            return Err(violation(
                "guideline-entry",
                format!("not a directory: {n}"),
            ));
        }
        if !valid_docid(&n) {
            return Err(violation(
                "guideline-entry",
                format!("invalid guideline id: {n}"),
            ));
        }
        source(&p)?;
        let g = collect(&p)?;
        derived(&g, "pl", "pl")?;
        derived(&g, "align", "tsv")?;
        plans.push(g);
    }
    if plans.is_empty() {
        return Err(violation("guidelines", "no guideline directories"));
    }
    unique_docids(&plans)?;
    Ok(plans)
}
// A document id names one document in any composition of guidelines: the loaded
// records and the release labels key on it alone.
fn unique_docids(plans: &[Guideline]) -> Result {
    let mut owner = std::collections::BTreeMap::new();
    for g in plans {
        for id in &g.docids {
            if let Some(first) = owner.insert(id, name(&g.path)) {
                return Err(violation(
                    "guideline-entry",
                    format!("docid {id} in guidelines {first} and {}", name(&g.path)),
                ));
            }
        }
    }
    Ok(())
}
fn pl_name(s: &str) -> bool {
    s.strip_suffix(".pl").is_some_and(valid_docid)
}
fn known_pl(s: &str) -> bool {
    if s.starts_with("vendor/ape/")
        || matches!(
            s,
            "vendor/clex/clex_lexicon.pl"
                | "rust/ckc/prolog/drs_dump.pl"
                | "rust/ckc/prolog/model_producer.pl"
                | "guidelines/schema.pl"
        )
    {
        return true;
    }
    let p: Vec<&str> = s.split('/').collect();
    match p.as_slice() {
        ["guidelines", id, "pl", file] => valid_docid(id) && pl_name(file),
        ["guidelines", id, "queries", dir, file] => {
            valid_docid(id) && ["pl", "answers", "traces"].contains(dir) && pl_name(file)
        }
        ["tests", "ui", color, _, tree, "guidelines", _, "pl", file] => {
            ["red", "green"].contains(color)
                && ["tree", "worktree"].contains(tree)
                && file.ends_with(".pl")
        }
        ["tests", "queries", color, case, pin, file] => {
            ["red", "green"].contains(color)
                && valid_docid(case)
                && ["answers-golden", "traces-golden"].contains(pin)
                && pl_name(file)
        }
        [
            "tests",
            "queries",
            color,
            case,
            "tree",
            "guidelines",
            id,
            "pl",
            file,
        ] => {
            ["red", "green"].contains(color)
                && valid_docid(case)
                && valid_docid(id)
                && pl_name(file)
        }
        [
            "tests",
            "queries",
            color,
            case,
            "tree",
            "guidelines",
            id,
            "queries",
            dir,
            file,
        ] => {
            ["red", "green"].contains(color)
                && valid_docid(case)
                && valid_docid(id)
                && ["pl", "answers", "traces"].contains(dir)
                && pl_name(file)
        }
        _ => false,
    }
}
pub(super) fn prolog() -> Result {
    let text = git_text(&["ls-files", "--", "*.pl"])?;
    let mut tracked: Vec<&str> = lines(&text).collect();
    tracked.sort();
    for path in tracked {
        if !known_pl(path) {
            return Err(violation(
                "prolog-inventory",
                format!("unauthorized tracked prolog: {path}"),
            ));
        }
    }
    Ok(())
}
pub(super) struct RedProbe {
    pub path: PathBuf,
    pub class: String,
    pub rc: i32,
}
// Probe directory law shared by tests/red + tests/green: each `<stem>.ace` carries
// a `<stem>.expect` pin; `.ulex`, `.vocabulary.tsv` + `.argv` sidecars are optional, and a
// green probe may carry a `.proof.expect` pin (c1 P4: the proof-mode payload).
fn probe_dir(kind: &str) -> Result<Vec<(PathBuf, String)>> {
    let dir = format!("tests/{kind}");
    let root = Path::new(&dir);
    let (dir_cat, entry) = (format!("{kind}-dir"), format!("{kind}-entry"));
    if root.is_symlink() {
        return Err(violation(&dir_cat, format!("is a symlink: {dir}")));
    }
    if !root.is_dir() {
        return Err(violation(&dir_cat, format!("missing: {dir}")));
    }
    let mut aces = vec![];
    let (mut ulex, mut pins, mut tables, mut argvs) = (vec![], vec![], vec![], vec![]);
    let mut proofs = vec![];
    for p in entries(root, &entry)? {
        let n = name(&p);
        if !p.is_file() || p.is_symlink() {
            return Err(violation(&entry, format!("not a regular file: {n}")));
        }
        if let Some(stem) = n.strip_suffix(".ace") {
            aces.push((p.clone(), stem.to_owned()));
        } else if let Some(stem) = n.strip_suffix(".ulex") {
            ulex.push(stem.to_owned());
        } else if let Some(stem) = n.strip_suffix(".vocabulary.tsv") {
            tables.push(stem.to_owned());
        } else if let Some(stem) = n.strip_suffix(".argv") {
            argvs.push(stem.to_owned());
        } else if let Some(stem) = n.strip_suffix(".proof.expect").filter(|_| kind == "green") {
            proofs.push(stem.to_owned());
        } else if let Some(stem) = n.strip_suffix(".expect") {
            pins.push(stem.to_owned());
        } else {
            return Err(violation(&entry, format!("unsupported entry: {n}")));
        }
    }
    for (items, ext) in [
        (&ulex, "ulex"),
        (&pins, "expect"),
        (&tables, "vocabulary.tsv"),
        (&argvs, "argv"),
        (&proofs, "proof.expect"),
    ] {
        for s in items {
            if !aces.iter().any(|(_, a)| a == s) {
                return Err(violation(
                    &entry,
                    format!("orphan {ext} without ace probe: {s}"),
                ));
            }
        }
    }
    for (_, s) in &aces {
        if !pins.contains(s) {
            return Err(violation(&entry, format!("probe lacks expect pin: {s}")));
        }
    }
    if aces.is_empty() {
        return Err(violation(&dir_cat, format!("no {kind} probes found")));
    }
    Ok(aces)
}
pub(super) fn red() -> Result<Vec<RedProbe>> {
    let mut probes = vec![];
    for (path, stem) in probe_dir("red")? {
        let Some((class, _)) = stem.split_once("--").filter(|(c, _)| !c.is_empty()) else {
            return Err(violation(
                "red-probe",
                format!("probe name lacks <class>-- prefix: {stem}.ace"),
            ));
        };
        let rc = match class {
            "input_utf8" | "ape_messages" | "empty_drs" | "sentence_lines" | "unsupported"
            | "safety" | "proof" => 1,
            "usage" | "ape_load" | "ulex_load" | "vocabulary_load" | "check_load" | "uncaught" => 2,
            _ => {
                return Err(violation(
                    "red-class",
                    format!("unknown error class: {class}"),
                ));
            }
        };
        probes.push(RedProbe {
            path,
            class: class.to_owned(),
            rc,
        });
    }
    Ok(probes)
}
// q12 P4: green probes compile under the docid of their stem.
pub(super) fn green() -> Result<Vec<PathBuf>> {
    let probes = probe_dir("green")?;
    for (_, stem) in &probes {
        if !valid_docid(stem) {
            return Err(violation(
                "green-probe",
                format!("probe name is no docid: {stem}"),
            ));
        }
    }
    Ok(probes.into_iter().map(|(p, _)| p).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_docid_in_two_guidelines_is_refused() {
        let g = |dir: &str, ids: &[&str]| Guideline {
            path: PathBuf::from(format!("guidelines/{dir}")),
            docids: ids.iter().map(|s| s.to_string()).collect(),
            lexicon: None,
            vocabulary: None,
        };
        assert!(unique_docids(&[g("g-a", &["doc-a", "doc-b"]), g("g-b", &["doc-c"])]).is_ok());
        let e = unique_docids(&[g("g-a", &["doc-a"]), g("g-b", &["doc-b", "doc-a"])]).unwrap_err();
        assert_eq!(
            (e.rc, String::from_utf8_lossy(&e.out).as_ref()),
            (
                1,
                "ckc: guideline-entry: docid doc-a in guidelines g-a and g-b\n"
            )
        );
    }
}
