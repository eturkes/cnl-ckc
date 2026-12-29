// M5.2 v1 suite (.agent/archive/contracts/harness.md H4): tests/v1/cases.tsv rows =
// 230 primary targets + 135 supplemental probes (+ the m7t-/q12- schema rows,
// the dq4-/q15-/q17-/q18- reject-offset rows + the sec2- comment-payload rows, each counted apart).
// Every case materializes
// under one private root at its recording layout (.scratch/m5u2/suite/cases/
// <case>/…, `.in` dropped, `.tpl.in` expanded, `.link.in` = a symlink to the path
// it holds), so argv and path-bearing
// diagnostics keep their recorded bytes; `ckc v1 <mode> <args>` runs with cwd =
// that root and must reproduce rc, stdout and stderr exactly.
// Every materialized input has a reader (`unread`), so a case's file never stands without a run.
// CKC_V1_TEST_BIN selects a prebuilt executable (red replay).
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

const LAYOUT: &str = ".scratch/m5u2/suite/cases";

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

struct Scratch(PathBuf);
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn digest_hex(bytes: &[u8]) -> String {
    use sha2::Digest;
    sha2::Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

// Balanced `','/2` tree over `first` + (n-1) × `leaf`, paired left to right per layer.
fn comma_tree(n: usize, first: &[u8], leaf: &[u8]) -> Vec<u8> {
    let mut layer: Vec<Vec<u8>> = std::iter::once(first.to_vec())
        .chain(std::iter::repeat_n(leaf.to_vec(), n - 1))
        .collect();
    while layer.len() > 1 {
        layer = layer
            .chunks(2)
            .map(|pair| match pair {
                [a, b] => [b"','(".as_slice(), a, b",", b, b")"].concat(),
                [a] => a.clone(),
                _ => unreachable!(),
            })
            .collect();
    }
    layer.pop().unwrap()
}

// Template lines: `@@sha256 <hex>` first; `@@run <lo> <hi> <text>` = one line per
// i in lo..=hi with `@i@` → i and `@j@` → i+1; `@@tree <n>\t<first>\t<leaf>\t
// <prefix>\t<suffix>` = prefix + comma_tree + suffix; any other line is literal.
fn expand(template: &[u8], label: &str) -> Vec<u8> {
    let text = std::str::from_utf8(template).unwrap();
    let mut lines = text.strip_suffix('\n').unwrap().split('\n');
    let pin = lines.next().unwrap().strip_prefix("@@sha256 ").unwrap();
    let mut out = Vec::new();
    for line in lines {
        if let Some(run) = line.strip_prefix("@@run ") {
            let mut parts = run.splitn(3, ' ');
            let lo: usize = parts.next().unwrap().parse().unwrap();
            let hi: usize = parts.next().unwrap().parse().unwrap();
            let body = parts.next().unwrap();
            for i in lo..=hi {
                out.extend_from_slice(
                    body.replace("@i@", &i.to_string())
                        .replace("@j@", &(i + 1).to_string())
                        .as_bytes(),
                );
                out.push(b'\n');
            }
        } else if let Some(tree) = line.strip_prefix("@@tree ") {
            let f: Vec<&str> = tree.split('\t').collect();
            out.extend_from_slice(f[3].as_bytes());
            out.extend(comma_tree(
                f[0].parse().unwrap(),
                f[1].as_bytes(),
                f[2].as_bytes(),
            ));
            out.extend_from_slice(f[4].as_bytes());
            out.push(b'\n');
        } else {
            assert!(!line.starts_with("@@"), "{label}: unknown directive");
            out.extend_from_slice(line.as_bytes());
            out.push(b'\n');
        }
    }
    assert_eq!(digest_hex(&out), pin, "{label}: template expansion sha256");
    out
}

fn materialize(from: &Path, to: &Path, top: bool) {
    for entry in fs::read_dir(from).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_str().unwrap().to_owned();
        if path.is_dir() {
            if !(top && name == "expect") {
                materialize(&path, &to.join(&name), false);
            }
            continue;
        }
        fs::create_dir_all(to).unwrap();
        let bytes = fs::read(&path).unwrap();
        if let Some(stem) = name.strip_suffix(".tpl.in") {
            fs::write(to.join(stem), expand(&bytes, &path.display().to_string())).unwrap();
        } else if let Some(stem) = name.strip_suffix(".link.in") {
            let target = std::str::from_utf8(&bytes).unwrap().trim_end();
            std::os::unix::fs::symlink(target, to.join(stem)).unwrap();
        } else {
            fs::write(to.join(name.strip_suffix(".in").unwrap()), bytes).unwrap();
        }
    }
}

