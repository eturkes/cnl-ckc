use super::common::*;
use super::{process, release_parts};
use ckc_kernel::EMember;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

pub(super) type Files = BTreeMap<String, Vec<u8>>;
type Rights = Vec<Vec<String>>;

// The members' bytes stay in the private stage: the plan holds what their rows name.
pub(super) struct ReleasePlan {
    stage: Scratch,
    // Every file, the tracked manifest + the bag's name come from this commit: HEAD can move meanwhile.
    pub commit: String,
    pub payload: Vec<EMember>,
    pub tags: Files,
    pub manifest: Vec<u8>,
    // The tracked files that hold the manifest's rows, one a guideline (`release_parts`).
    pub parts: Files,
    pub rejected: Vec<String>,
    pub contested: Vec<String>,
    pub shipped: usize,
}
impl ReleasePlan {
    // The bytes of one payload member; its path carries the bag's `data/`.
    pub fn bytes(&self, m: &EMember) -> Result<Vec<u8>> {
        let path = String::from_utf8_lossy(&m.path);
        let staged = self
            .stage
            .0
            .join(path.strip_prefix("data/").unwrap_or(&path));
        let bytes = fs::read(staged).map_err(|_| error("no-input archive"))?;
        if bytes.len() as u64 != m.size {
            return Err(error("no-input archive"));
        }
        Ok(bytes)
    }
}

pub(super) struct Scratch(pub PathBuf);
impl Scratch {
    pub fn new() -> Result<Self> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        loop {
            let path = std::env::temp_dir().join(format!(
                "ckc-dist.{}.{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::DirBuilder::new().mode(0o700).create(&path) {
                Ok(()) => return Ok(Self(path)),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(e) => return Err(error(format!("scratch: {e}"))),
            }
        }
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).ok();
    }
}

