use sha2::{Digest, Sha256};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

pub static SERIAL: Mutex<()> = Mutex::new(());
static NEXT: AtomicUsize = AtomicUsize::new(0);
const INDICATORS: [(&str, usize); 24] = [
    ("guideline_schema_version", 1),
    ("guideline_document", 4),
    ("guideline_entity", 4),
    ("guideline_cardinality", 5),
    ("guideline_event", 3),
    ("guideline_arg", 4),
    ("guideline_pp", 4),
    ("guideline_property", 4),
    ("guideline_operator", 3),
    ("guideline_interval", 6),
    ("guideline_recurrence", 4),
    ("guideline_frequency", 5),
    ("guideline_order", 4),
    ("guideline_recurrence_window", 7),
    ("guideline_range", 3),
    ("guideline_grade", 5),
    ("guideline_preference", 4),
    ("guideline_qualifier", 4),
    ("guideline_unit", 3),
    ("guideline_exclusion", 1),
    ("guideline_supersession", 4),
    ("guideline_evaluation_date", 1),
    ("guideline_judgment", 3),
    ("guideline_extent", 2),
];

pub fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}
pub fn bin() -> PathBuf {
    std::env::var_os("CKC_IMP_DEONTIC_TEST_BIN")
        .map(PathBuf::from)
        .unwrap_or_else(|| root().join("rust/target/release/ckc"))
}
pub fn text(path: &Path) -> &str {
    path.to_str().unwrap()
}
pub fn quote(raw: &str) -> String {
    format!("'{}'", raw.replace('\\', "\\\\").replace('\'', "\\'"))
}
fn atom(raw: &str) -> String {
    if raw.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
        && raw.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
    {
        raw.to_owned()
    } else {
        quote(raw)
    }
}
pub fn sha(raw: &str) -> String {
    Sha256::digest(raw.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
pub fn write(path: &Path, raw: impl AsRef<[u8]>) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, raw).unwrap();
}
pub struct Scratch(pub PathBuf);
impl Scratch {
    pub fn new(label: &str) -> Self {
        let path = root().join(format!(
            "rust/target/imp-acceptance-deontic/{}-{}-{label}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        assert!(!path.exists(), "scratch collision: {}", path.display());
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }
    pub fn file(&self, name: &str, raw: impl AsRef<[u8]>) -> PathBuf {
        let path = self.0.join(name);
        write(&path, raw);
        path
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
pub fn run(program: &Path, cwd: &Path, args: &[&str], input: &str) -> Output {
    let start = Instant::now();
    let mut child = Command::new("timeout")
        .args(["--kill-after=5", "180"])
        .arg(program)
        .args(args)
        .current_dir(cwd)
        .env("LANG", "C.UTF-8")
        .env("LC_ALL", "C.UTF-8")
        .env("CKC_JOBS", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
    let out = child.wait_with_output().unwrap();
    println!(
        "IMP-DEONTIC command={} {:?}; rc={:?}; stdout={:?}; stderr={:?}; time={:.3}s",
        program.file_name().unwrap().to_string_lossy(),
        args,
        out.status.code(),
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr),
        start.elapsed().as_secs_f64()
    );
    out
}
pub fn native(cwd: &Path, args: &[&str]) -> Output {
    run(&bin(), cwd, args, "")
}
pub fn ok<'a>(out: &'a Output, label: &str) -> &'a str {
    assert_eq!(
        out.status.code(),
        Some(0),
        "{label}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        out.stderr.is_empty(),
        "{label}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    std::str::from_utf8(&out.stdout).unwrap()
}
// Public codec shape only: follow the corpus identifier so ID2 cannot mask a TA assertion.
pub fn version() -> String {
    let doc = fs::read_to_string(
        root().join("guidelines/cdc-2022-opioid/pl/cdc2022-opioid-rec01-imp01.pl"),
    )
    .unwrap();
    doc.lines()
        .find_map(|line| {
            line.strip_prefix("guideline_schema_version(")
                .and_then(|s| s.strip_suffix(")."))
        })
        .unwrap()
        .to_owned()
}
pub fn raw_document(id: &str, clauses: &str) -> String {
    let ace: String = clauses
        .lines()
        .filter_map(|line| {
            line.strip_prefix("% S")
                .and_then(|s| s.split_once(": "))
                .map(|(_, line)| format!("{line}\n"))
        })
        .collect();
    let declarations: String = INDICATORS
        .iter()
        .map(|(p, a)| format!(":- multifile({p}/{a}).\n:- discontiguous({p}/{a}).\n"))
        .collect();
    let body: String = clauses
        .lines()
        .map(|line| {
            if line.starts_with("guideline_") {
                format!("{}\n", super::singletons::anonymize(&canonical(line)))
            } else {
                format!("{line}\n")
            }
        })
        .collect();
    format!(
        "% {id}.pl compiled from ACE by ace_to_pl; regenerate via ckc compile; do not edit.\n{declarations}guideline_schema_version({}).\nguideline_document({id},ace_sha256({}),ulex(none),vocabulary(none)).\n{body}",
        version(),
        atom(&sha(&ace))
    )
}
fn canonical(line: &str) -> String {
    let (mut quoted, mut escaped) = (false, false);
    let mut vars = Vec::new();
    line.chars()
        .map(|ch| {
            if escaped {
                escaped = false;
                ch
            } else if quoted && ch == '\\' {
                escaped = true;
                ch
            } else if ch == '\'' {
                quoted = !quoted;
                ch
            } else if !quoted && ch.is_ascii_uppercase() {
                let at = vars.iter().position(|v| *v == ch).unwrap_or_else(|| {
                    vars.push(ch);
                    vars.len() - 1
                });
                char::from(b'A' + u8::try_from(at).unwrap())
            } else {
                ch
            }
        })
        .collect()
}
