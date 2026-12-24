// ckc: thin unverified shell (enumerated, fixture-covered); a library, so that the suites + the fuzz
// targets reach its byte-level readers (`fuzz`), + the program `main.rs`. Subcommands:
// trust-audit (zero-trust gate) + align-check (M5.1 verified seam) + v1
// (M5.2 KB-consumption seams) + check (M5.3) + corpus pipeline (M5.4)
// + ui (M5.5 reviewer) + dist (M5.6) + bench (contract sb: scale benchmark).
use std::io::Write;
use std::process::ExitCode;

mod align_cli;
mod bench;
mod certify_cases_cli;
mod certify_cli;
mod check;
mod display;
#[doc(hidden)]
pub mod fuzz;
mod model_cli;
mod trust;
mod ui;
mod v1_cli;

const USAGE: &str = "usage: ckc trust-audit [--write] [workspace-root] | ckc align-check <align.tsv> <src.txt> <ace.txt> | ckc v1 <check|render|aggregate-check|recursion-check|combination-check|answer|trace|trace-check|model|model-check> … | ckc check [repo-root] | ckc check guideline <guideline-id> | ckc check combination <guideline-id>… | ckc certify <guideline-id> | ckc certify --cases <tsv> | ckc certify-one <doc|query|walks> <id> <ace> <ulex|-> <dump> <pl> [<vocabulary>] | ckc compile <guideline-id> | ckc queries <guideline-id> | ckc obligations <guideline-id> <dir> | ckc align <guideline-id> <docid> | ckc review-manifest <guideline-id> | ckc derive-review-manifest <guideline-dir> | ckc ledger-validate <ledger-path> <manifest-path> <label> | ckc release-manifest | ckc dist build [<dest>] | ckc ui <serve|render|check|request|copy-check> … | ckc compendium <merge|probe|apply> … | ckc bench <gen|run|cold|grade> …";

// A command's product on stdout: the caller maps a failed write or flush to rc 2
// (`ckc: stdout: <why>`), because the exit flush drops its error and a lost product
// would read as success.
pub(crate) fn stdout_all(bytes: &[u8]) -> std::io::Result<()> {
    let mut out = std::io::stdout().lock();
    out.write_all(bytes)?;
    out.flush()
}

pub fn main() -> ExitCode {
    // Subcommands read String arguments: a non-UTF-8 one is a usage refusal, not
    // `std::env::args`' panic.
    let Ok(args) = std::env::args_os()
        .map(|a| a.into_string())
        .collect::<Result<Vec<String>, _>>()
    else {
        eprintln!("ckc: usage: an argument is not valid UTF-8");
        return ExitCode::from(2);
    };
    match args.get(1).map(|s| s.as_str()) {
        Some("trust-audit") if args.get(2).is_some_and(|a| a == "--write") => {
            trust::write(args.get(3).map(|s| s.as_str()).unwrap_or("."))
        }
        Some("trust-audit") => trust::run(args.get(2).map(|s| s.as_str()).unwrap_or(".")),
        Some("align-check") if args.len() == 5 => align_cli::run(&args[2], &args[3], &args[4]),
        Some("v1") => v1_cli::run(&args[2..]),
        Some("ui") => ui::run(&args[2..]),
        Some("bench") => bench::run(&args[2..]),
        Some("dist") => check::dist::run(&args[2..]),
        Some("compendium") => check::compendium::merge::run(&args[2..]),
        Some("certify") if args.len() == 3 => certify_cli::run(&args[2]),
        Some("certify") if args.len() == 4 && args[2] == "--cases" => {
            certify_cases_cli::run(&args[3])
        }
        Some("certify-one") if args.len() == 8 || args.len() == 9 => {
            certify_cli::run_one(&args[2..])
        }
        Some(
            "release-manifest"
            | "compile"
            | "queries"
            | "obligations"
            | "align"
            | "review-manifest"
            | "derive-review-manifest"
            | "ledger-validate",
        ) => check::pipeline::run(&args[1..]),
        Some("check") if args.len() == 4 && args[2] == "guideline" => {
            check::run(".", check::Part::Guideline(&args[3]))
        }
        Some("check") if args.len() >= 4 && args[2] == "combination" => {
            check::run(".", check::Part::Combination(&args[3..]))
        }
        Some("check") if args.len() <= 3 => check::run(
            args.get(2).map(|s| s.as_str()).unwrap_or("."),
            check::Part::Whole,
        ),
        // Asked-for help is an answer (stdout, rc 0); a malformed call is a refusal (rc 2).
        Some("--help" | "-h" | "help") if args.len() == 2 => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}
