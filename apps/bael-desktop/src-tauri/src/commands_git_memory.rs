use std::path::PathBuf;

use bael_git::{
    gh_ci_failures as core_gh_ci_failures, gh_status as core_gh_status,
    git_status as core_git_status, git_timeline as core_git_timeline,
};
use bael_memory::{
    add_entry as core_memory_add, delete_entry as core_memory_delete,
    list_entries as core_memory_list, list_project_docs as core_list_project_docs,
    query_memory as core_memory_query, read_project_doc as core_read_project_doc,
};
use bael_model::{
    CiFailuresReport, CommitEntry, GitHubStatusReport, GitStatusReport, MemoryEntry, MemoryId,
    MemoryKind, MemoryQueryHit, NewMemoryEntry, ProjectDocContent, ProjectDocSummary, RepoPath,
};
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct MemoryAddCommandArgs {
    #[serde(default)]
    pub id: Option<String>,
    pub title: String,
    pub kind: MemoryKind,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub paths: Vec<String>,
    #[serde(default)]
    pub author: Option<String>,
    pub body: String,
}

#[tauri::command]
pub fn git_status(root: String) -> Result<GitStatusReport, String> {
    core_git_status(&PathBuf::from(root)).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn git_timeline(root: String, limit: Option<usize>) -> Result<Vec<CommitEntry>, String> {
    core_git_timeline(&PathBuf::from(root), limit.unwrap_or(20)).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn gh_status(root: String, limit: Option<usize>) -> Result<GitHubStatusReport, String> {
    core_gh_status(&PathBuf::from(root), limit.unwrap_or(10)).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn gh_ci_failures(
    root: String,
    pr_or_run: Option<String>,
    max_lines: Option<usize>,
) -> Result<CiFailuresReport, String> {
    let target = pr_or_run
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    core_gh_ci_failures(&PathBuf::from(root), target, max_lines.unwrap_or(120))
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn memory_list(
    root: String,
    kind: Option<MemoryKind>,
    tag: Option<String>,
) -> Result<Vec<MemoryEntry>, String> {
    let filter_tag = tag.as_deref().map(str::trim).filter(|s| !s.is_empty());
    core_memory_list(&PathBuf::from(root), kind, filter_tag).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn memory_query(
    root: String,
    query: String,
    kind: Option<MemoryKind>,
    paths: Option<Vec<String>>,
    limit: Option<usize>,
) -> Result<Vec<MemoryQueryHit>, String> {
    let parsed_paths = parse_repo_paths(paths.unwrap_or_default())?;
    core_memory_query(
        &PathBuf::from(root),
        &query,
        kind,
        &parsed_paths,
        limit.unwrap_or(25),
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn memory_add(root: String, args: MemoryAddCommandArgs) -> Result<MemoryEntry, String> {
    let parsed_id = match args.id.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        Some(raw) => Some(MemoryId::parse(raw).map_err(|e| e.to_string())?),
        None => None,
    };
    let parsed_paths = parse_repo_paths(args.paths)?;
    let entry = NewMemoryEntry {
        id: parsed_id,
        title: args.title,
        kind: args.kind,
        tags: args.tags,
        paths: parsed_paths,
        author: args.author,
        body: args.body,
    };
    core_memory_add(&PathBuf::from(root), entry).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn memory_delete(root: String, id: String) -> Result<(), String> {
    let parsed = MemoryId::parse(id.trim()).map_err(|e| e.to_string())?;
    core_memory_delete(&PathBuf::from(root), &parsed).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_project_docs(root: String) -> Result<Vec<ProjectDocSummary>, String> {
    core_list_project_docs(&PathBuf::from(root)).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn read_project_doc(root: String, path: String) -> Result<ProjectDocContent, String> {
    let repo_path = RepoPath::parse(path.trim()).map_err(|e| e.to_string())?;
    core_read_project_doc(&PathBuf::from(root), &repo_path).map_err(|e| e.to_string())
}

fn parse_repo_paths(raw_paths: Vec<String>) -> Result<Vec<RepoPath>, String> {
    raw_paths
        .into_iter()
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
        .map(|s| RepoPath::parse(&s).map_err(|e| e.to_string()))
        .collect()
}
