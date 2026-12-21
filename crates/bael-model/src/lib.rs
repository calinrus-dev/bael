//! Pure, zero-IO domain types for the Bael engineering workbench.
//!
//! Boundary inputs are parsed into validated value objects ([`RepoPath`],
//! [`TokenBudget`], [`LineRange`], [`PresetName`]) so downstream crates can
//! rely on domain invariants without defensive checks.

mod domain;
mod error;
mod types;

pub use domain::{LineRange, PresetName, RepoPath, TokenBudget};
pub use error::{BaelError, Result};
pub use types::{
    BaelConfig, DirStats, DirSummary, ExportMode, FileEntry, FileRole, Hotspot, Language,
    LanguageStats, OmitReason, OmittedFile, PackOutput, PackRequest, PackedFileInfo, Preset,
    ProjectOverview, ProjectRecord, RepoStats, RoleStats,
};
