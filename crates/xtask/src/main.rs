//! Repository automation, run as `cargo xtask <command>` via the alias in
//! `.cargo/config.toml`.
//!
//! Only commands that do something are listed. A planned one is added with its
//! implementation, not as a stub that succeeds while doing nothing.

#![forbid(unsafe_code)]

use std::process::ExitCode;

mod cli_reference;
mod codegen;
mod verify_docs;

const USAGE: &str = "\
usage: cargo xtask <command>

commands:
  codegen        regenerate schema/, crates/contract, and docs/ERRORS.md   (Phase 1.5)
  verify-docs    check repo-map paths, error codes, and markdown links     (Phase 0+)
";

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let Some(command) = args.next() else {
        eprint!("{USAGE}");
        return ExitCode::from(2);
    };

    match command.as_str() {
        "codegen" => match codegen::run() {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("xtask codegen: {error}");
                ExitCode::FAILURE
            }
        },
        "verify-docs" => match verify_docs::run() {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("xtask verify-docs: {error}");
                ExitCode::FAILURE
            }
        },
        other => {
            eprintln!("xtask: unknown command `{other}`");
            eprintln!();
            eprint!("{USAGE}");
            ExitCode::from(2)
        }
    }
}
