use super::common::*;
use super::fresh;
use ckc_kernel::EBundle;
use std::ffi::OsStr;
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::path::{Component, Path, PathBuf};
use std::process::Command;

const ARCHIVE_ERROR: &str = "ui: corpus: cannot read the committed guideline files";

// The guidelines a request or a render may read: ids in byte order, + where their files stand —
// the commit HEAD names, or, without git, the working files as they are.
pub(super) struct Corpus {
    pub root: PathBuf,
    pub commit: String,
    pub ids: Vec<String>,
}
// One guideline's files, for as long as they are read.
pub(super) struct Stage {
    pub dir: PathBuf,
    _snapshot: Option<Scratch>,
}
impl Corpus {
    pub fn worktree(root: &Path) -> Result<Self> {
        let guidelines = root.join("guidelines");
        if guidelines.is_symlink() || !guidelines.is_dir() {
            return Err("ui: viewmodel: missing guidelines directory".into());
        }
        let ids = entries(&guidelines)?
            .iter()
            .filter(|path| !path.is_symlink() && path.is_dir())
            .map(|path| name(path))
            .collect();
        Ok(Self {
            root: root.to_path_buf(),
            commit: String::new(),
            ids,
        })
    }
    pub fn committed(root: &Path) -> Result<Self> {
        let top = Command::new("git")
            .args(["rev-parse", "--show-toplevel"])
            .current_dir(root)
            .output()
            .map_err(|_| ARCHIVE_ERROR.to_string())?;
        if !top.status.success() {
            return Self::worktree(root);
        }
        let absolute = root.canonicalize().map_err(|_| ARCHIVE_ERROR.to_string())?;
        // The path's own bytes: only git's line end is not the name's.
        let reported = top.stdout.strip_suffix(b"\n").unwrap_or(&top.stdout);
        let reported = PathBuf::from(OsStr::from_bytes(reported));
        if reported.canonicalize().ok().as_ref() != Some(&absolute) {
            return Self::worktree(root);
        }
        let head = git(&absolute, &["rev-parse", "HEAD"]);
        let Some(commit) = head
            .map(|b| text(&b).trim().to_owned())
            .filter(|s| valid_hex(s, 40))
        else {
            return Self::worktree(root);
        };
        // A tree = a guideline; a regular file belongs to no page; a link of either kind could
        // hide a guideline, so it refuses the site.
        let list = git(
            &absolute,
            &["ls-tree", "-z", &format!("{commit}:guidelines")],
        )
        .ok_or(ARCHIVE_ERROR)?;
        let mut ids = Vec::new();
        for entry in list.split(|b| *b == 0).filter(|e| !e.is_empty()) {
            let (meta, name) = entry
                .iter()
                .position(|b| *b == b'\t')
                .map(|split| (&entry[..split], &entry[split + 1..]))
                .ok_or(ARCHIVE_ERROR)?;
            let name = std::str::from_utf8(name).map_err(|_| ARCHIVE_ERROR)?;
            if meta.starts_with(b"040000 tree ") {
                ids.push(name.to_owned());
            } else if !regular(meta) {
                return Err(ARCHIVE_ERROR.into());
            }
        }
        // Git sorts a tree as if its name ended in `/`: `a-2` before `a`.
        ids.sort();
        Ok(Self {
            root: absolute,
            commit,
            ids,
        })
    }
    // The guideline's files at the commit, the working tree's ledger over them.
    pub fn stage(&self, gid: &str) -> Result<Stage> {
        if self.commit.is_empty() {
            return Ok(Stage {
                dir: self.root.join("guidelines").join(gid),
                _snapshot: None,
            });
        }
        // An id outside the grammar is refused by the intake; git would read it as a pattern.
        if !valid_id(gid) {
            return Err(format!("ui: viewmodel: {gid} invalid guideline id"));
        }
        let snapshot = Scratch::new()?;
        let path = format!("guidelines/{gid}");
        let dir = extract(&self.root, &self.commit, &path, &snapshot.0)?.join(&path);
        let committed = dir.join("audit/adjudication.tsv");
        let live = self.root.join(&path).join("audit/adjudication.tsv");
        if live.is_symlink() || (live.exists() && !live.is_file()) {
            // The intake refuses it: a directory stands in the snapshot for whatever it is.
            fs::remove_file(&committed).ok();
            fs::create_dir_all(committed).map_err(|_| ARCHIVE_ERROR)?;
        } else if live.is_file() {
            let bytes = fs::read(live).map_err(|_| ARCHIVE_ERROR)?;
            fs::create_dir_all(committed.parent().ok_or(ARCHIVE_ERROR)?)
                .map_err(|_| ARCHIVE_ERROR)?;
            fs::write(committed, bytes).map_err(|_| ARCHIVE_ERROR)?;
        } else if committed.is_file() {
            fs::remove_file(committed).map_err(|_| ARCHIVE_ERROR)?;
        }
        Ok(Stage {
            dir,
            _snapshot: Some(snapshot),
        })
    }
    // Bundle v3 of one guideline at a posted commit. The id passed the kernel's
    // 40-lowercase-hex parse (no leading `-`); the commit must exist and be the
    // snapshot commit or its ancestor. None = no attestation (fail-closed).
    pub fn derive_at(&self, commit: &str, gid: &str) -> Option<Vec<EBundle>> {
        if self.commit.is_empty() || !valid_hex(commit, 40) {
            return None;
        }
        let object = format!("{commit}^{{commit}}");
        git(&self.root, &["cat-file", "-e", &object])?;
        git(
            &self.root,
            &["merge-base", "--is-ancestor", commit, &self.commit],
        )?;
        let scratch = Scratch::new().ok()?;
        let path = format!("guidelines/{gid}");
        let dest = extract(&self.root, commit, &path, &scratch.0).ok()?;
        fresh::derive(&dest.join(&path)).ok()
    }
}
fn regular(meta: &[u8]) -> bool {
    meta.starts_with(b"100644 blob ") || meta.starts_with(b"100755 blob ")
}
// Git owns tar serialization; preflight its immutable tree before extraction.
fn extract(repo: &Path, commit: &str, path: &str, scratch: &Path) -> Result<PathBuf> {
    let dest = scratch.join("corpus");
    fs::create_dir(&dest).map_err(|_| ARCHIVE_ERROR.to_string())?;
    let tree = git(repo, &["ls-tree", "-r", "-z", commit, "--", path]).ok_or(ARCHIVE_ERROR)?;
    for entry in tree.split(|b| *b == 0).filter(|e| !e.is_empty()) {
        let Some(split) = entry.iter().position(|b| *b == b'\t') else {
            return Err(ARCHIVE_ERROR.into());
        };
        let (meta, path) = (&entry[..split], &entry[split + 1..]);
        let path = std::str::from_utf8(path).map_err(|_| ARCHIVE_ERROR)?;
        if !regular(meta)
            || Path::new(path).is_absolute()
            || Path::new(path)
                .components()
                .any(|p| matches!(p, Component::ParentDir))
            || !path.starts_with("guidelines/")
        {
            return Err(ARCHIVE_ERROR.into());
        }
    }
    let archive = scratch.join("committed.tar");
    let out = Command::new("git")
        .args(["archive", "--format=tar", "-o"])
        .arg(&archive)
        .args([commit, path])
        .current_dir(repo)
        .output()
        .map_err(|_| ARCHIVE_ERROR.to_string())?;
    if !out.status.success() {
        return Err(ARCHIVE_ERROR.into());
    }
    let out = Command::new("tar")
        .args([
            "--extract",
            "--no-same-owner",
            "--no-same-permissions",
            "--file",
        ])
        .arg(&archive)
        .arg("--directory")
        .arg(&dest)
        .output()
        .map_err(|_| ARCHIVE_ERROR.to_string())?;
    if !out.status.success() {
        return Err(ARCHIVE_ERROR.into());
    }
    Ok(dest)
}
fn git(root: &Path, args: &[&str]) -> Option<Vec<u8>> {
    Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .ok()
        .filter(|out| out.status.success())
        .map(|out| out.stdout)
}