fn error(detail: impl AsRef<str>) -> Failure {
    violation("dist", detail)
}
// id2 D2: every staged product carries main's identifier before any hash or export — a
// document the line `guideline_schema_version(2).`, a question the record tag `v2` —
// since staging copies HEAD's bytes without the codec (schema.pl, answers, traces exempt).
// Exactly one identifier line per product: a second line (an old one beside the current) is as
// foreign to a composition as a missing one.
fn schema_identifier(path: &str, bytes: &[u8]) -> Result {
    let parts: Vec<&str> = path.split('/').collect();
    // (identifier lines' prefix, the current form, whether it spans the whole line)
    let (family, marker, whole): (&[u8], &[u8], bool) = match parts.as_slice() {
        ["guidelines", _, "pl", f] if f.ends_with(".pl") => (
            b"guideline_schema_version(",
            b"guideline_schema_version(2).",
            true,
        ),
        ["guidelines", _, "queries", "pl", f] if f.ends_with(".pl") => {
            (b"'$guideline_query'(", b"'$guideline_query'(v2,", false)
        }
        _ => return Ok(()),
    };
    let current = |line: &[u8]| {
        if whole {
            line == marker
        } else {
            line.starts_with(marker)
        }
    };
    let mut lines = bytes
        .split(|b| *b == b'\n')
        .filter(|line| line.starts_with(family));
    if matches!((lines.next(), lines.next()), (Some(line), None) if current(line)) {
        Ok(())
    } else {
        Err(error(format!("schema-identifier {path}")))
    }
}
fn dgit(root: &Path, args: &[&str], detail: &str) -> Result<Vec<u8>> {
    let out = Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .map_err(|_| error(detail))?;
    if !out.status.success() {
        return Err(error(detail));
    }
    Ok(out.stdout)
}
fn file_at(root: &Path, commit: &str, path: &str) -> Result<Vec<u8>> {
    dgit(
        root,
        &["show", &format!("{commit}:{path}")],
        &format!("no-input {path}"),
    )
}
fn rendered_path(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| match *b {
            b'\\' => "\\\\".to_owned(),
            b'\n' => "\\n".to_owned(),
            b'\r' => "\\r".to_owned(),
            b'\t' => "\\t".to_owned(),
            32..=126 => char::from(*b).to_string(),
            _ => format!("\\x{b:02x}"),
        })
        .collect()
}
fn clean(s: &str) -> bool {
    s.chars().all(|c| c >= ' ' && c != '\u{7f}')
}
pub(super) fn path_text(bytes: &[u8]) -> Result<String> {
    let bad = || error(format!("member-path {}", rendered_path(bytes)));
    let s = std::str::from_utf8(bytes).map_err(|_| bad())?;
    if !clean(s)
        || s.contains('\\')
        || s.starts_with('/')
        || s.split('/').any(|s| matches!(s, "" | "." | ".."))
    {
        return Err(bad());
    }
    Ok(s.to_owned())
}
fn staged(stage: &Path, gid: &str, path: &str) -> Option<Vec<u8>> {
    let path = stage.join("guidelines").join(gid).join(path);
    path.is_file().then(|| fs::read(path).ok()).flatten()
}
fn rights(gid: &str, stage: &Path) -> Result<Rights> {
    let bad = |s: &str| error(format!("rights {gid} {s}"));
    let bytes = staged(stage, gid, "rights.tsv").ok_or_else(|| bad("missing"))?;
    let text = std::str::from_utf8(&bytes).map_err(|_| bad("utf8"))?;
    let (head, body) = text.split_once('\n').unwrap_or((text, ""));
    if head != "profile\tstatement\turl\tretrieved\tnote" {
        return Err(bad("header"));
    }
    if !text.contains('\n') || (!body.is_empty() && !body.ends_with('\n')) {
        return Err(bad("rows"));
    }
    let mut rows = Vec::new();
    for (i, line) in body
        .strip_suffix('\n')
        .into_iter()
        .flat_map(|s| s.split('\n'))
        .enumerate()
    {
        let fields: Vec<String> = line.split('\t').map(str::to_owned).collect();
        let fail_row = |s: &str| bad(&format!("{s}:{}", i + 1));
        if fields.len() != 5 {
            return Err(fail_row("fields"));
        }
        if !matches!(
            fields[0].as_str(),
            "redistributable" | "reconstructable" | "restricted"
        ) {
            return Err(fail_row("profile"));
        }
        if fields[1].is_empty() {
            return Err(fail_row("statement"));
        }
        if fields[2].is_empty() {
            return Err(fail_row("url"));
        }
        if !iso_day(&fields[3]) {
            return Err(fail_row("retrieved"));
        }
        if !fields.iter().all(|s| clean(s)) {
            return Err(fail_row("control"));
        }
        rows.push(fields);
    }
    if rows.is_empty() {
        return Err(bad("rows"));
    }
    Ok(rows)
}
fn review_docs(gid: &str, stage: &Path) -> BTreeMap<String, String> {
    let mut docs = BTreeMap::new();
    if let Some(text) =
        staged(stage, gid, "audit/review-manifest.tsv").and_then(|b| String::from_utf8(b).ok())
    {
        for line in text
            .split('\n')
            .filter(|s| !s.is_empty() && !s.starts_with('#'))
        {
            let fields: Vec<&str> = line.split('\t').collect();
            if fields.len() >= 2 {
                docs.insert(fields[0].to_owned(), fields[fields.len() - 1].to_owned());
            }
        }
    }
    docs
}
fn classes(gid: &str, stage: &Path, docs: &BTreeMap<String, String>) -> BTreeMap<String, String> {
    let mut seen = BTreeSet::new();
    let mut approved = BTreeSet::new();
    let mut rejected = BTreeSet::new();
    if let Some(text) =
        staged(stage, gid, "audit/adjudication.tsv").and_then(|b| String::from_utf8(b).ok())
    {
        for line in text
            .split('\n')
            .filter(|s| !s.is_empty() && !s.starts_with('#'))
        {
            let f: Vec<&str> = line.split('\t').collect();
            if f.len() == 7 && docs.contains_key(f[0]) {
                seen.insert(f[0].to_owned());
                if docs.get(f[0]).is_some_and(|d| d == f[1]) {
                    if f[3] == "approved" {
                        approved.insert(f[0].to_owned());
                    }
                    if f[3] == "rejected" {
                        rejected.insert(f[0].to_owned());
                    }
                }
            }
        }
    }
    docs.keys()
        .map(|id| {
            let class = if !seen.contains(id) {
                "unreviewed"
            } else {
                match (approved.contains(id), rejected.contains(id)) {
                    (true, true) => "contested",
                    (true, false) => "approved",
                    (false, true) => "rejected",
                    _ => "stale",
                }
            };
            (id.clone(), class.to_owned())
        })
        .collect()
}
fn schema(text: &str) -> Result<String> {
    let anchor = "## Compiled Prolog schema";
    let after = text
        .split_once(&format!("\n{anchor}"))
        .map(|(_, s)| s)
        .or_else(|| text.strip_prefix(anchor))
        .ok_or_else(|| error("no-input docs/REFERENCE.md schema section"))?;
    Ok(match after.split_once("\n## ") {
        Some((s, _)) => format!("{anchor}{s}\n"),
        None => format!("{anchor}{after}"),
    })
}
fn rights_line(gid: &str, row: &[String], open: &str, close: &str) -> String {
    format!(
        "- {gid} ({}): \"{}\" {open}{}, retrieved {}{close}{}\n",
        row[0],
        row[1],
        row[2],
        row[3],
        if row[4].is_empty() {
            String::new()
        } else {
            format!(" {}", row[4])
        }
    )
}
fn readme(
    gids: &BTreeSet<String>,
    rs: &BTreeMap<String, Rights>,
    counts: &BTreeMap<String, usize>,
    labels: &BTreeMap<String, String>,
    schema: &str,
) -> String {
    let mut text = "# cnl-ckc knowledge base export\n\nThis archive is a BagIt 1.0 bag. It holds the compiled clinical-guideline knowledge base from the cnl-ckc repository. The name of its root directory gives the source commit.\n\n## Verification\n\nRun `sha256sum -c manifest-sha256.txt tagmanifest-sha256.txt` from this directory. Each line must report OK.\n\n## Contents\n\n".to_owned();
    for gid in gids {
        let n = counts.get(gid).copied().unwrap_or(0);
        text += &match rs[gid][0][0].as_str() {
            "restricted" => format!("- {gid}: {n} documents held back (restricted rights).\n"),
            "reconstructable" => format!(
                "- {gid} (reconstructable): {n} documents. Source files are not included. Fetch each source URL in release-manifest.tsv and verify its digest.\n"
            ),
            _ => format!("- {gid} (redistributable): {n} documents.\n"),
        };
    }
    text += "\n## Review status\n\nEach shipped document has a label row in release-manifest.tsv. A label states what reviewers decided about the ACE document and its source passage. The replay command `certify` checks the Prolog of each document against its ACE.\n\n";
    for class in ["approved", "rejected", "contested", "stale", "unreviewed"] {
        text += &format!(
            "- {class}: {} documents.\n",
            labels.values().filter(|s| s.as_str() == class).count()
        );
    }
    text += "\n## Rights\n\n";
    for gid in gids {
        for row in &rs[gid] {
            text += &rights_line(gid, row, "Source: ", ".");
        }
    }
    text += "\n## Replay\n\nRun `compile`, `check` and `certify` in the source repository at the commit that this archive names. Run `load` in the root directory of this archive.\n\n- compile: ckc compile <guideline-id>\n- check: ckc check\n- certify: ckc certify <guideline-id>\n- load: swipl -q -f none -F none -s data/guidelines/schema.pl -s data/guidelines/<guideline-id>/pl/<docid>.pl\n\n";
    text + schema
}
pub(super) fn member(path: &str, bytes: &[u8]) -> EMember {
    EMember {
        path: path.as_bytes().to_vec(),
        sha: crate::trust::sha256_hex(bytes).into_bytes(),
        size: bytes.len() as u64,
    }
}

