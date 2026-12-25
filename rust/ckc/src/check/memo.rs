// The memo of deterministic child runs (contract inc): `CKC_MEMO` names a directory that keeps the
// stdout of each run that ended rc 0 with an empty stderr, under a key over every byte the run
// reads, + the bundle digests of each commit a review ledger records (`adjudication.rs`). It keeps
// outputs, never verdicts: a check judges a repeated output like a fresh one.
use super::common::*;
use super::process::Output;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime};

// Which run of its inputs a caller asks for. Two runs of equal inputs must agree, so a caller that
// compares them asks for the first and the second; a probe of a failure asks for a fresh one.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Sample {
    Fresh,
    First,
    Second,
}

// A sha256 over length-framed parts: no two lists of parts share their bytes.
pub(crate) struct Key(Sha256);
impl Key {
    pub fn new(kind: &str) -> Self {
        let mut key = Self(Sha256::new());
        key.part(b"ckc-memo 1");
        key.part(kind.as_bytes());
        key
    }
    pub fn part(&mut self, bytes: &[u8]) {
        self.0.update((bytes.len() as u64).to_le_bytes());
        self.0.update(bytes);
    }
    // A file's bytes; an unreadable one has no key, so its run is never repeated from the memo.
    pub fn file(&mut self, path: &Path) -> std::io::Result<()> {
        self.part(&fs::read(path)?);
        Ok(())
    }
    // Every file below `root`: its path there + its bytes, in path order.
    pub fn tree(&mut self, root: &Path) -> std::io::Result<()> {
        let mut dirs = vec![root.to_owned()];
        let mut files = BTreeMap::new();
        while let Some(dir) = dirs.pop() {
            for entry in fs::read_dir(dir)? {
                let path = entry?.path();
                if path.is_dir() {
                    dirs.push(path);
                } else {
                    let name = path.strip_prefix(root).unwrap_or(&path).to_owned();
                    files.insert(name, path);
                }
            }
        }
        self.part(&(files.len() as u64).to_le_bytes());
        for (name, path) in files {
            self.part(name.as_os_str().as_encoded_bytes());
            self.file(&path)?;
        }
        Ok(())
    }
    pub fn hex(self) -> String {
        self.0
            .finalize()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    }
}