fn inputs(dir: &Path, under: &str, found: &mut Vec<String>) {
    for entry in fs::read_dir(dir).unwrap() {
        let entry = entry.unwrap();
        let name = format!("{under}{}", entry.file_name().to_str().unwrap());
        if entry.file_type().unwrap().is_dir() {
            inputs(&entry.path(), &format!("{name}/"), found);
        } else {
            found.push(name);
        }
    }
}

// A read file states a path where it stands as a whole cell, line or quoted word.
fn states(text: &str, path: &str) -> bool {
    let edge = |c: Option<char>| c.is_none_or(|c| c.is_whitespace() || "'\"(),".contains(c));
    text.match_indices(path).any(|(at, _)| {
        edge(text[..at].chars().next_back()) && edge(text[at + path.len()..].chars().next())
    })
}
// The inputs of a materialized case that no run can read. A reader = an argument of a row, a
// symlink's target or a path that a read file states. `input.txt` = the case's description;
// `comparator_matrix` + suite `q18_fixed_name_census` (refuses any stray file of its case) read theirs.
fn unread(dir: &Path, case: &str, args: &[&str]) -> Vec<String> {
    let mut left = Vec::new();
    inputs(dir, "", &mut left);
    left.retain(|name| {
        name != "input.txt"
            && (case, name.as_str()) != ("s4-r16-001", "comparator-matrix.tsv")
            && (case != "q18-k1-001" || name == "input.pl")
    });
    let (mut read, mut left): (Vec<_>, Vec<_>) = left
        .into_iter()
        .partition(|name| args.contains(&name.as_str()));
    while let Some(name) = read.pop() {
        let path = dir.join(&name);
        let target = fs::read_link(&path).ok().and_then(|to| {
            let to = path.parent()?.join(to);
            Some(to.parent()?.canonicalize().ok()?.join(to.file_name()?))
        });
        let text = String::from_utf8_lossy(&fs::read(&path).unwrap()).into_owned();
        let reads = |other: &String| {
            target.as_ref() == Some(&dir.canonicalize().unwrap().join(other))
                || states(&text, &format!("{LAYOUT}/{case}/{other}"))
        };
        let (stated, rest) = left.into_iter().partition(reads);
        read.extend::<Vec<_>>(stated);
        left = rest;
    }
    left
}

struct Row {
    case: String,
    probe: String,
    mode: String,
    rc: i32,
    stderr_lines: Option<usize>,
    args: Vec<String>,
}

// Run with a 120 s cap (the harness guard; runtime bounds = review R-13).
fn run(program: &Path, cwd: &Path, row: &Row) -> Result<(i32, Vec<u8>, Vec<u8>), String> {
    let mut child = Command::new(program)
        .arg("v1")
        .arg(&row.mode)
        .args(
            row.args
                .iter()
                .map(|a| format!("{LAYOUT}/{}/{a}", row.case)),
        )
        .current_dir(cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdout = child.stdout.take().unwrap();
    let mut stderr = child.stderr.take().unwrap();
    let out = std::thread::spawn(move || {
        let mut buf = Vec::new();
        stdout.read_to_end(&mut buf).unwrap();
        buf
    });
    let err = std::thread::spawn(move || {
        let mut buf = Vec::new();
        stderr.read_to_end(&mut buf).unwrap();
        buf
    });
    let deadline = Instant::now() + Duration::from_secs(120);
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if Instant::now() > deadline {
            let _ = child.kill();
            let _ = child.wait();
            return Err("timeout 120 s".into());
        }
        std::thread::sleep(Duration::from_millis(5));
    };
    Ok((
        status.code().unwrap_or(-1),
        out.join().unwrap(),
        err.join().unwrap(),
    ))
}