// The name of a commit's bag + the time of its members = the last commit that changed the tracked manifest.
// The manifest holds a digest of every file that the bag takes from the commit, and
// `release_parts::committed` refuses a manifest that does not fit them: a commit that changes a byte of
// the bag names another one.
pub(super) fn bag(root: &Path, commit: &str) -> Result<(String, i64)> {
    let lost = || error("no-input head");
    let format = "--format=%H %ct %P";
    let args = ["log", "-1", format, commit, "--", release_parts::DIR];
    let row = dgit(root, &args, "no-input head")?;
    let row = String::from_utf8_lossy(&row);
    let mut cells = row.split_whitespace();
    let last = cells.next().ok_or_else(lost)?;
    let time = cells.next().and_then(|t| t.parse().ok()).ok_or_else(lost)?;
    // Where a shallow clone ends, git shows a commit without its parents, as if it had changed every file.
    if cells.next().is_none() {
        let object = dgit(root, &["cat-file", "commit", last], "no-input head")?;
        let mut head = object
            .split(|b| *b == b'\n')
            .take_while(|line| !line.is_empty());
        if head.any(|line| line.starts_with(b"parent ")) {
            return Err(error(format!(
                "shallow-history {last}; fetch the rest: git fetch --unshallow"
            )));
        }
    }
    let short: String = last.chars().take(12).collect();
    Ok((format!("cnl-ckc-kb-g{short}"), time))
}

