use std::fs;
use std::path::Path;

use bael_model::{BaelError, ProjectDocContent, ProjectDocSummary, RepoPath, Result};

use crate::storage::validate_root;

const ROOT_DOCS: [&str; 5] = [
    "README.md",
    "ROADMAP.md",
    "CHANGELOG.md",
    "AGENTS.md",
    "CONTRIBUTING.md",
];
const MAX_HEADINGS: usize = 20;

/// Discover root Markdown documentation (`README.md`, `ROADMAP.md`, `CHANGELOG.md`,
/// `AGENTS.md`, `CONTRIBUTING.md`) and `docs/**/*.md` sorted deterministically with
/// line counts and top headings.
pub fn list_project_docs(root: &Path) -> Result<Vec<ProjectDocSummary>> {
    validate_root(root)?;

    let mut summaries = Vec::new();

    for name in ROOT_DOCS {
        let abs = root.join(name);
        if abs.is_file() {
            let rel = RepoPath::parse(name)?;
            summaries.push(summarize_doc(&abs, rel)?);
        }
    }

    let docs_dir = root.join("docs");
    if docs_dir.is_dir() {
        let mut doc_paths = Vec::new();
        collect_docs_md(root, &docs_dir, &mut doc_paths)?;
        doc_paths.sort();
        for rel in doc_paths {
            let abs = root.join(rel.as_str());
            summaries.push(summarize_doc(&abs, rel)?);
        }
    }

    Ok(summaries)
}

/// Read a specific repository Markdown document along with its summary metadata.
pub fn read_project_doc(root: &Path, rel_path: &RepoPath) -> Result<ProjectDocContent> {
    validate_root(root)?;
    let abs = root.join(rel_path.as_str());
    if !abs.is_file() {
        return Err(BaelError::FileNotFound {
            path: rel_path.to_string(),
        });
    }

    let content = fs::read_to_string(&abs).map_err(|source| BaelError::Io { path: abs, source })?;
    let summary = build_summary(rel_path.clone(), &content);

    Ok(ProjectDocContent { summary, content })
}

fn collect_docs_md(root: &Path, dir: &Path, out: &mut Vec<RepoPath>) -> Result<()> {
    let entries = fs::read_dir(dir).map_err(|source| BaelError::Io {
        path: dir.to_path_buf(),
        source,
    })?;

    for item in entries {
        let entry = item.map_err(|source| BaelError::Io {
            path: dir.to_path_buf(),
            source,
        })?;
        let path = entry.path();
        if path.is_dir() {
            collect_docs_md(root, &path, out)?;
        } else if path.is_file()
            && path
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|ext| ext.eq_ignore_ascii_case("md"))
            && let Ok(rel) = path.strip_prefix(root)
            && let Some(rel_str) = rel.to_str()
        {
            out.push(RepoPath::parse(rel_str)?);
        }
    }

    Ok(())
}

fn summarize_doc(abs: &Path, rel: RepoPath) -> Result<ProjectDocSummary> {
    let content = fs::read_to_string(abs).map_err(|source| BaelError::Io {
        path: abs.to_path_buf(),
        source,
    })?;
    Ok(build_summary(rel, &content))
}

fn build_summary(path: RepoPath, content: &str) -> ProjectDocSummary {
    let lines = content.lines().count();
    let mut in_fence = false;
    let mut title: Option<String> = None;
    let mut headings = Vec::new();

    for raw_line in content.lines() {
        let trimmed = raw_line.trim();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            continue;
        }

        if let Some(h1) = trimmed.strip_prefix("# ") {
            let text = h1.trim().trim_end_matches('#').trim().to_owned();
            if !text.is_empty() {
                if title.is_none() {
                    title = Some(text.clone());
                }
                if headings.len() < MAX_HEADINGS {
                    headings.push(text);
                }
            }
        } else if let Some(h2) = trimmed.strip_prefix("## ") {
            let text = h2.trim().trim_end_matches('#').trim().to_owned();
            if !text.is_empty() && headings.len() < MAX_HEADINGS {
                headings.push(text);
            }
        }
    }

    let resolved_title = title.unwrap_or_else(|| path.file_name().to_owned());
    ProjectDocSummary {
        path,
        title: resolved_title,
        lines,
        headings,
    }
}
