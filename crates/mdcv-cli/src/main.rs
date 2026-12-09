//! `mdcv`: builds HTML, PowerPoint or Word output from a Markdown file. See
//! `docs/cli.md`.

mod args;
mod build;
mod config;
mod diagrams;
mod inspect;
mod project;
mod remote;
mod theme_cmd;
mod themes;

use std::process::ExitCode;

use clap::Parser;

use args::{Cli, Command};
use mdcv_diagram::{DiagramRenderer, MmdcBackend};

fn main() -> ExitCode {
    // clap exits with code 2 on a usage error.
    let result = match Cli::parse().command {
        Command::Build(args) => build::run(&args),
        Command::Validate(args) => build::validate(&args),
        Command::Inspect { input, config } => inspect::run(&input, config.as_deref()),
        Command::Theme(command) => theme_cmd::run(&command),
        Command::Version { mmdc } => {
            version(mmdc.as_deref());
            Ok(())
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}

fn version(mmdc: Option<&str>) {
    println!("mdcv {}", env!("CARGO_PKG_VERSION"));
    let backend = match mmdc {
        Some(executable) => MmdcBackend::new().with_executable(executable),
        None => MmdcBackend::new(),
    };
    match backend.version() {
        Ok(version) => println!("mermaid: mmdc {version}"),
        Err(error) => println!("mermaid: {error}"),
    }
}
