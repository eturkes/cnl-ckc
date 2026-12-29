// The SWI-Prolog runs of the APE fork — its compiler + the DRS dump — over one built copy of its
// sources, repeated from the memo where one is set (contract inc).
use super::common::*;
use super::memo::{self, Key, Memo, Sample};
use super::process::{Output, Scratch, WALL, walled};
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

#[derive(Clone, Copy)]
pub(crate) enum Program {
    Compiler,
    Dump,
}
const DUMP: &str = "rust/ckc/prolog/drs_dump.pl";
// The fixed words of each command, a part of its key.
const FLAGS: [&str; 6] = ["-q", "-f", "none", "-F", "none", "-s"];
const GOAL: [&str; 5] = ["-g", "main", "-t", "halt(9)", "--"];
const GRAMMAR: [&str; 9] = [
    "-O",
    "-f",
    "none",
    "-F",
    "none",
    "-g",
    "[fit_to_plp], halt.",
    "-t",
    "halt",
];
const LEXICON: [&str; 9] = [
    "-q",
    "-f",
    "none",
    "-F",
    "none",
    "-g",
    "style_check(-discontiguous), qcompile(clex_lexicon, [encoding(utf8)]), halt.",
    "-t",
    "halt",
];

// One argument of a run: the key takes a file's bytes for its path and the sources for the tree's.
pub(crate) enum Arg {
    Tree,
    Word(String),
    File(PathBuf),
}
impl Arg {
    pub fn word(word: &str) -> Self {
        Self::Word(word.to_owned())
    }
    // The slot of an optional input file: its path, else `-`.
    pub fn slot(path: Option<&Path>) -> Self {
        path.map_or(Self::word("-"), |p| Self::File(p.to_owned()))
    }
}

// The caller's variables a run sees, and no others, so that its key can name them all. PATH counts
// only where `SWIPL` names a script, whose programs it finds; SWI-Prolog itself reads none of it.
const ENVIRONMENT: [&str; 7] = [
    "PATH",
    "LANG",
    "LANGUAGE",
    "LC_ALL",
    "LC_CTYPE",
    "LD_LIBRARY_PATH",
    "SWI_HOME_DIR",
];
fn program(swipl: &Path) -> Command {
    let mut command = Command::new(swipl);
    command.env_clear();
    for name in ENVIRONMENT {
        if let Some(value) = std::env::var_os(name) {
            command.env(name, value);
        }
    }
    command
}

// Why a run gave no output of its own; each caller words it in its own vocabulary.
pub(crate) enum Fault {
    Stage(StageFault),
    Run(Failure),
}
#[derive(Clone)]
pub(crate) enum StageFault {
    Copy(String),
    Clex(String),
    Build(BuildFault),
}