#[derive(Clone)]
pub(crate) struct Memo(PathBuf);
impl Memo {
    pub fn open() -> Result<Option<Self>> {
        let Some(dir) = std::env::var_os("CKC_MEMO").filter(|v| !v.is_empty()) else {
            return Ok(None);
        };
        let dir = PathBuf::from(dir);
        if !dir.is_absolute() {
            return Err(fail(
                "memo",
                format!("CKC_MEMO is not an absolute path: {}", show(&dir)),
            ));
        }
        Ok(Some(Self(dir)))
    }
    fn entry(&self, key: &str) -> PathBuf {
        self.0.join(&key[..2]).join(&key[2..])
    }
    // The stdout of `key`'s runs + how many gave it. An entry that is damaged, or that another key
    // wrote, is no entry.
    fn load(&self, key: &str) -> Option<(u8, Vec<u8>)> {
        let path = self.entry(key);
        let mut bytes = fs::read(&path).ok()?;
        let end = bytes.iter().position(|b| *b == b'\n')?;
        let head = std::str::from_utf8(&bytes[..end]).ok()?;
        let (runs, digest) = head.split_once(' ')?;
        let runs = runs.parse().ok()?;
        let digest = digest.to_owned();
        bytes.drain(..=end);
        (seal(key, runs, &bytes) == digest).then_some((runs, bytes))
    }
    // A lost write costs a later run its reuse, nothing else.
    fn store(&self, key: &str, runs: u8, out: &[u8]) {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = self.entry(key);
        let part = path.with_extension(format!(
            "{}.{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let mut bytes = format!("{runs} {}\n", seal(key, runs, out)).into_bytes();
        bytes.extend_from_slice(out);
        let written = path
            .parent()
            .map_or(Ok(()), fs::create_dir_all)
            .and_then(|()| fs::write(&part, bytes))
            .and_then(|()| fs::rename(&part, &path));
        if written.is_err() {
            fs::remove_file(&part).ok();
        }
    }
    // The stdout of the `sample`-th run, if the memo holds that many. A used entry's mtime says when
    // it last served: the recipes drop the ones that no longer do.
    pub fn recall(&self, key: &str, sample: Sample) -> Option<Vec<u8>> {
        let wanted = match sample {
            Sample::Fresh => return None,
            Sample::First => 1,
            Sample::Second => 2,
        };
        let (_, out) = self.load(key).filter(|(runs, _)| *runs >= wanted)?;
        fs::File::open(self.entry(key))
            .and_then(|f| f.set_modified(SystemTime::now()))
            .ok();
        Some(out)
    }
    // Entries that no run used for 30 days answer inputs that are gone. The caller names the directory:
    // a name that neither `entry` nor `store` gives is not ours, + no link is followed.
    pub fn prune(&self) {
        let limit = SystemTime::now() - Duration::from_secs(30 * 86_400);
        let within = |dir: &Path| fs::read_dir(dir).into_iter().flatten().flatten();
        let hex = |name: &str, digits: usize| {
            name.len() == digits && name.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
        };
        let number = |s: &&str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
        // An entry, or the part file <key>.<process>.<count> of a write that never ended.
        let stored = |name: &str| match name.split('.').collect::<Vec<_>>()[..] {
            [key] => hex(key, 62),
            [key, process, count] => hex(key, 62) && [process, count].iter().all(number),
            _ => false,
        };
        let name = |entry: &fs::DirEntry| entry.file_name().into_string().unwrap_or_default();
        let shards =
            within(&self.0).filter(|d| hex(&name(d), 2) && d.file_type().is_ok_and(|t| t.is_dir()));
        for entry in shards.flat_map(|dir| within(&dir.path())) {
            if stored(&name(&entry))
                && entry.file_type().is_ok_and(|t| t.is_file())
                && entry
                    .metadata()
                    .and_then(|m| m.modified())
                    .is_ok_and(|t| t < limit)
            {
                fs::remove_file(entry.path()).ok();
            }
        }
    }
    // A finished run. Bytes that differ from the stored ones leave no entry: neither run is the
    // answer, and the caller that compares the two reports it.
    pub fn record(&self, key: &str, out: &[u8]) {
        match self.load(key) {
            None => self.store(key, 1, out),
            Some((runs, old)) if old == out => self.store(key, runs.saturating_add(1).min(2), out),
            Some(_) => {
                fs::remove_file(self.entry(key)).ok();
            }
        }
    }
}
fn seal(key: &str, runs: u8, out: &[u8]) -> String {
    let mut seal = Key::new("entry");
    seal.part(key.as_bytes());
    seal.part(&[runs]);
    seal.part(out);
    seal.hex()
}

// `run`, or its stored stdout. `key` = None where an input has no key. It is read again once the
// run ends: a file edited meanwhile belongs to neither key, so that run is not stored.
pub(super) fn through(
    memo: Option<&Memo>,
    key: impl Fn() -> Option<String>,
    sample: Sample,
    run: impl FnOnce() -> Result<(bool, Output)>,
) -> Result<(bool, Output)> {
    let memo = memo.filter(|_| sample != Sample::Fresh);
    let known = memo.and_then(|memo| Some((memo, key()?)));
    if let Some((memo, key)) = &known
        && let Some(out) = memo.recall(key, sample)
    {
        return Ok((
            false,
            Output {
                rc: 0,
                out,
                err: vec![],
            },
        ));
    }
    let (timed, output) = run()?;
    if let Some((memo, before)) = known
        && !timed
        && output.rc == 0
        && output.err.is_empty()
        && key().as_ref() == Some(&before)
    {
        memo.record(&before, &output.out);
    }
    Ok((timed, output))
}

// The program that runs `ckc v1`: this one.
fn own_digest() -> Option<&'static str> {
    static DIGEST: OnceLock<Option<String>> = OnceLock::new();
    DIGEST
        .get_or_init(|| {
            let exe = std::env::current_exe().ok()?;
            Some(crate::trust::sha256_hex(&fs::read(exe).ok()?))
        })
        .as_deref()
}
// The key of a guideline's bundle digests at a commit, whose id covers every byte they derive from.
pub(super) fn history_key(gid: &str, commit: &str) -> Option<String> {
    let mut key = Key::new("history");
    key.part(own_digest()?.as_bytes());
    key.part(gid.as_bytes());
    key.part(commit.as_bytes());
    Some(key.hex())
}
// One file a composition names: its path + its bytes.
pub(crate) type Cell<'a> = (&'a [u8], &'a [u8]);
// The key of a `ckc v1 <mode>` run over `rows` (a manifest's knowledge + payload cells, in order)
// and its further files. A cell enters by its file name, its bytes and which earlier cell has the
// same path (a manifest that names a path twice is refused), so a scratch directory's name does not.
pub(crate) fn composition_key(mode: &str, rows: &[[Cell; 2]], files: &[&Path]) -> Option<String> {
    let mut key = Key::new("v1");
    key.part(own_digest()?.as_bytes());
    key.part(mode.as_bytes());
    key.part(&(rows.len() as u64).to_le_bytes());
    let mut seen = BTreeMap::new();
    for (path, bytes) in rows.iter().flatten() {
        let next = seen.len() as u64;
        let first = *seen.entry(*path).or_insert(next);
        key.part(&first.to_le_bytes());
        key.part(path.rsplit(|b| *b == b'/').next().unwrap_or_default());
        key.part(bytes);
    }
    for path in files {
        key.part(name(path).as_bytes());
        key.file(path).ok()?;
    }
    Some(key.hex())
}
// The same key for a manifest on disk; None where the run would refuse it or a cell is no file.
pub(super) fn manifest_key(mode: &str, manifest: &Path, files: &[&Path]) -> Option<String> {
    use std::os::unix::ffi::OsStrExt;
    let path = manifest.as_os_str().as_bytes();
    let source = crate::v1_cli::read_src(path);
    let rows = ckc_kernel::contract::v1_manifest(path, &source).ok()?;
    let read = |path: &[u8]| match crate::v1_cli::read_src(path) {
        ckc_kernel::ESrc::Bytes(bytes) => Some(bytes),
        _ => None,
    };
    let cells = rows
        .iter()
        .map(|r| Some([read(&r.pl)?, read(&r.payload)?]))
        .collect::<Option<Vec<_>>>()?;
    let rows: Vec<[Cell; 2]> = rows
        .iter()
        .zip(&cells)
        .map(|(r, [pl, payload])| [(&*r.pl, &**pl), (&*r.payload, &**payload)])
        .collect();
    composition_key(mode, &rows, files)
}

#[cfg(test)]
mod tests {
    use super::*;

