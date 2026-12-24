use super::common::*;
use flate2::{Compression, GzBuilder};
use std::borrow::Cow;
use std::collections::BTreeSet;
use std::fs;
use std::io::{BufRead, Read, Write};
use std::path::Path;

fn error(detail: impl AsRef<str>) -> Failure {
    violation("dist", detail)
}
fn octal(field: &mut [u8], value: i128) -> Result {
    let digits = if value < 0 {
        format!("-{:o}", value.unsigned_abs())
    } else {
        format!("{value:o}")
    };
    if digits.len() >= field.len() {
        return Err(error("tar numeric field overflow"));
    }
    let end = field.len() - 1;
    field[..end].fill(b'0');
    field[end - digits.len()..end].copy_from_slice(digits.as_bytes());
    field[end] = 0;
    Ok(())
}
fn header(name: &[u8], size: usize, epoch: i64, kind: u8) -> Result<[u8; 512]> {
    let mut h = [0; 512];
    h[..name.len()].copy_from_slice(name);
    octal(&mut h[100..108], 0o644)?;
    octal(&mut h[108..116], 0)?;
    octal(&mut h[116..124], 0)?;
    octal(&mut h[124..136], size as i128)?;
    octal(&mut h[136..148], epoch as i128)?;
    h[148..156].fill(b' ');
    h[156] = kind;
    h[257..263].copy_from_slice(b"ustar\0");
    h[263..265].copy_from_slice(b"00");
    octal(&mut h[329..337], 0)?;
    octal(&mut h[337..345], 0)?;
    let checksum: i128 = h.iter().map(|b| i128::from(*b)).sum();
    octal(&mut h[148..155], checksum)?;
    Ok(h)
}
fn write(out: &mut impl Write, bytes: &[u8]) -> Result {
    out.write_all(bytes).map_err(|e| error(e.to_string()))
}
fn record(out: &mut impl Write, name: &[u8], bytes: &[u8], epoch: i64, kind: u8) -> Result<usize> {
    write(out, &header(name, bytes.len(), epoch, kind)?)?;
    write(out, bytes)?;
    let pad = (512 - bytes.len() % 512) % 512;
    write(out, &[0; 512][..pad])?;
    Ok(512 + bytes.len() + pad)
}

// One member's bytes at a time: the bag never stands in memory.
pub(super) fn build<'a, W: Write>(
    files: impl Iterator<Item = Result<(&'a str, Cow<'a, [u8]>)>>,
    epoch: i64,
    out: W,
) -> Result<W> {
    let mut out = GzBuilder::new()
        .mtime(0)
        .operating_system(255)
        .write(out, Compression::new(9));
    let mut total = 0;
    for file in files {
        let (name, data) = file?;
        let name = name.as_bytes();
        if name.len() > 100 {
            let mut long = name.to_vec();
            long.push(0);
            total += record(&mut out, b"././@LongLink", &long, 0, b'L')?;
        }
        total += record(&mut out, &name[..name.len().min(100)], &data, epoch, b'0')?;
    }
    write(&mut out, &[0; 1024])?;
    total += 1024;
    write(&mut out, &[0; 10240][..(10240 - total % 10240) % 10240])?;
    out.finish().map_err(|e| error(e.to_string()))
}

fn number(field: &[u8]) -> Result<usize> {
    let text = std::str::from_utf8(field).map_err(|_| error("archive invalid numeric field"))?;
    usize::from_str_radix(text.trim_matches([' ', '\0']), 8)
        .map_err(|_| error("archive invalid numeric field"))
}

// Reads `size` bytes, or fewer where the archive ends; a claimed size reserves no memory.
fn take(tar: &mut impl Read, size: usize) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    match tar.take(size as u64).read_to_end(&mut bytes) {
        Ok(_) => Ok(bytes),
        Err(e) => Err(error(format!("archive gzip: {e}"))),
    }
}

