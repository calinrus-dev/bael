use std::fs;
use std::path::PathBuf;

use bael_mcp::ToolDefinition;
use bael_model::{
    BaelConfig, ExportMode, FileEntry, FileRole, PackOutput, PackRequest, PresetName,
    ProjectOverview, ProjectRecord, RepoStats, TokenBudget,
};
use bael_pack::{copy_to_clipboard, load_config, pack};
use bael_scan::{build_overview, build_stats, scan_repo};
use directories::BaseDirs;
use serde::{Deserialize, Serialize};

use crate::registry;

#[derive(Debug, Clone, Serialize)]
pub struct ProjectCardData {
    pub record: ProjectRecord,
    pub exists: bool,
    pub overview: Option<ProjectOverview>,
}

#[derive(Debug, Clone, Serialize)]
pub struct WorkspaceSnapshot {
    pub overview: ProjectOverview,
    pub stats: RepoStats,
    pub files: Vec<FileEntry>,
    pub config: BaelConfig,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PackCommandArgs {
    pub root: String,
    #[serde(default)]
    pub paths: Vec<String>,
    #[serde(default)]
    pub globs: Vec<String>,
    #[serde(default)]
    pub roles: Vec<FileRole>,
    #[serde(default)]
    pub preset: Option<String>,
    #[serde(default)]
    pub mode: ExportMode,
    #[serde(default)]
    pub budget: Option<usize>,
    #[serde(default)]
    pub include_toc: bool,
    #[serde(default)]
    pub diff_base: Option<String>,
    #[serde(default)]
    pub max_depth: Option<usize>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AgentAdapterStatus {
    pub id: String,
    pub label: String,
    pub installed: bool,
    pub adapter_path: String,
    pub install_command: String,
    pub config_path_hint: String,
    pub config_format: String,
    pub mcp_snippet: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct AgentIntegrationInfo {
    pub binary_hint: String,
    pub registry_path: String,
    pub adapters: Vec<AgentAdapterStatus>,
    pub tools: Vec<ToolDefinition>,
}

#[tauri::command]
pub fn list_projects() -> Result<Vec<ProjectCardData>, String> {
    let records = registry::list_records().map_err(|e| e.to_string())?;
    let mut cards = Vec::with_capacity(records.len());

    for record in records {
        let exists = record.path.is_dir();
        let overview = if exists {
            scan_repo(&record.path).ok().map(|scan| {
                let config = load_config(&scan.root).unwrap_or_default();
                let presets = config.presets.into_iter().map(|p| p.name).collect();
                build_overview(&scan, 5, config.line_threshold, presets)
            })
        } else {
            None
        };
        cards.push(ProjectCardData {
            record,
            exists,
            overview,
        });
    }

    Ok(cards)
}

#[tauri::command]
pub fn add_project(path: String, name: Option<String>) -> Result<ProjectRecord, String> {
    registry::add_record(&PathBuf::from(path), name).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn remove_project(target: String) -> Result<(), String> {
    registry::remove_record(&target).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn load_workspace_snapshot(
    root: String,
    line_threshold: Option<usize>,
    top_hotspots: Option<usize>,
) -> Result<WorkspaceSnapshot, String> {
    let scan = scan_repo(&PathBuf::from(root)).map_err(|e| e.to_string())?;
    let config = load_config(&scan.root).map_err(|e| e.to_string())?;
    let threshold = line_threshold.unwrap_or(config.line_threshold);
    let top = top_hotspots.unwrap_or(20);
    let preset_names = config.presets.iter().map(|p| p.name.clone()).collect();

    let overview = build_overview(&scan, 8, threshold, preset_names);
    let stats = build_stats(&scan, top, threshold);

    Ok(WorkspaceSnapshot {
        overview,
        stats,
        files: scan.entries,
        config,
    })
}

#[tauri::command]
pub fn pack_context(args: PackCommandArgs) -> Result<PackOutput, String> {
    let mut req = PackRequest::new(PathBuf::from(args.root));
    req.paths = args.paths;
    req.globs = args.globs;
    req.roles = args.roles;
    req.mode = args.mode;
    req.include_toc = args.include_toc;
    req.diff_base = args.diff_base;
    req.max_depth = args.max_depth;

    if let Some(raw_preset) = args.preset
        && !raw_preset.trim().is_empty()
    {
        req.preset = Some(PresetName::parse(&raw_preset).map_err(|e| e.to_string())?);
    }

    if let Some(raw_budget) = args.budget {
        req.budget = Some(TokenBudget::new(raw_budget).map_err(|e| e.to_string())?);
    }

    pack(&req).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn copy_markdown(text: String) -> Result<(), String> {
    copy_to_clipboard(&text).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn save_markdown(path: String, content: String) -> Result<(), String> {
    fs::write(&path, content).map_err(|e| format!("failed to write `{path}`: {e}"))
}

#[tauri::command]
pub fn get_agent_status() -> Result<AgentIntegrationInfo, String> {
    let home = std::env::var("BAEL_AGENT_HOME")
        .ok()
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| BaseDirs::new().map(|b| b.home_dir().to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("~"));

    let binary_hint = "bael".to_owned();
    let reg_path = registry::registry_path()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|_| "projects.toml".to_owned());

    let agy_path = home.join(".gemini/config/skills/bael/SKILL.md");
    let codex_path = home.join(".codex/bael/AGENTS_SNIPPET.md");
    let claude_path = home.join(".claude/skills/bael/SKILL.md");

    let json_snippet = format!(
        "{{\n  \"mcpServers\": {{\n    \"bael\": {{\n      \"command\": \"{binary_hint}\",\n      \"args\": [\"mcp\"]\n    }}\n  }}\n}}"
    );
    let toml_snippet = format!("[mcp_servers.bael]\ncommand = \"{binary_hint}\"\nargs = [\"mcp\"]");

    let adapters = vec![
        AgentAdapterStatus {
            id: "antigravity".to_owned(),
            label: "Antigravity".to_owned(),
            installed: agy_path.is_file(),
            adapter_path: agy_path.display().to_string(),
            install_command: "bael agent install --target antigravity".to_owned(),
            config_path_hint: "~/.gemini/antigravity/mcp_config.json".to_owned(),
            config_format: "json".to_owned(),
            mcp_snippet: json_snippet.clone(),
        },
        AgentAdapterStatus {
            id: "codex".to_owned(),
            label: "Codex".to_owned(),
            installed: codex_path.is_file(),
            adapter_path: codex_path.display().to_string(),
            install_command: "bael agent install --target codex".to_owned(),
            config_path_hint: "~/.codex/config.toml".to_owned(),
            config_format: "toml".to_owned(),
            mcp_snippet: toml_snippet,
        },
        AgentAdapterStatus {
            id: "claude".to_owned(),
            label: "Claude Code".to_owned(),
            installed: claude_path.is_file(),
            adapter_path: claude_path.display().to_string(),
            install_command: "bael agent install --target claude".to_owned(),
            config_path_hint: ".mcp.json".to_owned(),
            config_format: "json".to_owned(),
            mcp_snippet: json_snippet,
        },
    ];

    Ok(AgentIntegrationInfo {
        binary_hint,
        registry_path: reg_path,
        adapters,
        tools: bael_mcp::tool_definitions(),
    })
}
