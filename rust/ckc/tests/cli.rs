// Shell-tier fixture test: the `ckc v1` envelope over one committed document
// (contract m5u2 R9/R19). Kernel acceptance = Verus theorems; this pins the
// shell's io + envelope bytes (rc, stdout, stderr).
// CKC_QLF_TEST_BIN = another program for the stage tests.
use std::path::PathBuf;
use std::process::{Command, Output};

const DOC: &str = "guidelines/cdc-2022-opioid/pl/cdc2022-opioid-rec01-imp01.pl";

fn doc_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(DOC)
}

fn ckc(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ckc"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn check_accepts_and_render_echoes_committed_document() {
    let doc = doc_path();
    let bytes = std::fs::read(&doc).unwrap();
    let check = ckc(&["v1", "check", doc.to_str().unwrap()]);
    assert_eq!(
        (check.status.code(), check.stdout.len(), check.stderr.len()),
        (Some(0), 0, 0)
    );
    let render = ckc(&["v1", "render", doc.to_str().unwrap()]);
    assert_eq!(render.status.code(), Some(0));
    assert_eq!(render.stdout, bytes);
    assert!(render.stderr.is_empty());
}

#[test]
fn check_rejects_prepended_byte_at_line_1_column_1() {
    let mut bytes = b"x".to_vec();
    bytes.extend(std::fs::read(doc_path()).unwrap());
    let tmp = std::env::temp_dir().join(format!("ckc-cli-{}.pl", std::process::id()));
    std::fs::write(&tmp, bytes).unwrap();
    let out = ckc(&["v1", "check", tmp.to_str().unwrap()]);
    std::fs::remove_file(&tmp).unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    assert_eq!(
        out.stderr,
        b"ace_to_pl_error(check_load,noncanonical(1,1)).\n"
    );
}

