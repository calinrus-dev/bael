//! Real engineering audit engine for Bael.
//!
//! Evaluates file length hotspots, oversized functions (via `bael-ast`),
//! dependency cycles and architectural layer rules (via `bael-graph`), and
//! `TODO`/`FIXME`/`HACK`/`XXX` markers with exact `path:line` locations.

mod config;
mod markers;

use std::fs;
use std::path::Path;

use bael_ast::outline_file;
use bael_graph::build_graph;
use bael_model::{
    AuditFinding, AuditReport, AuditRule, AuditSeverity, AuditSummary, BaelError, FileRole, Result,
};
use bael_scan::{ScanResult, is_likely_binary, scan_repo};

pub use config::{CompiledAuditRules, compile_rules, load_rules};
use markers::scan_markers;

/// Scan and audit a repository using `.bael/rules.toml` (or an explicit `rules_path`).
pub fn audit_repo(root: &Path, rules_path: Option<&Path>) -> Result<AuditReport> {
    let scan = scan_repo(root)?;
    let rules = load_rules(&scan.root, rules_path)?;
    audit_scan(&scan.root, &scan, &rules)
}

/// Audit a pre-scanned repository against compiled [`CompiledAuditRules`].
pub fn audit_scan(
    root: &Path,
    scan: &ScanResult,
    rules: &CompiledAuditRules,
) -> Result<AuditReport> {
    let rule_file_error = AuditRule::parse("file-too-long")?;
    let rule_file_warn = AuditRule::parse("file-length-warning")?;
    let rule_fn_long = AuditRule::parse("function-too-long")?;
    let rule_cycle = AuditRule::parse("dependency-cycle")?;
    let rule_layer = AuditRule::parse("layer-violation")?;
    let rule_todo = AuditRule::parse("todo-marker")?;

    let mut findings: Vec<AuditFinding> = Vec::new();
    let cfg = &rules.config;

    for entry in &scan.entries {
        if matches!(entry.role, FileRole::Asset | FileRole::Config) {
            continue;
        }

        // 1. File length checks (code, shader, script).
        if matches!(
            entry.role,
            FileRole::Code | FileRole::Shader | FileRole::Script
        ) {
            if cfg.max_file_lines > 0 && entry.lines > cfg.max_file_lines {
                findings.push(AuditFinding {
                    severity: AuditSeverity::Error,
                    rule: rule_file_error.clone(),
                    path: Some(entry.path.clone()),
                    line: Some(entry.lines),
                    symbol: None,
                    message: format!(
                        "file has {} lines (exceeds max_file_lines = {})",
                        entry.lines, cfg.max_file_lines
                    ),
                });
            } else if cfg.warn_file_lines > 0 && entry.lines > cfg.warn_file_lines {
                findings.push(AuditFinding {
                    severity: AuditSeverity::Warning,
                    rule: rule_file_warn.clone(),
                    path: Some(entry.path.clone()),
                    line: Some(entry.lines),
                    symbol: None,
                    message: format!(
                        "file has {} lines (exceeds warn_file_lines = {})",
                        entry.lines, cfg.warn_file_lines
                    ),
                });
            }
        }

        // Read file once for AST function-size and marker checks.
        let need_ast =
            cfg.max_function_lines > 0 && matches!(entry.role, FileRole::Code | FileRole::Shader);
        let need_markers = cfg.check_todos
            && matches!(
                entry.role,
                FileRole::Code | FileRole::Shader | FileRole::Script | FileRole::Test
            );
        if !need_ast && !need_markers {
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

        // 2. Oversized functions via `bael-ast`.
        if need_ast {
            let outline = outline_file(&entry.path, entry.language, &source);
            for sym in outline.symbols {
                if sym.kind.is_callable() && sym.range.line_count() > cfg.max_function_lines {
                    findings.push(AuditFinding {
                        severity: AuditSeverity::Warning,
                        rule: rule_fn_long.clone(),
                        path: Some(entry.path.clone()),
                        line: Some(sym.range.start()),
                        symbol: Some(sym.qualified_name.clone()),
                        message: format!(
                            "{} `{}` spans {} lines (exceeds max_function_lines = {})",
                            sym.kind,
                            sym.qualified_name,
                            sym.range.line_count(),
                            cfg.max_function_lines
                        ),
                    });
                }
            }
        }

        // 3. TODO / FIXME / HACK / XXX markers.
        if need_markers {
            for hit in scan_markers(&source, entry.language) {
                let message = if hit.snippet.is_empty() {
                    hit.tag.to_owned()
                } else {
                    format!("{}: {}", hit.tag, hit.snippet)
                };
                findings.push(AuditFinding {
                    severity: AuditSeverity::Info,
                    rule: rule_todo.clone(),
                    path: Some(entry.path.clone()),
                    line: Some(hit.line),
                    symbol: None,
                    message,
                });
            }
        }
    }

    // 4. Dependency graph checks (cycles & architectural layer violations).
    let mut cycles_found = 0usize;
    if cfg.check_cycles || !rules.layer_rules.is_empty() {
        let graph = build_graph(root, scan)?;

        if cfg.check_cycles {
            cycles_found = graph.cycles.len();
            for cycle in &graph.cycles {
                let joined: Vec<&str> = cycle.iter().map(|p| p.as_str()).collect();
                findings.push(AuditFinding {
                    severity: AuditSeverity::Error,
                    rule: rule_cycle.clone(),
                    path: cycle.first().cloned(),
                    line: None,
                    symbol: None,
                    message: format!("dependency cycle: {}", joined.join(" -> ")),
                });
            }
        }

        if !rules.layer_rules.is_empty() {
            for edge in &graph.edges {
                for rule in &rules.layer_rules {
                    if rule.from.is_match(edge.from.as_str())
                        && rule.forbid_to.is_match(edge.to.as_str())
                    {
                        findings.push(AuditFinding {
                            severity: AuditSeverity::Error,
                            rule: rule_layer.clone(),
                            path: Some(edge.from.clone()),
                            line: Some(edge.line),
                            symbol: None,
                            message: format!(
                                "forbidden import `{}` ({} -> {}): {}",
                                edge.to, rule.from_raw, rule.forbid_to_raw, rule.reason
                            ),
                        });
                    }
                }
            }
        }
    }

    findings.sort_by(|a, b| {
        a.severity
            .cmp(&b.severity)
            .then_with(|| a.path.cmp(&b.path))
            .then_with(|| a.line.cmp(&b.line))
            .then_with(|| a.rule.cmp(&b.rule))
            .then_with(|| a.message.cmp(&b.message))
    });

    let errors = findings
        .iter()
        .filter(|f| f.severity == AuditSeverity::Error)
        .count();
    let warnings = findings
        .iter()
        .filter(|f| f.severity == AuditSeverity::Warning)
        .count();
    let info = findings
        .iter()
        .filter(|f| f.severity == AuditSeverity::Info)
        .count();

    Ok(AuditReport {
        root: scan.root.display().to_string(),
        rules_source: rules.source_label.clone(),
        summary: AuditSummary {
            total: findings.len(),
            errors,
            warnings,
            info,
            files_scanned: scan.entries.len(),
            cycles_found,
        },
        findings,
    })
}
