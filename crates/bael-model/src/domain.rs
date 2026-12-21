use std::fmt;
use std::num::NonZeroUsize;
use std::str::FromStr;

use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::error::{BaelError, Result};

/// A validated, repository-relative, `/`-normalized path.
///
/// Guarantees:
/// - Non-empty
/// - Relative (no leading `/`, `\`, or Windows drive prefix like `C:`)
/// - Contains no `..` parent traversal segments or NUL bytes
/// - Uses `/` separators with no leading/trailing slashes or empty segments
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, JsonSchema)]
#[schemars(transparent)]
pub struct RepoPath(String);

impl RepoPath {
    /// Parse and normalize an untrusted path string into a [`RepoPath`].
    pub fn parse(raw: &str) -> Result<Self> {
        if raw.is_empty() {
            return Err(BaelError::InvalidRepoPath {
                raw: raw.to_owned(),
                reason: "path cannot be empty".to_owned(),
            });
        }
        if raw.as_bytes().contains(&0) {
            return Err(BaelError::InvalidRepoPath {
                raw: raw.to_owned(),
                reason: "path cannot contain NUL bytes".to_owned(),
            });
        }
        if raw.starts_with('/') || raw.starts_with('\\') {
            return Err(BaelError::InvalidRepoPath {
                raw: raw.to_owned(),
                reason: "absolute paths are not allowed".to_owned(),
            });
        }

        let bytes = raw.as_bytes();
        if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
            return Err(BaelError::InvalidRepoPath {
                raw: raw.to_owned(),
                reason: "drive-prefixed paths are not allowed".to_owned(),
            });
        }

        let normalized = raw.replace('\\', "/");
        let mut segments = Vec::new();
        for segment in normalized.split('/') {
            match segment {
                "" | "." => continue,
                ".." => {
                    return Err(BaelError::InvalidRepoPath {
                        raw: raw.to_owned(),
                        reason: "parent directory traversal `..` is not allowed".to_owned(),
                    });
                }
                valid => segments.push(valid),
            }
        }

        if segments.is_empty() {
            return Err(BaelError::InvalidRepoPath {
                raw: raw.to_owned(),
                reason: "path resolves to empty repository root".to_owned(),
            });
        }

        Ok(Self(segments.join("/")))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Final path component (always present because [`RepoPath`] is non-empty).
    pub fn file_name(&self) -> &str {
        self.0.rsplit('/').next().unwrap_or(self.0.as_str())
    }

    /// File extension without leading dot, if any (dotfiles like `.gitignore` return `None`).
    pub fn extension(&self) -> Option<&str> {
        let name = self.file_name();
        let (stem, ext) = name.rsplit_once('.')?;
        if stem.is_empty() || ext.is_empty() {
            None
        } else {
            Some(ext)
        }
    }

    /// Parent directory relative path (`""` if this file is at the repository root).
    pub fn parent(&self) -> &str {
        match self.0.rsplit_once('/') {
            Some((dir, _)) => dir,
            None => "",
        }
    }

    /// 1-based depth (root-level file has depth `1`, `a/b.rs` has depth `2`).
    pub fn depth(&self) -> usize {
        self.0.bytes().filter(|&b| b == b'/').count() + 1
    }

    /// Iterator over normalized path segments.
    pub fn segments(&self) -> impl Iterator<Item = &str> {
        self.0.split('/')
    }

    /// True if this path equals `prefix` or lives inside directory `prefix/`.
    pub fn matches_prefix(&self, prefix: &RepoPath) -> bool {
        self.0 == prefix.0
            || self
                .0
                .strip_prefix(prefix.0.as_str())
                .is_some_and(|rest| rest.starts_with('/'))
    }
}

impl AsRef<str> for RepoPath {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl fmt::Display for RepoPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl FromStr for RepoPath {
    type Err = BaelError;

    fn from_str(s: &str) -> Result<Self> {
        Self::parse(s)
    }
}

impl Serialize for RepoPath {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for RepoPath {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        let raw = String::deserialize(deserializer)?;
        Self::parse(&raw).map_err(serde::de::Error::custom)
    }
}

/// Positive upper bound on estimated tokens for context packing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, JsonSchema)]
#[schemars(transparent)]
pub struct TokenBudget(NonZeroUsize);

impl TokenBudget {
    pub fn new(tokens: usize) -> Result<Self> {
        NonZeroUsize::new(tokens)
            .map(Self)
            .ok_or(BaelError::InvalidTokenBudget { value: tokens })
    }

    pub const fn get(self) -> usize {
        self.0.get()
    }
}

impl fmt::Display for TokenBudget {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl FromStr for TokenBudget {
    type Err = BaelError;

