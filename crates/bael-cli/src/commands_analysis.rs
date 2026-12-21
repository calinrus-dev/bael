use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use bael_ast::{outline_file, slice_symbol};
use bael_audit::audit_repo;
use bael_graph::{build_graph, impact};
use bael_model::{
    AuditReport, BaelError, DependencyGraph, FileOutline, ImpactReport, Language, RepoPath, Result,
    SymbolId, SymbolSlice,
};
use bael_scan::{detect_language, is_likely_binary, scan_repo};

use crate::cli::{AuditCmd, GraphCmd, ImpactCmd, OutlineCmd, SliceCmd};

pub fn run_outline(cmd: OutlineCmd) -> Result<()> {
    let (repo_path, language, source) = read_repo_file(&cmd.path, &cmd.file)?;
    let outline = outline_file(&repo_path, language, &source);
    if cmd.json {
        print_json(&outline)?;
    } else {
        print!("{}", format_outline_text(&outline));
    }
    Ok(())
}

pub fn run_slice(cmd: SliceCmd) -> Result<()> {
    let (repo_path, language, source) = read_repo_file(&cmd.path, &cmd.file)?;
    let symbol_id = SymbolId::parse(&cmd.symbol)?;
    let slices = slice_symbol(&repo_path, language, &source, &symbol_id)?;
    if cmd.json {
        print_json(&slices)?;
    } else {
        print!("{}", format_slices_text(&slices));
    }
    Ok(())
}

pub fn run_graph(cmd: GraphCmd) -> Result<()> {
    let scan = scan_repo(&cmd.path)?;
    let graph = build_graph(&scan.root, &scan)?;
    if cmd.json {
        print_json(&graph)?;
    } else {
        print!(
            "{}",
            format_graph_text(&graph, cmd.cycles_only, cmd.orphans_only, cmd.limit.max(1))
        );
    }
    Ok(())
}

pub fn run_impact(cmd: ImpactCmd) -> Result<()> {
    let target = RepoPath::parse(&cmd.target)?;
    let scan = scan_repo(&cmd.path)?;
    let graph = build_graph(&scan.root, &scan)?;
    let report = impact(&graph, &target, cmd.max_depth)?;
    if cmd.json {
        print_json(&report)?;
    } else {
        print!("{}", format_impact_text(&report));
    }
    Ok(())
}

pub fn run_audit(cmd: AuditCmd) -> Result<()> {
    let report = audit_repo(&cmd.path, cmd.rules.as_deref())?;
    if cmd.json {
        print_json(&report)?;
    } else {
        print!("{}", format_audit_text(&report, cmd.limit.max(1)));
    }
    Ok(())
}

fn read_repo_file(root: &Path, raw_file: &str) -> Result<(RepoPath, Language, String)> {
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
    let repo_path = RepoPath::parse(raw_file)?;
    let abs_path = root.join(repo_path.as_str());
    if !abs_path.is_file() {
        return Err(BaelError::FileNotFound {
            path: repo_path.to_string(),
        });
    }
    let raw = fs::read(&abs_path).map_err(|source| BaelError::Io {
        path: abs_path,
        source,
    })?;
    if is_likely_binary(&raw) {
        return Err(BaelError::Parse {
            path: repo_path.to_string(),
            message: "file appears to be binary".to_owned(),
        });
    }
    let source = String::from_utf8(raw).map_err(|_| BaelError::Parse {
        path: repo_path.to_string(),
        message: "file is not valid UTF-8".to_owned(),
    })?;
    let language = detect_language(&repo_path);
    Ok((repo_path, language, source))
}

fn print_json<T: serde::Serialize>(value: &T) -> Result<()> {
    let json = serde_json::to_string_pretty(value).map_err(|err| BaelError::Protocol {
        code: -32603,
        message: err.to_string(),
    })?;
    println!("{json}");
    Ok(())
}

fn format_outline_text(o: &FileOutline) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "{} ({}, {} L, {} symbols)",
        o.path,
        o.language,
        o.total_lines,
        o.symbols.len()
    );
    for s in &o.symbols {
        let _ = writeln!(
            out,
            "  L{:>4}-{:<4}  [{:<11}] {:<8} {} — {}",
            s.range.start(),
            s.range.end(),
            s.kind,
            s.visibility,
            s.qualified_name,
            s.signature
        );
    }
    out
}