#[test]
fn v1_suite() {
    let program = std::env::var_os("CKC_V1_TEST_BIN")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_BIN_EXE_ckc")));
    let suite = root().join("tests/v1");
    let scratch = Scratch(root().join(format!("rust/target/v1-suite/{}", std::process::id())));
    let _ = fs::remove_dir_all(&scratch.0);
    let rows: Vec<Row> = fs::read_to_string(suite.join("cases.tsv"))
        .unwrap()
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            Row {
                case: f[0].into(),
                probe: f[1].into(),
                mode: f[2].into(),
                rc: f[3].parse().unwrap(),
                stderr_lines: (f[4] != "-").then(|| f[4].parse().unwrap()),
                args: f[5]
                    .split(' ')
                    .filter(|a| !a.is_empty())
                    .map(str::to_owned)
                    .collect(),
            }
        })
        .collect();
    let census = |prefix: &str| {
        let family: Vec<_> = rows
            .iter()
            .filter(|r| match prefix {
                "" => {
                    !r.case.starts_with("m7t-")
                        && !r.case.starts_with("dq4-")
                        && !r.case.starts_with("q12-")
                        && !r.case.starts_with("q15-")
                        && !r.case.starts_with("q17-")
                        && !r.case.starts_with("q18-")
                        && !r.case.starts_with("eso-")
                        && !r.case.starts_with("sec2-")
                }
                p => r.case.starts_with(p),
            })
            .collect();
        let primary = family.iter().filter(|r| r.probe == "target").count();
        (primary, family.len() - primary)
    };
    assert_eq!(census(""), (230, 135), "tests/v1 legacy row census");
    assert_eq!(census("m7t-"), (31, 12), "tests/v1 M7T row census");
    assert_eq!(census("dq4-"), (7, 0), "tests/v1 reject-offset row census");
    assert_eq!(census("q12-"), (53, 38), "tests/v1 q12 row census");
    assert_eq!(census("q15-"), (4, 0), "tests/v1 q15 row census");
    assert_eq!(census("q17-"), (3, 0), "tests/v1 q17 row census");
    assert_eq!(census("q18-"), (39, 0), "tests/v1 q18 row census");
    assert_eq!(census("eso-"), (30, 89), "tests/v1 ESO row census");
    assert_eq!(
        census("sec2-"),
        (16, 0),
        "tests/v1 comment-payload row census"
    );
    // The pins on disk name the rows: a row repeated or dropped leaves its pin without a run.
    let mut named: Vec<_> = rows
        .iter()
        .map(|r| (r.case.clone(), r.probe.clone()))
        .collect();
    named.sort();
    let mut pins = Vec::new();
    for case in fs::read_dir(&suite).unwrap().map(|e| e.unwrap()) {
        if case.path().is_dir() {
            for pin in fs::read_dir(case.path().join("expect")).unwrap() {
                let pin = pin.unwrap().file_name().into_string().unwrap();
                if let Some(probe) = pin.strip_suffix(".stdout") {
                    pins.push((case.file_name().into_string().unwrap(), probe.to_owned()));
                }
            }
        }
    }
    pins.sort();
    assert_eq!(named, pins);
    let mut cases: Vec<&str> = rows.iter().map(|r| r.case.as_str()).collect();
    cases.dedup();
    let unread_of = |case: &str| {
        let args: Vec<&str> = rows
            .iter()
            .filter(|r| r.case == case)
            .flat_map(|r| r.args.iter().map(String::as_str))
            .collect();
        unread(&scratch.0.join(LAYOUT).join(case), case, &args)
    };
    let mut stray = Vec::new();
    for case in &cases {
        materialize(&suite.join(case), &scratch.0.join(LAYOUT).join(case), true);
        stray.extend(unread_of(case).into_iter().map(|n| format!("{case}/{n}")));
    }
    assert!(
        stray.is_empty(),
        "tests/v1 inputs without a reader:\n{}",
        stray.join("\n")
    );
    // Planted: a name that ends in a read one's name, which stands in no row or read file; then a read
    // link from a directory of the case.
    let case = scratch.0.join(LAYOUT).join("t-c604");
    let plant = case.join("old-query.pl");
    fs::write(&plant, "").unwrap();
    assert_eq!(unread_of("t-c604"), ["old-query.pl"]);
    fs::create_dir(case.join("sub")).unwrap();
    std::os::unix::fs::symlink("../old-query.pl", case.join("sub/alias")).unwrap();
    assert!(
        unread(&case, "t-c604", &["query.pl", "sub/alias"])
            .iter()
            .all(|n| n != "old-query.pl")
    );
    fs::remove_dir_all(case.join("sub")).unwrap();
    fs::remove_file(plant).unwrap();
    for (text, stated) in [
        ("dir/a.pl", true),
        ("x\tdir/a.pl\ty\n", true),
        ("source('dir/a.pl').", true),
        ("old/dir/a.pl", false),
        ("dir/a.pl+more", false),
        ("dir/a.plx dir/a.pl/b", false),
        ("-dir/a.pl, dir/a.pl", true),
    ] {
        assert_eq!(states(text, "dir/a.pl"), stated, "{text}");
    }
    let next = AtomicUsize::new(0);
    let failures = Mutex::new(Vec::new());
    let workers = std::thread::available_parallelism().map_or(4, |n| n.get().min(8));
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                while let Some(row) = rows.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let label = format!("{}/{}", row.case, row.probe);
                    let expect = |s: &str| {
                        fs::read(
                            suite
                                .join(&row.case)
                                .join("expect")
                                .join(format!("{}.{s}", row.probe)),
                        )
                        .unwrap()
                    };
                    let verdict = match run(&program, &scratch.0, row) {
                        Err(e) => Some(e),
                        Ok((rc, _, _)) if rc != row.rc => {
                            Some(format!("rc {rc} expected {}", row.rc))
                        }
                        Ok((_, out, _)) if out != expect("stdout") => Some(format!(
                            "stdout {:?}",
                            String::from_utf8_lossy(&out[..out.len().min(300)])
                        )),
                        Ok((_, _, err)) if err != expect("stderr") => Some(format!(
                            "stderr {:?}",
                            String::from_utf8_lossy(&err[..err.len().min(500)])
                        )),
                        Ok((_, _, err)) => row.stderr_lines.and_then(|want| {
                            let got = err.iter().filter(|&&b| b == b'\n').count()
                                + usize::from(!err.is_empty() && !err.ends_with(b"\n"));
                            (got != want).then(|| format!("stderr lines {got} expected {want}"))
                        }),
                    };
                    if let Some(v) = verdict {
                        failures
                            .lock()
                            .unwrap()
                            .push(format!("{label}[{}]: {v}", row.mode));
                    }
                }
            });
        }
    });
    let mut failures = failures.into_inner().unwrap();
    failures.sort();
    assert!(
        failures.is_empty(),
        "v1 suite: {} of {} rows failed:\n{}",
        failures.len(),
        rows.len(),
        failures.join("\n")
    );
}

// The matrix states each pair's standard order + its reason; the pin of the case's answers follows it.
#[test]
fn comparator_matrix() {
    let case = root().join("tests/v1/s4-r16-001");
    let matrix = fs::read_to_string(case.join("comparator-matrix.tsv.in")).unwrap();
    let pin = fs::read_to_string(case.join("expect/target.stdout")).unwrap();
    let pairs: Vec<_> = matrix
        .lines()
        .skip(1)
        .map(|row| row.split('\t').nth(2).unwrap().split_once(" < ").unwrap())
        .collect();
    assert_eq!(pairs.len(), 62);
    for (i, (low, high)) in (1..).zip(pairs) {
        let ordered = format!("sol([{i},{low}]),sol([{i},{high}])");
        assert!(pin.contains(&ordered), "pair {i}: {ordered}");
    }
}
