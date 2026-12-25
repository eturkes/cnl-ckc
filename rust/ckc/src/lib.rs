// ckc: thin unverified shell (enumerated, fixture-covered); a library, so that the suites + the fuzz
// targets reach its byte-level readers (`fuzz`), + the program `main.rs`. Subcommands:
// trust-audit (zero-trust gate) + align-check (M5.1 verified seam) + v1
// (M5.2 KB-consumption seams) + check (M5.3) + corpus pipeline (M5.4)
// + ui (M5.5 reviewer) + dist (M5.6) + bench (contract sb: scale benchmark).
use std::io::Write;
use std::os::fd::AsFd;
use std::process::ExitCode;
use std::sync::OnceLock;

// Every line of the crate goes through `say`: std's macro of this name reports a descriptor that
// takes no writes as a success and panics on every other failure.
macro_rules! println {
    ($($t:tt)*) => { $crate::say(format!("{}\n", format_args!($($t)*)).as_bytes()) };
}
// A diagnosis that cannot be written leaves the command its exit code + a server thread its answer:
// std's macro of this name panics.
macro_rules! eprintln {
    ($($t:tt)*) => {{
        use std::io::Write as _;
        let _ = std::io::stderr().write_all(format!("{}\n", format_args!($($t)*)).as_bytes());
    }};
}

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

// All of `bytes` on descriptor 1, written through a `File`, because std's own stdout answers a
// descriptor opened for reading alone (EBADF) with success. A descriptor closed before the start is
// `/dev/null` here: the Rust runtime opens it, and nothing tells it from the caller's own.
pub(crate) fn stdout_all(bytes: &[u8]) -> std::io::Result<()> {
    std::fs::File::from(std::io::stdout().as_fd().try_clone_to_owned()?).write_all(bytes)
}

static LOST: OnceLock<String> = OnceLock::new();

// A command's product on stdout. A lost byte ends the command: rc 2, `ckc: stdout: <why>`, after the
// unwinding has dropped its scratch guards.
pub(crate) fn say(bytes: &[u8]) {
    if let Err(e) = stdout_all(bytes) {
        LOST.set(e.to_string()).ok();
        std::panic::resume_unwind(Box::new("stdout lost"));
    }
}

pub fn main() -> ExitCode {
    let ended = std::panic::catch_unwind(command);
    if let Some(why) = LOST.get() {
        eprintln!("ckc: stdout: {why}");
        return ExitCode::from(2);
    }
    ended.unwrap_or_else(|panic| std::panic::resume_unwind(panic))
}

fn command() -> ExitCode {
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
        // Its default, like every other command's, is right in the repository root.
        Some("trust-audit") if args.len() <= 3 && args.get(2).is_none_or(|a| a != "--write") => {
            trust::run(args.get(2).map_or("rust", String::as_str))
        }
        Some("trust-audit") if (3..=4).contains(&args.len()) && args[2] == "--write" => {
            trust::write(args.get(3).map_or("rust", String::as_str))
        }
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
