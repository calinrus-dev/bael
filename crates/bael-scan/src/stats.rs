use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::Command;

use bael_model::{
    DirStats, DirSummary, FileEntry, FileRole, Hotspot, Language, LanguageStats, PresetName,
    ProjectOverview, RepoStats, RoleStats,
};

use crate::walker::ScanResult;

#[derive(Default)]
struct DirNode {
    file_count: usize,
    lines: usize,
    bytes: u64,
    tokens: usize,
    children: BTreeMap<String, DirNode>,
}

impl DirNode {
    fn insert(&mut self, segments: &[&str], entry: &FileEntry) {
        self.file_count += 1;
        self.lines += entry.lines;
        self.bytes += entry.bytes;
        self.tokens += entry.tokens;

        if let Some((first, rest)) = segments.split_first() {
            self.children
                .entry((*first).to_owned())
                .or_default()
                .insert(rest, entry);
        }
    }

    fn into_stats(self, prefix: &str) -> DirStats {
        let children = self
            .children
            .into_iter()
            .map(|(name, child)| {
                let child_path = if prefix.is_empty() {
                    name
                } else {
                    format!("{prefix}/{name}")
                };
                child.into_stats(&child_path)
            })
            .collect();

        DirStats {
            path: prefix.to_owned(),
            file_count: self.file_count,
            lines: self.lines,
            bytes: self.bytes,
            tokens: self.tokens,
            children,
        }
    }
}

/// Build a deterministic directory rollup tree from scanned entries.
pub fn build_dir_tree(entries: &[FileEntry]) -> DirStats {
    let mut root = DirNode::default();
    for entry in entries {
        let parent = entry.path.parent();
        let dirs: Vec<&str> = if parent.is_empty() {
            Vec::new()
        } else {
            parent.split('/').collect()
        };
        root.insert(&dirs, entry);
    }
    root.into_stats("")
}

/// Compute complete repository statistics including breakdowns and hotspots.
pub fn build_stats(scan: &ScanResult, top_hotspots: usize, line_threshold: usize) -> RepoStats {
    let mut total_lines = 0usize;
    let mut total_bytes = 0u64;
    let mut total_tokens = 0usize;

    let mut lang_map: BTreeMap<Language, LanguageStats> = BTreeMap::new();
    let mut role_map: BTreeMap<FileRole, RoleStats> = BTreeMap::new();

    for entry in &scan.entries {
        total_lines += entry.lines;
        total_bytes += entry.bytes;
        total_tokens += entry.tokens;

        let l = lang_map.entry(entry.language).or_insert(LanguageStats {
            language: entry.language,
            files: 0,
            lines: 0,
            tokens: 0,
            bytes: 0,
        });
        l.files += 1;
        l.lines += entry.lines;
        l.tokens += entry.tokens;
        l.bytes += entry.bytes;

        let r = role_map.entry(entry.role).or_insert(RoleStats {
            role: entry.role,
            files: 0,
            lines: 0,
            tokens: 0,
            bytes: 0,
        });
        r.files += 1;
        r.lines += entry.lines;
        r.tokens += entry.tokens;
        r.bytes += entry.bytes;
    }

    let mut by_language: Vec<LanguageStats> = lang_map.into_values().collect();
    by_language.sort_by(|a, b| {
        b.lines
            .cmp(&a.lines)
            .then_with(|| a.language.cmp(&b.language))
    });

    let mut by_role: Vec<RoleStats> = role_map.into_values().collect();
    by_role.sort_by(|a, b| b.lines.cmp(&a.lines).then_with(|| a.role.cmp(&b.role)));

    let mut hotspot_candidates: Vec<&FileEntry> =
        scan.entries.iter().filter(|e| e.lines > 0).collect();
    hotspot_candidates.sort_by(|a, b| b.lines.cmp(&a.lines).then_with(|| a.path.cmp(&b.path)));

    let hotspots = hotspot_candidates
        .into_iter()
        .take(top_hotspots)
        .map(|e| Hotspot {
            path: e.path.clone(),
            language: e.language,
            role: e.role,
            lines: e.lines,
            tokens: e.tokens,
            exceeds_threshold: e.lines > line_threshold,
        })
        .collect();

    let tree = build_dir_tree(&scan.entries);

    RepoStats {
        root: scan.root.display().to_string(),
        total_files: scan.entries.len(),
        total_lines,
        total_bytes,
        total_tokens,
        scan_ms: scan.scan_ms,
        line_threshold,
        by_language,
        by_role,
        hotspots,
        tree,
    }
}

/// Build a compact token-efficient [`ProjectOverview`] from a [`ScanResult`].
pub fn build_overview(
    scan: &ScanResult,
    top_hotspots: usize,
    line_threshold: usize,
    presets: Vec<PresetName>,
) -> ProjectOverview {
    let stats = build_stats(scan, top_hotspots, line_threshold);
    let name = scan
        .root
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("repository")
        .to_owned();

    let mut top_dirs: Vec<DirSummary> = stats
        .tree
        .children
        .iter()
        .map(|child| DirSummary {
            path: child.path.clone(),
            files: child.file_count,
            lines: child.lines,
            tokens: child.tokens,
        })
        .collect();
    top_dirs.sort_by(|a, b| b.lines.cmp(&a.lines).then_with(|| a.path.cmp(&b.path)));
    top_dirs.truncate(12);

    let (branch, is_dirty) = inspect_git_metadata(&scan.root);

    ProjectOverview {
        name,
        root: stats.root,
        branch,
        is_dirty,
        total_files: stats.total_files,
        total_lines: stats.total_lines,
        total_tokens: stats.total_tokens,
        scan_ms: stats.scan_ms,
        top_languages: stats.by_language.into_iter().take(8).collect(),
        by_role: stats.by_role,
        top_dirs,
        presets,
        hotspots: stats.hotspots,
    }
}

fn inspect_git_metadata(root: &Path) -> (Option<String>, Option<bool>) {
    let git_dir = root.join(".git");
    if !git_dir.exists() {
        return (None, None);
    }

    let branch = read_head_branch(&git_dir);
    let is_dirty = Command::new("git")
        .args(["status", "--porcelain"])
        .current_dir(root)
        .output()
        .ok()
        .filter(|out| out.status.success())
        .map(|out| !out.stdout.is_empty());

    (branch, is_dirty)
}

fn read_head_branch(git_dir: &Path) -> Option<String> {
    let head_path = if git_dir.is_dir() {
        git_dir.join("HEAD")
    } else {
        // Git worktree or submodule `.git` file pointing to `gitdir: ...`.
        let pointer = fs::read_to_string(git_dir).ok()?;
        let target = pointer.trim().strip_prefix("gitdir:")?.trim();
        let resolved = if Path::new(target).is_absolute() {
            Path::new(target).to_path_buf()
        } else {
            git_dir.parent()?.join(target)
        };
        resolved.join("HEAD")
    };

    let head = fs::read_to_string(head_path).ok()?;
    let trimmed = head.trim();
    if let Some(ref_name) = trimmed.strip_prefix("ref: refs/heads/") {
        Some(ref_name.to_owned())
    } else if trimmed.len() >= 7 {
        Some(trimmed[..7].to_owned())
    } else {
        None
    }
}
