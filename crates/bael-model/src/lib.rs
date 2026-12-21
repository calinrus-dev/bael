//! Pure, zero-IO domain types for the Bael engineering workbench.
//!
//! Boundary inputs are parsed into validated value objects ([`RepoPath`],
//! [`TokenBudget`], [`LineRange`], [`PresetName`], [`SymbolId`], [`AuditRule`])
//! so downstream crates can rely on domain invariants without defensive checks.

mod analysis;
mod domain;
mod error;
mod git_memory;
mod types;

pub use analysis::{
    AuditConfig, AuditFinding, AuditReport, AuditSeverity, AuditSummary, DependencyGraph,
    FileOutline, GraphEdge, GraphNode, ImpactNode, ImpactReport, ImportKind, LayerRule, RawImport,
    Symbol, SymbolKind, SymbolSlice, Visibility,
};
pub use domain::{AuditRule, LineRange, PresetName, RepoPath, SymbolId, TokenBudget};
pub use error::{BaelError, Result};
pub use git_memory::{
    CiFailureBlock, CiFailuresReport, CiRunSummary, CommitEntry, GitHubStatusReport,
    GitStatusReport, IssueSummary, MemoryEntry, MemoryId, MemoryKind, MemoryQueryHit,
    NewMemoryEntry, PrSummary, ProjectDocContent, ProjectDocSummary,
};
pub use types::{
    BaelConfig, DirStats, DirSummary, ExportMode, FileEntry, FileRole, Hotspot, Language,
    LanguageStats, OmitReason, OmittedFile, PackOutput, PackRequest, PackedFileInfo, Preset,
    ProjectOverview, ProjectRecord, RepoStats, RoleStats,
};
