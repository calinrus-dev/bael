use std::path::PathBuf;

use bael_git::{gh_ci_failures, gh_status, git_status};
use bael_memory::{add_entry, query_memory};
use bael_model::{BaelError, MemoryId, MemoryKind, NewMemoryEntry, RepoPath, Result};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::protocol::CallToolResult;

const DEFAULT_GH_LIMIT: usize = 10;
const MAX_GH_LIMIT: usize = 50;
const DEFAULT_CI_MAX_LINES: usize = 120;
const MAX_CI_LINES: usize = 500;
const DEFAULT_MEMORY_LIMIT: usize = 10;
const MAX_MEMORY_LIMIT: usize = 50;

/// Arguments for `bael_git_status`.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct GitStatusArgs {
    /// Absolute or relative path to the target Git repository root.
    pub path: String,
}

/// Arguments for `bael_gh_status`.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct GhStatusArgs {
    /// Absolute or relative path to the target Git repository root.
    pub path: String,
    /// Maximum number of PRs, issues, and CI runs to fetch per section (default: 10, max: 50).
    #[serde(default)]
    pub limit: Option<usize>,
}

/// Arguments for `bael_ci_failures`.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct CiFailuresArgs {
    /// Absolute or relative path to the target Git repository root.
    pub path: String,
    /// Optional PR number (`"42"`, `"#42"`, `"pr:42"`) or Actions run ID (`"run:123456789"`). Omit for latest failed run on current branch.
    #[serde(default)]
    pub pr_or_run: Option<String>,
    /// Maximum total failure log lines to extract (default: 120, max: 500).
    #[serde(default)]
    pub max_lines: Option<usize>,
}

/// Arguments for `bael_memory_query`.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct MemoryQueryArgs {
    /// Absolute or relative path to the target repository root.
    pub path: String,
    /// Free-text search query (omit or pass empty string to list recent entries).
    #[serde(default)]
    pub query: Option<String>,
    /// Optional memory kind filter (`decision`, `invariant`, `pitfall`, `note`).
    #[serde(default)]
    pub kind: Option<MemoryKind>,
    /// Optional repository-relative paths to boost matching scoped memories.
    #[serde(default)]
    pub paths: Option<Vec<String>>,
    /// Maximum number of ranked hits to return (default: 10, max: 50).
    #[serde(default)]
    pub limit: Option<usize>,
}

/// Arguments for `bael_memory_add`.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct MemoryAddArgs {
    /// Absolute or relative path to the target repository root.
    pub path: String,
    /// Concise title summarizing the architectural decision, invariant, pitfall, or note.
    pub title: String,
    /// Entry classification (`decision`, `invariant`, `pitfall`, `note`).
    pub kind: MemoryKind,
    /// Optional lowercase tags for categorization and search boost.
    #[serde(default)]
    pub tags: Option<Vec<String>>,
    /// Optional repository-relative file or directory paths scoped to this entry.
    #[serde(default)]
    pub paths: Option<Vec<String>>,
    /// Markdown body describing the rationale, rule, or pitfall.
    pub body: String,
    /// Optional author or agent identifier.
    #[serde(default)]
    pub author: Option<String>,
    /// Optional explicit lowercase slug identifier (`[a-z0-9_-]`); auto-derived from title if omitted.
    #[serde(default)]
    pub id: Option<String>,
}

#[derive(Serialize)]
struct CompactMemoryQueryPayload<'a> {
    query: &'a str,
    total_hits: usize,
    hits: Vec<bael_model::MemoryQueryHit>,
}

pub(crate) fn exec_git_status(args: GitStatusArgs) -> Result<CallToolResult> {
    let root = PathBuf::from(&args.path);
    let report = git_status(&root)?;
    to_json_result(&report)
}

pub(crate) fn exec_gh_status(args: GhStatusArgs) -> Result<CallToolResult> {
    let root = PathBuf::from(&args.path);
    let limit = args
        .limit
        .unwrap_or(DEFAULT_GH_LIMIT)
        .clamp(1, MAX_GH_LIMIT);
    let report = gh_status(&root, limit)?;
    to_json_result(&report)
}

pub(crate) fn exec_ci_failures(args: CiFailuresArgs) -> Result<CallToolResult> {
    let root = PathBuf::from(&args.path);
    let max_lines = args
        .max_lines
        .unwrap_or(DEFAULT_CI_MAX_LINES)
        .clamp(1, MAX_CI_LINES);
    let report = gh_ci_failures(&root, args.pr_or_run.as_deref(), max_lines)?;
    to_json_result(&report)
}

pub(crate) fn exec_memory_query(args: MemoryQueryArgs) -> Result<CallToolResult> {
    let root = PathBuf::from(&args.path);
    let query = args.query.as_deref().unwrap_or("");
    let limit = args
        .limit
        .unwrap_or(DEFAULT_MEMORY_LIMIT)
        .clamp(1, MAX_MEMORY_LIMIT);

    let mut parsed_paths = Vec::new();
    if let Some(raw_paths) = args.paths {
        for raw in raw_paths {
            parsed_paths.push(RepoPath::parse(&raw)?);
        }
    }

    let hits = query_memory(&root, query, args.kind, &parsed_paths, limit)?;
    let payload = CompactMemoryQueryPayload {
        query,
        total_hits: hits.len(),
        hits,
    };
    to_json_result(&payload)
}

pub(crate) fn exec_memory_add(args: MemoryAddArgs) -> Result<CallToolResult> {
    let root = PathBuf::from(&args.path);
    let id = match args.id {
        Some(raw) => Some(MemoryId::parse(&raw)?),
        None => None,
    };
    let mut parsed_paths = Vec::new();
    if let Some(raw_paths) = args.paths {
        for raw in raw_paths {
            parsed_paths.push(RepoPath::parse(&raw)?);
        }
    }

    let entry = add_entry(
        &root,
        NewMemoryEntry {
            id,
            title: args.title,
            kind: args.kind,
            tags: args.tags.unwrap_or_default(),
            paths: parsed_paths,
            author: args.author,
            body: args.body,
        },
    )?;
    to_json_result(&entry)
}

fn to_json_result<T: Serialize>(value: &T) -> Result<CallToolResult> {
    let json_text = serde_json::to_string_pretty(value).map_err(|err| BaelError::Protocol {
        code: -32603,
        message: err.to_string(),
    })?;
    Ok(CallToolResult::text(json_text))
}