pub(crate) struct Front {
    swipl: PathBuf,
    tree: PathBuf,
    built: Mutex<Option<std::result::Result<(), StageFault>>>,
    memo: Option<Memo>,
    // What every run reads: SWI-Prolog, the fork's sources + the environment. None = no key.
    base: Option<Base>,
    // SWI-Prolog's own files were replaced under the command: no key names its runs any more.
    moved: AtomicBool,
}
#[derive(PartialEq)]
struct Base {
    key: String,
    home: PathBuf,
    // The files SWI-Prolog runs from, no copy of which the command holds.
    stamp: Stamp,
}
// Each file's inode, size + times of change: a look too cheap to leave out after any run.
type Stamp = Vec<(PathBuf, [i64; 6])>;
fn stamp(swipl: &Path, home: &Path) -> std::io::Result<Stamp> {
    let (mut dirs, mut files) = (vec![home.to_owned()], vec![swipl.to_owned()]);
    while let Some(dir) = dirs.pop() {
        for entry in fs::read_dir(dir)? {
            let path = entry?.path();
            let place = if path.is_dir() { &mut dirs } else { &mut files };
            place.push(path);
        }
    }
    files.sort();
    let of = |path: PathBuf| {
        let m = fs::metadata(&path)?;
        let (inode, size) = (m.ino() as i64, m.size() as i64);
        let times = [m.mtime(), m.mtime_nsec(), m.ctime(), m.ctime_nsec()];
        let [a, b, c, d] = times;
        Ok((path, [inode, size, a, b, c, d]))
    };
    files.into_iter().map(of).collect()
}
impl Front {
    // The tree is built here, or with a memo at the first run that needs it.
    pub fn new(
        scratch: &Scratch,
        swipl: PathBuf,
        memo: Option<Memo>,
    ) -> std::result::Result<Self, Fault> {
        let base = memo.as_ref().and_then(|_| base(&swipl));
        let front = Self {
            swipl,
            tree: scratch.0.join("ape-stage"),
            built: Mutex::new(None),
            memo,
            base,
            moved: AtomicBool::new(false),
        };
        if front.base.is_none() {
            front.tree().map_err(Fault::Stage)?;
        }
        Ok(front)
    }
    pub(super) fn open(scratch: &Scratch, swipl: PathBuf) -> Result<Self> {
        let compiler = Path::new(APE).join("prolog/ace_to_pl.pl");
        if !compiler.is_file() {
            return Err(fail(
                "compiler-source",
                format!("missing: {}", show(&compiler)),
            ));
        }
        Ok(Self::new(scratch, swipl, Memo::open()?)?)
    }
    fn tree(&self) -> std::result::Result<&Path, StageFault> {
        let mut built = self.built.lock().unwrap_or_else(|e| e.into_inner());
        built
            .get_or_insert_with(|| {
                build(&self.tree, &self.swipl)?;
                // The copy answers to the key only if its sources held still.
                if self.base.is_some() && base(&self.swipl) != self.base {
                    let why = "its sources changed while the run copied them";
                    return Err(StageFault::Copy(why.to_owned()));
                }
                Ok(())
            })
            .clone()
            .map(|()| self.tree.as_path())
    }
    fn key(&self, which: Program, args: &[Arg], input: &[u8]) -> Option<String> {
        if self.moved.load(Relaxed) {
            return None;
        }
        let mut key = Key::new("swipl");
        key.part(self.base.as_ref()?.key.as_bytes());
        match which {
            Program::Compiler => key.part(b"compiler"),
            Program::Dump => {
                key.part(b"dump");
                key.file(Path::new(DUMP)).ok()?;
            }
        }
        for arg in args {
            match arg {
                Arg::Tree => key.part(b"tree"),
                Arg::Word(word) => {
                    key.part(b"word");
                    key.part(word.as_bytes());
                }
                Arg::File(path) => {
                    key.part(b"file");
                    key.file(path).ok()?;
                }
            }
        }
        key.part(b"input");
        key.part(input);
        Some(key.hex())
    }
    // One run over `input`: whether the wall ended it + its output.
    pub fn walled(
        &self,
        which: Program,
        args: &[Arg],
        input: &[u8],
        sample: Sample,
    ) -> std::result::Result<(bool, Output), Fault> {
        for arg in args {
            if let Arg::File(path) = arg
                && let Ok(bytes) = fs::read(path)
            {
                seen(&bytes, &show(path)).map_err(Fault::Run)?;
            }
        }
        written(input, "the ACE text").map_err(Fault::Run)?;
        let mut fault = None;
        let key = || self.key(which, args, input);
        let result = memo::through(self.memo.as_ref(), key, sample, || {
            let tree = self.tree().map_err(|f| {
                let failure = Failure::from(f.clone());
                fault = Some(f);
                failure
            })?;
            let mut command = program(&self.swipl);
            command.args(FLAGS);
            match which {
                Program::Compiler => command.arg(tree.join("prolog/ace_to_pl.pl")),
                Program::Dump => command.arg(DUMP),
            };
            command.args(GOAL);
            for arg in args {
                match arg {
                    Arg::Tree => command.arg(tree),
                    Arg::Word(word) => command.arg(word),
                    Arg::File(path) => command.arg(path),
                };
            }
            let ended = walled(&mut command, Some(input), WALL);
            if let Some(base) = &self.base
                && stamp(&self.swipl, &base.home).ok().as_ref() != Some(&base.stamp)
            {
                self.moved.store(true, Relaxed);
            }
            ended
        });
        result.map_err(|failure| fault.map_or(Fault::Run(failure), Fault::Stage))
    }
    pub(super) fn bounded(
        &self,
        which: Program,
        args: &[Arg],
        input: &[u8],
        label: &str,
        sample: Sample,
    ) -> Result<Output> {
        let (timed, output) = self.walled(which, args, input, sample)?;
        if timed {
            return Err(fail(
                "swipl-timeout",
                format!("{label} exceeded {}s wall clock", WALL.as_secs()),
            ));
        }
        Ok(output)
    }
}

