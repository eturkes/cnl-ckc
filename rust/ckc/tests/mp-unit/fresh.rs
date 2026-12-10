use super::support::*;
use std::process::{Command, Stdio};

// Equal wrong outcomes do not pass: every selected child test must succeed first.
#[test]
fn p5_every_constructed_checker_and_shell_row_is_process_deterministic() {
    let exe = std::env::current_exe().unwrap();
    let listed = Command::new(&exe)
        .args(["--list", "--format", "terse"])
        .output()
        .unwrap();
    assert!(listed.status.success());
    let names = String::from_utf8(listed.stdout)
        .unwrap()
        .lines()
        .filter_map(|l| l.strip_suffix(": test"))
        .filter(|n| {
            n.starts_with("shell::p1_")
                || n.starts_with("kernel::p1_") && !n.contains("non_ground_direct_fact")
                || n.starts_with("process::p3_deadline_")
                || *n == "process::p3_capture_cleanup_write_failure_does_not_replace_deadline"
        })
        .map(str::to_owned)
        .collect::<Vec<_>>();
    assert!(
        names.len() > 50,
        "positive control: all constructed row families selected"
    );
    for name in names {
        let mut observations = vec![];
        for _ in 0..2 {
            let o = run(Command::new(&exe)
                .args([&name, "--exact", "--nocapture", "--test-threads=1"])
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped()));
            assert!(
                o.status.success(),
                "row {name} must pass before determinism counts: {}\n{}",
                String::from_utf8_lossy(&o.stdout),
                String::from_utf8_lossy(&o.stderr)
            );
            let lines = String::from_utf8(o.stderr)
                .unwrap()
                .lines()
                .filter(|l| l.starts_with("MP-OBS "))
                .map(str::to_owned)
                .collect::<Vec<_>>();
            assert!(
                !lines.is_empty(),
                "row {name} emitted no frozen-outcome observation"
            );
            observations.push(lines);
        }
        assert_eq!(
            observations[0], observations[1],
            "fresh-process frozen bytes differ for {name}"
        );
    }
}
