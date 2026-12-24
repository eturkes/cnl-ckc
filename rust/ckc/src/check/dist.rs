use super::common::*;
use super::{dist_archive, pipeline_release, release_parts};
use ckc_kernel::EMember;
use pipeline_release::{ReleasePlan, member};
use sha2::{Digest, Sha256};
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{BufRead, BufReader, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::{AtomicU64, Ordering};

fn error(detail: impl AsRef<str>) -> Failure {
    violation("dist", detail)
}
fn prepare(root: &Path) -> Result<ReleasePlan> {
    let plan = pipeline_release::derive(root)?;
    release_parts::committed(root, &plan.parts)?;
    if let Some(id) = plan.rejected.first() {
        return Err(error(format!("rejected-verdict {id}")));
    }
    if let Some(id) = plan.contested.first() {
        return Err(error(format!("contested-verdict {id}")));
    }
    Ok(plan)
}
// `<dir>/<target>.tmp.<pid>.<n>`. A killed run skips Drop ⇒ a later run that draws
// its pid finds its names taken and steps past them.
static NEXT: AtomicU64 = AtomicU64::new(0);
struct PendingFile(PathBuf);
impl PendingFile {
    fn create(dir: &Path, target: &str) -> Result<(Self, File)> {
        let pid = std::process::id();
        loop {
            let path = dir.join(format!(
                "{target}.tmp.{pid}.{}",
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            match OpenOptions::new().write(true).create_new(true).open(&path) {
                Ok(file) => return Ok((Self(path), file)),
                Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
                Err(e) => return Err(error(e.to_string())),
            }
        }
    }
    fn publish(self, target: &Path) -> Result {
        fs::rename(&self.0, target).map_err(|e| error(e.to_string()))
    }
}
impl Drop for PendingFile {
    fn drop(&mut self) {
        fs::remove_file(&self.0).ok();
    }
}
// The digest + length of the bytes that reached the file.
struct Counted {
    file: File,
    sha: Sha256,
    bytes: u64,
}
impl Write for Counted {
    fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
        let n = self.file.write(data)?;
        self.sha.update(&data[..n]);
        self.bytes += n as u64;
        Ok(n)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.file.flush()
    }
}
pub(super) fn same_bytes(a: &Path, b: &Path) -> std::io::Result<bool> {
    let (mut a, mut b) = (
        BufReader::new(File::open(a)?),
        BufReader::new(File::open(b)?),
    );
    loop {
        let (x, y) = (a.fill_buf()?, b.fill_buf()?);
        let n = x.len().min(y.len());
        if n == 0 {
            return Ok(x.len() == y.len());
        }
        if x[..n] != y[..n] {
            return Ok(false);
        }
        a.consume(n);
        b.consume(n);
    }
}
fn regular(path: &Path, what: &str, name: &str) -> Result {
    if path.is_symlink() {
        return Err(error(format!("dest {what} path is a symlink: {name}")));
    }
    if path.exists() && !path.is_file() {
        return Err(error(format!(
            "dest {what} path is not a regular file: {name}"
        )));
    }
    Ok(())
}
// `write` streams the archive into a pending file of the destination: its bytes never stand in memory.
fn publish(
    requested: &Path,
    name: &str,
    write: impl FnOnce(Counted) -> Result<Counted>,
) -> Result<(String, u64)> {
    // pathlib removes dot/empty components before checking the final symlink.
    let normalized: PathBuf = requested.components().collect();
    let dest = if normalized.as_os_str().is_empty() {
        Path::new(".")
    } else {
        &normalized
    };
    if dest.is_symlink() {
        return Err(error(format!(
            "dest destination is a symlink: {}",
            requested.display()
        )));
    }
    if dest.exists() {
        if !dest.is_dir() {
            return Err(error(format!(
                "dest destination is not a directory: {}",
                requested.display()
            )));
        }
    } else {
        fs::create_dir_all(dest).map_err(|e| error(e.to_string()))?;
    }
    let archive = dest.join(name);
    regular(&archive, "archive", name)?;
    let (pending, file) = PendingFile::create(dest, name)?;
    let done = write(Counted {
        file,
        sha: Sha256::new(),
        bytes: 0,
    })?;
    if archive.exists() && !same_bytes(&archive, &pending.0).map_err(|e| error(e.to_string()))? {
        return Err(error(format!("output-collision {name}")));
    }
    let sidecar_name = format!("{name}.sha256");
    let sidecar = dest.join(&sidecar_name);
    regular(&sidecar, "sidecar", &sidecar_name)?;
    pending.publish(&archive)?;
    let digest = crate::trust::hex(done.sha);
    let (pending, mut file) = PendingFile::create(dest, &sidecar_name)?;
    file.write_all(format!("{digest}  {name}\n").as_bytes())
        .map_err(|e| error(e.to_string()))?;
    pending.publish(&sidecar)?;
    Ok((digest, done.bytes))
}
struct Build {
    name: String,
    sha256: String,
    bytes: u64,
    shipped: usize,
    members: usize,
}
enum Body<'a> {
    Staged(&'a EMember),
    Tag(&'a [u8]),
}
fn build(root: &Path, dest: &Path) -> Result<Build> {
    let plan = prepare(root)?;
    let bag = format!(
        "cnl-ckc-kb-g{}",
        plan.head.chars().take(12).collect::<String>()
    );
    let digest = ckc_kernel::contract::dist_digest_lines(&plan.payload);
    let mut tags = plan.tags.clone();
    tags.insert("release-manifest.tsv".to_owned(), plan.manifest.clone());
    tags.insert("manifest-sha256.txt".to_owned(), digest);
    let tag_members = tags.iter().map(|(p, b)| member(p, b)).collect();
    let tagmanifest = ckc_kernel::contract::dist_tagmanifest_lines(&tag_members);
    tags.insert("tagmanifest-sha256.txt".to_owned(), tagmanifest);
    let staged = plan
        .payload
        .iter()
        .map(|m| (String::from_utf8_lossy(&m.path), Body::Staged(m)));
    let tags = tags.iter().map(|(p, b)| (p.into(), Body::Tag(b)));
    let files: BTreeMap<_, _> = staged
        .chain(tags)
        .map(|(p, body)| (format!("{bag}/{p}"), body))
        .collect();
    let name = format!("{bag}.tar.gz");
    let (sha256, bytes) = publish(dest, &name, |out| {
        let bodies = files.iter().map(|(name, body)| {
            let bytes = match body {
                Body::Staged(m) => Cow::Owned(plan.bytes(m)?),
                Body::Tag(b) => Cow::Borrowed(*b),
            };
            Ok((name.as_str(), bytes))
        });
        dist_archive::build(bodies, plan.epoch, out)
    })?;
    Ok(Build {
        name,
        sha256,
        bytes,
        shipped: plan.shipped,
        members: files.len(),
    })
}
fn refusal(e: Failure) -> ExitCode {
    let message = if e.err.is_empty() { &e.out } else { &e.err };
    let text = String::from_utf8_lossy(message);
    let text = text.trim_end_matches(['\r', '\n']);
    let detail = text.strip_prefix("ckc: dist: ").unwrap_or(text);
    eprintln!("dist: {}", detail.replace('\n', "\\n").replace('\r', "\\r"));
    ExitCode::from(1)
}
pub(crate) fn run(args: &[String]) -> ExitCode {
    if args.first().map(String::as_str) != Some("build") || args.len() > 2 {
        eprintln!("dist: usage: ckc dist build [<dest>]");
        return ExitCode::from(2);
    }
    let dest = args.get(1).map(String::as_str).unwrap_or("dist");
    match build(Path::new("."), Path::new(dest)) {
        Ok(built) => {
            println!(
                "dist: ok {} guidelines {} members {} bytes",
                built.shipped, built.members, built.bytes
            );
            println!("dist: sha256={} {}", built.sha256, built.name);
            ExitCode::SUCCESS
        }
        Err(e) => refusal(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Own-pid pending files a killed run left behind (either name form): publish steps
    // past them, renames its own, and leaves the leftovers untouched.
    #[test]
    fn publish_steps_past_taken_pending_names() {
        let dest = std::env::temp_dir().join(format!("ckc-dist-test.{}", std::process::id()));
        fs::remove_dir_all(&dest).ok();
        fs::create_dir(&dest).unwrap();
        let (pid, next) = (std::process::id(), NEXT.load(Ordering::Relaxed));
        let mut planted = vec![];
        for (target, end) in [("x.tar.gz", next + 6), ("x.tar.gz.sha256", next + 10)] {
            planted.push(format!("{target}.tmp.{pid}"));
            planted.extend((next..end).map(|n| format!("{target}.tmp.{pid}.{n}")));
        }
        for name in &planted {
            fs::write(dest.join(name), b"leftover").unwrap();
        }
        let archive = |mut out: Counted| out.write_all(b"archive").map(|()| out);
        let (digest, bytes) = publish(&dest, "x.tar.gz", |out| Ok(archive(out).unwrap())).unwrap();
        assert_eq!(
            (digest, bytes),
            (
                crate::trust::sha256_hex(b"archive"),
                b"archive".len() as u64
            )
        );
        assert_eq!(fs::read(dest.join("x.tar.gz")).unwrap(), b"archive");
        assert_eq!(
            fs::read(dest.join("x.tar.gz.sha256")).unwrap(),
            format!("{}  x.tar.gz\n", crate::trust::sha256_hex(b"archive")).into_bytes()
        );
        let mut left: Vec<_> = fs::read_dir(&dest)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .filter(|n| n.contains(".tmp."))
            .collect();
        left.sort();
        planted.sort();
        assert_eq!(left, planted);
        for name in &planted {
            assert_eq!(fs::read(dest.join(name)).unwrap(), b"leftover", "{name}");
        }
        fs::remove_dir_all(&dest).unwrap();
    }
}
