use std::path::Path;
use std::process::Command;

// A page stands only beside a review manifest that holds the document's table rows (contract jdg
// J7) → a suite that swaps a table derives the manifest again before it asks for the pages.
pub fn derive(ckc: &Path, guideline: &Path) {
    let out = Command::new(ckc)
        .arg("derive-review-manifest")
        .arg(guideline)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    std::fs::write(guideline.join("audit/review-manifest.tsv"), out.stdout).unwrap();
}
