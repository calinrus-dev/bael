use std::path::PathBuf;

use bael_model::{BaelError, ExportMode, FileRole, PackRequest, PresetName, Result, TokenBudget};
use bael_pack::{load_config, pack};
use bael_scan::{build_overview, build_stats, scan_repo};
use schemars::{JsonSchema, schema_for};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::protocol::{CallToolResult, ToolDefinition};
use crate::tools_analysis::{
    AuditArgs, GraphArgs, ImpactArgs, OutlineArgs, SliceArgs, exec_audit, exec_graph, exec_impact,
    exec_outline, exec_slice,
};
use crate::tools_git_memory::{
    CiFailuresArgs, GhStatusArgs, GitStatusArgs, MemoryAddArgs, MemoryQueryArgs, exec_ci_failures,
    exec_gh_status, exec_git_status, exec_memory_add, exec_memory_query,
};

/// Arguments for `bael_overview`.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct OverviewArgs {
    /// Absolute or relative path to the target repository root.
    pub path: String,
    /// Maximum number of largest files (hotspots) to include (default: 5).
    #[serde(default)]
    pub top_hotspots: Option<usize>,
    /// Line count threshold for flagging hotspots (default: config or 500).
    #[serde(default)]
    pub line_threshold: Option<usize>,
}

/// Arguments for `bael_tree`.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct TreeArgs {
    /// Absolute or relative path to the target repository root.
    pub path: String,
    /// Maximum directory depth to render.
    #[serde(default)]
    pub depth: Option<usize>,
    /// Optional role filter (`code`, `shader`, `test`, `doc`, `script`, `config`, `asset`).
    #[serde(default)]
    pub roles: Option<Vec<FileRole>>,
}

/// Arguments for `bael_stats`.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct StatsArgs {
    /// Absolute or relative path to the target repository root.
    pub path: String,
    /// Maximum number of hotspot files to return (default: 15).
    #[serde(default)]
    pub top: Option<usize>,
    /// Line count threshold for marking files as oversized (default: config or 500).
    #[serde(default)]
    pub threshold: Option<usize>,
}

/// Arguments for `bael_pack`.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct PackArgs {
    /// Absolute or relative path to the target repository root.
    pub path: String,
    /// Explicit repository-relative files or directories to include.
    #[serde(default)]
    pub paths: Option<Vec<String>>,
    /// Glob patterns to match repository-relative paths.
    #[serde(default)]
    pub globs: Option<Vec<String>>,
    /// Filter by file roles (`code`, `shader`, `test`, `doc`, `script`, `config`, `asset`).
    #[serde(default)]
    pub roles: Option<Vec<FileRole>>,
    /// Named preset from `.bael/config.toml`.
    #[serde(default)]
    pub preset: Option<String>,
    /// Export mode: `full`, `skeleton`, `tree`, or `diff` (default: `full`).
    #[serde(default)]
    pub mode: Option<ExportMode>,
    /// Positive upper token budget to prevent flooding context.
    #[serde(default)]
    pub budget: Option<usize>,
    /// Include a Markdown table of contents section.
    #[serde(default)]
    pub toc: Option<bool>,
    /// Git ref base for `diff` mode (defaults to working-tree diff).
    #[serde(default)]
    pub diff_base: Option<String>,
}