// The compiler would copy such a character into the document, whose own check names no input.
fn seen(bytes: &[u8], what: &str) -> Result {
    refuse(crate::display::hidden(bytes), what)
}
fn refuse(hidden: Option<(usize, char)>, what: &str) -> Result {
    hidden.map_or(Ok(()), |(at, c)| {
        let detail = format!("hidden control U+{:04X} at byte {at} of {what}", c as u32);
        Err(fail("compiler-input", detail))
    })
}
fn written(bytes: &[u8], what: &str) -> Result {
    refuse(crate::display::hidden_in_ace(bytes), what)
}
// An ACE file, so that a refusal names it.
pub(super) fn ace(path: &Path, category: &str) -> Result<Vec<u8>> {
    let bytes = read(path, category)?;
    written(&bytes, &show(path)).map(|()| bytes)
}

impl From<StageFault> for Failure {
    fn from(fault: StageFault) -> Self {
        let relay = |rc, err| Self {
            rc,
            out: vec![],
            err,
        };
        match fault {
            StageFault::Copy(why) | StageFault::Clex(why) => fail("ape-stage", why),
            StageFault::Build(BuildFault::Spawn { rc, err }) => relay(rc, err),
            StageFault::Build(BuildFault::Timeout) => fail(
                "swipl-timeout",
                format!("ape-stage build exceeded {}s wall clock", WALL.as_secs()),
            ),
            StageFault::Build(BuildFault::Grammar { rc: 0, .. }) => {
                fail("ape-stage", "missing grammar.plp after build")
            }
            StageFault::Build(BuildFault::Grammar { rc, err }) => relay(rc as u8, err),
            StageFault::Build(BuildFault::Lexicon(detail)) => fail("ape-stage", detail),
        }
    }
}
impl From<Fault> for Failure {
    fn from(fault: Fault) -> Self {
        match fault {
            Fault::Stage(fault) => fault.into(),
            Fault::Run(failure) => failure,
        }
    }
}

// SWI-Prolog's own files (its program, library + boot state), the commands' fixed words, the
// environment and the sources of the tree. The system's shared libraries stay out: a host's package
// update can change them.
fn base(swipl: &Path) -> Option<Base> {
    let (timed, probe) = walled(program(swipl).arg("--dump-runtime-variables"), None, WALL).ok()?;
    if timed {
        return None;
    }
    let home = String::from_utf8(probe.out)
        .ok()?
        .lines()
        .find_map(|l| Some(l.strip_prefix("PLBASE=\"")?.split('"').next()?.to_owned()))?;
    let home = PathBuf::from(home);
    // Before the bytes are read: a replacement from here on shows.
    let stamp = stamp(swipl, &home).ok()?;
    let mut key = Key::new("base");
    key.file(swipl).ok()?;
    key.tree(&home).ok()?;
    for word in [&FLAGS[..], &GOAL, &GRAMMAR, &LEXICON].concat() {
        key.part(word.as_bytes());
    }
    let script = fs::read(swipl).ok()?.starts_with(b"#!");
    for name in &ENVIRONMENT[usize::from(!script)..] {
        let value = std::env::var_os(name);
        key.part(name.as_bytes());
        key.part(&[u8::from(value.is_some())]);
        key.part(value.unwrap_or_default().as_encoded_bytes());
    }
    key.tree(Path::new(APE)).ok()?;
    key.file(Path::new(CLEX)).ok()?;
    let key = key.hex();
    Some(Base { key, home, stamp })
}
const APE: &str = "vendor/ape";
const CLEX: &str = "vendor/clex/clex_lexicon.pl";

