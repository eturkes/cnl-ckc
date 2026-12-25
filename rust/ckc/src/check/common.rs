use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

#[derive(Clone, Debug)]
pub(crate) struct Failure {
    pub rc: u8,
    pub out: Vec<u8>,
    pub err: Vec<u8>,
}
pub(crate) type Result<T = ()> = std::result::Result<T, Failure>;

fn message(category: &str, detail: impl AsRef<str>) -> Vec<u8> {
    format!(
        "ckc: {category}: {}\n",
        detail.as_ref().replace('\n', "\\n").replace('\r', "\\r")
    )
    .into_bytes()
}
pub(super) fn violation(category: &str, detail: impl AsRef<str>) -> Failure {
    Failure {
        rc: 1,
        out: message(category, detail),
        err: vec![],
    }
}
pub(super) fn fail(category: &str, detail: impl AsRef<str>) -> Failure {
    Failure {
        rc: 2,
        out: vec![],
        err: message(category, detail),
    }
}
pub(super) fn emit(result: Result) -> ExitCode {
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            crate::say(&e.out);
            std::io::stderr().write_all(&e.err).ok();
            ExitCode::from(e.rc)
        }
    }
}
pub(super) fn show(path: &Path) -> String {
    // pathlib preserves a double root, drops empty/dot components, and keeps .. .
    let raw = path.to_string_lossy();
    let prefix = if raw.starts_with("//") && !raw.starts_with("///") {
        "//"
    } else if raw.starts_with('/') {
        "/"
    } else {
        ""
    };
    let parts: Vec<_> = raw
        .split('/')
        .filter(|p| !p.is_empty() && *p != ".")
        .collect();
    let normalized = format!("{prefix}{}", parts.join("/"));
    if normalized.is_empty() {
        ".".to_owned()
    } else {
        normalized
    }
}
pub(super) fn name(path: &Path) -> String {
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}
pub(super) fn entries(path: &Path, category: &str) -> Result<Vec<PathBuf>> {
    let mut paths = fs::read_dir(path)
        .map_err(|_| violation(category, format!("unreadable {}", show(path))))?
        .map(|e| e.map(|e| e.path()))
        .collect::<std::io::Result<Vec<_>>>()
        .map_err(|_| violation(category, format!("unreadable {}", show(path))))?;
    paths.sort();
    Ok(paths)
}
pub(super) fn read(path: &Path, category: &str) -> Result<Vec<u8>> {
    fs::read(path).map_err(|_| violation(category, format!("unreadable {}", show(path))))
}
pub(super) fn corpus(path: &Path, category: &str) -> Result<Vec<u8>> {
    if path.is_symlink() {
        return Err(violation(category, format!("is a symlink: {}", show(path))));
    }
    if !path.is_file() {
        return Err(violation(category, format!("missing: {}", show(path))));
    }
    read(path, category)
}
pub(super) fn utf8(bytes: Vec<u8>, path: &Path, category: &str) -> Result<String> {
    let text = String::from_utf8(bytes)
        .map_err(|_| violation(category, format!("invalid_utf8 {}", show(path))))?;
    visible(&text, path, category).map(|()| text)
}
pub(super) fn visible(text: &str, path: &Path, category: &str) -> Result {
    let hidden = text.chars().find(|c| crate::display::control(*c));
    hidden.map_or(Ok(()), |c| {
        let detail = format!("hidden control U+{:04X} in {}", c as u32, show(path));
        Err(violation(category, detail))
    })
}
pub(super) fn text(path: &Path, category: &str) -> Result<String> {
    utf8(read(path, category)?, path, category)
}
pub(super) fn corpus_text(path: &Path, category: &str) -> Result<String> {
    utf8(corpus(path, category)?, path, category)
}
// YYYY-MM-DD that names a calendar day.
pub(super) fn iso_day(s: &str) -> bool {
    let b = s.as_bytes();
    let shape = |(i, c): (usize, &u8)| match i {
        4 | 7 => *c == b'-',
        _ => c.is_ascii_digit(),
    };
    if b.len() != 10 || !b.iter().enumerate().all(shape) {
        return false;
    }
    let number = |range: std::ops::Range<usize>| s[range].parse::<u32>().unwrap_or(0);
    let (y, m, d) = (number(0..4), number(5..7), number(8..10));
    let leap = y.is_multiple_of(4) && (!y.is_multiple_of(100) || y.is_multiple_of(400));
    let days = match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => 28 + u32::from(leap),
        _ => 0,
    };
    y > 0 && (1..=days).contains(&d)
}
pub(super) fn valid_docid(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 250
        && !s.starts_with('-')
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}
pub(super) fn git(args: &[&str]) -> Result<Vec<u8>> {
    let out = Command::new("git")
        .args(args)
        .output()
        .map_err(|_| fail("git", "not executable: git"))?;
    if !out.status.success() {
        let why = String::from_utf8_lossy(&out.stderr);
        return Err(fail(
            "git",
            format!(
                "{} failed: {}",
                args.join(" "),
                why.lines().next().unwrap_or("")
            ),
        ));
    }
    Ok(out.stdout)
}
pub(super) fn git_text(args: &[&str]) -> Result<String> {
    String::from_utf8(git(args)?).map_err(|_| fail("git", "invalid_utf8 output"))
}
