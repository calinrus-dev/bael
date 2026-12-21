use std::path::PathBuf;

use thiserror::Error;

/// Convenience result alias used across Bael library crates.
pub type Result<T> = std::result::Result<T, BaelError>;

/// Typed error hierarchy for all Bael domain, scan, pack, and protocol operations.
#[derive(Debug, Error)]
pub enum BaelError {
    #[error("invalid repository path `{raw}`: {reason}")]
    InvalidRepoPath { raw: String, reason: String },

    #[error("invalid token budget `{value}`: budget must be greater than zero")]
    InvalidTokenBudget { value: usize },

    #[error(
        "invalid token budget string `{raw}`: expected positive integer with optional k/m suffix"
    )]
    InvalidTokenBudgetFormat { raw: String },

    #[error("invalid line range {start}..={end}: lines are 1-based and start must be <= end")]
    InvalidLineRange { start: usize, end: usize },

    #[error("invalid preset name `{raw}`: use 1..=64 ASCII alphanumeric, `-`, or `_` characters")]
    InvalidPresetName { raw: String },

    #[error(
        "invalid symbol identifier `{raw}`: must be non-empty, <= 256 chars, with no NUL bytes"
    )]
    InvalidSymbolId { raw: String },

    #[error(
        "invalid audit rule `{raw}`: use 1..=64 lowercase ASCII alphanumeric, `-`, or `_` characters"
    )]
    InvalidAuditRule { raw: String },

    #[error(
        "invalid memory id `{raw}`: use 1..=64 lowercase ASCII alphanumeric, `-`, or `_` characters"
    )]
    InvalidMemoryId { raw: String },

    #[error("unknown memory kind `{raw}`: expected one of decision, invariant, pitfall, note")]
    InvalidMemoryKind { raw: String },

    #[error("memory entry `{id}` not found")]
    MemoryNotFound { id: String },

    #[error(
        "unknown file role `{raw}`: expected one of code, shader, test, doc, script, config, asset"
    )]
    InvalidFileRole { raw: String },

    #[error("unknown export mode `{raw}`: expected one of full, skeleton, tree, diff")]
    InvalidExportMode { raw: String },

    #[error("symbol `{symbol}` not found in `{file}`")]
    SymbolNotFound { file: String, symbol: String },

    #[error("file `{path}` not found in repository")]
    FileNotFound { path: String },

    #[error("feature `{feature}` is disabled; cannot use {capability}")]
    FeatureDisabled { feature: String, capability: String },

    #[error("failed to parse `{path}`: {message}")]
    Parse { path: String, message: String },

    #[error("invalid glob pattern `{pattern}`: {message}")]
    InvalidGlob { pattern: String, message: String },

    #[error("preset `{name}` not found in .bael/config.toml")]
    PresetNotFound { name: String },

    #[error("repository root does not exist: `{}`", path.display())]
    RootNotFound { path: PathBuf },

    #[error("repository root is not a directory: `{}`", path.display())]
    NotADirectory { path: PathBuf },

    #[error("failed to parse configuration `{}`: {message}", path.display())]
    ConfigParse { path: PathBuf, message: String },

    #[error("I/O error on `{}`: {source}", path.display())]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("clipboard operation failed: {message}")]
    Clipboard { message: String },

    #[error("git operation failed: {message}")]
    Git { message: String },

    #[error("GitHub CLI operation failed: {message}")]
    GitHub { message: String },

    #[error("protocol error ({code}): {message}")]
    Protocol { code: i32, message: String },
}
