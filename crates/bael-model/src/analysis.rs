use std::fmt;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::domain::{AuditRule, LineRange, RepoPath};
use crate::types::{FileRole, Language};

/// Kind of symbol extracted by `bael-ast`.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum SymbolKind {
    Function,
    Method,
    Struct,
    Class,
    Enum,
    Union,
    Trait,
    Interface,
    TypeAlias,
    Constant,
    Module,
    Namespace,
    ShaderEntry,
    CBuffer,
    ParameterBlock,
    Macro,
    Heading,
}

impl SymbolKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Function => "fn",
            Self::Method => "method",
            Self::Struct => "struct",
            Self::Class => "class",
            Self::Enum => "enum",
            Self::Union => "union",
            Self::Trait => "trait",
            Self::Interface => "interface",
            Self::TypeAlias => "type",
            Self::Constant => "const",
            Self::Module => "mod",
            Self::Namespace => "namespace",
            Self::ShaderEntry => "shader",
            Self::CBuffer => "cbuffer",
            Self::ParameterBlock => "param_block",
            Self::Macro => "macro",
            Self::Heading => "heading",
        }
    }

    pub const fn is_callable(self) -> bool {
        matches!(self, Self::Function | Self::Method | Self::ShaderEntry)
    }
}

impl fmt::Display for SymbolKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Visibility level of a parsed symbol.
#[derive(
    Debug,
    Default,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Serialize,
    Deserialize,
    JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum Visibility {
    Public,
    Crate,
    #[default]
    Private,
}

impl Visibility {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Public => "pub",
            Self::Crate => "pub(crate)",
            Self::Private => "private",
        }
    }
}

impl fmt::Display for Visibility {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Single structural symbol extracted from a source or documentation file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Symbol {
    pub name: String,
    pub qualified_name: String,
    pub kind: SymbolKind,
    pub signature: String,
    pub range: LineRange,
    pub visibility: Visibility,
}

/// Complete symbol outline for a single repository file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct FileOutline {
    pub path: RepoPath,
    pub language: Language,
    pub total_lines: usize,
    pub symbols: Vec<Symbol>,
}

/// Exact line-numbered source slice for a matched symbol.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SymbolSlice {
    pub path: RepoPath,
    pub language: Language,
    pub symbol: Symbol,
    pub code: String,
}

/// Kind of import/include directive extracted from source code.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum ImportKind {
    Module,
    RelativeModule,
    IncludeLocal,
    IncludeSystem,
    RustMod,
}

/// Unresolved import or include reference extracted from a source file.
#[derive(
    Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
pub struct RawImport {
    pub specifier: String,
    pub line: usize,
    pub kind: ImportKind,
}

/// Resolved directed dependency edge (`from` depends on `to`).
#[derive(
    Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
pub struct GraphEdge {
    pub from: RepoPath,
    pub to: RepoPath,
    pub line: usize,
    pub specifier: String,
}

/// Node metadata stored inside a [`DependencyGraph`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct GraphNode {
    pub path: RepoPath,
    pub language: Language,
    pub role: FileRole,
    pub in_degree: usize,
    pub out_degree: usize,
}

/// Resolved intra-repository dependency graph with cycles and orphans.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct DependencyGraph {
    pub root: String,
    pub nodes: Vec<GraphNode>,
    pub edges: Vec<GraphEdge>,
    pub cycles: Vec<Vec<RepoPath>>,
    pub orphans: Vec<RepoPath>,
}

/// A file affected by modifying a target node in the dependency graph.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ImpactNode {
    pub path: RepoPath,
    pub depth: usize,
    pub role: FileRole,
    pub is_test: bool,
}

/// Blast-radius impact report for a target repository file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ImpactReport {
    pub target: RepoPath,
    pub max_depth: Option<usize>,
    pub direct_dependents: Vec<RepoPath>,
    pub transitive_dependents: Vec<RepoPath>,
    pub affected_tests: Vec<RepoPath>,
    pub nodes: Vec<ImpactNode>,
    pub total_affected: usize,
}

/// Severity of an engineering audit finding.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "lowercase")]
pub enum AuditSeverity {
    Error,
    Warning,
    Info,
}

impl AuditSeverity {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Warning => "warning",
            Self::Info => "info",
        }
    }
}

impl fmt::Display for AuditSeverity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Single architectural layer boundary rule in `.bael/rules.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct LayerRule {
    pub from: String,
    pub forbid_to: String,
    pub reason: String,
}

/// Audit rules configuration loaded from `.bael/rules.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct AuditConfig {
    #[serde(default = "default_warn_file_lines")]
    pub warn_file_lines: usize,
    #[serde(default = "default_max_file_lines")]
    pub max_file_lines: usize,
    #[serde(default = "default_max_function_lines")]
    pub max_function_lines: usize,
    #[serde(default = "default_true")]
    pub check_cycles: bool,
    #[serde(default = "default_true")]
    pub check_todos: bool,
    #[serde(default)]
    pub layer_rules: Vec<LayerRule>,
}

const fn default_warn_file_lines() -> usize {
    500
}

const fn default_max_file_lines() -> usize {
    800
}

const fn default_max_function_lines() -> usize {
    120
}

const fn default_true() -> bool {
    true
}

impl Default for AuditConfig {
    fn default() -> Self {
        Self {
            warn_file_lines: default_warn_file_lines(),
            max_file_lines: default_max_file_lines(),
            max_function_lines: default_max_function_lines(),
            check_cycles: true,
            check_todos: true,
            layer_rules: Vec::new(),
        }
    }
}

/// Individual finding produced by `bael-audit`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct AuditFinding {
    pub severity: AuditSeverity,
    pub rule: AuditRule,
    pub path: Option<RepoPath>,
    pub line: Option<usize>,
    pub symbol: Option<String>,
    pub message: String,
}

/// Aggregate finding counts for an [`AuditReport`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct AuditSummary {
    pub total: usize,
    pub errors: usize,
    pub warnings: usize,
    pub info: usize,
    pub files_scanned: usize,
    pub cycles_found: usize,
}

/// Structured engineering audit report for a repository.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct AuditReport {
    pub root: String,
    pub rules_source: String,
    pub summary: AuditSummary,
    pub findings: Vec<AuditFinding>,
}
