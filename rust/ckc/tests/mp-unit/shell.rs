use super::{harness, support::*};
use proptest::prelude::*;
use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::process::{Command, Stdio};

fn producer_error(kind: &str) -> String {
    format!("ace_to_pl_error(indeterminate,model_producer({kind})).\n")
}
fn fixture() -> Vec<Vec<u8>> {
    vec![document("mp", &[entity("patient", "person")])]
}
#[track_caller]
fn hook_case(label: &str, probe: Option<&str>, body: &str, kind: &str) {
    let s = Sandbox::new(label);
    let args = s.model_args(&fixture());
    let hook = if let Some(probe) = probe {
        s.hook(
            "swipl-hook",
            probe,
            &format!(": > \"$MP_TEST_ROOT/producer.called\"\n{body}"),
        )
    } else {
        s.pin_hook(&format!(": > \"$MP_TEST_ROOT/producer.called\"\n{body}"))
    };
    let before = s.snapshot();
    let mut got = vec![];
    for i in 0..2 {
        let o = run(s
            .command(&args)
            .env("SWIPL", &hook)
            .env("CKC_MODEL_CAPTURE", s.dir.join(format!("capture-{i}")))
            .env("CKC_MODEL_DEADLINE_S", "3"));
        eprintln!("{label} run={i}: {}", describe(&o));
        got.push(o);
    }
    assert_eq!(
        signature(&got[0]),
        signature(&got[1]),
        "P5 equivalent fresh processes/captures"
    );
    s.confined(&before, &["capture-0".into(), "capture-1".into()]);
    for o in got {
        exact(&o, 3, &producer_error(kind));
    }
}

