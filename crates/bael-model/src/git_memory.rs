use std::fmt;
use std::str::FromStr;

use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::domain::RepoPath;
use crate::error::{BaelError, Result};

/// Structured Git working tree and branch status report.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct GitStatusReport {
    pub branch: String,
    pub head_sha: Option<String>,
    pub ahead: usize,
    pub behind: usize,
    pub dirty_count: usize,
    pub staged: Vec<RepoPath>,
    pub modified: Vec<RepoPath>,
    pub untracked: Vec<RepoPath>,
    pub remote_url: Option<String>,
}

/// Single commit entry from repository history.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CommitEntry {
    pub sha: String,
    pub short_sha: String,
    pub author: String,
    pub timestamp: String,
    pub subject: String,
    pub refs: Vec<String>,
}

/// Summary of an open GitHub pull request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PrSummary {
    pub number: u64,
    pub title: String,
    pub state: String,
    pub author: String,
    pub head_ref: String,
    pub base_ref: String,
    pub is_draft: bool,
    pub url: String,
    pub updated_at: String,
}

/// Summary of an open GitHub issue.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct IssueSummary {
    pub number: u64,
    pub title: String,
    pub state: String,
    pub author: String,
    pub labels: Vec<String>,
    pub url: String,
    pub updated_at: String,
}

/// Summary of a recent GitHub Actions workflow run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CiRunSummary {
    pub id: u64,
    pub name: String,
    pub workflow: String,
    pub status: String,
    pub conclusion: Option<String>,
    pub branch: String,
    pub event: String,
    pub url: String,
    pub created_at: String,
}

/// Aggregated GitHub repository status (PRs, issues, recent CI runs).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct GitHubStatusReport {
    pub repo: String,
    pub open_prs: Vec<PrSummary>,
    pub open_issues: Vec<IssueSummary>,
    pub recent_runs: Vec<CiRunSummary>,
}

/// Focused error context block extracted from a failed CI run log.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CiFailureBlock {
    pub job: String,
    pub step: String,
    pub headline: String,
    pub lines: Vec<String>,
    pub line_count: usize,
}

/// Surgical CI failure extraction report for a GitHub Actions run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CiFailuresReport {
    pub run_id: u64,
    pub run_url: String,
    pub total_raw_lines: usize,
    pub extracted_lines: usize,
    pub blocks: Vec<CiFailureBlock>,
}

/// Validated shared-memory slug identifier (`1..=64` ASCII `[a-z0-9_-]`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, JsonSchema)]
#[schemars(transparent)]
pub struct MemoryId(String);

impl MemoryId {
    pub fn parse(raw: &str) -> Result<Self> {
        if raw.is_empty()
            || raw.len() > 64
            || !raw
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
        {
            return Err(BaelError::InvalidMemoryId {
                raw: raw.to_owned(),
            });
        }
        Ok(Self(raw.to_owned()))
    }

    /// Derive a deterministic validated slug from an arbitrary entry title.
    pub fn from_title_slug(title: &str) -> Result<Self> {
        let mut slug = String::new();
        let mut prev_dash = false;
        for ch in title.chars() {
            let lower = ch.to_ascii_lowercase();
            if lower.is_ascii_lowercase() || lower.is_ascii_digit() {
                slug.push(lower);
                prev_dash = false;
            } else if (ch.is_whitespace() || ch == '-' || ch == '_' || ch == '/' || ch == '.')
                && !slug.is_empty()
                && !prev_dash
            {
                slug.push('-');
                prev_dash = true;
            }
            if slug.len() >= 56 {
                break;
            }
        }
        let trimmed = slug.trim_matches('-');
        if trimmed.is_empty() {
            return Self::parse("note");
        }
        Self::parse(trimmed)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for MemoryId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl FromStr for MemoryId {
    type Err = BaelError;

    fn from_str(s: &str) -> Result<Self> {
        Self::parse(s)
    }
}

impl Serialize for MemoryId {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for MemoryId {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        let raw = String::deserialize(deserializer)?;
        Self::parse(&raw).map_err(serde::de::Error::custom)
    }
}

/// Classification kind for a shared repository memory entry.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "lowercase")]
pub enum MemoryKind {
    Decision,
    Invariant,
    Pitfall,
    Note,
}

impl MemoryKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Decision => "decision",
            Self::Invariant => "invariant",
            Self::Pitfall => "pitfall",
            Self::Note => "note",
        }
    }
}

impl fmt::Display for MemoryKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for MemoryKind {
    type Err = BaelError;

    fn from_str(s: &str) -> Result<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "decision" => Ok(Self::Decision),
            "invariant" => Ok(Self::Invariant),
            "pitfall" => Ok(Self::Pitfall),
            "note" => Ok(Self::Note),
            _ => Err(BaelError::InvalidMemoryKind { raw: s.to_owned() }),
        }
    }
}

/// Persistent shared repository memory entry stored in `.bael/memory/<id>.md`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct MemoryEntry {
    pub id: MemoryId,
    pub title: String,
    pub kind: MemoryKind,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub paths: Vec<RepoPath>,
    #[serde(default)]
    pub author: Option<String>,
    pub created: String,
    pub updated: String,
    pub body: String,
}

/// Input payload for creating a new shared memory entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct NewMemoryEntry {
    #[serde(default)]
    pub id: Option<MemoryId>,
    pub title: String,
    pub kind: MemoryKind,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub paths: Vec<RepoPath>,
    #[serde(default)]
    pub author: Option<String>,
    pub body: String,
}

/// Ranked memory search hit returned by `bael-memory`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct MemoryQueryHit {
    pub entry: MemoryEntry,
    pub score: f64,
    pub matched_terms: Vec<String>,
    pub path_boosted: bool,
}

/// Summary metadata for a discovered repository Markdown document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ProjectDocSummary {
    pub path: RepoPath,
    pub title: String,
    pub lines: usize,
    pub headings: Vec<String>,
}

/// Full content and metadata for a repository Markdown document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ProjectDocContent {
    pub summary: ProjectDocSummary,
    pub content: String,
}