/// Return the authoritative list of MCP tools with schemas generated from Rust structs.
pub fn tool_definitions() -> Vec<ToolDefinition> {
    vec![
        ToolDefinition {
            name: "bael_overview".to_owned(),
            description: "Compact repository overview (~400 tokens): git branch/dirty state, file/line/token totals, language and role breakdown, top directories, presets, and largest files.".to_owned(),
            input_schema: schema_json::<OverviewArgs>(),
        },
        ToolDefinition {
            name: "bael_tree".to_owned(),
            description: "Deterministic Unicode directory tree filtered by optional depth and file roles, annotated with line counts and role tags.".to_owned(),
            input_schema: schema_json::<TreeArgs>(),
        },
        ToolDefinition {
            name: "bael_stats".to_owned(),
            description: "Detailed repository x-ray: breakdown by language, engineering role, directory rollup tree, and hotspot files exceeding a line threshold.".to_owned(),
            input_schema: schema_json::<StatsArgs>(),
        },
        ToolDefinition {
            name: "bael_pack".to_owned(),
            description: "Export deterministic Markdown context (`full`, `skeleton`, `tree`, or `diff`) with path/glob/role/preset filtering and strict token budget enforcement.".to_owned(),
            input_schema: schema_json::<PackArgs>(),
        },
        ToolDefinition {
            name: "bael_outline".to_owned(),
            description: "Extract a structural symbol outline (functions, methods, structs, traits, shaders, headings) with signatures, visibility, and 1-based line ranges.".to_owned(),
            input_schema: schema_json::<OutlineArgs>(),
        },
        ToolDefinition {
            name: "bael_slice".to_owned(),
            description: "Slice exact 1-based line-numbered source code for a named or qualified symbol from a file without reading the entire file.".to_owned(),
            input_schema: schema_json::<SliceArgs>(),
        },
        ToolDefinition {
            name: "bael_graph".to_owned(),
            description: "Build the intra-repository dependency graph across Mojo, Rust, C/C++, Shaders, Python, and TS/JS with Tarjan cycle detection and orphan analysis.".to_owned(),
            input_schema: schema_json::<GraphArgs>(),
        },
        ToolDefinition {
            name: "bael_impact".to_owned(),
            description: "Compute reverse-dependency blast radius for a target file: direct dependents, transitive dependents, affected tests, and hop depths.".to_owned(),
            input_schema: schema_json::<ImpactArgs>(),
        },
        ToolDefinition {
            name: "bael_audit".to_owned(),
            description: "Run engineering quality audit (file length hotspots, oversized functions, dependency cycles, architectural layer violations, and TODO/FIXME markers).".to_owned(),
            input_schema: schema_json::<AuditArgs>(),
        },
        ToolDefinition {
            name: "bael_git_status".to_owned(),
            description: "Inspect Git branch, HEAD SHA, ahead/behind counts, staged/modified/untracked files, and origin remote URL.".to_owned(),
            input_schema: schema_json::<GitStatusArgs>(),
        },
        ToolDefinition {
            name: "bael_gh_status".to_owned(),
            description: "Fetch open GitHub pull requests, open issues, and recent GitHub Actions workflow runs via `gh`.".to_owned(),
            input_schema: schema_json::<GhStatusArgs>(),
        },
        ToolDefinition {
            name: "bael_ci_failures".to_owned(),
            description: "Surgically extract compiler, test, and lint failure blocks from a failed GitHub Actions CI run log (90-98% noise reduction).".to_owned(),
            input_schema: schema_json::<CiFailuresArgs>(),
        },
        ToolDefinition {
            name: "bael_memory_query".to_owned(),
            description: "Search shared repository agent memory (.bael/memory/) with BM25 field weighting and path-prefix boosting.".to_owned(),
            input_schema: schema_json::<MemoryQueryArgs>(),
        },
        ToolDefinition {
            name: "bael_memory_add".to_owned(),
            description: "Persist a new shared repository memory entry (decision, invariant, pitfall, or note) in .bael/memory/<id>.md.".to_owned(),
            input_schema: schema_json::<MemoryAddArgs>(),
        },
    ]
}

fn schema_json<T: JsonSchema>() -> Value {
    serde_json::to_value(schema_for!(T)).unwrap_or_else(|_| json!({ "type": "object" }))
}