fn format_slices_text(slices: &[SymbolSlice]) -> String {
    let mut out = String::new();
    for (i, slice) in slices.iter().enumerate() {
        if i > 0 {
            let _ = writeln!(out);
        }
        let _ = writeln!(
            out,
            "# {} :: {} ({}, L{}-L{})",
            slice.path,
            slice.symbol.qualified_name,
            slice.symbol.kind,
            slice.symbol.range.start(),
            slice.symbol.range.end()
        );
        out.push_str(&slice.code);
    }
    out
}

fn format_graph_text(
    g: &DependencyGraph,
    cycles_only: bool,
    orphans_only: bool,
    limit: usize,
) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "Dependency Graph: {} ({} nodes | {} edges | {} cycles | {} orphans)",
        g.root,
        g.nodes.len(),
        g.edges.len(),
        g.cycles.len(),
        g.orphans.len()
    );

    let show_all = !cycles_only && !orphans_only;

    if show_all || cycles_only {
        let _ = writeln!(out, "\nCycles ({}):", g.cycles.len());
        if g.cycles.is_empty() {
            let _ = writeln!(out, "  (none)");
        } else {
            for cycle in g.cycles.iter().take(limit) {
                let joined: Vec<&str> = cycle.iter().map(RepoPath::as_str).collect();
                let _ = writeln!(out, "  - {}", joined.join(" <-> "));
            }
        }
    }

    if show_all || orphans_only {
        let _ = writeln!(out, "\nOrphans ({}):", g.orphans.len());
        if g.orphans.is_empty() {
            let _ = writeln!(out, "  (none)");
        } else {
            for orphan in g.orphans.iter().take(limit) {
                let _ = writeln!(out, "  - {orphan}");
            }
            if g.orphans.len() > limit {
                let _ = writeln!(out, "  ... ({} more)", g.orphans.len() - limit);
            }
        }
    }

    if show_all {
        let _ = writeln!(out, "\nEdges ({}):", g.edges.len());
        for edge in g.edges.iter().take(limit) {
            let _ = writeln!(out, "  {} -> {} (L{})", edge.from, edge.to, edge.line);
        }
        if g.edges.len() > limit {
            let _ = writeln!(out, "  ... ({} more)", g.edges.len() - limit);
        }
    }

    out
}

fn format_impact_text(r: &ImpactReport) -> String {
    let mut out = String::new();
    let depth_label = match r.max_depth {
        Some(d) => format!("max_depth={d}"),
        None => "full transitive".to_owned(),
    };
    let _ = writeln!(
        out,
        "Impact for {} ({depth_label}): {} affected ({} direct, {} transitive, {} tests)",
        r.target,
        r.total_affected,
        r.direct_dependents.len(),
        r.transitive_dependents.len(),
        r.affected_tests.len()
    );

    if !r.direct_dependents.is_empty() {
        let _ = writeln!(out, "\nDirect Dependents:");
        for p in &r.direct_dependents {
            let _ = writeln!(out, "  [hop 1] {p}");
        }
    }
    if !r.transitive_dependents.is_empty() {
        let _ = writeln!(out, "\nTransitive Dependents:");
        for node in r.nodes.iter().filter(|n| !n.is_test && n.depth >= 2) {
            let _ = writeln!(out, "  [hop {}] {}", node.depth, node.path);
        }
    }
    if !r.affected_tests.is_empty() {
        let _ = writeln!(out, "\nAffected Tests:");
        for node in r.nodes.iter().filter(|n| n.is_test) {
            let _ = writeln!(out, "  [hop {}] {}", node.depth, node.path);
        }
    }
    out
}

fn format_audit_text(r: &AuditReport, limit: usize) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "Audit: {} (rules: {})", r.root, r.rules_source);
    let _ = writeln!(
        out,
        "Summary: {} errors | {} warnings | {} info | {} files | {} cycles",
        r.summary.errors,
        r.summary.warnings,
        r.summary.info,
        r.summary.files_scanned,
        r.summary.cycles_found
    );

    if r.findings.is_empty() {
        let _ = writeln!(out, "\nNo findings.");
        return out;
    }

    let _ = writeln!(
        out,
        "\nFindings (showing up to {limit} of {}):",
        r.findings.len()
    );
    for f in r.findings.iter().take(limit) {
        let loc = match (&f.path, f.line) {
            (Some(p), Some(l)) => format!("{p}:{l}"),
            (Some(p), None) => p.to_string(),
            (None, _) => "<repo>".to_owned(),
        };
        let _ = writeln!(
            out,
            "  [{:<7}] {:<20} {} — {}",
            f.severity, f.rule, loc, f.message
        );
    }
    if r.findings.len() > limit {
        let _ = writeln!(out, "  ... ({} more findings)", r.findings.len() - limit);
    }
    out
}
