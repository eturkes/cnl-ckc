// Contract vbd: a frozen tree of page fixtures in today's form, by the script that re-pinned the live ones.
pub fn port(root: &std::path::Path, dir: &std::path::Path) {
    let script = root.join(".agent/archive/migrations/vbd-repin.py");
    let out = std::process::Command::new("python3")
        .arg("-I")
        .args([script.as_path(), dir])
        .output()
        .unwrap();
    assert!(out.status.success(), "vbd port: {out:?}");
}