// Validate the emitted regular-file/LongLink subset while the bag materializes, one member at a time.
// The stream is read to its end, so a broken gzip trailer outranks every defect of the archive in it.
pub(super) fn extract(raw: impl BufRead, bag: &str, destination: &Path) -> Result<usize> {
    let mut tar = flate2::bufread::GzDecoder::new(raw);
    let members = members(&mut tar, bag, destination);
    std::io::copy(&mut tar, &mut std::io::sink())
        .map_err(|e| error(format!("archive gzip: {e}")))?;
    members
}
fn members(tar: &mut impl Read, bag: &str, destination: &Path) -> Result<usize> {
    let prefix = format!("{bag}/");
    let tags = [
        "bagit.txt",
        "manifest-sha256.txt",
        "tagmanifest-sha256.txt",
        "README-dist.md",
        "NOTICE",
        "LICENSE",
        "release-manifest.tsv",
    ];
    let mut long: Option<String> = None;
    let mut seen = BTreeSet::new();
    loop {
        let h = take(tar, 512)?;
        if h.len() < 512 {
            return Err(error("archive truncated header"));
        }
        if h.iter().all(|b| *b == 0) {
            if long.is_some() {
                return Err(error("archive long name without member"));
            }
            return Ok(seen.len());
        }
        let sum: usize = h
            .iter()
            .enumerate()
            .map(|(i, b)| usize::from(if (148..156).contains(&i) { b' ' } else { *b }))
            .sum();
        if number(&h[148..156])? != sum {
            return Err(error("archive header checksum mismatch"));
        }
        let size = number(&h[124..136])?;
        let body = take(tar, size)?;
        if body.len() < size {
            return Err(error("archive truncated member"));
        }
        let pad = (512 - size % 512) % 512;
        if take(tar, pad)?.len() < pad {
            return Err(error("archive truncated padding"));
        }
        if h[156] == b'L' {
            let name = body
                .strip_suffix(&[0])
                .ok_or_else(|| error("archive invalid long name"))?;
            long = Some(
                std::str::from_utf8(name)
                    .map_err(|_| error("archive invalid member name"))?
                    .to_owned(),
            );
            continue;
        }
        let name = match long.take() {
            Some(name) => name,
            None => std::str::from_utf8(h[..100].split(|b| *b == 0).next().unwrap_or_default())
                .map_err(|_| error("archive invalid member name"))?
                .to_owned(),
        };
        if h[156] != b'0' && h[156] != 0 {
            return Err(error(format!(
                "archive member is not a regular file: {name}"
            )));
        }
        super::pipeline_release::path_text(name.as_bytes())?;
        let relative = name
            .strip_prefix(&prefix)
            .ok_or_else(|| error(format!("archive member outside bag root: {name}")))?;
        if !tags.contains(&relative) && !relative.starts_with("data/guidelines/") {
            return Err(error(format!("archive member outside layout: {relative}")));
        }
        if !seen.insert(name.clone()) {
            return Err(error(format!("archive duplicate member: {name}")));
        }
        let target = destination.join(name);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|e| error(e.to_string()))?;
        }
        fs::write(target, body).map_err(|e| error(e.to_string()))?;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufReader, Cursor};
    use std::path::PathBuf;

    struct Dir(PathBuf);
    impl Dir {
        fn new(name: &str) -> Self {
            let path =
                std::env::temp_dir().join(format!("ckc-extract-{name}-{}", std::process::id()));
            fs::remove_dir_all(&path).ok();
            fs::create_dir(&path).unwrap();
            Self(path)
        }
    }
    impl Drop for Dir {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).ok();
        }
    }
    fn gzip(tar: &[u8]) -> Vec<u8> {
        let mut out = flate2::write::GzEncoder::new(Vec::new(), Compression::new(1));
        out.write_all(tar).unwrap();
        out.finish().unwrap()
    }
    fn refusal(raw: &[u8]) -> String {
        let dir = Dir::new("refusal");
        let e = extract(raw, "bag", &dir.0).unwrap_err();
        String::from_utf8(e.out).unwrap()
    }

    // The reader hands out the archive's last byte only once the first member stands on disk.
    struct Watch {
        raw: Cursor<Vec<u8>>,
        first: PathBuf,
        streamed: bool,
    }
    impl Read for Watch {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            let half = self.raw.get_ref().len() as u64 / 2;
            if self.raw.position() < half {
                self.streamed = self.first.is_file();
            }
            let n = buf.len().min(4096);
            self.raw.read(&mut buf[..n])
        }
    }
    #[test]
    fn members_reach_the_disk_while_the_archive_is_read() {
        let mut state = 1u32;
        let noise: Vec<u8> = (0..1 << 18)
            .map(|_| {
                state = state.wrapping_mul(1_103_515_245).wrapping_add(12345);
                (state >> 16) as u8
            })
            .collect();
        let files = [
            ("bag/LICENSE", b"text\n".as_slice()),
            ("bag/NOTICE", &noise),
        ];
        let raw = build(
            files.map(|(n, b)| Ok((n, Cow::Borrowed(b)))).into_iter(),
            0,
            Vec::new(),
        );
        let dir = Dir::new("stream");
        let mut watch = Watch {
            raw: Cursor::new(raw.unwrap()),
            first: dir.0.join("bag/LICENSE"),
            streamed: false,
        };
        assert!(watch.raw.get_ref().len() > 1 << 17);
        let members = extract(BufReader::with_capacity(4096, &mut watch), "bag", &dir.0);
        assert_eq!(members.unwrap(), 2);
        assert!(watch.streamed);
        assert_eq!(fs::read(dir.0.join("bag/NOTICE")).unwrap(), noise);
    }
    #[test]
    fn a_broken_stream_outranks_a_broken_archive() {
        let one = |body: &[u8]| {
            let mut tar = header(b"bag/NOTICE", body.len(), 0, b'0').unwrap().to_vec();
            tar.extend_from_slice(body);
            tar.resize(tar.len().next_multiple_of(512) + 1024, 0);
            tar
        };
        let tar = one(b"text");
        let raw = gzip(&tar);
        let dir = Dir::new("whole");
        assert_eq!(extract(raw.as_slice(), "bag", &dir.0).unwrap(), 1);
        // the trailer cut off, then its checksum changed, behind a whole archive + behind a broken one
        let mut bad = tar.clone();
        bad[0] ^= 1;
        for tar in [&tar, &bad] {
            let raw = gzip(tar);
            let mut sum = raw.clone();
            let at = sum.len() - 8;
            sum[at] ^= 1;
            for raw in [&raw[..raw.len() - 4], &sum] {
                let text = refusal(raw);
                assert!(text.starts_with("ckc: dist: archive gzip: "), "{text}");
            }
        }
        assert_eq!(
            refusal(&gzip(&bad)),
            "ckc: dist: archive header checksum mismatch\n"
        );
        for (keep, what) in [
            (100, "header"),
            (514, "member"),
            (900, "padding"),
            (1024, "header"),
        ] {
            let text = refusal(&gzip(&tar[..keep]));
            assert_eq!(
                text,
                format!("ckc: dist: archive truncated {what}\n"),
                "{keep}"
            );
        }
    }
}
