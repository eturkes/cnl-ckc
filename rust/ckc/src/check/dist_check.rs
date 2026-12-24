use super::common::*;
use super::{dist, dist_archive, dist_probes, par, pipeline_release, release_parts};
use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn error(detail: impl AsRef<str>) -> Failure {
    violation("dist", detail)
}
fn archive(dir: &Path, second: bool) -> Result<PathBuf> {
    let paths: Vec<_> = entries(dir, "dist")?
        .into_iter()
        .filter(|p| {
            p.file_name()
                .is_some_and(|s| s.to_string_lossy().ends_with(".tar.gz"))
        })
        .collect();
    if paths.len() != 1 {
        return Err(error(format!(
            "{}live build archive count {}",
            if second { "second " } else { "" },
            paths.len()
        )));
    }
    Ok(paths[0].clone())
}
pub(super) fn check() -> Result {
    let root = Path::new(".");
    let plan = pipeline_release::derive(root)?;
    release_parts::check(root, &plan.parts)?;
    let (rejected, contested) = (plan.rejected.len(), plan.contested.len());
    let (shipped, bag) = (
        plan.shipped,
        format!(
            "cnl-ckc-kb-g{}",
            plan.head.chars().take(12).collect::<String>()
        ),
    );
    // Its stage holds the whole corpus; each build below stages one of its own.
    drop(plan);
    let scratch = pipeline_release::Scratch::new()?;
    dist_probes::check(&scratch.0)?;
    if rejected + contested > 0 {
        println!("ckc: dist blocked rejected={rejected} contested={contested}");
        return Ok(());
    }
    let dests = ["live-one", "live-two"].map(|name| scratch.0.join(name));
    let builds = par::map(&dests, |dest| dist_probes::build(root, dest))?;
    if builds[0].rc != 0 {
        return Err(error(format!(
            "live build failed: {}",
            String::from_utf8_lossy(&builds[0].err).trim()
        )));
    }
    if !builds[0].out.starts_with(b"dist: ok ") {
        return Err(error(format!(
            "live build meter grammar: {}",
            String::from_utf8_lossy(&builds[0].out).trim()
        )));
    }
    if builds[1].rc != 0 {
        return Err(error("second live build failed"));
    }
    let io = |e: std::io::Error| error(e.to_string());
    let one = archive(&dests[0], false)?;
    if !dist::same_bytes(&one, &archive(&dests[1], true)?).map_err(io)? {
        return Err(error("live builds are not byte-identical"));
    }
    let extraction = scratch.0.join("extract");
    let raw = BufReader::new(File::open(&one).map_err(io)?);
    let members = dist_archive::extract(raw, &bag, &extraction)?;
    let verify = Command::new("sha256sum")
        .args(["-c", "manifest-sha256.txt", "tagmanifest-sha256.txt"])
        .current_dir(extraction.join(bag))
        .stdout(Stdio::null())
        .output()
        .map_err(io)?;
    if !verify.status.success() {
        return Err(error(format!(
            "sha256sum verification failed rc {}",
            verify.status.code().unwrap_or(1)
        )));
    }
    if !verify.stderr.is_empty() {
        return Err(error("sha256sum verification stderr not empty"));
    }
    println!(
        "ckc: dist ok {shipped} guidelines {members} members {} bytes",
        std::fs::metadata(&one).map_err(io)?.len()
    );
    Ok(())
}