fn copy_tree(from: &Path, to: &Path) -> std::io::Result<()> {
    fs::create_dir(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy_tree(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}
fn build(tree: &Path, swipl: &Path) -> std::result::Result<(), StageFault> {
    copy_tree(Path::new(APE), tree).map_err(|e| StageFault::Copy(e.to_string()))?;
    fs::copy(CLEX, tree.join("prolog/lexicon/clex_lexicon.pl"))
        .map_err(|e| StageFault::Clex(e.to_string()))?;
    build_stage(tree, swipl).map_err(StageFault::Build)
}
#[derive(Clone)]
pub(crate) enum BuildFault {
    Spawn { rc: u8, err: Vec<u8> },
    Timeout,
    Grammar { rc: i32, err: Vec<u8> },
    Lexicon(String),
}
// Builds a copied APE stage in place: the parser (`fit_to_plp`), then Clex qcompiled beside its
// source with the options `clex.pl` loads it with, so each per-document process loads the `.qlf`
// (0.10 s vs 1.24 s from source; contract qlf). From source a malformed lexicon reaches stderr in
// every per-document run; from the `.qlf` only the qcompile run sees it → that run must exit 0
// silent. SWI-Prolog 11.0.4 reloads from source only once the source's mtime passes the `.qlf`'s
// and its content differs from the hash recorded there (boot/init.pl `'$qlf_out_of_date'`), and
// recompiles a writable `.qlf` then → the order is checked.
fn build_stage(stage: &Path, swipl: &Path) -> std::result::Result<(), BuildFault> {
    let parser = stage.join("prolog/parser");
    let built = build_run(program(swipl).current_dir(&parser).args(GRAMMAR))?;
    if built.rc != 0 || !parser.join("grammar.plp").is_file() {
        return Err(BuildFault::Grammar {
            rc: built.rc,
            err: built.err,
        });
    }
    let lexicon = stage.join("prolog/lexicon");
    let out = build_run(program(swipl).current_dir(&lexicon).args(LEXICON))?;
    if out.rc != 0 || !out.out.is_empty() || !out.err.is_empty() {
        return Err(BuildFault::Lexicon(format!(
            "clex qcompile rc {}: {}{}",
            out.rc,
            String::from_utf8_lossy(&out.out),
            String::from_utf8_lossy(&out.err)
        )));
    }
    let modified = |name: &str| fs::metadata(lexicon.join(name)).and_then(|m| m.modified());
    match (modified("clex_lexicon.pl"), modified("clex_lexicon.qlf")) {
        (Ok(source), Ok(qlf)) if qlf >= source => Ok(()),
        (_, Err(_)) => Err(BuildFault::Lexicon(
            "missing clex_lexicon.qlf after qcompile".into(),
        )),
        _ => Err(BuildFault::Lexicon(
            "clex_lexicon.qlf older than its source".into(),
        )),
    }
}
fn build_run(command: &mut Command) -> std::result::Result<Output, BuildFault> {
    match walled(command, None, WALL) {
        Err(f) => Err(BuildFault::Spawn {
            rc: f.rc,
            err: f.err,
        }),
        Ok((true, _)) => Err(BuildFault::Timeout),
        Ok((false, out)) => Ok(out),
    }
}
