mod agent;
mod cli;
mod commands;
mod projects;

use std::process::ExitCode;

use clap::Parser;

use crate::cli::{Cli, Command};

fn main() -> ExitCode {
    let cli = Cli::parse();
    let result = match cli.command {
        Command::Overview(args) => commands::run_overview(args),
        Command::Tree(args) => commands::run_tree(args),
        Command::Stats(args) => commands::run_stats(args),
        Command::Pack(args) => commands::run_pack(args),
        Command::Projects(args) => projects::run_projects(args),
        Command::Mcp => bael_mcp::run_stdio(),
        Command::Agent(args) => agent::run_agent(args),
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}
