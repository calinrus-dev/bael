use std::fs;
use std::path::PathBuf;

use bael_ast::{outline_file as ast_outline_file, slice_symbol as ast_slice_symbol};
use bael_audit::audit_repo;
use bael_graph::{build_graph as graph_build, impact as graph_impact};
use bael_model::{
    AuditReport, BaelError, DependencyGraph, FileOutline, ImpactReport, Language, RepoPath,
    SymbolId, SymbolSlice,
};
use bael_scan::{detect_language, is_likely_binary, scan_repo};

fn read_validated_repo_file(
    raw_root: &str,
    raw_file: &str,
) -> Result<(RepoPath, Language, String), String> {
    let root = PathBuf::from(raw_root);
    if !root.exists() {
        return Err(BaelError::RootNotFound { path: root }.to_string());
    }
    if !root.is_dir() {
        return Err(BaelError::NotADirectory { path: root }.to_string());
    }

    let repo_path = RepoPath::parse(raw_file).map_err(|e| e.to_string())?;
    let abs_path = root.join(repo_path.as_str());
    if !abs_path.is_file() {
        return Err(BaelError::FileNotFound {
            path: repo_path.to_string(),
        }
        .to_string());
    }

    let raw = fs::read(&abs_path).map_err(|source| {
        BaelError::Io {
            path: abs_path.clone(),
            source,
        }
        .to_string()
    })?;

    if is_likely_binary(&raw) {
        return Err(BaelError::Parse {
            path: repo_path.to_string(),
            message: "file appears to be binary".to_owned(),
        }
        .to_string());
    }

    let source = String::from_utf8(raw).map_err(|_| {
        BaelError::Parse {
            path: repo_path.to_string(),
            message: "file is not valid UTF-8".to_owned(),
        }
        .to_string()
    })?;

    let language = detect_language(&repo_path);
    Ok((repo_path, language, source))
}

#[tauri::command]
pub fn outline_file(root: String, file: String) -> Result<FileOutline, String> {
    let (repo_path, language, source) = read_validated_repo_file(&root, &file)?;
    Ok(ast_outline_file(&repo_path, language, &source))
}

#[tauri::command]
pub fn slice_symbol(
    root: String,
    file: String,
    symbol: String,
) -> Result<Vec<SymbolSlice>, String> {
    let (repo_path, language, source) = read_validated_repo_file(&root, &file)?;
    let symbol_id = SymbolId::parse(&symbol).map_err(|e| e.to_string())?;
    ast_slice_symbol(&repo_path, language, &source, &symbol_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn build_graph(root: String) -> Result<DependencyGraph, String> {
    let scan = scan_repo(&PathBuf::from(root)).map_err(|e| e.to_string())?;
    graph_build(&scan.root, &scan).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn compute_impact(
    root: String,
    target: String,
    max_depth: Option<usize>,
) -> Result<ImpactReport, String> {
    let target_path = RepoPath::parse(&target).map_err(|e| e.to_string())?;
    let scan = scan_repo(&PathBuf::from(root)).map_err(|e| e.to_string())?;
    let graph = graph_build(&scan.root, &scan).map_err(|e| e.to_string())?;
    graph_impact(&graph, &target_path, max_depth).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn run_audit(root: String, rules_path: Option<String>) -> Result<AuditReport, String> {
    let rules_pb = rules_path
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .map(PathBuf::from);
    audit_repo(&PathBuf::from(root), rules_pb.as_deref()).map_err(|e| e.to_string())
}
