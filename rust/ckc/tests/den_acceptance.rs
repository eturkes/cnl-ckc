// Contract den P0 (CDC sample), P1–P6 + P8: denial extent, refusal, certification,
// proof replay and whole matches in SWI, v1 answer + v1 model. CKC_DEN_ROOT selects
// the tree under test (including its built rust/target/release/ckc).
#[path = "../../../tests/den-acceptance/cdc.rs"]
mod cdc;
#[path = "support/compile_run.rs"]
pub mod compile_run;
#[path = "../../../tests/den-acceptance/controls.rs"]
mod controls;
#[path = "support/copy_tree.rs"]
mod copy_tree;
#[path = "../../../tests/den-acceptance/oracle.rs"]
mod oracle;
#[path = "support/prop.rs"]
mod prop;
#[path = "support/swi_load.rs"]
mod swi_load;

use compile_run::{Checks, Compiler, Observed, command, difference, write};
use std::fmt::Write;
use std::fs;
use std::io::{BufRead, BufReader, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdout, Command, Stdio};
use std::sync::{Arc, Mutex, Weak};
use swi_load::{consult_goal, quote};

const TABLE: &str = include_str!("../../../tests/s2-compiler/all.tsv");
const LEX: &str = include_str!("../../../tests/s2-compiler/lexicon.ulex");
const DECL: &str = ":- multifile(guideline_extent/2).\n:- discontiguous(guideline_extent/2).\n";

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}
fn root() -> PathBuf {
    std::env::var_os("CKC_DEN_ROOT").map_or_else(repo, |s| fs::canonicalize(s).unwrap())
}
fn fixture() -> PathBuf {
    root().join("guidelines/cdc-2022-opioid")
}
fn text(p: impl AsRef<Path>) -> String {
    fs::read_to_string(p).unwrap()
}
fn ok(out: Observed) -> String {
    assert!(out.ok(), "{}", out.describe());
    out.stdout
}
fn run(bin: &Path, cwd: &Path, args: &[&str], input: &str) -> Observed {
    let args = args.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    command(bin, cwd, &args, input.as_bytes())
}
fn swi(dir: &Path, goal: &str) -> String {
    ok(run(
        Path::new("swipl"),
        dir,
        &[
            "-q", "-f", "none", "-F", "none", "-g", goal, "-t", "halt(9)",
        ],
        "",
    ))
}
struct Dir(PathBuf);
impl Dir {
    fn new(label: &str) -> Self {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let p = repo().join(format!(
            ".scratch/den-{}-{label}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::create_dir(&p).unwrap();
        Self(p)
    }
}
impl Drop for Dir {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
// A fresh process per main/0, but parse APE + Clex once: a cold SWI start per input
// dominates the character and count tables. One valid sentence builds parser indexes
// before the fork. No child sees any other test input.
struct Worker(Child, BufReader<ChildStdout>);
impl Worker {
    fn new(dir: &Path, script: &Path) -> Self {
        let mut child = Command::new("swipl")
            .current_dir(dir)
            .args(["-q", "-f", "none", "-F", "none", "-s"])
            .arg(script)
            .args([
                "-g",
                "use_module(library(unix)),use_module('ape/prolog/parser/ace_to_drs.pl',[]),
                ace_to_drs:acetext_to_drs('A man sleeps.',off,off,_,_,_,[],_),
                prompt(_,''),repeat,read(Job),(Job==end_of_file -> halt;
                  Job=run(Dir,Args),fork(P),(P==child -> working_directory(_,Dir),
                    open(ace,read,I),open(out,write,O),open(err,write,E),set_prolog_IO(I,O,E),
                    set_prolog_flag(argv,Args),main,halt(9);
                    wait(P,S),writeln(S),flush_output,fail))",
                "-t",
                "halt(9)",
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let output = child.stdout.take().unwrap();
        Self(child, BufReader::new(output))
    }
    fn run(&mut self, dir: &Path, args: &str) -> Observed {
        writeln!(
            self.0.stdin.as_mut().unwrap(),
            "run({},[{args}]).",
            quote(dir)
        )
        .unwrap();
        let mut status = String::new();
        self.1.read_line(&mut status).unwrap();
        let code = status
            .trim()
            .strip_prefix("exited(")
            .and_then(|s| s.strip_suffix(')'))
            .unwrap_or_else(|| panic!("SWI child {status:?}"));
        Observed {
            rc: Some(code.parse().unwrap()),
            stdout: text(dir.join("out")),
            stderr: text(dir.join("err")),
        }
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        self.0.stdin.take();
        self.0.wait().unwrap();
    }
}
struct Stage {
    ape: Compiler,
    compiler: Mutex<Worker>,
    driver: Mutex<Worker>,
    _dir: Dir,
}
fn stage() -> Arc<Stage> {
    static SHARED: Mutex<Weak<Stage>> = Mutex::new(Weak::new());
    let mut shared = SHARED.lock().unwrap();
    if let Some(live) = shared.upgrade() {
        return live;
    }
    let dir = Dir::new("stage");
    let ape = Compiler::new(&dir.0);
    swi(
        &dir.0,
        "style_check(-discontiguous),qcompile('ape/prolog/lexicon/clex_lexicon.pl'),halt",
    );
    let live = Arc::new(Stage {
        compiler: Mutex::new(Worker::new(&dir.0, &ape.stage.join("prolog/ace_to_pl.pl"))),
        driver: Mutex::new(Worker::new(
            &dir.0,
            &root().join("rust/ckc/prolog/drs_dump.pl"),
        )),
        ape,
        _dir: dir,
    });
    *shared = Arc::downgrade(&live);
    live
}
struct Scene {
    dir: Dir,
    stage: Arc<Stage>,
    table: &'static str,
}
impl Scene {
    fn new(label: &str) -> Self {
        let dir = Dir::new(label);
        let s = Self {
            dir,
            stage: stage(),
            table: "table",
        };
        s.file("table", TABLE);
        s.file("lex", LEX);
        s.file("empty", "");
        s
    }
    fn path(&self) -> &Path {
        &self.dir.0
    }
    fn file(&self, name: &str, content: impl AsRef<[u8]>) {
        write(&self.path().join(name), content);
    }
    fn native(&self, args: &[&str]) -> Observed {
        run(
            &root().join("rust/target/release/ckc"),
            self.path(),
            args,
            "",
        )
    }
    fn emit(&self, id: &str, mode: &str, ace: &str) -> Observed {
        self.file("ace", ace);
        let tree = quote(&self.stage.ape.stage);
        if mode == "dump" {
            return self
                .stage
                .driver
                .lock()
                .unwrap()
                .run(self.path(), &format!("{tree},lex"));
        }
        let q = if mode == "query" { "question," } else { "" };
        let proof = if mode == "proof" { ",proof" } else { "" };
        self.stage.compiler.lock().unwrap().run(
            self.path(),
            &format!("{q}{tree},'{id}','{}',lex{proof}", self.table),
        )
    }
    fn certify(&self, id: &str, mode: &str, pl: &str) -> Observed {
        self.file("product", pl);
        let mut args = vec!["certify-one", mode, id, "ace", "lex", "dump", "product"];
        if self.table != "-" {
            args.push(self.table);
        }
        self.native(&args)
    }
    fn prepare(&self, id: &str, ace: &str) {
        self.file("dump", ok(self.emit(id, "dump", ace)));
    }
    fn certified(&self, id: &str, mode: &str, ace: &str) -> String {
        let out = self.emit(id, mode, ace);
        assert!(out.ok(), "{id} {ace}: {}", out.describe());
        self.prepare(id, ace);
        let certified = ok(self.certify(id, mode, &out.stdout));
        if mode == "doc" {
            let proof = ok(self.emit(id, "proof", ace));
            assert!(
                !proof.is_empty() && proof == certified,
                "{id}: {}",
                difference(&proof, &certified)
            );
            self.file(&format!("{id}.proof"), proof);
        }
        self.file(&format!("{id}.pl"), &out.stdout);
        out.stdout
    }
    fn manifest(&self, ids: &[&str]) -> Vec<PathBuf> {
        let mut files = vec![root().join("guidelines/schema.pl")];
        let mut manifest = String::new();
        for id in ids {
            files.push(self.path().join(format!("{id}.pl")));
            writeln!(manifest, "{id}.pl\tempty").unwrap();
        }
        self.file("manifest", manifest);
        files
    }
    fn compare(
        &self,
        files: &[PathBuf],
        goal: &str,
        result: &str,
        checks: &mut Checks,
        label: &str,
    ) {
        let got = swi(self.path(), &consult_goal(self.path(), files, goal));
        checks.require(
            got.trim_end() == result,
            format!("SWI {label}: expected {result}, got {got}"),
        );
        for mode in ["answer", "model"] {
            let out = self.native(&["v1", mode, "manifest", "q.pl"]);
            checks.require(
                out.ok() && out.stdout.ends_with(&format!(",result({result})).\n")),
                format!("{mode} {label}: expected {result}, {}", out.describe()),
            );
        }
    }
    fn ask(&self, ids: &[&str], yes: bool, checks: &mut Checks, label: &str) {
        let files = self.manifest(ids);
        let goal = "(guideline_event(actual,E,sleep),guideline_arg(actual,E,1,P),\
                    guideline_entity(actual,P,man,countable),guideline_cardinality(actual,P,na,eq,1)\
                    -> writeln(yes) ; writeln(no(finite_failure))),halt";
        let result = if yes { "yes" } else { "no(finite_failure)" };
        self.compare(&files, goal, result, checks, label);
    }
}
