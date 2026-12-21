use std::fs;
use std::path::{Path, PathBuf};

use bael_model::{BaelError, Result};
use directories::BaseDirs;

use crate::cli::{AgentAction, AgentCmd, AgentTarget};

const ANTIGRAVITY_SKILL: &str = include_str!("../../../agents/antigravity/SKILL.md");
const CODEX_SNIPPET: &str = include_str!("../../../agents/codex/AGENTS_SNIPPET.md");
const CLAUDE_SKILL: &str = include_str!("../../../agents/claude/SKILL.md");

pub fn run_agent(cmd: AgentCmd) -> Result<()> {
    match cmd.action {
        AgentAction::Install { target, dry_run } => run_install(target, dry_run),
        AgentAction::Doctor => run_doctor(),
    }
}

fn home_dir() -> Result<PathBuf> {
    if let Ok(override_home) = std::env::var("BAEL_AGENT_HOME")
        && !override_home.is_empty()
    {
        return Ok(PathBuf::from(override_home));
    }

    let base = BaseDirs::new().ok_or_else(|| BaelError::Io {
        path: PathBuf::from("~"),
        source: std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "could not determine home directory",
        ),
    })?;
    Ok(base.home_dir().to_path_buf())
}

fn bael_executable_str() -> String {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.to_str().map(ToOwned::to_owned))
        .unwrap_or_else(|| "bael".to_owned())
}

fn run_install(target: AgentTarget, dry_run: bool) -> Result<()> {
    let home = home_dir()?;
    let exe = bael_executable_str();
    let mode_tag = if dry_run { "[dry-run] " } else { "" };

    let targets: &[AgentTarget] = match target {
        AgentTarget::All => &[
            AgentTarget::Antigravity,
            AgentTarget::Codex,
            AgentTarget::Claude,
        ],
        _ => std::slice::from_ref(&target),
    };

    for &t in targets {
        match t {
            AgentTarget::Antigravity => {
                let skill_path = home.join(".gemini/config/skills/bael/SKILL.md");
                write_adapter_file(&skill_path, ANTIGRAVITY_SKILL, dry_run)?;
                println!("{mode_tag}Antigravity skill -> {}", skill_path.display());
                println!(
                    "{mode_tag}Antigravity MCP snippet (add to ~/.gemini/antigravity/mcp_config.json):\n\
                     {{\"mcpServers\": {{\"bael\": {{\"command\": \"{exe}\", \"args\": [\"mcp\"]}}}}}}"
                );
            }
            AgentTarget::Codex => {
                let snippet_path = home.join(".codex/bael/AGENTS_SNIPPET.md");
                write_adapter_file(&snippet_path, CODEX_SNIPPET, dry_run)?;
                println!("{mode_tag}Codex snippet -> {}", snippet_path.display());
                println!(
                    "{mode_tag}Codex MCP config (~/.codex/config.toml):\n\
                     [mcp_servers.bael]\ncommand = \"{exe}\"\nargs = [\"mcp\"]"
                );
            }
            AgentTarget::Claude => {
                let skill_path = home.join(".claude/skills/bael/SKILL.md");
                write_adapter_file(&skill_path, CLAUDE_SKILL, dry_run)?;
                println!("{mode_tag}Claude Code skill -> {}", skill_path.display());
                println!(
                    "{mode_tag}Claude Code MCP snippet (.mcp.json):\n\
                     {{\"mcpServers\": {{\"bael\": {{\"command\": \"{exe}\", \"args\": [\"mcp\"]}}}}}}"
                );
            }
            AgentTarget::All => {}
        }
    }

    Ok(())
}

fn write_adapter_file(path: &Path, content: &str, dry_run: bool) -> Result<()> {
    if dry_run {
        return Ok(());
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|source| BaelError::Io {
            path: parent.to_path_buf(),
            source,
        })?;
    }
    fs::write(path, content).map_err(|source| BaelError::Io {
        path: path.to_path_buf(),
        source,
    })
}

fn run_doctor() -> Result<()> {
    let home = home_dir()?;
    let exe = bael_executable_str();
    println!("Bael Agent Doctor");
    println!("  binary:      {exe}");
    println!("  mcp tools:   {}", bael_mcp::tool_definitions().len());

    let checks = [
        (
            "antigravity",
            home.join(".gemini/config/skills/bael/SKILL.md"),
        ),
        ("codex", home.join(".codex/bael/AGENTS_SNIPPET.md")),
        ("claude", home.join(".claude/skills/bael/SKILL.md")),
    ];

    for (label, path) in checks {
        let status = if path.is_file() {
            "installed"
        } else {
            "not installed"
        };
        println!("  {label:<12} [{status:<13}] {}", path.display());
    }

    Ok(())
}
