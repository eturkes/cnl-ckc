// The tracked release manifest (contract rsp D3 + D4) = the rows of the manifest a bag carries, cut by
// guideline: `release-manifest/guidelines/<gid>.tsv` holds every row of that guideline's members, source
// files + documents, `release-manifest/shared.tsv` the others. One file a guideline keeps two guidelines'
// changes apart + each file far below a repository host's limit.
use super::common::*;
use super::pipeline_release::Files;
use super::process;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::Command;

pub(super) const DIR: &str = "release-manifest";
const GUIDELINES: &str = "release-manifest/guidelines";
const HINT: &str = "; regenerate: ckc release-manifest";

fn error(detail: impl AsRef<str>) -> Failure {
    violation("dist", detail)
}
fn io<T>(result: std::io::Result<T>, path: &str) -> Result<T> {
    result.map_err(|e| error(format!("{path}: {e}")))
}

// `owners` = the guideline of each labeled document.
pub(super) fn cut(manifest: &[u8], owners: &BTreeMap<String, String>) -> Files {
    let mut parts = Files::new();
    for row in manifest.split_inclusive(|b| *b == b'\n') {
        let text = String::from_utf8_lossy(row);
        let mut fields = text.trim_end_matches('\n').split('\t');
        let (kind, key) = (fields.next().unwrap_or(""), fields.next().unwrap_or(""));
        let gid = match kind {
            "member" | "source" => key
                .strip_prefix("data/guidelines/")
                .and_then(|p| p.split_once('/'))
                .map(|(gid, _)| gid),
            "label" => owners.get(key).map(String::as_str),
            _ => None,
        };
        let path = match gid {
            Some(gid) => format!("{GUIDELINES}/{gid}.tsv"),
            None => format!("{DIR}/shared.tsv"),
        };
        parts.entry(path).or_default().extend_from_slice(row);
    }
    parts
}

// What stands under the directory beside the set's files; a link at its two levels is refused, never
// followed.
fn beyond(root: &Path, parts: &Files) -> Result<Vec<String>> {
    let mut found = Vec::new();
    for dir in [DIR, GUIDELINES] {
        let path = root.join(dir);
        if path.is_symlink() {
            return Err(error(format!("release manifest is a symlink: {dir}")));
        }
        if !path.exists() {
            continue;
        }
        if !path.is_dir() {
            return Err(error(format!("release manifest is not a directory: {dir}")));
        }
        for entry in entries(&path, "dist")? {
            let entry = format!("{dir}/{}", name(&entry));
            if entry != GUIDELINES && !parts.contains_key(&entry) {
                found.push(entry);
            }
        }
    }
    Ok(found)
}
// The part of a guideline that left the release, by its name + its first row: the writer's to remove.
// Anything else is its author's.
fn obsolete(root: &Path, path: &str) -> bool {
    let file = root.join(path);
    let gid = path
        .strip_prefix(GUIDELINES)
        .and_then(|p| p.strip_prefix('/')?.strip_suffix(".tsv"));
    !file.is_symlink()
        && file.is_file()
        && gid.is_some_and(|gid| {
            let row = format!("member\tdata/guidelines/{gid}/");
            fs::read(&file).is_ok_and(|b| b.starts_with(row.as_bytes()))
        })
}
fn regular(root: &Path, path: &str) -> Result {
    let file = root.join(path);
    if file.is_symlink() {
        return Err(error(format!("release manifest is a symlink: {path}")));
    }
    if file.exists() && !file.is_file() {
        return Err(error(format!(
            "release manifest is not a regular file: {path}"
        )));
    }
    Ok(())
}
fn foreign(path: &str) -> Failure {
    error(format!("release manifest does not know the file: {path}"))
}

// Every refusal precedes the first write.
pub(super) fn write(root: &Path, parts: &Files) -> Result {
    let extra = beyond(root, parts)?;
    if let Some(path) = extra.iter().find(|p| !obsolete(root, p)) {
        return Err(foreign(path));
    }
    for path in parts.keys() {
        regular(root, path)?;
    }
    io(fs::create_dir_all(root.join(GUIDELINES)), GUIDELINES)?;
    for (path, bytes) in parts {
        let file = root.join(path);
        if !file.exists() || io(fs::read(&file), path)? != *bytes {
            io(fs::write(&file, bytes), path)?;
        }
    }
    for path in &extra {
        io(fs::remove_file(root.join(path)), path)?;
    }
    Ok(())
}

