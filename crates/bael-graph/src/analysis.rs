use std::collections::{BTreeMap, VecDeque};

use bael_model::{
    BaelError, DependencyGraph, FileRole, GraphNode, ImpactNode, ImpactReport, RepoPath, Result,
};

/// Detect orphan code/shader modules (zero incoming edges), excluding
/// conventional entrypoints, tests, docs, scripts, configs, and assets.
pub(crate) fn find_orphans(nodes: &[GraphNode]) -> Vec<RepoPath> {
    let mut orphans: Vec<RepoPath> = nodes
        .iter()
        .filter(|node| node.in_degree == 0)
        .filter(|node| matches!(node.role, FileRole::Code | FileRole::Shader))
        .filter(|node| !is_conventional_entrypoint(&node.path))
        .map(|node| node.path.clone())
        .collect();
    orphans.sort();
    orphans
}

fn is_conventional_entrypoint(path: &RepoPath) -> bool {
    let name = path.file_name();
    let lower = name.to_ascii_lowercase();

    if matches!(
        lower.as_str(),
        "lib.rs"
            | "mod.rs"
            | "build.rs"
            | "__init__.mojo"
            | "__init__.🔥"
            | "__init__.py"
            | "index.ts"
            | "index.tsx"
            | "index.js"
            | "index.jsx"
            | "app.tsx"
            | "setup.py"
            | "conftest.py"
    ) {
        return true;
    }

    if let Some((stem, _)) = lower.rsplit_once('.')
        && stem == "main"
    {
        return true;
    }

    false
}

/// Compute the reverse-dependency blast radius for `target` up to `max_depth` hops.
pub fn impact(
    graph: &DependencyGraph,
    target: &RepoPath,
    max_depth: Option<usize>,
) -> Result<ImpactReport> {
    let mut by_path: BTreeMap<&str, &GraphNode> = BTreeMap::new();
    for node in &graph.nodes {
        by_path.insert(node.path.as_str(), node);
    }

    if !by_path.contains_key(target.as_str()) {
        return Err(BaelError::FileNotFound {
            path: target.to_string(),
        });
    }

    // Build reverse adjacency map: dependency -> sorted list of direct dependents.
    let mut reverse_adj: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for edge in &graph.edges {
        reverse_adj
            .entry(edge.to.as_str())
            .or_default()
            .push(edge.from.as_str());
    }
    for dependents in reverse_adj.values_mut() {
        dependents.sort_unstable();
        dependents.dedup();
    }

    let limit = max_depth.unwrap_or(usize::MAX);
    let mut visited: BTreeMap<&str, usize> = BTreeMap::new();
    let mut queue: VecDeque<(&str, usize)> = VecDeque::new();
    visited.insert(target.as_str(), 0);
    queue.push_back((target.as_str(), 0));

    while let Some((curr, depth)) = queue.pop_front() {
        if depth >= limit {
            continue;
        }
        if let Some(dependents) = reverse_adj.get(curr) {
            for &dep in dependents {
                if !visited.contains_key(dep) {
                    visited.insert(dep, depth + 1);
                    queue.push_back((dep, depth + 1));
                }
            }
        }
    }

    let mut nodes: Vec<ImpactNode> = Vec::new();
    let mut direct_dependents: Vec<RepoPath> = Vec::new();
    let mut transitive_dependents: Vec<RepoPath> = Vec::new();
    let mut affected_tests: Vec<RepoPath> = Vec::new();

    for (path_str, depth) in visited {
        if depth == 0 {
            continue;
        }
        let Some(node) = by_path.get(path_str) else {
            continue;
        };
        let is_test = node.role == FileRole::Test;
        if is_test {
            affected_tests.push(node.path.clone());
        } else if depth == 1 {
            direct_dependents.push(node.path.clone());
        } else {
            transitive_dependents.push(node.path.clone());
        }
        nodes.push(ImpactNode {
            path: node.path.clone(),
            depth,
            role: node.role,
            is_test,
        });
    }

    direct_dependents.sort();
    transitive_dependents.sort();
    affected_tests.sort();
    nodes.sort_by(|a, b| a.depth.cmp(&b.depth).then_with(|| a.path.cmp(&b.path)));
    let total_affected = nodes.len();

    Ok(ImpactReport {
        target: target.clone(),
        max_depth,
        direct_dependents,
        transitive_dependents,
        affected_tests,
        nodes,
        total_affected,
    })
}
