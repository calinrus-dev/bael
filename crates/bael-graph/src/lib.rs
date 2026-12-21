//! Intra-repository dependency graph construction, Tarjan SCC cycle detection,
//! orphan detection, and blast-radius impact analysis for Bael.
//!
//! Depends strictly on `bael-model`, `bael-scan`, and `bael-ast`.

mod analysis;
mod resolve;
mod tarjan;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use bael_ast::extract_imports;
use bael_model::{BaelError, DependencyGraph, FileRole, GraphEdge, GraphNode, Language, Result};
use bael_scan::{ScanResult, is_likely_binary};

use analysis::find_orphans;
pub use analysis::impact;
use resolve::PathIndex;
use tarjan::find_cycles;

/// Build a deterministic intra-repository [`DependencyGraph`] from a [`ScanResult`].
pub fn build_graph(root: &Path, scan: &ScanResult) -> Result<DependencyGraph> {
    let index = PathIndex::from_entries(&scan.entries);
    let mut edge_set: BTreeSet<(usize, usize)> = BTreeSet::new();
    let mut edges: Vec<GraphEdge> = Vec::new();
    let mut in_degree = vec![0usize; scan.entries.len()];
    let mut out_degree = vec![0usize; scan.entries.len()];

    for (from_idx, entry) in scan.entries.iter().enumerate() {
        if !supports_imports(entry.language) || entry.role == FileRole::Asset {
            continue;
        }

        let abs_path = root.join(entry.path.as_str());
        let raw = fs::read(&abs_path).map_err(|source| BaelError::Io {
            path: abs_path,
            source,
        })?;
        if is_likely_binary(&raw) {
            continue;
        }
        let Ok(source) = String::from_utf8(raw) else {
            continue;
        };

        let raw_imports = extract_imports(&entry.path, entry.language, &source);
        for imp in raw_imports {
            let Some(target) = index.resolve(&entry.path, entry.language, &imp) else {
                continue;
            };
            let Some(to_idx) = index.index_of(&target) else {
                continue;
            };
            if to_idx == from_idx {
                continue;
            }
            if edge_set.insert((from_idx, to_idx)) {
                out_degree[from_idx] += 1;
                in_degree[to_idx] += 1;
                edges.push(GraphEdge {
                    from: entry.path.clone(),
                    to: target,
                    line: imp.line,
                    specifier: imp.specifier,
                });
            }
        }
    }

    edges.sort();

    let nodes: Vec<GraphNode> = scan
        .entries
        .iter()
        .enumerate()
        .map(|(i, entry)| GraphNode {
            path: entry.path.clone(),
            language: entry.language,
            role: entry.role,
            in_degree: in_degree[i],
            out_degree: out_degree[i],
        })
        .collect();

    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); nodes.len()];
    let path_to_idx: BTreeMap<&str, usize> = nodes
        .iter()
        .enumerate()
        .map(|(i, n)| (n.path.as_str(), i))
        .collect();
    for edge in &edges {
        if let (Some(&u), Some(&v)) = (
            path_to_idx.get(edge.from.as_str()),
            path_to_idx.get(edge.to.as_str()),
        ) {
            adj[u].push(v);
        }
    }

    let cycles = find_cycles(&nodes, &adj);
    let orphans = find_orphans(&nodes);

    Ok(DependencyGraph {
        root: scan.root.display().to_string(),
        nodes,
        edges,
        cycles,
        orphans,
    })
}

fn supports_imports(language: Language) -> bool {
    matches!(
        language,
        Language::Mojo
            | Language::Rust
            | Language::C
            | Language::Cpp
            | Language::Slang
            | Language::Glsl
            | Language::Hlsl
            | Language::Wgsl
            | Language::Python
            | Language::TypeScript
            | Language::JavaScript
    )
}
