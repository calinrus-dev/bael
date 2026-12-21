use std::fmt::Write;
use std::path::Path;
use std::process::Command;

use bael_model::{
    BaelError, ExportMode, Language, OmitReason, OmittedFile, PackOutput, PackedFileInfo, RepoPath,
    Result,
};
use bael_scan::{classify_role, count_lines, detect_language, estimate_tokens};

use crate::filter::ResolvedSpec;

struct DiffChunk {
    path: RepoPath,
    language: Language,
    role: bael_model::FileRole,
    lines: usize,
    tokens: usize,
    body: String,
}

/// Generate a deterministic Markdown context pack from Git diff output.
pub(crate) fn pack_diff(root: &Path, repo_name: &str, spec: &ResolvedSpec) -> Result<PackOutput> {
    verify_git_repo(root)?;

    let raw_diff = collect_git_diff(root, spec.diff_base.as_deref())?;
    let mut chunks = parse_diff_chunks(&raw_diff)?
        .into_iter()
        .filter(|chunk| spec.matches_path_and_role(&chunk.path, chunk.role))
        .collect::<Vec<_>>();

    chunks.sort_by(|a, b| a.path.cmp(&b.path));

    let mut included_files = Vec::new();
    let mut omitted_files = Vec::new();
    let mut included_chunks = Vec::new();
    let mut used_tokens = 0usize;
    let mut total_lines = 0usize;
    let mut truncated = false;

    for chunk in chunks {
        if truncated {
            omitted_files.push(OmittedFile {
                path: chunk.path,
                tokens: chunk.tokens,
                reason: OmitReason::BudgetExceeded,
            });
            continue;
        }

        if let Some(budget) = spec.budget
            && used_tokens + chunk.tokens > budget.get()
        {
            truncated = true;
            omitted_files.push(OmittedFile {
                path: chunk.path,
                tokens: chunk.tokens,
                reason: OmitReason::BudgetExceeded,
            });
            continue;
        }

        used_tokens += chunk.tokens;
        total_lines += chunk.lines;
        included_files.push(PackedFileInfo {
            path: chunk.path.clone(),
            language: chunk.language,
            role: chunk.role,
            lines: chunk.lines,
            tokens: chunk.tokens,
        });
        included_chunks.push(chunk);
    }

    let mut md = String::new();
    let _ = writeln!(md, "# {repo_name} — Git Diff Pack");
    let _ = writeln!(md);
    let base_label = spec.diff_base.as_deref().unwrap_or("working-tree");
    let _ = writeln!(
        md,
        "> Mode: `diff` ({base_label}) | Files: {} | Diff lines: {} | Estimated tokens: ~{}",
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
                "- `{}` ({} L, ~{} tok)",
                file.path, file.lines, file.tokens
            );
        }
    }

    if included_chunks.is_empty() {
        let _ = writeln!(md);
        let _ = writeln!(md, "_No matching changes in diff._");
    } else {
        for chunk in &included_chunks {
            let _ = writeln!(md);
            let _ = writeln!(md, "## {}", chunk.path);
            let _ = writeln!(md);
            let fence = backtick_fence(&chunk.body);
            let _ = writeln!(md, "{fence}diff");
            let normalized = chunk.body.replace("\r\n", "\n");
            md.push_str(&normalized);
            if !normalized.ends_with('\n') {
                md.push('\n');
            }
            let _ = writeln!(md, "{fence}");
        }
    }

    if !omitted_files.is_empty() {
        let _ = writeln!(md);
        let _ = writeln!(md, "## Omitted Files");
        let _ = writeln!(md);
        for item in &omitted_files {
            let _ = writeln!(
                md,
                "- `{}` (~{} tok, budget exceeded)",
                item.path, item.tokens
            );
        }
    }

    let total_files = included_files.len();
    Ok(PackOutput {
        mode: ExportMode::Diff,
        markdown: md,
        included_files,
        omitted_files,
        total_files,
        total_lines,
        total_tokens: used_tokens,
        truncated,
    })
}

fn verify_git_repo(root: &Path) -> Result<()> {
    let output = Command::new("git")
        .args(["rev-parse", "--is-inside-work-tree"])
        .current_dir(root)
        .output()
        .map_err(|err| BaelError::Git {
            message: format!("failed to invoke git: {err}"),
        })?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(BaelError::Git {
            message: format!(
                "`{}` is not a git repository: {}",
                root.display(),
                stderr.trim()
            ),
        });
    }
    Ok(())
}

fn collect_git_diff(root: &Path, diff_base: Option<&str>) -> Result<String> {
    if let Some(base) = diff_base {
        return run_git_diff(root, &["diff", "--no-color", base]);
    }

    let has_head = Command::new("git")
        .args(["rev-parse", "--verify", "HEAD"])
        .current_dir(root)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);

    if has_head {
        run_git_diff(root, &["diff", "--no-color", "HEAD"])
    } else {
        let cached = run_git_diff(root, &["diff", "--no-color", "--cached"])?;
        let unstaged = run_git_diff(root, &["diff", "--no-color"])?;
        Ok(format!("{cached}{unstaged}"))
    }
}

fn run_git_diff(root: &Path, args: &[&str]) -> Result<String> {
    let output = Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .map_err(|err| BaelError::Git {
            message: format!("failed to run git {}: {err}", args.join(" ")),
        })?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(BaelError::Git {
            message: format!("git {} failed: {}", args.join(" "), stderr.trim()),
        });
    }

    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn parse_diff_chunks(raw: &str) -> Result<Vec<DiffChunk>> {
    if raw.trim().is_empty() {
        return Ok(Vec::new());
    }

    let mut sections: Vec<String> = Vec::new();
    let mut current = String::new();

    for line in raw.lines() {
        if line.starts_with("diff --git ") && !current.is_empty() {
            sections.push(std::mem::take(&mut current));
        }
        current.push_str(line);
        current.push('\n');
    }
    if !current.is_empty() {
        sections.push(current);
    }

    let mut chunks = Vec::with_capacity(sections.len());
    for body in sections {
        let Some(path) = extract_diff_path(&body)? else {
            continue;
        };
        let language = detect_language(&path);
        let role = classify_role(&path, language, false);
        let lines = count_lines(&body);
        let tokens = estimate_tokens(&body, language);
        chunks.push(DiffChunk {
            path,
            language,
            role,
            lines,
            tokens,
            body,
        });
    }

    Ok(chunks)
}

fn extract_diff_path(section: &str) -> Result<Option<RepoPath>> {
    let Some(header) = section.lines().next() else {
        return Ok(None);
    };
    let Some(rest) = header.strip_prefix("diff --git ") else {
        return Ok(None);
    };

    // Format: `a/<path> b/<path>` (possibly quoted if spaces exist).
    let raw_target = if let Some((_, b_part)) = rest.rsplit_once(" b/") {
        b_part.trim().trim_matches('"')
    } else if let Some(a_part) = rest.strip_prefix("a/") {
        a_part
            .split_whitespace()
            .next()
            .unwrap_or("")
            .trim_matches('"')
    } else {
        return Ok(None);
    };

    if raw_target.is_empty() {
        return Ok(None);
    }

    Ok(Some(RepoPath::parse(raw_target)?))
}

pub(crate) fn backtick_fence(content: &str) -> String {
    let mut max_run = 0usize;
    let mut current = 0usize;
    for b in content.bytes() {
        if b == b'`' {
            current += 1;
            if current > max_run {
                max_run = current;
            }
        } else {
            current = 0;
        }
    }
    "`".repeat(max_run.max(2) + 1)
}