pub(super) fn derive(root: &Path) -> Result<ReleasePlan> {
    let head = ["rev-parse", "--verify", "HEAD^{commit}"];
    let commit = dgit(root, &head, "no-guidelines")?;
    let commit = String::from_utf8_lossy(commit.trim_ascii()).into_owned();
    let raw = dgit(
        root,
        &["ls-tree", "-r", "-z", &commit, "--", "guidelines"],
        "no-guidelines",
    )?;
    let mut inventory = Vec::new();
    for row in raw.split(|b| *b == 0).filter(|s| !s.is_empty()) {
        let Some(tab) = row.iter().position(|b| *b == b'\t') else {
            return Err(error("no-guidelines"));
        };
        let path = path_text(&row[tab + 1..])?;
        inventory.push((&row[..tab], path));
    }
    if inventory.is_empty() {
        return Err(error("no-guidelines"));
    }
    for (meta, path) in &inventory {
        let f: Vec<&[u8]> = meta.split(|b| *b == b' ').collect();
        if f.len() != 3 || !matches!(f[0], b"100644" | b"100755") || f[1] != b"blob" {
            return Err(error(format!("member-not-regular {path}")));
        }
    }
    // c1 D4: a guideline holding the pre-c1 table name is refused, never exported.
    if let Some((_, path)) = inventory
        .iter()
        .find(|(_, p)| p.ends_with("/temporal.tsv") && p.matches('/').count() == 2)
    {
        return Err(error(format!(
            "retired table name: {path} (rename to vocabulary.tsv)"
        )));
    }
    let mut gids = BTreeSet::new();
    for (_, path) in &inventory {
        let parts: Vec<&str> = path.split('/').collect();
        if parts.len() == 2 {
            // nt1 D10: the schema file ships with every archive, outside any guideline's rights
            if path == "guidelines/schema.pl" {
                continue;
            }
            return Err(error(format!("stray-root-member {path}")));
        }
        gids.insert(parts[1].to_owned());
    }
    let stage = Scratch::new()?;
    let tar = stage.0.join("archive.tar");
    let into = format!("--output={}", tar.display());
    dgit(
        root,
        &["archive", "--format=tar", &into, &commit, "guidelines"],
        "no-input archive",
    )?;
    let (timed, out) = process::walled(
        Command::new("tar")
            .args(["-x", "-f"])
            .arg(&tar)
            .arg("-C")
            .arg(&stage.0),
        None,
        process::WALL,
    )?;
    if timed || out.rc != 0 {
        return Err(error("no-input archive"));
    }
    fs::remove_file(&tar).map_err(|_| error("no-input archive"))?;
    // An archive attribute can leave a tracked file out or rewrite it: each member = the commit's blob.
    let archived = |path: &str| stage.0.join(path);
    if let Some((_, path)) = inventory.iter().find(|(_, p)| !archived(p).is_file()) {
        return Err(error(format!("member-not-archived {path}")));
    }
    let listed = inventory.iter().map(|(_, p)| show(&archived(p)) + "\n");
    let (timed, hashed) = process::walled(
        Command::new("git")
            .args(["hash-object", "--no-filters", "--stdin-paths"])
            .current_dir(root),
        Some(listed.collect::<String>().as_bytes()),
        process::WALL,
    )?;
    if timed || hashed.rc != 0 {
        return Err(error("no-input archive"));
    }
    let mut members = Vec::new();
    for ((meta, path), id) in inventory.iter().zip(hashed.out.split(|b| *b == b'\n')) {
        if !meta.ends_with(id) || id.is_empty() {
            return Err(error(format!("member-rewritten {path}")));
        }
        let bytes = fs::read(archived(path)).map_err(|_| error("no-input archive"))?;
        schema_identifier(path, &bytes)?;
        members.push(member(path, &bytes));
    }
    let compiler = file_at(root, &commit, "vendor/ape/prolog/ace_to_pl.pl")?;
    let lexicon = file_at(root, &commit, "vendor/clex/clex_lexicon.pl")?;
    let reference = file_at(root, &commit, "docs/REFERENCE.md")?;
    let notice = file_at(root, &commit, "NOTICE")?;
    let license = file_at(root, &commit, "LICENSE")?;
    let reference =
        std::str::from_utf8(&reference).map_err(|_| error("no-input docs/REFERENCE.md"))?;
    let mut notice = String::from_utf8(notice).map_err(|_| error("no-input docs/REFERENCE.md"))?;
    let schema = schema(reference)?;
    let mut rs = BTreeMap::new();
    for gid in &gids {
        rs.insert(gid.clone(), rights(gid, &stage.0)?);
    }
    let mut counts = BTreeMap::new();
    let mut labels = BTreeMap::new();
    let mut owners = BTreeMap::new();
    let mut shipped = 0;
    for gid in &gids {
        let docs = review_docs(gid, &stage.0);
        counts.insert(gid.clone(), docs.len());
        if rs[gid][0][0] != "restricted" {
            shipped += 1;
            // Labels key on the docid alone: a second guideline's document must never
            // replace the first one's verdict (`ckc check` refuses such a corpus too).
            for (id, class) in classes(gid, &stage.0, &docs) {
                if labels.insert(id.clone(), class).is_some() {
                    return Err(error(format!("docid {id} in two guidelines")));
                }
                owners.insert(id, gid.clone());
            }
        }
    }
    let readme = readme(&gids, &rs, &counts, &labels, &schema);
    if !notice.ends_with('\n') {
        notice.push('\n');
    }
    notice += "\nRights records for distributed sources:\n";
    for gid in &gids {
        for row in &rs[gid] {
            notice += &rights_line(gid, row, "(", ")");
        }
    }
    notice += "\nThe pl/ Prolog files in the payload are outputs that the vendored ACE compiler derived from the ace/ source documents.\n";
    let tags = Files::from([
        (
            "bagit.txt".to_owned(),
            b"BagIt-Version: 1.0\nTag-File-Character-Encoding: UTF-8\n".to_vec(),
        ),
        ("README-dist.md".to_owned(), readme.into_bytes()),
        ("NOTICE".to_owned(), notice.into_bytes()),
        ("LICENSE".to_owned(), license),
    ]);
    let tag_members = tags.iter().map(|(p, b)| member(p, b)).collect();
    let profiles = gids
        .iter()
        .map(|g| (g.as_bytes().to_vec(), rs[g][0][0].as_bytes().to_vec()))
        .collect();
    let urls = gids
        .iter()
        .map(|g| (g.as_bytes().to_vec(), rs[g][0][2].as_bytes().to_vec()))
        .collect();
    let label_rows = labels
        .iter()
        .map(|(a, b)| (a.as_bytes().to_vec(), b.as_bytes().to_vec()))
        .collect();
    let manifest = ckc_kernel::contract::release_manifest(
        crate::trust::sha256_hex(&compiler).as_bytes(),
        crate::trust::sha256_hex(&lexicon).as_bytes(),
        &members,
        &profiles,
        &urls,
        &label_rows,
        &tag_members,
    );
    let payload = members
        .into_iter()
        .filter(|m| {
            let p = String::from_utf8_lossy(&m.path);
            if p == "guidelines/schema.pl" {
                return true;
            }
            let gid = p.split('/').nth(1).unwrap_or("");
            let profile = &rs[gid][0][0];
            profile != "restricted"
                && !(profile == "reconstructable"
                    && p.starts_with(&format!("guidelines/{gid}/source/")))
        })
        .map(|mut m| {
            m.path.splice(..0, *b"data/");
            m
        })
        .collect();
    let verdicts = |class: &str| {
        labels
            .iter()
            .filter(|(_, c)| c.as_str() == class)
            .map(|(id, _)| id.clone())
            .collect()
    };
    Ok(ReleasePlan {
        stage,
        commit,
        payload,
        tags,
        parts: release_parts::cut(&manifest, &owners),
        manifest,
        rejected: verdicts("rejected"),
        contested: verdicts("contested"),
        shipped,
    })
}

pub(super) fn run() -> Result {
    let plan = derive(Path::new("."))?;
    release_parts::write(Path::new("."), &plan.parts)?;
    println!(
        "ckc: release-manifest {} guidelines {} members",
        plan.shipped,
        plan.payload.len() + plan.tags.len()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    // The release staging tree holds HEAD's guidelines, ledgers included (SEC F4).
    #[test]
    fn scratch_is_private() {
        let scratch = Scratch::new().unwrap();
        let mode = fs::metadata(&scratch.0).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o700, "{}", scratch.0.display());
    }
}