pub(super) fn check(root: &Path, parts: &Files) -> Result {
    let extra = beyond(root, parts)?;
    for (path, bytes) in parts {
        regular(root, path)?;
        let file = root.join(path);
        if !file.exists() {
            return Err(error(format!("release manifest missing: {path}{HINT}")));
        }
        if read(&file, "dist")? != *bytes {
            return Err(error(format!("release manifest stale: {path}{HINT}")));
        }
    }
    match extra.first() {
        Some(path) if obsolete(root, path) => {
            Err(error(format!("release manifest stale: {path}{HINT}")))
        }
        Some(path) => Err(foreign(path)),
        None => Ok(()),
    }
}

// The commit's files under the directory: path → (git mode, bytes).
type Held = BTreeMap<String, (Vec<u8>, Vec<u8>)>;
fn held(root: &Path, commit: &str) -> Result<Held> {
    let bad = || error(format!("manifest-drift {DIR}"));
    let git = |args: &[&str], input: Option<&[u8]>| {
        let (timed, out) = process::walled(
            Command::new("git").args(args).current_dir(root),
            input,
            process::WALL,
        )?;
        if timed || out.rc != 0 {
            return Err(bad());
        }
        Ok(out.out)
    };
    let list = git(&["ls-tree", "-r", "-z", commit, "--", DIR], None)?;
    let (mut rows, mut ids) = (Vec::new(), Vec::new());
    for row in list.split(|b| *b == 0).filter(|r| !r.is_empty()) {
        let tab = row.iter().position(|b| *b == b'\t').ok_or_else(bad)?;
        let path = String::from_utf8(row[tab + 1..].to_vec()).map_err(|_| bad())?;
        let fields: Vec<&[u8]> = row[..tab].split(|b| *b == b' ').collect();
        let [mode, b"blob", id] = fields.as_slice() else {
            return Err(bad());
        };
        ids.extend_from_slice(id);
        ids.push(b'\n');
        rows.push((path, mode.to_vec()));
    }
    // `<id> blob <size>\n<bytes>\n` a blob, in the order asked for.
    let blobs = git(&["cat-file", "--batch"], Some(&ids))?;
    let mut rest = blobs.as_slice();
    let mut files = BTreeMap::new();
    for (path, mode) in rows {
        let end = rest.iter().position(|b| *b == b'\n').ok_or_else(bad)?;
        let size: usize = std::str::from_utf8(&rest[..end])
            .ok()
            .and_then(|s| s.rsplit(' ').next()?.parse().ok())
            .ok_or_else(bad)?;
        let bytes = rest.get(end + 1..end + 1 + size).ok_or_else(bad)?;
        files.insert(path, (mode, bytes.to_vec()));
        rest = rest.get(end + 2 + size..).ok_or_else(bad)?;
    }
    Ok(files)
}
fn row_map<'a>(text: &'a str, kind: &str) -> BTreeMap<&'a str, &'a str> {
    text.split('\n')
        .filter_map(|line| {
            let mut fields = line.split('\t');
            (fields.next()? == kind).then_some((fields.next()?, line))
        })
        .collect()
}
// The first row in which the committed set differs, by kind, then key; rows alike → the first file.
pub(super) fn committed(root: &Path, commit: &str, parts: &Files) -> Result {
    let held = held(root, commit)?;
    let regular = |mode: &[u8]| matches!(mode, b"100644" | b"100755");
    if held.len() == parts.len()
        && held
            .iter()
            .zip(parts)
            .all(|((p, (mode, a)), (q, b))| p == q && regular(mode) && a == b)
    {
        return Ok(());
    }
    let drift = |key: &str| Err(error(format!("manifest-drift {key}")));
    if held.is_empty() {
        return drift(DIR);
    }
    let (a, b) = (
        held.values().map(|(_, b)| b.as_slice()).collect::<Vec<_>>(),
        parts.values().map(Vec::as_slice).collect::<Vec<_>>(),
    );
    // An empty line between two files is no row; a last row without its line feed stays one.
    let text = |files: Vec<&[u8]>| String::from_utf8_lossy(&files.join(&b'\n')).into_owned();
    let (a, b) = (text(a), text(b));
    for kind in ["member", "source", "label", "meta"] {
        let (a, b) = (row_map(&a, kind), row_map(&b, kind));
        let mut keys: Vec<_> = a.keys().chain(b.keys()).copied().collect();
        keys.sort_unstable();
        if let Some(key) = keys.into_iter().find(|k| a.get(k) != b.get(k)) {
            return drift(key);
        }
    }
    let mut paths: Vec<_> = held.keys().chain(parts.keys()).collect();
    paths.sort_unstable();
    let same = |p: &str| match (held.get(p), parts.get(p)) {
        (Some((mode, a)), Some(b)) => regular(mode) && a == b,
        _ => false,
    };
    drift(paths.iter().find(|p| !same(p)).map_or(DIR, |p| p.as_str()))
}
