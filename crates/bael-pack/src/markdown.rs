use std::fmt::Write;
use std::fs;
use std::path::Path;

use bael_model::{
    BaelError, ExportMode, FileEntry, FileRole, OmitReason, OmittedFile, PackOutput, PackRequest,
    PackedFileInfo, Result,
};
use bael_scan::{is_likely_binary, scan_repo};

use crate::config::load_config;
use crate::diff::{backtick_fence, pack_diff};
use crate::filter::ResolvedSpec;
use crate::tree::render_tree;

/// Pack a repository (or subset of it) into deterministic Markdown according to [`PackRequest`].
pub fn pack(request: &PackRequest) -> Result<PackOutput> {
    if !request.root.exists() {
        return Err(BaelError::RootNotFound {
            path: request.root.clone(),
        });
    }
    if !request.root.is_dir() {
        return Err(BaelError::NotADirectory {
            path: request.root.clone(),
        });
    }

    let canonical_root = fs::canonicalize(&request.root).map_err(|source| BaelError::Io {
        path: request.root.clone(),
        source,
    })?;

    let config = load_config(&canonical_root)?;
    let spec = ResolvedSpec::from_request(request, &config)?;
    let repo_name = canonical_root
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("repository");

    match spec.mode {
        ExportMode::Diff => pack_diff(&canonical_root, repo_name, &spec),
        ExportMode::Tree => pack_tree(&canonical_root, repo_name, &spec),
        ExportMode::Full => pack_full(&canonical_root, repo_name, &spec),
    }
}

fn pack_tree(root: &Path, repo_name: &str, spec: &ResolvedSpec) -> Result<PackOutput> {
    let scan = scan_repo(root)?;
    let filtered = spec.filter_entries(&scan.entries);

    let included_files: Vec<PackedFileInfo> = filtered
        .iter()
        .map(|entry| PackedFileInfo {
            path: entry.path.clone(),
            language: entry.language,
            role: entry.role,
            lines: entry.lines,
            tokens: entry.tokens,
        })
        .collect();

    let total_files = included_files.len();
    let total_lines: usize = included_files.iter().map(|f| f.lines).sum();
    let total_tokens: usize = included_files.iter().map(|f| f.tokens).sum();

    let rendered = render_tree(&filtered, spec.max_depth);
    let mut md = String::new();
    let _ = writeln!(md, "# {repo_name} — Repository Tree");
    let _ = writeln!(md);
    let _ = writeln!(
        md,
        "> Mode: `tree` | Files: {total_files} | Lines: {total_lines} | Estimated tokens: ~{total_tokens}"
    );
    let _ = writeln!(md);
    let _ = writeln!(md, "```text");
    md.push_str(&rendered);
    let _ = writeln!(md, "```");

    Ok(PackOutput {
        mode: ExportMode::Tree,
        markdown: md,
        included_files,
        omitted_files: Vec::new(),
        total_files,
        total_lines,
        total_tokens,
        truncated: false,
    })
}

fn pack_full(root: &Path, repo_name: &str, spec: &ResolvedSpec) -> Result<PackOutput> {
    let scan = scan_repo(root)?;
    let filtered = spec.filter_entries(&scan.entries);

    let mut included_files = Vec::new();
    let mut included_contents: Vec<(&FileEntry, String)> = Vec::new();
    let mut omitted_files = Vec::new();
    let mut used_tokens = 0usize;
    let mut total_lines = 0usize;
    let mut truncated = false;

    for entry in filtered {
        if entry.role == FileRole::Asset {
            omitted_files.push(OmittedFile {
                path: entry.path.clone(),
                tokens: entry.tokens,
                reason: OmitReason::BinaryOrUnreadable,
            });
            continue;
        }

        if truncated {
            omitted_files.push(OmittedFile {
                path: entry.path.clone(),
                tokens: entry.tokens,
                reason: OmitReason::BudgetExceeded,
            });
            continue;
        }

        if let Some(budget) = spec.budget
            && used_tokens + entry.tokens > budget.get()
        {
            truncated = true;
            omitted_files.push(OmittedFile {
                path: entry.path.clone(),
                tokens: entry.tokens,
                reason: OmitReason::BudgetExceeded,
            });
            continue;
        }

        let abs_path = root.join(entry.path.as_str());
        let raw = fs::read(&abs_path).map_err(|source| BaelError::Io {
            path: abs_path.clone(),
            source,
        })?;

        if is_likely_binary(&raw) {
            omitted_files.push(OmittedFile {
                path: entry.path.clone(),
                tokens: entry.tokens,
                reason: OmitReason::BinaryOrUnreadable,
            });
            continue;
        }

        let Ok(text) = String::from_utf8(raw) else {
            omitted_files.push(OmittedFile {
                path: entry.path.clone(),
                tokens: entry.tokens,
                reason: OmitReason::BinaryOrUnreadable,
            });
            continue;
        };

        used_tokens += entry.tokens;
        total_lines += entry.lines;
        included_files.push(PackedFileInfo {
            path: entry.path.clone(),
            language: entry.language,
            role: entry.role,
            lines: entry.lines,
            tokens: entry.tokens,
        });
        included_contents.push((entry, text.replace("\r\n", "\n")));
    }

    let mut md = String::new();
    let _ = writeln!(md, "# {repo_name} — Context Pack");
    let _ = writeln!(md);
    let _ = writeln!(
        md,
        "> Mode: `full` | Files: {} | Lines: {} | Estimated tokens: ~{}",
        included_files.len(),
        total_lines,
        used_tokens
    );

    if spec.include_toc && !included_files.is_empty() {
        let _ = writeln!(md);
        let _ = writeln!(md, "## Table of Contents");
        let _ = writeln!(md);
        for file in &included_files {
            let _ = writeln!(
                md,
                "- `{}` ({}, {} L, ~{} tok)",
                file.path, file.role, file.lines, file.tokens
            );
        }
    }

    for (entry, content) in &included_contents {
        let _ = writeln!(md);
        let _ = writeln!(md, "## {}", entry.path);
        let _ = writeln!(md);
        let fence = backtick_fence(content);
        let _ = writeln!(md, "{fence}{}", entry.language.fence_tag());
        md.push_str(content);
        if !content.is_empty() && !content.ends_with('\n') {
            md.push('\n');
        }
        let _ = writeln!(md, "{fence}");
    }

    if !omitted_files.is_empty() {
        let _ = writeln!(md);
        let _ = writeln!(md, "## Omitted Files");
        let _ = writeln!(md);
        for item in &omitted_files {
            let reason = match item.reason {
                OmitReason::BudgetExceeded => "budget exceeded",
                OmitReason::BinaryOrUnreadable => "binary/asset",
            };
            let _ = writeln!(md, "- `{}` (~{} tok, {reason})", item.path, item.tokens);
        }
    }

    let total_files = included_files.len();
    Ok(PackOutput {
        mode: ExportMode::Full,
        markdown: md,
        included_files,
        omitted_files,
        total_files,
        total_lines,
        total_tokens: used_tokens,
        truncated,
    })
}
