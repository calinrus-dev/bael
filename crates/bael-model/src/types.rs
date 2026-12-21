use std::fmt;
use std::path::PathBuf;
use std::str::FromStr;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::domain::{PresetName, RepoPath, TokenBudget};
use crate::error::{BaelError, Result};

/// Programming, shader, markup, and configuration languages recognized by Bael.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    Mojo,
    Rust,
    C,
    Cpp,
    Slang,
    Glsl,
    Hlsl,
    Wgsl,
    Python,
    TypeScript,
    JavaScript,
    Markdown,
    Toml,
    Json,
    Yaml,
    Shell,
    CMake,
    Other,
}

impl Language {
    /// Markdown fenced code block info string.
    pub const fn fence_tag(self) -> &'static str {
        match self {
            Self::Mojo => "mojo",
            Self::Rust => "rust",
            Self::C => "c",
            Self::Cpp => "cpp",
            Self::Slang => "slang",
            Self::Glsl => "glsl",
            Self::Hlsl => "hlsl",
            Self::Wgsl => "wgsl",
            Self::Python => "python",
            Self::TypeScript => "typescript",
            Self::JavaScript => "javascript",
            Self::Markdown => "markdown",
            Self::Toml => "toml",
            Self::Json => "json",
            Self::Yaml => "yaml",
            Self::Shell => "bash",
            Self::CMake => "cmake",
            Self::Other => "text",
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Mojo => "Mojo",
            Self::Rust => "Rust",
            Self::C => "C",
            Self::Cpp => "C++",
            Self::Slang => "Slang",
            Self::Glsl => "GLSL",
            Self::Hlsl => "HLSL",
            Self::Wgsl => "WGSL",
            Self::Python => "Python",
            Self::TypeScript => "TypeScript",
            Self::JavaScript => "JavaScript",
            Self::Markdown => "Markdown",
            Self::Toml => "TOML",
            Self::Json => "JSON",
            Self::Yaml => "YAML",
            Self::Shell => "Shell",
            Self::CMake => "CMake",
            Self::Other => "Other",
        }
    }

    pub const fn is_shader(self) -> bool {
        matches!(self, Self::Slang | Self::Glsl | Self::Hlsl | Self::Wgsl)
    }
}

impl fmt::Display for Language {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.display_name())
    }
}

/// High-level engineering role of a file in a repository.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "lowercase")]
pub enum FileRole {
    Code,
    Shader,
    Test,
    Doc,
    Script,
    Config,
    Asset,
}

impl FileRole {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Code => "code",
            Self::Shader => "shader",
            Self::Test => "test",
            Self::Doc => "doc",
            Self::Script => "script",
            Self::Config => "config",
            Self::Asset => "asset",
        }
    }
}

impl fmt::Display for FileRole {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for FileRole {
    type Err = BaelError;

    fn from_str(s: &str) -> Result<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "code" => Ok(Self::Code),
            "shader" | "shaders" => Ok(Self::Shader),
            "test" | "tests" => Ok(Self::Test),
            "doc" | "docs" => Ok(Self::Doc),
            "script" | "scripts" => Ok(Self::Script),
            "config" | "configs" => Ok(Self::Config),
            "asset" | "assets" => Ok(Self::Asset),
            _ => Err(BaelError::InvalidFileRole { raw: s.to_owned() }),
        }
    }
}

/// Scanned metadata for a single repository file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct FileEntry {
    pub path: RepoPath,
    pub language: Language,
    pub role: FileRole,
    pub lines: usize,
    pub bytes: u64,
    pub tokens: usize,
}

/// Recursive rollup metrics for a directory node.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct DirStats {
    pub path: String,
    pub file_count: usize,
    pub lines: usize,
    pub bytes: u64,
    pub tokens: usize,
    pub children: Vec<DirStats>,
}

/// Compact summary for a top-level directory.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct DirSummary {
    pub path: String,
    pub files: usize,
    pub lines: usize,
    pub tokens: usize,
}

/// Aggregate metrics grouped by language.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct LanguageStats {
    pub language: Language,
    pub files: usize,
    pub lines: usize,
    pub tokens: usize,
    pub bytes: u64,
}

/// Aggregate metrics grouped by engineering role.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct RoleStats {
    pub role: FileRole,
    pub files: usize,
    pub lines: usize,
    pub tokens: usize,
    pub bytes: u64,
}

/// Largest or threshold-exceeding file identified during scan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Hotspot {
    pub path: RepoPath,
    pub language: Language,
    pub role: FileRole,
    pub lines: usize,
    pub tokens: usize,
    pub exceeds_threshold: bool,
}

