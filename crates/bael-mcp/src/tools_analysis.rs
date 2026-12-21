use std::fs;
use std::path::PathBuf;

use bael_ast::{outline_file, slice_symbol};
use bael_audit::audit_repo;
use bael_graph::{build_graph, impact};
use bael_model::{BaelError, RepoPath, Result, SymbolId};
use bael_scan::{detect_language, is_likely_binary, scan_repo};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::protocol::CallToolResult;

const DEFAULT_LIMIT: usize = 100;

/// Arguments for `bael_outline`.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct OutlineArgs {
    /// Absolute or relative path to the target repository root.
    pub path: String,
    /// Repository-relative path to the file to outline.
    pub file: String,
}

/// Arguments for `bael_slice`.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct SliceArgs {
    /// Absolute or relative path to the target repository root.
    pub path: String,
    /// Repository-relative path to the file containing the symbol.
    pub file: String,
    /// Exact or qualified symbol name (e.g. `PhysicsWorld.empty` or `Engine::step`).
    pub symbol: String,
}

/// Arguments for `bael_graph`.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct GraphArgs {
    /// Absolute or relative path to the target repository root.
    pub path: String,
    /// Return only dependency cycles (omits full edge list).
    #[serde(default)]
    pub cycles_only: Option<bool>,
    /// Return only orphan modules (omits full edge list).
    #[serde(default)]
    pub orphans_only: Option<bool>,
    /// Maximum number of edges/orphans/cycles to include (default: 100).
    #[serde(default)]
    pub limit: Option<usize>,
}

/// Arguments for `bael_impact`.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct ImpactArgs {
    /// Absolute or relative path to the target repository root.
    pub path: String,
    /// Repository-relative path of the file whose blast radius to compute.
    pub target: String,
    /// Maximum reverse-dependency hop depth (omit for full transitive closure).
    #[serde(default)]
    pub max_depth: Option<usize>,
}

/// Arguments for `bael_audit`.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct AuditArgs {
    /// Absolute or relative path to the target repository root.
    pub path: String,
    /// Optional path to a custom rules TOML file (defaults to `.bael/rules.toml`).
    #[serde(default)]
    pub rules_path: Option<String>,
    /// Maximum number of findings to include in the payload (default: 100).
    #[serde(default)]
    pub limit: Option<usize>,
}

#[derive(Serialize)]
struct CompactGraphPayload<'a> {
    root: &'a str,
    total_nodes: usize,
    total_edges: usize,
    total_cycles: usize,
    total_orphans: usize,
    truncated: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    edges: Option<&'a [bael_model::GraphEdge]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cycles: Option<&'a [Vec<RepoPath>]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    orphans: Option<&'a [RepoPath]>,
}

#[derive(Serialize)]
struct BoundedAuditPayload<'a> {
    root: &'a str,
    rules_source: &'a str,
    summary: &'a bael_model::AuditSummary,
    truncated: bool,
    findings: &'a [bael_model::AuditFinding],
}

pub(crate) fn exec_outline(args: OutlineArgs) -> Result<CallToolResult> {
    let (repo_path, language, source) = read_repo_file(&args.path, &args.file)?;
    let outline = outline_file(&repo_path, language, &source);
    to_json_result(&outline)
}

pub(crate) fn exec_slice(args: SliceArgs) -> Result<CallToolResult> {
    let (repo_path, language, source) = read_repo_file(&args.path, &args.file)?;
    let symbol_id = SymbolId::parse(&args.symbol)?;
    let slices = slice_symbol(&repo_path, language, &source, &symbol_id)?;
    to_json_result(&slices)
}

