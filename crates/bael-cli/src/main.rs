mod agent;
mod cli;
mod commands;
mod commands_analysis;
mod commands_git_memory;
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
        Command::Outline(args) => commands_analysis::run_outline(args),
        Command::Slice(args) => commands_analysis::run_slice(args),
        Command::Graph(args) => commands_analysis::run_graph(args),
        Command::Impact(args) => commands_analysis::run_impact(args),
        Command::Audit(args) => commands_analysis::run_audit(args),
        Command::Git(args) => commands_git_memory::run_git(args),
        Command::Gh(args) => commands_git_memory::run_gh(args),
        Command::CiErrors(args) => commands_git_memory::run_ci_errors(args),
        Command::Memory(args) => commands_git_memory::run_memory(args),
        Command::Docs(args) => commands_git_memory::run_docs(args),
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