/// Full statistical x-ray of a scanned repository.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct RepoStats {
    pub root: String,
    pub total_files: usize,
    pub total_lines: usize,
    pub total_bytes: u64,
    pub total_tokens: usize,
    pub scan_ms: u64,
    pub line_threshold: usize,
    pub by_language: Vec<LanguageStats>,
    pub by_role: Vec<RoleStats>,
    pub hotspots: Vec<Hotspot>,
    pub tree: DirStats,
}

/// Supported export formats for `bael pack`.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum ExportMode {
    #[default]
    Full,
    Skeleton,
    Tree,
    Diff,
}

impl ExportMode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Full => "full",
            Self::Skeleton => "skeleton",
            Self::Tree => "tree",
            Self::Diff => "diff",
        }
    }
}

impl fmt::Display for ExportMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for ExportMode {
    type Err = BaelError;

    fn from_str(s: &str) -> Result<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "full" => Ok(Self::Full),
            "skeleton" => Ok(Self::Skeleton),
            "tree" => Ok(Self::Tree),
            "diff" => Ok(Self::Diff),
            _ => Err(BaelError::InvalidExportMode { raw: s.to_owned() }),
        }
    }
}

/// Named export preset loaded from `.bael/config.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Preset {
    pub name: PresetName,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub paths: Vec<String>,
    #[serde(default)]
    pub globs: Vec<String>,
    #[serde(default)]
    pub roles: Vec<FileRole>,
    #[serde(default)]
    pub mode: ExportMode,
    #[serde(default)]
    pub budget: Option<TokenBudget>,
    #[serde(default)]
    pub include_toc: bool,
}

/// Per-repository Bael configuration (`.bael/config.toml`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct BaelConfig {
    #[serde(default = "default_line_threshold")]
    pub line_threshold: usize,
    #[serde(default)]
    pub presets: Vec<Preset>,
}

const fn default_line_threshold() -> usize {
    500
}

impl Default for BaelConfig {
    fn default() -> Self {
        Self {
            line_threshold: default_line_threshold(),
            presets: Vec::new(),
        }
    }
}

/// Compact token-efficient repository overview (~300–500 tokens).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ProjectOverview {
    pub name: String,
    pub root: String,
    pub branch: Option<String>,
    pub is_dirty: Option<bool>,
    pub total_files: usize,
    pub total_lines: usize,
    pub total_tokens: usize,
    pub scan_ms: u64,
    pub top_languages: Vec<LanguageStats>,
    pub by_role: Vec<RoleStats>,
    pub top_dirs: Vec<DirSummary>,
    pub presets: Vec<PresetName>,
    pub hotspots: Vec<Hotspot>,
}

/// Input parameters for a context pack operation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PackRequest {
    pub root: PathBuf,
    #[serde(default)]
    pub paths: Vec<String>,
    #[serde(default)]
    pub globs: Vec<String>,
    #[serde(default)]
    pub roles: Vec<FileRole>,
    #[serde(default)]
    pub preset: Option<PresetName>,
    #[serde(default)]
    pub mode: ExportMode,
    #[serde(default)]
    pub budget: Option<TokenBudget>,
    #[serde(default)]
    pub include_toc: bool,
    #[serde(default)]
    pub diff_base: Option<String>,
    #[serde(default)]
    pub max_depth: Option<usize>,
}

impl PackRequest {
    pub fn new(root: PathBuf) -> Self {
        Self {
            root,
            paths: Vec::new(),
            globs: Vec::new(),
            roles: Vec::new(),
            preset: None,
            mode: ExportMode::Full,
            budget: None,
            include_toc: false,
            diff_base: None,
            max_depth: None,
        }
    }
}

/// Metadata for a file included in a [`PackOutput`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PackedFileInfo {
    pub path: RepoPath,
    pub language: Language,
    pub role: FileRole,
    pub lines: usize,
    pub tokens: usize,
}

/// Why a candidate file was omitted from a [`PackOutput`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum OmitReason {
    BudgetExceeded,
    BinaryOrUnreadable,
}

/// Metadata for a file skipped during packing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct OmittedFile {
    pub path: RepoPath,
    pub tokens: usize,
    pub reason: OmitReason,
}

/// Deterministic output of a pack operation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PackOutput {
    pub mode: ExportMode,
    pub markdown: String,
    pub included_files: Vec<PackedFileInfo>,
    pub omitted_files: Vec<OmittedFile>,
    pub total_files: usize,
    pub total_lines: usize,
    pub total_tokens: usize,
    pub truncated: bool,
}

/// Entry persisted in the user's tracked project registry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ProjectRecord {
    pub name: String,
    pub path: PathBuf,
}
