// The `-g` goal of a corpus load: the file list + the goal travel in a job file, because one exec
// argument ends at 128 KiB (E2BIG) and the list grows with the corpus.
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

pub fn quote(path: &Path) -> String {
    format!(
        "'{}'",
        path.to_str()
            .unwrap()
            .replace('\\', "\\\\")
            .replace('\'', "\\'")
    )
}

// Consults `files` in order, then runs `goal`; the job file stays in `dir`.
pub fn consult_goal(dir: &Path, files: &[PathBuf], goal: &str) -> String {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let job = dir.join(format!("load-{}.job", NEXT.fetch_add(1, Ordering::Relaxed)));
    let files: Vec<String> = files.iter().map(|p| quote(p)).collect();
    fs::write(&job, format!("job([{}],\n({goal})).\n", files.join(",\n"))).unwrap();
    format!(
        "open({},read,S),read(S,job(Files,Goal)),close(S),consult(Files),call(Goal)",
        quote(&job)
    )
}
