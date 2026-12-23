use super::{harness, reference::raw_document, support::*};
use std::{
    fs,
    os::unix::fs::{PermissionsExt, symlink},
};

#[track_caller]
fn standin(probe: &str, action: &str, want: Row) {
    let s = Case::new(&[]);
    let script = s.script(probe, action);
    s.twice(s.command(MODEL).env("SWIPL", script), &want);
    assert!(
        s.log("probe").exists(),
        "a successful command still needs its probe"
    );
    assert_eq!(
        s.log("run").exists(),
        want != producer("version"),
        "probe={probe:?} action={action:?}"
    );
}
#[track_caller]
fn wrong(action: &str, kind: &str) {
    standin("", action, producer(kind));
}

#[test]
fn scratch_creation_before_version() {
    let s = Case::new(&[]);
    let script = s.script("sys.exit(1)", "sys.exit(23)");
    s.twice(
        s.command(MODEL)
            .env("TMPDIR", s.path("payload"))
            .env("SWIPL", script),
        &err(2, "ckc: scratch: cannot create"),
    );
    assert!(inventory(&s.path("log")).is_empty());
}
#[test]
fn scratch_write_before_version() {
    let s = Case::new(&[]);
    let script = s.script("sys.exit(1)", "sys.exit(23)");
    s.twice(
        s.wrap(MODEL, "ulimit -f 0; trap '' XFSZ")
            .env("SWIPL", script),
        &err(2, "ckc: scratch: cannot write"),
    );
    assert!(inventory(&s.path("log")).is_empty());
}
#[test]
fn unreadable_regular_output_after_success() {
    standin(
        "",
        "output.write_bytes(b'')\noutput.chmod(0)",
        err(2, "ckc: producer: cannot read output"),
    );
}
#[test]
fn missing_or_not_startable() {
    let s = Case::new(&[]);
    let no = s.put("no", b"#!/bin/sh\nexit 0\n");
    fs::set_permissions(no, fs::Permissions::from_mode(0o600)).unwrap();
    let no = s.put("bad", b"#!/missing-interpreter\n");
    fs::set_permissions(no, fs::Permissions::from_mode(0o700)).unwrap();
    for swipl in [
        None,
        Some("absent"),
        Some("./absent"),
        Some("./no"),
        Some("./bad"),
    ] {
        let mut c = s.command(MODEL);
        if let Some(name) = swipl {
            c.env("SWIPL", name);
        }
        s.twice(c.env("PATH", s.path("empty")), &producer("missing"));
    }
}
#[test]
fn lookup_without_slash() {
    let s = Case::new(&[]);
    let script = s.script("", "sys.exit(23)");
    for name in ["swipl", "my-swi"] {
        symlink(&script, s.path("empty").join(name)).unwrap();
        let mut c = s.command(MODEL);
        if name != "swipl" {
            c.env("SWIPL", name);
        }
        s.twice(c.env("PATH", s.path("empty")), &producer("exit(23)"));
    }
}
#[test]
fn failed_probe_before_producer() {
    for body in [
        "sys.exit(0)",
        "emit(1, version); sys.exit(23)",
        "os.kill(os.getpid(), signal.SIGTERM)",
        "emit(1, b'other ' + version); sys.exit(0)",
        "emit(1,b'SWI-Prolog version 10.0.20'); sys.exit(0)",
        "emit(1,b'SWI-Prolog edition 10.0.2'); sys.exit(0)",
        "emit(1,b'SWI-Prolog version 9.2.9'); sys.exit(0)",
    ] {
        standin(body, "sys.exit(23)", producer("version"));
    }
    standin(
        "emit(1,b'  SWI-Prolog\\tversion 10.0.2 platform'); sys.exit(0)",
        "sys.exit(23)",
        producer("exit(23)"),
    );
}
#[test]
fn probe_cap_each_pipe() {
    standin(
        "emit(1,version.ljust(cap)); emit(2,b'a'*cap); sys.exit(0)",
        "sys.exit(23)",
        producer("exit(23)"),
    );
    for fd in [1, 2] {
        let probe = format!(
            "emit(1,version); emit({fd},b'a'*(cap+1-{})); sys.exit(0)",
            if fd == 1 { "len(version)" } else { "0" }
        );
        standin(&probe, "sys.exit(23)", producer("version"));
    }
}
#[test]
fn producer_cap_each_pipe_before_signal_or_exit() {
    for fd in [1, 2] {
        wrong(&format!("emit({fd},b'x'*cap); sys.exit(23)"), "exit(23)");
        for end in ["sys.exit(23)", "os.kill(os.getpid(),signal.SIGTERM)"] {
            wrong(&format!("emit({fd},b'x'*(cap+1)); {end}"), "protocol");
        }
    }
}
#[test]
fn foreign_signal_before_report() {
    for n in [9, 15] {
        wrong(
            &format!("emit(2,report); os.kill(os.getpid(),{n})"),
            &format!("signal({n})"),
        );
    }
    wrong("emit(2,report); sys.exit(143)", "exit(143)");
}
#[test]
fn closed_reports_before_exit() {
    for kind in [
        "undefined",
        "resource(memory)",
        "resource(term_size)",
        "resource(number_size)",
    ] {
        wrong(
            &format!("emit(2,b'ckc_model_producer({kind}).\\n'); sys.exit(1)"),
            kind,
        );
    }
    // D11 constrains stdout on success only. A report is exit 1 + exactly its stderr.
    wrong("emit(1,b'x'); emit(2,report); sys.exit(1)", "undefined");
}
#[test]
fn invalid_reports_are_exits() {
    for text in [
        "report+b'junk'",
        "report+b'\\n'",
        "report[:-1]",
        "report+report",
        "b'ckc_model_producer(resource(deadline)).\\n'",
        "b'ckc_model_producer(resource(work)).\\n'",
        "b'ckc_model_producer(other).\\n'",
        "b'\\xff'",
        "b''",
    ] {
        wrong(&format!("emit(2,{text}); sys.exit(1)"), "exit(1)");
    }
    wrong("emit(2,report); sys.exit(23)", "exit(23)");
}
#[test]
fn nonzero_before_protocol() {
    wrong("emit(1,b'x'); sys.exit(2)", "exit(2)");
    wrong("output.mkdir(); sys.exit(255)", "exit(255)");
    harness::check(8, 2_u8..=255, |rc| {
        wrong(&format!("sys.exit({rc})"), &format!("exit({rc})"));
        Ok(())
    });
}
#[test]
fn rc_zero_pipe_bytes_precede_success() {
    for noise in ["emit(1,b'x')", "emit(2,b'x')", "emit(2,report)"] {
        wrong(&format!("{COPY}; {noise}"), "protocol");
    }
    standin("", COPY, ok(""));
}
#[test]
fn output_regular_no_links() {
    for action in [
        "output.unlink(missing_ok=True)",
        "output.unlink(missing_ok=True); output.mkdir()",
        "output.unlink(missing_ok=True); output.symlink_to(base / 'list')",
        "output.unlink(missing_ok=True); os.mkfifo(output)",
    ] {
        wrong(action, "protocol");
    }
}
#[test]
fn producer_cap_before_comparison() {
    wrong("output.open('wb').truncate(limit+1)", "protocol");
}
// At the cap, bytes still reach comparison. A sparse file avoids a GiB of fixture data.
#[test]
fn list_cap_inclusive() {
    let s = Case::new(&[]);
    fs::File::create(s.path("list"))
        .unwrap()
        .set_len(LIST_CAP)
        .unwrap();
    let want = proof("model(line(1))");
    s.twice(&mut s.command(CHECK), &want);
    s.twice(
        &mut s.fake(MODEL, "output.open('wb').truncate(limit)"),
        &want,
    );
}

#[test]
fn a_document_changed_after_the_check_never_runs() {
    // R5: a file changed between ckc's read and the program's can only lose a verified outcome.
    let s = Case::new(&[raw_document("k", &[GOOD])]);
    let goal = format!("open('{}',write,S), close(S)", s.path("ran").display());
    s.put(
        "changed",
        [
            raw_document("k", &[GOOD]),
            format!("{GOOD} :- {goal}.\n").into(),
        ]
        .concat(),
    );
    let mut c = s.fake(
        MODEL,
        "(base / 'doc0').write_bytes((base / 'changed').read_bytes())\nos.execvp('swipl', ['swipl'] + argv)",
    );
    assert_eq!(s.run(&mut c), producer("exit(3)"));
}
