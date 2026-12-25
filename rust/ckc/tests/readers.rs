// Byte-level readers (contract fz): every entry of `ckc::fuzz::READERS` over its committed inputs
// (`rust/ckc-fuzz/corpus/<reader>/`: seeds + each input that ever crashed it) + over edits of them.
// Coverage-guided campaigns over the same entries = `just fuzz` (weekly).
use ckc::fuzz::{READERS, Reader};
use proptest::collection::vec;
use proptest::prelude::*;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

#[path = "support/prop.rs"]
mod harness;

const CASES: u32 = 4_000;

fn crate_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../ckc-fuzz")
}
fn listed(dir: &Path) -> BTreeSet<String> {
    let entries = std::fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
    let names = entries.map(|e| e.unwrap().file_name().into_string().unwrap());
    names.collect()
}
fn inputs(reader: &str) -> Vec<Vec<u8>> {
    let dir = crate_dir().join("corpus").join(reader);
    let read = |name: &String| std::fs::read(dir.join(name)).unwrap();
    listed(&dir).iter().map(read).collect()
}

// kind, place, length, byte, another input
type Edit = (u8, u16, u8, u8, u8);
fn edited(inputs: &[Vec<u8>], first: u8, edits: &[Edit]) -> Vec<u8> {
    let mut out = inputs[usize::from(first) % inputs.len()].clone();
    for (kind, place, length, byte, other) in edits {
        let at = usize::from(*place) % (out.len() + 1);
        let end = (at + usize::from(*length)).min(out.len());
        let other = &inputs[usize::from(*other) % inputs.len()];
        let from = usize::from(*place) % (other.len() + 1);
        let to = (from + usize::from(*length)).min(other.len());
        match kind {
            0 => out[at..end].iter_mut().take(1).for_each(|b| *b = *byte),
            1 => out.insert(at, *byte),
            2 => drop(out.drain(at..end)),
            3 => out.extend_from_within(at..end),
            _ => drop(out.splice(at..at, other[from..to].iter().copied())),
        }
    }
    out
}
// The committed inputs, then edits of them, on a thread named after the reader with the stack of a
// `ckc ui serve` connection.
fn drive(name: &str, reader: Reader, inputs: Vec<Vec<u8>>) -> std::thread::Result<()> {
    let run = move || {
        // An entry whose fixture refuses every input would stay green + read nothing.
        let passed = inputs.iter().filter(|b| reader(b)).count();
        assert!(passed > 0, "no committed input passes the reader");
        let edit = (0_u8..5, any::<u16>(), any::<u8>(), any::<u8>(), any::<u8>());
        harness::check(CASES, (any::<u8>(), vec(edit, 1..6)), |(first, edits)| {
            reader(&edited(&inputs, first, &edits));
            Ok(())
        });
    };
    let thread = std::thread::Builder::new().name(name.into());
    thread.spawn(run).unwrap().join()
}

#[test]
fn each_reader_has_a_target_and_inputs() {
    let readers: BTreeSet<String> = READERS.iter().map(|(name, _)| name.to_string()).collect();
    let mut targets: BTreeSet<String> = readers.iter().map(|n| format!("{n}.rs")).collect();
    targets.insert("planted.rs".into());
    assert_eq!(listed(&crate_dir().join("fuzz_targets")), targets);
    assert_eq!(listed(&crate_dir().join("corpus")), readers);
    for name in &readers {
        let target = std::fs::read_to_string(crate_dir().join(format!("fuzz_targets/{name}.rs")));
        assert!(
            target.unwrap().contains(&format!("run(\"{name}\", b)")),
            "{name}"
        );
        assert!(inputs(name).iter().any(|b| b.len() > 1), "{name}: no input");
    }
}

#[test]
fn readers_return_on_their_inputs_and_edits() {
    let failed: Vec<&str> = std::thread::scope(|s| {
        let runs = READERS.map(|(name, reader)| {
            let run = s.spawn(move || drive(name, reader, inputs(name)));
            (name, run)
        });
        let red = runs.into_iter().filter_map(|(name, run)| {
            let ended = run.join().unwrap();
            ended.err().map(|_| name)
        });
        red.collect()
    });
    assert!(failed.is_empty(), "{failed:?}");
}

// The controls: a reader that fails on a committed input, one that fails on an edit alone.
#[test]
fn a_failing_reader_shows() {
    fn on_an_input(b: &[u8]) -> bool {
        assert!(!b.starts_with(b"POST"), "planted");
        true
    }
    fn on_an_edit(b: &[u8]) -> bool {
        assert!(!b.contains(&0xF7), "planted");
        true
    }
    assert!(drive("control-input", on_an_input, inputs("request")).is_err());
    assert!(drive("control-edit", on_an_edit, inputs("request")).is_err());
    assert!(drive("control-deaf", |_| false, inputs("request")).is_err());
    assert!(drive("control-none", |_| true, inputs("request")).is_ok());
}