    /// Parses plain integers (`32000`) or shorthand suffixes (`32k`, `128K`, `1m`).
    fn from_str(s: &str) -> Result<Self> {
        let trimmed = s.trim();
        if trimmed.is_empty() {
            return Err(BaelError::InvalidTokenBudgetFormat { raw: s.to_owned() });
        }

        let (digits, multiplier) = match trimmed.as_bytes().last() {
            Some(b'k' | b'K') => (&trimmed[..trimmed.len() - 1], 1_000usize),
            Some(b'm' | b'M') => (&trimmed[..trimmed.len() - 1], 1_000_000usize),
            _ => (trimmed, 1usize),
        };

        let base: usize = digits
            .parse()
            .map_err(|_| BaelError::InvalidTokenBudgetFormat { raw: s.to_owned() })?;
        let total = base
            .checked_mul(multiplier)
            .ok_or_else(|| BaelError::InvalidTokenBudgetFormat { raw: s.to_owned() })?;
        Self::new(total)
    }
}

impl Serialize for TokenBudget {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_u64(self.0.get() as u64)
    }
}

impl<'de> Deserialize<'de> for TokenBudget {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        let value = usize::deserialize(deserializer)?;
        Self::new(value).map_err(serde::de::Error::custom)
    }
}

/// 1-based inclusive line range with guaranteed invariant `1 <= start <= end`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, JsonSchema)]
pub struct LineRange {
    start: NonZeroUsize,
    end: NonZeroUsize,
}

impl LineRange {
    pub fn new(start: usize, end: usize) -> Result<Self> {
        let Some(start_nz) = NonZeroUsize::new(start) else {
            return Err(BaelError::InvalidLineRange { start, end });
        };
        let Some(end_nz) = NonZeroUsize::new(end) else {
            return Err(BaelError::InvalidLineRange { start, end });
        };
        if start_nz > end_nz {
            return Err(BaelError::InvalidLineRange { start, end });
        }
        Ok(Self {
            start: start_nz,
            end: end_nz,
        })
    }

    pub const fn start(self) -> usize {
        self.start.get()
    }

    pub const fn end(self) -> usize {
        self.end.get()
    }

    pub const fn line_count(self) -> usize {
        self.end.get() - self.start.get() + 1
    }
}

impl<'de> Deserialize<'de> for LineRange {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        #[derive(Deserialize)]
        struct RawLineRange {
            start: usize,
            end: usize,
        }
        let raw = RawLineRange::deserialize(deserializer)?;
        Self::new(raw.start, raw.end).map_err(serde::de::Error::custom)
    }
}

/// Validated preset identifier (`1..=64` ASCII `[A-Za-z0-9_-]`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, JsonSchema)]
#[schemars(transparent)]
pub struct PresetName(String);

impl PresetName {
    pub fn parse(raw: &str) -> Result<Self> {
        if raw.is_empty()
            || raw.len() > 64
            || !raw
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        {
            return Err(BaelError::InvalidPresetName {
                raw: raw.to_owned(),
            });
        }
        Ok(Self(raw.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for PresetName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl FromStr for PresetName {
    type Err = BaelError;

    fn from_str(s: &str) -> Result<Self> {
        Self::parse(s)
    }
}

impl Serialize for PresetName {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for PresetName {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        let raw = String::deserialize(deserializer)?;
        Self::parse(&raw).map_err(serde::de::Error::custom)
    }
}

/// Validated non-empty symbol query or identifier (`1..=256` non-NUL characters).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, JsonSchema)]
#[schemars(transparent)]
pub struct SymbolId(String);

impl SymbolId {
    pub fn parse(raw: &str) -> Result<Self> {
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.len() > 256 || trimmed.as_bytes().contains(&0) {
            return Err(BaelError::InvalidSymbolId {
                raw: raw.to_owned(),
            });
        }
        Ok(Self(trimmed.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for SymbolId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl FromStr for SymbolId {
    type Err = BaelError;

    fn from_str(s: &str) -> Result<Self> {
        Self::parse(s)
    }
}

impl Serialize for SymbolId {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for SymbolId {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        let raw = String::deserialize(deserializer)?;
        Self::parse(&raw).map_err(serde::de::Error::custom)
    }
}

/// Validated kebab/snake audit rule identifier (`1..=64` ASCII `[a-z0-9_-]`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, JsonSchema)]
#[schemars(transparent)]
pub struct AuditRule(String);

impl AuditRule {
    pub fn parse(raw: &str) -> Result<Self> {
        if raw.is_empty()
            || raw.len() > 64
            || !raw
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
        {
            return Err(BaelError::InvalidAuditRule {
                raw: raw.to_owned(),
            });
        }
        Ok(Self(raw.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for AuditRule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl FromStr for AuditRule {
    type Err = BaelError;

    fn from_str(s: &str) -> Result<Self> {
        Self::parse(s)
    }
}

impl Serialize for AuditRule {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for AuditRule {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        let raw = String::deserialize(deserializer)?;
        Self::parse(&raw).map_err(serde::de::Error::custom)
    }
}
