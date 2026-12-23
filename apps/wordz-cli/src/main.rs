//! The `wordz-cli` program: [`wordz_cli::run_program`] with the process's streams.

use std::process::ExitCode;

fn main() -> ExitCode {
    wordz_engine::malloc_tuning::apply();
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    // The engine logs this, but the command line installs no logger, and it is where a reproducible build runs.
    if let Some(problem) = wordz_engine::cmd::source_date_epoch_problem() {
        eprintln!("wordz-cli: warning: {problem}");
    }
    let code = wordz_cli::run_program(args, &mut std::io::stdout(), &mut std::io::stderr());
    ExitCode::from(u8::try_from(code).unwrap_or(1))
}
