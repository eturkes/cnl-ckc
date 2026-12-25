// The one HEAD clone of the suites (contract sto D3). Its corpus = one guideline, because a clone a worker
// of the whole corpus grows with it (8 x 13 GB at 1,000 CDC-sized guidelines), while these suites plant
// faults in the laws of a repository + of one guideline's files; what spans guidelines = the combination part.
use std::path::{Path, PathBuf};
use std::process::Command;

pub const SUBJECT: &str = "cdc-2022-opioid";

fn run(program: &Path, dir: &Path, args: &[&str]) -> String {
    let out = Command::new(program)
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{} {args:?}: {}",
        program.display(),
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap().trim().to_owned()
}

/// `<dir>/<name>` = a clone of `repo` that shares its objects, + the commit it stands on: HEAD, or a
/// commit above HEAD without the guidelines beside `SUBJECT`, whose manifest `ckc` wrote again.
pub fn clone_head(repo: &Path, ckc: &Path, dir: &Path, name: &str) -> (PathBuf, String) {
    let git = |at: &Path, args: &[&str]| run(Path::new("git"), at, args);
    let head = git(repo, &["rev-parse", "HEAD"]);
    let from = repo.to_str().unwrap();
    git(
        dir,
        &["clone", "-q", "--shared", "--no-checkout", from, name],
    );
    let tree = dir.join(name);
    let entries = git(
        &tree,
        &["ls-tree", "-d", "--name-only", &head, "guidelines/"],
    );
    let others: Vec<String> = entries
        .lines()
        .filter_map(|path| path.strip_prefix("guidelines/"))
        .filter(|gid| *gid != SUBJECT)
        .flat_map(|gid| {
            [
                format!("guidelines/{gid}"),
                format!("release-manifest/guidelines/{gid}.tsv"),
            ]
        })
        .collect();
    if others.is_empty() {
        git(&tree, &["checkout", "-q", "--detach", &head]);
        return (tree, head);
    }
    let identity = ["-c", "user.name=ckc", "-c", "user.email=ckc@localhost"];
    git(&tree, &["read-tree", &head]);
    // A restricted guideline has no part in the manifest.
    let mut remove = vec!["rm", "-r", "-q", "--cached", "--ignore-unmatch", "--"];
    remove.extend(others.iter().map(String::as_str));
    git(&tree, &remove);
    let one = git(&tree, &["write-tree"]);
    let commit = [
        &identity[..],
        &["commit-tree", "-p", &head, "-m", "one guideline", &one],
    ];
    let bounded = git(&tree, &commit.concat());
    git(&tree, &["checkout", "-q", "-f", "--detach", &bounded]);
    run(ckc, &tree, &["release-manifest"]);
    let amend = [
        &identity[..],
        &["commit", "-q", "-a", "--amend", "--no-edit"],
    ];
    git(&tree, &amend.concat());
    let bounded = git(&tree, &["rev-parse", "HEAD"]);
    (tree, bounded)
}
