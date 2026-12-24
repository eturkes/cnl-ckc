// Scale benchmark (contracts `sb` + `sb2`): `ckc bench gen` writes the synthetic knowledge bases;
// `run` times the library path over one of them, `cold` the command; `grade` = the acceptance
// series' verdict.
pub(crate) mod fuzz;
mod generate;
mod grade;
mod plan;
pub(crate) mod procfs;
mod run;

pub fn run(args: &[String]) -> std::process::ExitCode {
    match args.first().map(|s| s.as_str()) {
        Some("gen") => generate::run(&args[1..]),
        Some("run") => run::warm(&args[1..]),
        Some("cold") => run::cold(&args[1..]),
        Some("grade") => grade::run(&args[1..]),
        _ => usage(),
    }
}

pub(crate) fn usage() -> std::process::ExitCode {
    eprintln!("ckc: bench: usage: ckc bench <gen|run|cold|grade> …");
    std::process::ExitCode::from(2)
}