    // A commit's digests belong to one guideline at one commit.
    #[test]
    fn history_keys_differ_by_guideline_and_commit() {
        let keys = [("a", "bc"), ("ab", "c"), ("a", "c"), ("b", "bc")];
        let keys = keys.map(|(gid, commit)| history_key(gid, commit).unwrap());
        assert_eq!(std::collections::BTreeSet::from(keys).len(), 4);
    }

    #[test]
    fn only_old_entries_go() {
        let dir = std::env::temp_dir().join(format!("ckc-memo-prune-{}", std::process::id()));
        let memo = Memo(dir.join("memo"));
        let key = "01ab".repeat(16);
        memo.store(&key, 1, b"out");
        let entry = memo.entry(&key);
        let part = entry.with_extension("7.0");
        let shard = entry.parent().unwrap();
        let own = entry.file_name().unwrap();
        // Names that hold a key + more, each under a directory + a file name.
        let beside = ["txt", "7", "7.0.txt", "7.x"].map(|end| entry.with_extension(end));
        let shards = ["no", "01.notes", "0a1", "AB"].map(|d| dir.join("memo").join(d).join(own));
        let upper = shard.join(own.to_str().unwrap().to_uppercase());
        let linked = dir.join("elsewhere").join(own);
        let foreign: Vec<_> = [&beside[..], &shards, &[upper, linked]].concat();
        for file in foreign.iter().chain([&part]) {
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, "x").unwrap();
        }
        std::os::unix::fs::symlink(dir.join("elsewhere"), dir.join("memo/ab")).unwrap();
        let age = |file: &Path, days: u64| {
            let then = SystemTime::now() - Duration::from_secs(days * 86_400);
            let file = fs::File::options().append(true).open(file).unwrap();
            file.set_modified(then).unwrap();
        };
        let all = || foreign.iter().chain([&entry, &part]);
        let left = || all().filter(|f| f.exists()).cloned().collect::<Vec<_>>();
        all().for_each(|f| age(f, 29));
        memo.prune();
        assert_eq!(left().len(), foreign.len() + 2);
        all().for_each(|f| age(f, 31));
        memo.prune();
        assert_eq!(left(), foreign);
        fs::remove_dir_all(dir).unwrap();
    }
}
