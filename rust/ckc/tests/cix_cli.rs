// Contract cix, lane a (tests/cix/): compositions whose first arguments steer the clause index (wild,
// integer, `[]`, atom, compound; interleaved predicates, redo, a waiting operator goal, witness
// facts first): `ckc v1 answer|trace|aggregate-check` = the pins of the pre-index binary, byte for byte.
// CKC_CIX_TEST_BIN selects a prebuilt executable.
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static SERIAL: AtomicUsize = AtomicUsize::new(0);

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn fixtures() -> PathBuf {
    root().join("tests/cix")
}

// The test build's own binary by default, so a mutation run grades the mutated shell.
fn program() -> PathBuf {
    std::env::var_os("CKC_CIX_TEST_BIN")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_BIN_EXE_ckc")))
        .canonicalize()
        .expect("CKC_CIX_TEST_BIN names an existing binary")
}

#[derive(Debug)]
struct Row {
    case: String,
    mode: String,
    query: String,
    pin: String,
}

fn rows() -> Vec<Row> {
    let text = fs::read_to_string(fixtures().join("cases.tsv")).unwrap();
    let mut lines = text.lines();
    assert_eq!(lines.next(), Some("case\tmode\tquery\tpin"));
    lines
        .map(|line| {
            let cells: Vec<_> = line.split('\t').collect();
            assert_eq!(cells.len(), 4, "{line}");
            Row {
                case: cells[0].into(),
                mode: cells[1].into(),
                query: cells[2].into(),
                pin: cells[3].into(),
            }
        })
        .collect()
}

struct Stage(PathBuf);

impl Stage {
    fn new(source: &Path) -> Self {
        let path = root().join(format!(
            "rust/target/cix-cli.{}.{}",
            std::process::id(),
            SERIAL.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        for file in fs::read_dir(source).unwrap() {
            let file = file.unwrap();
            let name = file.file_name();
            if let Some(name) = name.to_str().unwrap().strip_suffix(".in") {
                fs::copy(file.path(), path.join(name)).unwrap();
            }
        }
        Self(path)
    }
}

impl Drop for Stage {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn run(row: &Row, binary: &Path) {
    let source = fixtures().join(&row.case);
    let stage = Stage::new(&source);
    let pins = source.join("expect");
    let mut args = vec!["v1", row.mode.as_str(), "manifest.tsv"];
    if row.query != "-" {
        args.push(&row.query);
    }
    if row.mode == "trace" {
        let query = row.query.strip_suffix(".pl").unwrap();
        fs::copy(
            pins.join(format!("{query}.answer.stdout")),
            stage.0.join("answers.pl"),
        )
        .unwrap();
        args.push("answers.pl");
    }
    let output = Command::new(binary)
        .args(&args)
        .current_dir(&stage.0)
        .output()
        .unwrap();
    let rc: i32 = fs::read_to_string(pins.join(format!("{}.rc", row.pin)))
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(rc),
        "{row:?}: stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        output.stdout,
        fs::read(pins.join(format!("{}.stdout", row.pin))).unwrap(),
        "{row:?}: stdout"
    );
    assert_eq!(
        output.stderr,
        fs::read(pins.join(format!("{}.stderr", row.pin))).unwrap(),
        "{row:?}: stderr"
    );
}

// The pins on disk name the rows: a row repeated or dropped leaves its pin without a run.
#[test]
fn every_pin_has_one_row_and_every_row_gives_it() {
    let rows = rows();
    let mut named: Vec<_> = rows
        .iter()
        .map(|r| (r.case.clone(), r.pin.clone()))
        .collect();
    named.sort();
    let mut pins = Vec::new();
    for case in fs::read_dir(fixtures()).unwrap().map(|e| e.unwrap()) {
        let dir = case.path().join("expect");
        if dir.is_dir() {
            for pin in fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name()) {
                if let Some(pin) = pin.to_str().unwrap().strip_suffix(".rc") {
                    pins.push((case.file_name().into_string().unwrap(), pin.to_owned()));
                }
            }
        }
    }
    pins.sort();
    assert_eq!(named, pins);
    // A pin says which command + question gave it.
    for row in &rows {
        let query = row.query.strip_suffix(".pl");
        let pin = query.map_or("aggregate".into(), |q| format!("{q}.{}", row.mode));
        assert_eq!(row.pin, pin, "{row:?}");
        assert!(query.is_some() || row.mode == "aggregate-check", "{row:?}");
    }
    // The contract's lanes: a row that leaves with its pin still shows here.
    let lane = |mode: &str| rows.iter().filter(|r| r.mode == mode).count();
    let lanes = ["aggregate-check", "answer", "trace"].map(lane);
    assert_eq!((lanes, rows.len()), ([3, 24, 23], 50));
    let binary = program();
    for row in rows {
        run(&row, &binary);
    }
}
