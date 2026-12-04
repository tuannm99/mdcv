//! `mdcv`: builds HTML or PowerPoint output from a Markdown file. See `docs/cli.md`.

mod args;
mod build;
mod themes;

use std::process::ExitCode;

use clap::Parser;

use args::{Cli, Command};

fn main() -> ExitCode {
    // clap exits with code 2 on a usage error.
    let result = match Cli::parse().command {
        Command::Build(args) => build::run(&args),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}