pub(crate) fn exec_graph(args: GraphArgs) -> Result<CallToolResult> {
    let root = PathBuf::from(&args.path);
    let scan = scan_repo(&root)?;
    let graph = build_graph(&scan.root, &scan)?;

    let limit = args.limit.unwrap_or(DEFAULT_LIMIT).max(1);
    let cycles_only = args.cycles_only.unwrap_or(false);
    let orphans_only = args.orphans_only.unwrap_or(false);

    let (edges_slice, cycles_slice, orphans_slice, truncated) = if cycles_only && !orphans_only {
        let len = graph.cycles.len().min(limit);
        (
            None,
            Some(&graph.cycles[..len]),
            None,
            graph.cycles.len() > limit,
        )
    } else if orphans_only && !cycles_only {
        let len = graph.orphans.len().min(limit);
        (
            None,
            None,
            Some(&graph.orphans[..len]),
            graph.orphans.len() > limit,
        )
    } else if cycles_only && orphans_only {
        let c_len = graph.cycles.len().min(limit);
        let o_len = graph.orphans.len().min(limit);
        (
            None,
            Some(&graph.cycles[..c_len]),
            Some(&graph.orphans[..o_len]),
            graph.cycles.len() > limit || graph.orphans.len() > limit,
        )
    } else {
        let e_len = graph.edges.len().min(limit);
        let c_len = graph.cycles.len().min(limit);
        let o_len = graph.orphans.len().min(limit);
        (
            Some(&graph.edges[..e_len]),
            Some(&graph.cycles[..c_len]),
            Some(&graph.orphans[..o_len]),
            graph.edges.len() > limit || graph.cycles.len() > limit || graph.orphans.len() > limit,
        )
    };

    let payload = CompactGraphPayload {
        root: &graph.root,
        total_nodes: graph.nodes.len(),
        total_edges: graph.edges.len(),
        total_cycles: graph.cycles.len(),
        total_orphans: graph.orphans.len(),
        truncated,
        edges: edges_slice,
        cycles: cycles_slice,
        orphans: orphans_slice,
    };
    to_json_result(&payload)
}

pub(crate) fn exec_impact(args: ImpactArgs) -> Result<CallToolResult> {
    let root = PathBuf::from(&args.path);
    let target = RepoPath::parse(&args.target)?;
    let scan = scan_repo(&root)?;
    let graph = build_graph(&scan.root, &scan)?;
    let report = impact(&graph, &target, args.max_depth)?;
    to_json_result(&report)
}

pub(crate) fn exec_audit(args: AuditArgs) -> Result<CallToolResult> {
    let root = PathBuf::from(&args.path);
    let rules_pb = args.rules_path.as_deref().map(PathBuf::from);
    let report = audit_repo(&root, rules_pb.as_deref())?;
    let limit = args.limit.unwrap_or(DEFAULT_LIMIT).max(1);
    let truncated = report.findings.len() > limit;
    let shown = &report.findings[..report.findings.len().min(limit)];

    let payload = BoundedAuditPayload {
        root: &report.root,
        rules_source: &report.rules_source,
        summary: &report.summary,
        truncated,
        findings: shown,
    };
    to_json_result(&payload)
}

fn read_repo_file(
    raw_root: &str,
    raw_file: &str,
) -> Result<(RepoPath, bael_model::Language, String)> {
    let root = PathBuf::from(raw_root);
    if !root.exists() {
        return Err(BaelError::RootNotFound { path: root });
    }
    if !root.is_dir() {
        return Err(BaelError::NotADirectory { path: root });
    }
    let repo_path = RepoPath::parse(raw_file)?;
    let abs_path = root.join(repo_path.as_str());
    if !abs_path.is_file() {
        return Err(BaelError::FileNotFound {
            path: repo_path.to_string(),
        });
    }
    let raw = fs::read(&abs_path).map_err(|source| BaelError::Io {
        path: abs_path.clone(),
        source,
    })?;
    if is_likely_binary(&raw) {
        return Err(BaelError::Parse {
            path: repo_path.to_string(),
            message: "file appears to be binary".to_owned(),
        });
    }
    let source = String::from_utf8(raw).map_err(|_| BaelError::Parse {
        path: repo_path.to_string(),
        message: "file is not valid UTF-8".to_owned(),
    })?;
    let language = detect_language(&repo_path);
    Ok((repo_path, language, source))
}

fn to_json_result<T: Serialize>(value: &T) -> Result<CallToolResult> {
    let json_text = serde_json::to_string_pretty(value).map_err(|err| BaelError::Protocol {
        code: -32603,
        message: err.to_string(),
    })?;
    Ok(CallToolResult::text(json_text))
}
