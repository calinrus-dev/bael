use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

use bael_model::{BaelError, FileEntry, RepoPath, Result};
use ignore::WalkBuilder;
use rayon::prelude::*;

use crate::classify::{classify_role, detect_language};
use crate::metrics::{count_lines, estimate_tokens, is_likely_binary};

/// Configuration for repository scanning.
#[derive(Debug, Clone)]
pub struct ScanOptions {
    /// Respect `.gitignore`, `.git/info/exclude`, and global ignore files.
    pub respect_gitignore: bool,
    /// Maximum file size in bytes to read for line/token counting (default 4 MiB).
    pub max_text_bytes: u64,
}

impl Default for ScanOptions {
    fn default() -> Self {
        Self {
            respect_gitignore: true,
            max_text_bytes: 4 * 1024 * 1024,
        }
    }
}

/// Output of scanning a repository root.
#[derive(Debug, Clone)]
pub struct ScanResult {
    pub root: PathBuf,
    pub entries: Vec<FileEntry>,
    pub scan_ms: u64,
}

/// Scan a repository with default [`ScanOptions`].
pub fn scan_repo(root: &Path) -> Result<ScanResult> {
    scan_repo_with_options(root, &ScanOptions::default())
}

/// Scan a repository in parallel using `ignore` + `rayon` and return entries
/// sorted deterministically by normalized [`RepoPath`].
pub fn scan_repo_with_options(root: &Path, options: &ScanOptions) -> Result<ScanResult> {
    if !root.exists() {
        return Err(BaelError::RootNotFound {
            path: root.to_path_buf(),
        });
    }
    if !root.is_dir() {
        return Err(BaelError::NotADirectory {
            path: root.to_path_buf(),
        });
    }

    let canonical_root = fs::canonicalize(root).map_err(|source| BaelError::Io {
        path: root.to_path_buf(),
        source,
    })?;

    let started = Instant::now();
    let candidates = collect_candidate_paths(&canonical_root, options)?;

    let mut entries: Vec<FileEntry> = candidates
        .into_par_iter()
        .map(|(abs_path, repo_path)| analyze_file(&abs_path, repo_path, options.max_text_bytes))
        .collect::<Result<Vec<_>>>()?;

    entries.sort_by(|a, b| a.path.cmp(&b.path));

    let scan_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);

    Ok(ScanResult {
        root: canonical_root,
        entries,
        scan_ms,
    })
}

fn collect_candidate_paths(root: &Path, options: &ScanOptions) -> Result<Vec<(PathBuf, RepoPath)>> {
    let mut builder = WalkBuilder::new(root);
    builder
        .hidden(false)
        .git_ignore(options.respect_gitignore)
        .git_global(options.respect_gitignore)
        .git_exclude(options.respect_gitignore)
        .ignore(options.respect_gitignore)
        .require_git(false)
        .filter_entry(|entry| !should_prune_dir(entry.path()));

    let mut candidates = Vec::new();
    for item in builder.build() {
        let dir_entry = match item {
            Ok(entry) => entry,
            Err(err) => {
                let path = root.to_path_buf();
                return Err(BaelError::Io {
                    path,
                    source: std::io::Error::other(err.to_string()),
                });
            }
        };

        let Some(file_type) = dir_entry.file_type() else {
            continue;
        };
        if !file_type.is_file() {
            continue;
        }

        let abs_path = dir_entry.into_path();
        let Ok(rel) = abs_path.strip_prefix(root) else {
            continue;
        };
        let rel_str = rel.to_string_lossy();
        let repo_path = RepoPath::parse(&rel_str)?;
        candidates.push((abs_path, repo_path));
    }

    Ok(candidates)
}

fn should_prune_dir(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
        return false;
    };
    if name == ".git" {
        return true;
    }
    if name == "local"
        && path
            .parent()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            == Some(".bael")
    {
        return true;
    }
    false
}

fn analyze_file(abs_path: &Path, path: RepoPath, max_text_bytes: u64) -> Result<FileEntry> {
    let metadata = fs::metadata(abs_path).map_err(|source| BaelError::Io {
        path: abs_path.to_path_buf(),
        source,
    })?;
    let bytes_len = metadata.len();
    let language = detect_language(&path);

    if bytes_len == 0 {
        let role = classify_role(&path, language, false);
        return Ok(FileEntry {
            path,
            language,
            role,
            lines: 0,
            bytes: 0,
            tokens: 0,
        });
    }

    if bytes_len > max_text_bytes {
        let role = classify_role(&path, language, true);
        return Ok(FileEntry {
            path,
            language,
            role,
            lines: 0,
            bytes: bytes_len,
            tokens: 0,
        });
    }

    let raw = fs::read(abs_path).map_err(|source| BaelError::Io {
        path: abs_path.to_path_buf(),
        source,
    })?;

    let binary = is_likely_binary(&raw);
    if binary {
        let role = classify_role(&path, language, true);
        return Ok(FileEntry {
            path,
            language,
            role,
            lines: 0,
            bytes: bytes_len,
            tokens: 0,
        });
    }

    let Ok(text) = String::from_utf8(raw) else {
        let role = classify_role(&path, language, true);
        return Ok(FileEntry {
            path,
            language,
            role,
            lines: 0,
            bytes: bytes_len,
            tokens: 0,
        });
    };

    let role = classify_role(&path, language, false);
    let lines = count_lines(&text);
    let tokens = estimate_tokens(&text, language);

    Ok(FileEntry {
        path,
        language,
        role,
        lines,
        bytes: bytes_len,
        tokens,
    })
}