#[test]
fn check_reports_unreadable_path() {
    let out = ckc(&["v1", "check", "/nonexistent/ckc-cli-probe.pl"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    assert_eq!(out.stderr, b"ace_to_pl_error(check_load,unreadable).\n");
}

#[test]
fn usage_without_arguments_is_rc2() {
    let out = ckc(&[]);
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    assert!(out.stderr.starts_with(b"usage: ckc "));
}

#[test]
fn v1_trace_arities_dispatch_on_the_mode_word() {
    const USAGE: &[u8] = b"usage: ckc v1 <check|render> <pl> | ckc v1 <aggregate-check|recursion-check|combination-check> <manifest> | ckc v1 answer <manifest> <query.pl> | ckc v1 trace <manifest> <query.pl> <answers.pl> | ckc v1 trace-check <manifest> <query.pl> <answers.pl> <traces.pl> | ckc v1 model <manifest> [<query.pl>] | ckc v1 model-check <manifest> <model>\n";
    for args in [
        &["v1", "answer", "m", "q", "a"][..],
        &["v1", "answer", "m", "q", "a", "t"],
        &["v1", "trace-check", "m", "q", "a"],
        &["v1", "trace", "m", "q", "a", "t"],
    ] {
        let out = ckc(args);
        assert_eq!(
            (
                out.status.code(),
                out.stdout.as_slice(),
                out.stderr.as_slice()
            ),
            (Some(2), &b""[..], USAGE),
            "{args:?}"
        );
    }
}

#[test]
fn pipeline_arity_keeps_legacy_fail_envelopes() {
    let cases = [
        ("compile", " <guideline-id>"),
        ("queries", " <guideline-id>"),
        ("obligations", " <guideline-id> <dir>"),
        ("align", " <guideline-id> <docid>"),
        ("review-manifest", " <guideline-id>"),
        ("derive-review-manifest", " <guideline-dir>"),
        ("ledger-validate", " <ledger-path> <manifest-path> <label>"),
        ("release-manifest", ""),
    ];
    for (mode, tail) in cases {
        let args = if mode == "release-manifest" {
            vec![mode, "extra"]
        } else {
            vec![mode]
        };
        let out = ckc(&args);
        assert_eq!(out.status.code(), Some(2), "{mode}");
        assert!(out.stdout.is_empty(), "{mode}");
        assert_eq!(
            out.stderr,
            format!("ckc: usage: expected: ckc {mode}{tail}\n").as_bytes(),
            "{mode}"
        );
    }
}

// R18 regular-file law on direct arguments: a FIFO, a device and a directory
// read as `unreadable` (a FIFO without a writer used to block the reader).
#[test]
#[cfg(target_os = "linux")]
fn check_and_render_reject_non_regular_paths() {
    let dir = std::env::temp_dir().join(format!("ckc-cli-special-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir(&dir).unwrap();
    let fifo = dir.join("fifo.pl");
    assert!(
        Command::new("mkfifo")
            .arg(&fifo)
            .status()
            .unwrap()
            .success()
    );
    for mode in ["check", "render"] {
        for path in [fifo.to_str().unwrap(), "/dev/null", dir.to_str().unwrap()] {
            let mut child = Command::new(env!("CARGO_BIN_EXE_ckc"))
                .args(["v1", mode, path])
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::piped())
                .spawn()
                .unwrap();
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(120);
            while child.try_wait().unwrap().is_none() {
                if std::time::Instant::now() > deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    let _ = std::fs::remove_dir_all(&dir);
                    panic!("{mode} {path}: still running after 120 s");
                }
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            let out = child.wait_with_output().unwrap();
            assert_eq!(out.status.code(), Some(2), "{mode} {path}");
            assert!(out.stdout.is_empty(), "{mode} {path}");
            assert_eq!(
                out.stderr, b"ace_to_pl_error(check_load,unreadable).\n",
                "{mode} {path}"
            );
        }
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

// `ckc compile` refuses a symlinked `guidelines/schema.pl` (rc 2, as a symlinked pl dir)
// instead of writing the schema bytes through it: the link target stays untouched.
#[test]
#[cfg(unix)]
fn compile_refuses_a_symlinked_schema_file() {
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let root = std::env::temp_dir().join(format!("ckc-cli-schema-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("rust/ckc")).unwrap();
    std::os::unix::fs::symlink(repo.join("vendor"), root.join("vendor")).unwrap();
    std::os::unix::fs::symlink(repo.join("rust/ckc/prolog"), root.join("rust/ckc/prolog")).unwrap();
    let fixture = repo.join("tests/queries/green/positive/tree/guidelines");
    let copy = Command::new("cp")
        .arg("-a")
        .arg(&fixture)
        .arg(root.join("guidelines"))
        .status()
        .unwrap();
    assert!(copy.success());
    let outside = root.join("outside.txt");
    std::fs::write(&outside, b"keep\n").unwrap();
    std::os::unix::fs::symlink(&outside, root.join("guidelines/schema.pl")).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_ckc"))
        .args(["compile", "fx"])
        .current_dir(&root)
        .output()
        .unwrap();
    let text =
        String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr);
    let kept = std::fs::read(&outside).unwrap();
    std::fs::remove_dir_all(&root).unwrap();
    assert_eq!(out.status.code(), Some(2), "{text}");
    assert!(
        text.contains("ckc: schema-file: not a regular file: guidelines/schema.pl"),
        "{text}"
    );
    assert_eq!(kept, b"keep\n");
}

// A command's product is its stdout: a lost byte must fail the command (R19: rc 0 → stdout = the
// exact bytes). /dev/full answers every write with ENOSPC, the full-disk case; a descriptor opened
// for reading alone answers EBADF, which Rust's own stdout reports as success.
fn ckc_onto(stdout: std::fs::File, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ckc"))
        .args(args)
        .stdout(stdout)
        .output()
        .unwrap()
}
fn ckc_full_stdout(args: &[&str]) -> Output {
    ckc_onto(std::fs::File::create("/dev/full").unwrap(), args)
}

fn assert_stdout_failure(out: &Output) {
    assert_eq!(
        out.status.code(),
        Some(2),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        out.stderr.starts_with(b"ckc: stdout: "),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn render_fails_when_stdout_rejects_its_bytes() {
    let doc = doc_path();
    assert_stdout_failure(&ckc_full_stdout(&["v1", "render", doc.to_str().unwrap()]));
}

#[test]
fn answer_fails_when_stdout_rejects_its_lines() {
    let case = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/v1/s4-k2-003");
    let dir = std::env::temp_dir().join(format!("ckc-cli-answer-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for name in ["manifest.tsv", "query.pl"] {
        std::fs::copy(case.join(format!("{name}.in")), dir.join(name)).unwrap();
    }
    let (m, q) = (dir.join("manifest.tsv"), dir.join("query.pl"));
    let control = ckc(&["v1", "answer", m.to_str().unwrap(), q.to_str().unwrap()]);
    let out = ckc_full_stdout(&["v1", "answer", m.to_str().unwrap(), q.to_str().unwrap()]);
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(
        (control.status.code(), control.stdout.is_empty()),
        (Some(0), false)
    );
    assert_stdout_failure(&out);
}

#[test]
fn derive_review_manifest_fails_when_stdout_rejects_its_rows() {
    let g = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../guidelines/cdc-2022-opioid");
    assert_stdout_failure(&ckc_full_stdout(&[
        "derive-review-manifest",
        g.to_str().unwrap(),
    ]));
}

// One command per kind of product: a line (`println!`), kernel bytes (`EOut`), an echo, a verdict.
#[test]
fn every_kind_of_product_fails_when_its_bytes_are_lost() {
    let doc = doc_path();
    let doc = doc.to_str().unwrap();
    let dir = std::env::temp_dir().join(format!("ckc-cli-lost-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let put = |name: &str, text: &str| {
        let path = dir.join(name);
        std::fs::write(&path, text).unwrap();
        path.to_str().unwrap().to_owned()
    };
    let align = put("align", "0\tace\t0\ta\n0\tsrc\t0\ts\n");
    let (src, ace, empty) = (put("src", "s"), put("ace", "a"), put("empty", ""));
    let rows: [&[&str]; 6] = [
        &["--help"],
        &["align-check", &align, &src, &ace],
        &["align-check", &src, &src, &ace],
        &["v1", "render", doc],
        &["v1", "recursion-check", &empty],
        &["v1", "model-check", &empty, &empty],
    ];
    for args in rows {
        let control = ckc(args);
        assert!(
            !control.stdout.is_empty(),
            "{args:?}: a control without a product"
        );
        assert!(matches!(control.status.code(), Some(0 | 1)), "{args:?}");
        for (kind, stdout) in [
            ("full", std::fs::File::create("/dev/full")),
            ("read-only", std::fs::File::open("/dev/null")),
        ] {
            let out = ckc_onto(stdout.unwrap(), args);
            let err = String::from_utf8_lossy(&out.stderr);
            assert_eq!(out.status.code(), Some(2), "{args:?} {kind}: {err}");
            assert_eq!(err.lines().count(), 1, "{args:?} {kind}: {err}");
            assert!(err.starts_with("ckc: stdout: "), "{args:?} {kind}: {err}");
        }
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

// A diagnosis that is lost too takes no exit code with it.
#[test]
fn a_full_stderr_leaves_the_exit_code() {
    let full = || std::fs::File::create("/dev/full").unwrap();
    for (args, stdout) in [
        (&["--help"][..], full()),
        (&["nosuch"], std::fs::File::create("/dev/null").unwrap()),
        (&["v1", "check", "/nosuch"], full()),
    ] {
        let mut command = Command::new(env!("CARGO_BIN_EXE_ckc"));
        let ended = command.args(args).stdout(stdout).stderr(full()).status();
        assert_eq!(ended.unwrap().code(), Some(2), "{args:?}");
    }
}

// `trust-audit [--write] [workspace-root]`: a further operand is a malformed call, refused before the
// writer touches a pin; without one the workspace is `rust`, so the command runs where every other
// command does, in the repository root.
#[test]
fn trust_audit_takes_one_workspace_and_defaults_to_the_repositorys() {
    let here = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_ckc"))
            .args(args)
            .current_dir(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."))
            .output()
            .unwrap()
    };
    let named = here(&["trust-audit", "rust"]);
    assert!(named.stdout.starts_with(b"ckc: trust spec="), "{named:?}");
    assert_eq!(here(&["trust-audit"]), named);
    let nowhere = std::env::temp_dir().join(format!("ckc-cli-nowhere-{}", std::process::id()));
    let nowhere = nowhere.to_str().unwrap();
    for args in [
        &["trust-audit", nowhere, "stray"][..],
        &["trust-audit", nowhere, "--write"],
        &["trust-audit", "--write", nowhere, "stray"],
    ] {
        let out = here(args);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert!(
            out.stderr.starts_with(b"usage: ckc trust-audit "),
            "{args:?}: {out:?}"
        );
    }
}

#[test]
fn non_utf8_argument_is_a_usage_refusal() {
    use std::os::unix::ffi::OsStrExt;
    let out = Command::new(env!("CARGO_BIN_EXE_ckc"))
        .args(["v1", "check"])
        .arg(std::ffi::OsStr::from_bytes(b"/tmp/\xff.pl"))
        .output()
        .unwrap();
    assert_eq!(
        out.status.code(),
        Some(2),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(out.stdout.is_empty());
    assert_eq!(out.stderr, b"ckc: usage: an argument is not valid UTF-8\n");
}

// `ckc certify` runs SWI-Prolog through the one resolver (REFERENCE § Running:
// SWIPL names the program; 11.0.4 guard): a different `swipl` earlier on PATH is
// never called, and a wrong version refuses before any staging.
#[test]
fn certify_runs_the_selected_swipl_under_its_version_guard() {
    use std::os::unix::fs::PermissionsExt;
    let dir = std::env::temp_dir().join(format!("ckc-cli-swipl-{}", std::process::id()));
    std::fs::remove_dir_all(&dir).ok();
    for sub in [
        "root/guidelines/fx/ace",
        "root/vendor/ape/prolog/parser",
        "root/vendor/ape/prolog/lexicon",
        "root/vendor/clex",
        "bin",
    ] {
        std::fs::create_dir_all(dir.join(sub)).unwrap();
    }
    std::fs::write(
        dir.join("root/guidelines/fx/ace/doc.ace"),
        b"A person sleeps.\n",
    )
    .unwrap();
    std::fs::write(dir.join("root/vendor/clex/clex_lexicon.pl"), b"% empty\n").unwrap();
    let called = dir.join("called");
    let sentinel = |path: PathBuf, label: &str, version: &str| {
        let script = format!(
            "#!/bin/sh\necho {label} >> '{}'\n[ \"$1\" = --version ] && {{ echo 'SWI-Prolog version {version} for x86_64-linux'; exit 0; }}\nexit 23\n",
            called.display()
        );
        std::fs::write(&path, script).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        path
    };
    let selected = sentinel(dir.join("selected"), "selected", "11.0.4");
    let old = sentinel(dir.join("old"), "old", "9.2.9");
    sentinel(dir.join("bin/swipl"), "path", "11.0.4");
    let run = |swipl: &PathBuf| {
        std::fs::remove_file(&called).ok();
        let out = Command::new(env!("CARGO_BIN_EXE_ckc"))
            .args(["certify", "fx"])
            .current_dir(dir.join("root"))
            .env("SWIPL", swipl)
            .env(
                "PATH",
                format!("{}:/usr/bin:/bin", dir.join("bin").display()),
            )
            .output()
            .unwrap();
        (out, std::fs::read_to_string(&called).unwrap_or_default())
    };
    let (out, log) = run(&selected);
    assert_eq!(
        (out.status.code(), log.as_str()),
        (Some(1), "selected\nselected\n"),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(out.stderr, b"ckc: certify: fx: stage_grammar_failed.\n");
    let (out, log) = run(&old);
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!((out.status.code(), log.as_str()), (Some(2), "old\n"));
    assert!(
        out.stderr
            .starts_with(b"ckc: swipl-version: expected 11.0.4, found: "),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn help_answers_with_the_usage_on_stdout() {
    for flag in ["--help", "-h", "help"] {
        let out = ckc(&[flag]);
        assert_eq!(out.status.code(), Some(0), "{flag}");
        assert!(out.stdout.starts_with(b"usage: ckc "), "{flag}");
        assert!(out.stderr.is_empty(), "{flag}");
    }
}

// A fixture repository for the stage tests (contract qlf): the positive query fixture's
// guideline `fx`, the repository's fork + M6 driver by symlink, and a Clex copy the test may
// spoil. `CKC_QLF_TEST_BIN` selects a prebuilt binary for red replay.
#[cfg(unix)]
fn qlf_root(name: &str, clex_tail: &[u8]) -> (PathBuf, PathBuf) {
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let dir = std::env::temp_dir().join(format!("ckc-cli-qlf-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let root = dir.join("root");
    std::fs::create_dir_all(root.join("rust/ckc")).unwrap();
    std::fs::create_dir_all(root.join("vendor/clex")).unwrap();
    std::os::unix::fs::symlink(repo.join("rust/ckc/prolog"), root.join("rust/ckc/prolog")).unwrap();
    std::os::unix::fs::symlink(repo.join("vendor/ape"), root.join("vendor/ape")).unwrap();
    let mut clex = std::fs::read(repo.join("vendor/clex/clex_lexicon.pl")).unwrap();
    clex.extend_from_slice(clex_tail);
    std::fs::write(root.join("vendor/clex/clex_lexicon.pl"), clex).unwrap();
    let copy = Command::new("cp")
        .arg("-a")
        .arg(repo.join("tests/queries/green/positive/tree/guidelines"))
        .arg(root.join("guidelines"))
        .status()
        .unwrap();
    assert!(copy.success());
    (dir, root)
}

#[cfg(unix)]
fn qlf_ckc(root: &std::path::Path, args: &[&str], swipl: Option<&std::path::Path>) -> Output {
    let bin = std::env::var_os("CKC_QLF_TEST_BIN")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_BIN_EXE_ckc")));
    let mut command = Command::new(bin);
    command.args(args).current_dir(root);
    if let Some(swipl) = swipl {
        command.env("SWIPL", swipl);
    }
    command.output().unwrap()
}

// The SWI-Prolog program the shell resolves (REFERENCE § Running: SWIPL, else PATH).
#[cfg(unix)]
fn real_swipl() -> PathBuf {
    use std::os::unix::fs::PermissionsExt;
    if let Some(path) = std::env::var_os("SWIPL") {
        return PathBuf::from(path);
    }
    std::env::split_paths(&std::env::var_os("PATH").unwrap())
        .map(|dir| dir.join("swipl"))
        .find(|p| std::fs::metadata(p).is_ok_and(|m| m.permissions().mode() & 0o111 != 0))
        .expect("swipl on PATH")
}

// Each per-document SWI-Prolog process of `ckc compile` + `ckc certify` loads the staged
// Clex from its `.qlf` (contract qlf P1). A SWIPL wrapper probes every stage an invocation
// names — the compiler's `-s <stage>/prolog/ace_to_pl.pl`, the M6 driver's `<stage>` argument —
// by loading that stage's `clex` with `verbose_load(full)`, then runs the real program.
#[test]
#[cfg(unix)]
fn per_document_processes_load_clex_from_its_qlf() {
    use std::os::unix::fs::PermissionsExt;
    let (dir, root) = qlf_root("load", b"");
    let log = dir.join("probes");
    let wrapper = dir.join("swipl");
    let script = format!(
        "#!/bin/sh\nfor a in \"$@\"; do\n  case \"$a\" in\n    */ape-stage) d=$a ;;\n    */ape-stage/prolog/ace_to_pl.pl) d=${{a%/prolog/ace_to_pl.pl}} ;;\n    *) continue ;;\n  esac\n  '{real}' -f none -F none -g \"set_prolog_flag(verbose_load, full), use_module('$d/prolog/lexicon/clex'), halt.\" -t halt 2>&1 | grep -o 'clex_lexicon [a-z]* into clex' >> '{log}'\ndone\nexec '{real}' \"$@\"\n",
        real = real_swipl().display(),
        log = log.display()
    );
    std::fs::write(&wrapper, script).unwrap();
    std::fs::set_permissions(&wrapper, std::fs::Permissions::from_mode(0o755)).unwrap();
    for args in [["compile", "fx"], ["certify", "fx"]] {
        std::fs::remove_file(&log).ok();
        let out = qlf_ckc(&root, &args, Some(&wrapper));
        let probes = std::fs::read_to_string(&log).unwrap_or_default();
        assert_eq!(
            out.status.code(),
            Some(0),
            "{args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(
            !probes.is_empty(),
            "{args:?}: no per-document process probed"
        );
        assert!(
            probes.lines().all(|l| l == "clex_lexicon loaded into clex"),
            "{args:?}: {probes}"
        );
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

// A malformed Clex stops the stage (contract qlf P2): per-document processes load the `.qlf`
// in silence, so the qcompile run alone sees the syntax error and must refuse it.
#[test]
#[cfg(unix)]
fn a_malformed_clex_stops_the_stage() {
    let (dir, root) = qlf_root("malformed", b"\nnoun_sg(spoiled, spoiled, neutr.\n");
    let out = qlf_ckc(&root, &["compile", "fx"], None);
    let err = String::from_utf8_lossy(&out.stderr).into_owned();
    assert_eq!(out.status.code(), Some(2), "{err}");
    assert!(
        err.starts_with("ckc: ape-stage: clex qcompile rc "),
        "{err}"
    );
    assert!(err.contains("Syntax error"), "{err}");
    let out = qlf_ckc(&root, &["certify", "fx"], None);
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(
        (out.status.code(), out.stderr.as_slice()),
        (
            Some(1),
            b"ckc: certify: fx: stage_lexicon_failed.\n".as_slice()
        ),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
}
