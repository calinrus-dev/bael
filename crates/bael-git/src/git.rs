use std::collections::BTreeSet;
use std::path::Path;

use bael_model::{BaelError, CommitEntry, GitStatusReport, RepoPath, Result};

use crate::runner::{run_git, run_git_optional, verify_git_repo};

/// Inspect Git branch, ahead/behind, staged/modified/untracked files, and origin remote.
pub fn git_status(root: &Path) -> Result<GitStatusReport> {
    verify_git_repo(root)?;

    let porcelain = run_git(root, &["status", "--porcelain=v2", "--branch", "-uall"])?;
    let remote_url = run_git_optional(root, &["config", "--get", "remote.origin.url"]);

    parse_porcelain_v2(&porcelain, remote_url)
}

/// Return recent Git commit history using unambiguous ASCII control delimiters.
pub fn git_timeline(root: &Path, limit: usize) -> Result<Vec<CommitEntry>> {
    verify_git_repo(root)?;
    if limit == 0 {
        return Ok(Vec::new());
    }

    // Unborn repository (no commits yet) returns an empty timeline cleanly.
    if run_git_optional(root, &["rev-parse", "--verify", "HEAD"]).is_none() {
        return Ok(Vec::new());
    }

    let limit_arg = limit.to_string();
    let raw = run_git(
        root,
        &[
            "log",
            "-n",
            &limit_arg,
            "--format=%H%x1f%h%x1f%an%x1f%aI%x1f%s%x1f%D%x1e",
        ],
    )?;

    parse_timeline_records(&raw)
}

fn parse_porcelain_v2(raw: &str, remote_url: Option<String>) -> Result<GitStatusReport> {
    let mut branch = "(unknown)".to_owned();
    let mut head_sha: Option<String> = None;
    let mut ahead = 0usize;
    let mut behind = 0usize;
    let mut staged_set = BTreeSet::new();
    let mut modified_set = BTreeSet::new();
    let mut untracked_set = BTreeSet::new();
    let mut dirty_set = BTreeSet::new();

    for raw_line in raw.lines() {
        let line = raw_line.trim_end_matches('\r');
        if line.is_empty() {
            continue;
        }

        if let Some(rest) = line.strip_prefix("# branch.oid ") {
            let trimmed = rest.trim();
            if trimmed != "(initial)" && !trimmed.is_empty() {
                head_sha = Some(trimmed.to_owned());
            }
            continue;
        }
        if let Some(rest) = line.strip_prefix("# branch.head ") {
            let trimmed = rest.trim();
            branch = if trimmed == "(detached)" {
                "HEAD (detached)".to_owned()
            } else {
                trimmed.to_owned()
            };
            continue;
        }
        if let Some(rest) = line.strip_prefix("# branch.ab ") {
            let mut parts = rest.split_whitespace();
            if let Some(a) = parts.next().and_then(|s| s.strip_prefix('+')) {
                ahead = a.parse().unwrap_or(0);
            }
            if let Some(b) = parts.next().and_then(|s| s.strip_prefix('-')) {
                behind = b.parse().unwrap_or(0);
            }
            continue;
        }

        if let Some(rest) = line.strip_prefix("1 ") {
            // `1 <XY> <sub> <mH> <mI> <mW> <hH> <hI> <path>`
            let fields: Vec<&str> = rest.splitn(8, ' ').collect();
            if fields.len() == 8 {
                let xy = fields[0];
                let path = parse_git_path(fields[7])?;
                record_xy_status(
                    xy,
                    &path,
                    &mut staged_set,
                    &mut modified_set,
                    &mut dirty_set,
                );
            }
        } else if let Some(rest) = line.strip_prefix("2 ") {
            // `2 <XY> <sub> <mH> <mI> <mW> <hH> <hI> <X><score> <path>\t<origPath>`
            let fields: Vec<&str> = rest.splitn(9, ' ').collect();
            if fields.len() == 9 {
                let xy = fields[0];
                let path_part = fields[8].split('\t').next().unwrap_or(fields[8]);
                let path = parse_git_path(path_part)?;
                record_xy_status(
                    xy,
                    &path,
                    &mut staged_set,
                    &mut modified_set,
                    &mut dirty_set,
                );
            }
        } else if let Some(rest) = line.strip_prefix("u ") {
            // `u <XY> <sub> <m1> <m2> <m3> <mW> <h1> <h2> <h3> <path>`
            let fields: Vec<&str> = rest.splitn(10, ' ').collect();
            if fields.len() == 10 {
                let path = parse_git_path(fields[9])?;
                modified_set.insert(path.clone());
                dirty_set.insert(path);
            }
        } else if let Some(rest) = line.strip_prefix("? ") {
            let path = parse_git_path(rest)?;
            untracked_set.insert(path.clone());
            dirty_set.insert(path);
        }
    }

    Ok(GitStatusReport {
        branch,
        head_sha,
        ahead,
        behind,
        dirty_count: dirty_set.len(),
        staged: staged_set.into_iter().collect(),
        modified: modified_set.into_iter().collect(),
        untracked: untracked_set.into_iter().collect(),
        remote_url,
    })
}

fn record_xy_status(
    xy: &str,
    path: &RepoPath,
    staged: &mut BTreeSet<RepoPath>,
    modified: &mut BTreeSet<RepoPath>,
    dirty: &mut BTreeSet<RepoPath>,
) {
    let bytes = xy.as_bytes();
    if let Some(&x) = bytes.first()
        && x != b'.'
    {
        staged.insert(path.clone());
        dirty.insert(path.clone());
    }
    if let Some(&y) = bytes.get(1)
        && y != b'.'
    {
        modified.insert(path.clone());
        dirty.insert(path.clone());
    }
}

fn parse_git_path(raw: &str) -> Result<RepoPath> {
    let trimmed = raw.trim();
    let unquoted = if trimmed.starts_with('"') && trimmed.ends_with('"') && trimmed.len() >= 2 {
        trimmed[1..trimmed.len() - 1]
            .replace("\\\"", "\"")
            .replace("\\\\", "\\")
    } else {
        trimmed.to_owned()
    };
    RepoPath::parse(&unquoted)
}

fn parse_timeline_records(raw: &str) -> Result<Vec<CommitEntry>> {
    let mut entries = Vec::new();
    for record in raw.split('\x1e') {
        let cleaned = record.trim_matches(|c| c == '\n' || c == '\r');
        if cleaned.is_empty() {
            continue;
        }
        let fields: Vec<&str> = cleaned.split('\x1f').collect();
        if fields.len() != 6 {
            return Err(BaelError::Git {
                message: format!(
                    "unexpected git log record field count: expected 6, got {}",
                    fields.len()
                ),
            });
        }
        let refs = fields[5]
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToOwned::to_owned)
            .collect();

        entries.push(CommitEntry {
            sha: fields[0].to_owned(),
            short_sha: fields[1].to_owned(),
            author: fields[2].to_owned(),
            timestamp: fields[3].to_owned(),
            subject: fields[4].to_owned(),
            refs,
        });
    }
    Ok(entries)
}