pub(crate) fn dispatch_tool(name: &str, args: Value) -> Result<CallToolResult> {
    match name {
        "bael_overview" => {
            let parsed: OverviewArgs = parse_args(name, args)?;
            exec_overview(parsed)
        }
        "bael_tree" => {
            let parsed: TreeArgs = parse_args(name, args)?;
            exec_tree(parsed)
        }
        "bael_stats" => {
            let parsed: StatsArgs = parse_args(name, args)?;
            exec_stats(parsed)
        }
        "bael_pack" => {
            let parsed: PackArgs = parse_args(name, args)?;
            exec_pack(parsed)
        }
        "bael_outline" => {
            let parsed: OutlineArgs = parse_args(name, args)?;
            exec_outline(parsed)
        }
        "bael_slice" => {
            let parsed: SliceArgs = parse_args(name, args)?;
            exec_slice(parsed)
        }
        "bael_graph" => {
            let parsed: GraphArgs = parse_args(name, args)?;
            exec_graph(parsed)
        }
        "bael_impact" => {
            let parsed: ImpactArgs = parse_args(name, args)?;
            exec_impact(parsed)
        }
        "bael_audit" => {
            let parsed: AuditArgs = parse_args(name, args)?;
            exec_audit(parsed)
        }
        "bael_git_status" => {
            let parsed: GitStatusArgs = parse_args(name, args)?;
            exec_git_status(parsed)
        }
        "bael_gh_status" => {
            let parsed: GhStatusArgs = parse_args(name, args)?;
            exec_gh_status(parsed)
        }
        "bael_ci_failures" => {
            let parsed: CiFailuresArgs = parse_args(name, args)?;
            exec_ci_failures(parsed)
        }
        "bael_memory_query" => {
            let parsed: MemoryQueryArgs = parse_args(name, args)?;
            exec_memory_query(parsed)
        }
        "bael_memory_add" => {
            let parsed: MemoryAddArgs = parse_args(name, args)?;
            exec_memory_add(parsed)
        }
        other => Err(BaelError::Protocol {
            code: crate::protocol::ERR_INVALID_PARAMS,
            message: format!("unknown tool `{other}`"),
        }),
    }
}

fn parse_args<T: for<'de> Deserialize<'de>>(tool: &str, args: Value) -> Result<T> {
    serde_json::from_value(args).map_err(|err| BaelError::Protocol {
        code: crate::protocol::ERR_INVALID_PARAMS,
        message: format!("invalid arguments for `{tool}`: {err}"),
    })
}

fn exec_overview(args: OverviewArgs) -> Result<CallToolResult> {
    let root = PathBuf::from(&args.path);
    let scan = scan_repo(&root)?;
    let config = load_config(&scan.root)?;
    let threshold = args.line_threshold.unwrap_or(config.line_threshold);
    let top_hotspots = args.top_hotspots.unwrap_or(5);
    let preset_names = config.presets.into_iter().map(|p| p.name).collect();
    let overview = build_overview(&scan, top_hotspots, threshold, preset_names);

    let json_text = serde_json::to_string_pretty(&overview).map_err(|err| BaelError::Protocol {
        code: -32603,
        message: err.to_string(),
    })?;
    Ok(CallToolResult::text(json_text))
}

fn exec_tree(args: TreeArgs) -> Result<CallToolResult> {
    let mut req = PackRequest::new(PathBuf::from(&args.path));
    req.mode = ExportMode::Tree;
    req.max_depth = args.depth;
    if let Some(roles) = args.roles {
        req.roles = roles;
    }

    let output = pack(&req)?;
    Ok(CallToolResult::text(output.markdown))
}

fn exec_stats(args: StatsArgs) -> Result<CallToolResult> {
    let root = PathBuf::from(&args.path);
    let scan = scan_repo(&root)?;
    let config = load_config(&scan.root)?;
    let threshold = args.threshold.unwrap_or(config.line_threshold);
    let top = args.top.unwrap_or(15);
    let stats = build_stats(&scan, top, threshold);

    let json_text = serde_json::to_string_pretty(&stats).map_err(|err| BaelError::Protocol {
        code: -32603,
        message: err.to_string(),
    })?;
    Ok(CallToolResult::text(json_text))
}

fn exec_pack(args: PackArgs) -> Result<CallToolResult> {
    let mut req = PackRequest::new(PathBuf::from(&args.path));
    if let Some(paths) = args.paths {
        req.paths = paths;
    }
    if let Some(globs) = args.globs {
        req.globs = globs;
    }
    if let Some(roles) = args.roles {
        req.roles = roles;
    }
    if let Some(raw_preset) = args.preset {
        req.preset = Some(PresetName::parse(&raw_preset)?);
    }
    if let Some(mode) = args.mode {
        req.mode = mode;
    }
    if let Some(raw_budget) = args.budget {
        req.budget = Some(TokenBudget::new(raw_budget)?);
    }
    req.include_toc = args.toc.unwrap_or(false);
    req.diff_base = args.diff_base;

    let output = pack(&req)?;
    Ok(CallToolResult::text(output.markdown))
}