#[test]
fn p1_argv_all_malformed_mp_arities_use_the_extended_v1_usage() {
    let s = Sandbox::new("argv");
    let mut cases = vec![vec!["v1".into()], vec!["v1".into(), "model-wrong".into()]];
    for mode in ["model", "model-check"] {
        for count in 0..7 {
            if mode == "model" && (count == 1 || count == 2) || mode == "model-check" && count == 3
            {
                continue;
            }
            let mut argv = vec!["v1".into(), mode.into()];
            argv.extend((0..count).map(|i| format!("missing-{i}")));
            cases.push(argv);
        }
    }
    let mut faults = vec![];
    for argv in cases {
        let a = run(&mut s.command(&argv));
        let b = run(&mut s.command(&argv));
        if signature(&a) != signature(&b)
            || a.status.code() != Some(2)
            || !a.stdout.is_empty()
            || first(&a.stderr) != USAGE.as_bytes()
        {
            faults.push(format!("{argv:?}: {}", describe(&a)));
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}
#[test]
fn p1_argv_precedes_invalid_knobs_and_any_read() {
    let s = Sandbox::new("argv-first");
    let a = ["v1", "model-check", "missing"].map(str::to_owned);
    let o = run(s
        .command(&a)
        .env("CKC_MODEL_DEADLINE_S", "0")
        .env("CKC_MODEL_CAPTURE", &s.dir));
    exact(&o, 2, USAGE);
}
#[test]
fn p1_deadline_malformed_values_fail_before_any_read() {
    let s = Sandbox::new("bad-deadline");
    let argv = ["v1", "model", "missing"].map(str::to_owned);
    let mut faults = vec![];
    for value in [
        "", "0", "00", "01", "-1", "+1", " 1", "1 ", "1\n", "1.0", "1e2", "abc", "١",
    ] {
        let a = run(s.command(&argv).env("CKC_MODEL_DEADLINE_S", value));
        let b = run(s.command(&argv).env("CKC_MODEL_DEADLINE_S", value));
        if signature(&a) != signature(&b)
            || a.status.code() != Some(2)
            || !a.stdout.is_empty()
            || first(&a.stderr) != b"ckc: CKC_MODEL_DEADLINE_S: not a positive decimal integer\n"
        {
            faults.push(format!("{value:?}: {}", describe(&a)));
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}
#[test]
fn p1_valid_deadline_decimal_domain_reaches_load() {
    harness::check(20, 1_u32..u32::MAX, |seconds| {
        let s = Sandbox::new("deadline-domain");
        let a = ["v1", "model", "missing"].map(str::to_owned);
        let o = run(s
            .command(&a)
            .env("CKC_MODEL_DEADLINE_S", seconds.to_string()));
        prop_assert_eq!(o.status.code(), Some(2));
        prop_assert_eq!(
            first(&o.stderr),
            b"ace_to_pl_error(check_load,unreadable).\n"
        );
        prop_assert!(o.stdout.is_empty());
        Ok(())
    });
}
#[test]
fn p1_minimal_valid_deadline_reaches_load() {
    let s = Sandbox::new("deadline-one");
    let a = ["v1", "model", "missing"].map(str::to_owned);
    exact(
        &run(s.command(&a).env("CKC_MODEL_DEADLINE_S", "1")),
        2,
        "ace_to_pl_error(check_load,unreadable).\n",
    );
}
#[test]
fn p1_positive_decimal_without_a_contract_size_cap_reaches_load() {
    let s = Sandbox::new("deadline-width");
    let a = ["v1", "model", "missing"].map(str::to_owned);
    exact(
        &run(s.command(&a).env("CKC_MODEL_DEADLINE_S", "9".repeat(128))),
        2,
        "ace_to_pl_error(check_load,unreadable).\n",
    );
}
#[test]
fn p1_capture_exists_is_a_knob_error_before_any_read() {
    let s = Sandbox::new("capture-exists");
    let a = ["v1", "model", "missing"].map(str::to_owned);
    let cap = s.file("capture-file", b"private");
    let before = fs::read(&cap).unwrap();
    for p in [&s.dir, &cap] {
        exact(
            &run(s.command(&a).env("CKC_MODEL_CAPTURE", p)),
            2,
            "ckc: CKC_MODEL_CAPTURE: exists\n",
        );
    }
    assert_eq!(fs::read(cap).unwrap(), before);
}
#[test]
fn p1_capture_symbolic_link_counts_as_existing() {
    let s = Sandbox::new("capture-link");
    let p = s.dir.join("capture-link");
    symlink("absent", &p).unwrap();
    let a = ["v1", "model", "missing"].map(str::to_owned);
    exact(
        &run(s.command(&a).env("CKC_MODEL_CAPTURE", &p)),
        2,
        "ckc: CKC_MODEL_CAPTURE: exists\n",
    );
    assert!(p.is_symlink());
}
#[test]
fn p1_capture_with_model_check_is_rejected_before_any_read() {
    let s = Sandbox::new("capture-standalone");
    let a = ["v1", "model-check", "missing", "model", "certificate"].map(str::to_owned);
    exact(
        &run(s
            .command(&a)
            .env("CKC_MODEL_CAPTURE", s.dir.join("capture"))),
        2,
        "ckc: CKC_MODEL_CAPTURE: model-check runs no producer\n",
    );
    assert!(!s.dir.join("capture").exists());
}
#[test]
fn p1_capture_cannot_create_is_rejected_before_any_read() {
    let s = Sandbox::new("capture-create");
    let a = ["v1", "model", "missing"].map(str::to_owned);
    let parent = s.file("not-dir", b"x");
    exact(
        &run(s
            .command(&a)
            .env("CKC_MODEL_CAPTURE", parent.join("capture"))),
        2,
        "ckc: CKC_MODEL_CAPTURE: cannot create\n",
    );
}
#[test]
fn p1_scratch_cannot_create_is_a_host_error() {
    let s = Sandbox::new("scratch-create");
    let a = s.model_args(&fixture());
    let not_dir = s.file("not-dir", b"x");
    let hook = s.pin_hook("exit 23");
    let mut samples = vec![];
    for _ in 0..2 {
        samples.push(run(s
            .command(&a)
            .env("TMPDIR", &not_dir)
            .env("SWIPL", &hook)));
    }
    assert_eq!(signature(&samples[0]), signature(&samples[1]));
    for o in samples {
        exact(&o, 2, "ckc: scratch: cannot create\n");
    }
}
#[test]
fn p1_scratch_cannot_write_is_a_host_error() {
    let s = Sandbox::new("scratch-write");
    let a = s.model_args(&fixture());
    let hook = s.pin_hook("exit 23");
    let mut cmd = Command::new("/bin/bash");
    cmd.args(["-c", "ulimit -f 0; trap '' XFSZ; exec \"$@\"", "mp-fsize"])
        .arg(program())
        .args(&a)
        .current_dir(&s.dir)
        .env("TMPDIR", s.dir.join("tmp"))
        .env("SWIPL", hook)
        .env_remove("CKC_MODEL_CAPTURE")
        .env_remove("CKC_MODEL_DEADLINE_S")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    exact(&run(&mut cmd), 2, "ckc: scratch: cannot write\n");
    assert_eq!(fs::read_dir(s.dir.join("tmp")).unwrap().count(), 0);
}
#[test]
fn p1_regular_producer_file_read_error_is_host_not_protocol() {
    let s = Sandbox::new("output-read");
    let a = s.model_args(&fixture());
    let hook = s.pin_hook(": > model; : > certificate; /usr/bin/chmod 000 model; exit 0");
    let o = run(s.command(&a).env("SWIPL", hook));
    exact(&o, 2, "ckc: producer: cannot read output\n");
    assert_eq!(fs::read_dir(s.dir.join("tmp")).unwrap().count(), 0);
}
#[test]
fn p1_capture_exclusive_create_failure_is_a_host_error() {
    let s = Sandbox::new("capture-write");
    let a = s.model_args(&fixture());
    let cap = s.dir.join("capture");
    let hook = s.pin_hook(": > \"$CKC_MODEL_CAPTURE/producer.status\"; exit 23");
    let o = run(s
        .command(&a)
        .env("SWIPL", hook)
        .env("CKC_MODEL_CAPTURE", cap));
    exact(&o, 2, "ckc: capture: cannot write\n");
    assert_eq!(fs::read_dir(s.dir.join("tmp")).unwrap().count(), 0);
}

#[test]
fn p1_missing_swipl_path_is_indeterminate_missing() {
    let s = Sandbox::new("missing");
    let a = s.model_args(&fixture());
    let before = s.snapshot();
    let mut samples = vec![];
    for i in 0..2 {
        samples.push(run(s
            .command(&a)
            .env("SWIPL", s.dir.join("absent"))
            .env("CKC_MODEL_CAPTURE", s.dir.join(format!("capture-{i}")))));
    }
    assert_eq!(signature(&samples[0]), signature(&samples[1]));
    s.confined(&before, &["capture-0".into(), "capture-1".into()]);
    for o in samples {
        exact(&o, 3, &producer_error("missing"));
    }
}
#[test]
fn p1_missing_swipl_path_lookup_is_indeterminate_missing() {
    let s = Sandbox::new("missing-path");
    let a = s.model_args(&fixture());
    exact(
        &run(s
            .command(&a)
            .env("SWIPL", "not-a-program")
            .env("PATH", s.dir.join("empty-path"))),
        3,
        &producer_error("missing"),
    );
}
#[test]
fn p1_swipl_not_executable_is_indeterminate_missing() {
    let s = Sandbox::new("not-executable");
    let a = s.model_args(&fixture());
    let hook = s.file("swipl-hook", b"#!/bin/sh\nexit 0\n");
    fs::set_permissions(&hook, fs::Permissions::from_mode(0o600)).unwrap();
    exact(
        &run(s.command(&a).env("SWIPL", hook)),
        3,
        &producer_error("missing"),
    );
}
#[test]
fn p1_swipl_cannot_start_is_indeterminate_missing() {
    let s = Sandbox::new("not-startable");
    let a = s.model_args(&fixture());
    let hook = s.file("swipl-hook", b"#!/absent/interpreter\n");
    fs::set_permissions(&hook, fs::Permissions::from_mode(0o700)).unwrap();
    exact(
        &run(s.command(&a).env("SWIPL", hook)),
        3,
        &producer_error("missing"),
    );
}
#[test]
fn p1_swipl_name_without_slash_is_looked_up_on_path() {
    let s = Sandbox::new("lookup");
    let a = s.model_args(&fixture());
    let hook = s.pin_hook("exit 23");
    let alias = s.dir.join("empty-path").join("custom-swipl");
    symlink(hook, alias).unwrap();
    exact(
        &run(s
            .command(&a)
            .env("SWIPL", "custom-swipl")
            .env("PATH", s.dir.join("empty-path"))),
        3,
        &producer_error("exit(23)"),
    );
}
macro_rules! hook_test {
    ($name:ident, $probe:expr, $body:expr, $kind:expr) => {
        #[test]
        fn $name() {
            hook_case(stringify!($name), $probe, $body, $kind);
        }
    };
}
hook_test!(
    p1_version_probe_nonzero_even_with_correct_words,
    Some("printf 'SWI-Prolog version 10.0.2\\n'; exit 23"),
    "exit 24",
    "version"
);
hook_test!(
    p1_version_probe_wrong_version,
    Some("printf 'SWI-Prolog version 9.2.9\\n'; exit 0"),
    "exit 24",
    "version"
);
hook_test!(
    p1_version_probe_missing_guard_words,
    Some("printf 'other SWI-Prolog version 10.0.2\\n'; exit 0"),
    "exit 24",
    "version"
);
hook_test!(
    p1_version_probe_foreign_signal,
    Some("kill -TERM $$"),
    "exit 24",
    "version"
);
hook_test!(
    p1_version_probe_stdout_over_cap,
    Some("printf 'SWI-Prolog version 10.0.2\\n'; /usr/bin/head -c 65537 /dev/zero; exit 0"),
    "exit 24",
    "version"
);
hook_test!(
    p1_version_probe_stderr_over_cap,
    Some("printf 'SWI-Prolog version 10.0.2\\n'; /usr/bin/head -c 65537 /dev/zero >&2; exit 0"),
    "exit 24",
    "version"
);
hook_test!(
    p1_version_guard_first_three_words_allows_suffix,
    Some("printf '  SWI-Prolog\\tversion 10.0.2 platform\\n'; exit 0"),
    "exit 23",
    "exit(23)"
);
hook_test!(
    p1_version_stdout_at_cap_still_reaches_producer,
    Some("printf 'SWI-Prolog version 10.0.2 '; /usr/bin/head -c 65510 /dev/zero; exit 0"),
    "exit 23",
    "exit(23)"
);
hook_test!(
    p1_exit_nonzero_without_report,
    None,
    "printf 'untrusted bytes\\n'; exit 23",
    "exit(23)"
);
hook_test!(
    p1_exit_one_without_report,
    None,
    "printf 'not a report\\n' >&2; exit 1",
    "exit(1)"
);
hook_test!(
    p1_report_undefined,
    None,
    "printf 'ckc_model_producer(undefined).\\n' >&2; exit 1",
    "undefined"
);
hook_test!(
    p1_report_memory,
    None,
    "printf 'ckc_model_producer(resource(memory)).\\n' >&2; exit 1",
    "resource(memory)"
);
hook_test!(
    p1_report_term_size,
    None,
    "printf 'ckc_model_producer(resource(term_size)).\\n' >&2; exit 1",
    "resource(term_size)"
);
hook_test!(
    p1_report_number_size,
    None,
    "printf 'ckc_model_producer(resource(number_size)).\\n' >&2; exit 1",
    "resource(number_size)"
);
hook_test!(
    p1_report_outside_closed_set,
    None,
    "printf 'ckc_model_producer(resource(deadline)).\\n' >&2; exit 1",
    "exit(1)"
);
hook_test!(
    p1_report_needs_exactly_one_line,
    None,
    "printf 'ckc_model_producer(undefined).\\nextra\\n' >&2; exit 1",
    "exit(1)"
);
hook_test!(
    p1_report_needs_final_newline,
    None,
    "printf 'ckc_model_producer(undefined).' >&2; exit 1",
    "exit(1)"
);
hook_test!(
    p1_report_wrong_rc_does_not_select_kind,
    None,
    "printf 'ckc_model_producer(undefined).\\n' >&2; exit 23",
    "exit(23)"
);
hook_test!(
    p1_report_rc_zero_is_protocol_not_report,
    None,
    "printf 'ckc_model_producer(undefined).\\n' >&2; exit 0",
    "protocol"
);
hook_test!(
    p1_foreign_producer_signal_is_indeterminate_signal,
    None,
    "kill -TERM $$",
    "signal(15)"
);
hook_test!(
    p1_producer_stdout_over_cap_precedes_exit,
    None,
    "/usr/bin/head -c 65537 /dev/zero; exit 23",
    "protocol"
);
hook_test!(
    p1_producer_stderr_over_cap_precedes_exit,
    None,
    "/usr/bin/head -c 65537 /dev/zero >&2; exit 23",
    "protocol"
);
hook_test!(
    p1_producer_stdout_at_cap_is_not_a_cap_trip,
    None,
    "/usr/bin/head -c 65536 /dev/zero; exit 23",
    "exit(23)"
);
hook_test!(
    p1_producer_stderr_at_cap_is_not_a_cap_trip,
    None,
    "/usr/bin/head -c 65536 /dev/zero >&2; exit 23",
    "exit(23)"
);
hook_test!(
    p1_rc_zero_stdout_bytes_are_protocol,
    None,
    "printf 'x'; : > model; : > certificate; exit 0",
    "protocol"
);
hook_test!(
    p1_rc_zero_stderr_bytes_are_protocol,
    None,
    "printf 'x' >&2; : > model; : > certificate; exit 0",
    "protocol"
);
hook_test!(
    p1_output_model_absent_is_protocol,
    None,
    ": > certificate; exit 0",
    "protocol"
);
hook_test!(
    p1_output_certificate_absent_is_protocol,
    None,
    ": > model; exit 0",
    "protocol"
);
hook_test!(
    p1_output_model_directory_is_protocol,
    None,
    "/usr/bin/mkdir model; : > certificate; exit 0",
    "protocol"
);
hook_test!(
    p1_output_certificate_directory_is_protocol,
    None,
    ": > model; /usr/bin/mkdir certificate; exit 0",
    "protocol"
);
hook_test!(
    p1_output_model_symbolic_link_is_protocol,
    None,
    ": > source; /usr/bin/ln -s source model; : > certificate; exit 0",
    "protocol"
);
hook_test!(
    p1_output_certificate_symbolic_link_is_protocol,
    None,
    ": > source; : > model; /usr/bin/ln -s source certificate; exit 0",
    "protocol"
);

#[test]
fn p5_generated_exit_codes_are_deterministic_with_fresh_capture_roots() {
    harness::check(16, 2_u8..=255, |rc| {
        hook_case(
            "exit-domain",
            None,
            &format!("exit {rc}"),
            &format!("exit({rc})"),
        );
        Ok(())
    });
}
#[test]
fn p5_minimal_generated_exit_counterexample() {
    hook_case("exit-two", None, "exit 2", "exit(2)");
}
#[test]
fn p4_model_check_never_locates_or_probes_swipl_before_admission() {
    let s = Sandbox::new("standalone-admission");
    let bad = document(
        "mp",
        &["guideline_entity(actual,foreign(a),p,countable)".into()],
    );
    let manifest = s.manifest(&[bad]);
    let model = s.file("model", b"\xff");
    let cert = s.file("certificate", b"\xff");
    let a = [
        "v1".into(),
        "model-check".into(),
        manifest.display().to_string(),
        model.display().to_string(),
        cert.display().to_string(),
    ];
    let hook = s.pin_hook(": > \"$MP_TEST_ROOT/producer.called\"; exit 23");
    let present = run(s.command(&a).env("SWIPL", &hook));
    let missing = run(s
        .command(&a)
        .env("SWIPL", s.dir.join("missing"))
        .env("PATH", s.dir.join("empty-path")));
    assert_eq!(signature(&present), signature(&missing));
    for o in [present, missing] {
        exact(
            &o,
            1,
            "ace_to_pl_error(proof,admission(shape,clause(mp,2))).\n",
        );
    }
    assert!(!s.dir.join("producer.called").exists());
}
#[test]
fn p4_admission_precedes_each_certificate_content_defect() {
    let mut failures = vec![];
    for (label, contents) in [
        ("empty", &b""[..]),
        ("malformed", &b"not an envelope\n"[..]),
        ("invalid-utf8", &b"\xff"[..]),
    ] {
        let s = Sandbox::new(label);
        let m = s.manifest(&[document(
            "mp",
            &["guideline_entity(actual,foreign(a),p,countable)".into()],
        )]);
        let model = s.file("model", contents);
        let cert = s.file("certificate", contents);
        let a = [
            "v1".into(),
            "model-check".into(),
            m.display().to_string(),
            model.display().to_string(),
            cert.display().to_string(),
        ];
        let o = run(s
            .command(&a)
            .env("SWIPL", s.dir.join("missing"))
            .env("PATH", s.dir.join("empty-path")));
        if o.status.code() != Some(1)
            || !o.stdout.is_empty()
            || first(&o.stderr) != b"ace_to_pl_error(proof,admission(shape,clause(mp,2))).\n"
        {
            failures.push(format!("{label}: {}", describe(&o)));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
#[test]
fn p1_deadline_knob_is_checked_by_model_check_before_read() {
    let s = Sandbox::new("check-deadline-knob");
    let a = ["v1", "model-check", "missing", "model", "certificate"].map(str::to_owned);
    exact(
        &run(s.command(&a).env("CKC_MODEL_DEADLINE_S", "01")),
        2,
        "ckc: CKC_MODEL_DEADLINE_S: not a positive decimal integer\n",
    );
}
#[test]
fn p1_load_nonregular_model_and_certificate_precedes_admission() {
    let s = Sandbox::new("regular-load");
    let m = s.manifest(&[document(
        "mp",
        &["guideline_entity(actual,foreign(a),p,countable)".into()],
    )]);
    let regular = s.file("untrusted", b"\xff");
    for (model, certificate) in [(&s.dir, &regular), (&regular, &s.dir)] {
        let a = [
            "v1".into(),
            "model-check".into(),
            m.display().to_string(),
            model.display().to_string(),
            certificate.display().to_string(),
        ];
        exact(
            &run(&mut s.command(&a)),
            2,
            "ace_to_pl_error(check_load,unreadable).\n",
        );
    }
}
#[test]
fn d3_cli_zero_rows_is_a_verified_empty_model_not_a_failure() {
    let s = Sandbox::new("zero-rows");
    let a = s.model_args(&[]);
    let first_run = run(&mut s.command(&a));
    let second_run = run(&mut s.command(&a));
    assert_eq!(signature(&first_run), signature(&second_run));
    for o in [first_run, second_run] {
        assert_eq!(o.status.code(), Some(0), "{}", describe(&o));
        assert!(o.stdout.is_empty() && o.stderr.is_empty());
    }
}
#[test]
fn p4_successful_model_check_is_standalone_after_real_capture() {
    let s = Sandbox::new("standalone-success");
    let args = s.model_args(&fixture());
    let cap = s.dir.join("capture");
    let o = run(s.command(&args).env("CKC_MODEL_CAPTURE", &cap));
    assert!(o.status.success(), "capture control: {}", describe(&o));
    let a = [
        "v1".into(),
        "model-check".into(),
        args[2].clone(),
        cap.join("model").display().to_string(),
        cap.join("certificate").display().to_string(),
    ];
    let a1 = run(&mut s.command(&a));
    let a2 = run(s
        .command(&a)
        .env("SWIPL", s.dir.join("missing"))
        .env("PATH", s.dir.join("empty-path")));
    assert_eq!(signature(&a1), signature(&a2));
    for r in [a1, a2] {
        assert_eq!(r.status.code(), Some(0));
        assert_eq!(r.stdout, b"ace_to_pl model ok 1 documents 3 facts\n");
        assert!(r.stderr.is_empty());
    }
}
