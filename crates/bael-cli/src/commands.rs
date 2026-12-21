use std::fmt::Write as _;
use std::fs;

use bael_model::{BaelError, ExportMode, PackRequest, ProjectOverview, RepoStats, Result};
use bael_pack::{copy_to_clipboard, load_config, pack};
use bael_scan::{build_overview, build_stats, scan_repo};

use crate::cli::{OverviewCmd, PackCmd, StatsCmd, TreeCmd};

pub fn run_overview(cmd: OverviewCmd) -> Result<()> {
    let scan = scan_repo(&cmd.path)?;
    let config = load_config(&scan.root)?;
    let threshold = cmd.threshold.unwrap_or(config.line_threshold);
    let presets = config.presets.into_iter().map(|p| p.name).collect();
    let overview = build_overview(&scan, cmd.top, threshold, presets);

    if cmd.json {
        print_json(&overview)?;
    } else if cmd.md {
        print!("{}", format_overview_md(&overview));
    } else {
        print!("{}", format_overview_text(&overview));
    }
    Ok(())
}

pub fn run_tree(cmd: TreeCmd) -> Result<()> {
    let mut req = PackRequest::new(cmd.path);
    req.mode = ExportMode::Tree;
    req.max_depth = cmd.depth;
    req.roles = cmd.roles;

    let output = pack(&req)?;
    if cmd.copy {
        copy_to_clipboard(&output.markdown)?;
    }

    if cmd.json {
        print_json(&output)?;
    } else {
        print!("{}", output.markdown);
    }
    Ok(())
}

pub fn run_stats(cmd: StatsCmd) -> Result<()> {
    let scan = scan_repo(&cmd.path)?;
    let config = load_config(&scan.root)?;
    let threshold = cmd.threshold.unwrap_or(config.line_threshold);
    let stats = build_stats(&scan, cmd.top, threshold);

    if cmd.json {
        print_json(&stats)?;
    } else {
        print!("{}", format_stats_text(&stats));
    }
    Ok(())
}

pub fn run_pack(cmd: PackCmd) -> Result<()> {
    let mut req = PackRequest::new(cmd.path);
    req.paths = cmd.paths;
    req.globs = cmd.globs;
    req.roles = cmd.roles;
    req.preset = cmd.preset;
    req.mode = cmd.mode;
    req.diff_base = cmd.diff_base;
    req.budget = cmd.budget;
    req.include_toc = cmd.toc;

    let output = pack(&req)?;

    if let Some(out_path) = &cmd.output {
        fs::write(out_path, &output.markdown).map_err(|source| BaelError::Io {
            path: out_path.clone(),
            source,
        })?;
    }

    if cmd.copy {
        copy_to_clipboard(&output.markdown)?;
    }

    if cmd.json {
        print_json(&output)?;
    } else if cmd.output.is_none() {
        print!("{}", output.markdown);
    } else if let Some(out_path) = &cmd.output {
        println!(
            "Wrote {} ({} files, {} L, ~{} tok{})",
            out_path.display(),
            output.total_files,
            output.total_lines,
            output.total_tokens,
            if output.truncated { ", truncated" } else { "" }
        );
    }
    Ok(())
}

fn print_json<T: serde::Serialize>(value: &T) -> Result<()> {
    let json = serde_json::to_string_pretty(value).map_err(|err| BaelError::Protocol {
        code: -32603,
        message: err.to_string(),
    })?;
    println!("{json}");
    Ok(())
}

fn format_overview_text(o: &ProjectOverview) -> String {
    let mut out = String::new();
    let git_badge = match (&o.branch, o.is_dirty) {
        (Some(branch), Some(true)) => format!(" [{branch}*]"),
        (Some(branch), _) => format!(" [{branch}]"),
        _ => String::new(),
    };
    let _ = writeln!(out, "{}{git_badge} ({})", o.name, o.root);
    let _ = writeln!(
        out,
        "Files: {} | Lines: {} | Tokens: ~{} | Scanned in {} ms",
        o.total_files, o.total_lines, o.total_tokens, o.scan_ms
    );

    if !o.top_languages.is_empty() {
        let _ = writeln!(out, "\nLanguages:");
        for lang in &o.top_languages {
            let _ = writeln!(
                out,
                "  {:<12} {:>5} files {:>8} L  ~{:>8} tok",
                lang.language.display_name(),
                lang.files,
                lang.lines,
                lang.tokens
            );
        }
    }

    if !o.by_role.is_empty() {
        let _ = writeln!(out, "\nRoles:");
        for role in &o.by_role {
            let _ = writeln!(
                out,
                "  {:<12} {:>5} files {:>8} L  ~{:>8} tok",
                role.role.as_str(),
                role.files,
                role.lines,
                role.tokens
            );
        }
    }

    if !o.top_dirs.is_empty() {
        let _ = writeln!(out, "\nTop Directories:");
        for dir in &o.top_dirs {
            let _ = writeln!(
                out,
                "  {:<24} {:>5} files {:>8} L",
                format!("{}/", dir.path),
                dir.files,
                dir.lines
            );
        }
    }

    if !o.presets.is_empty() {
        let names: Vec<&str> = o.presets.iter().map(|p| p.as_str()).collect();
        let _ = writeln!(out, "\nPresets: {}", names.join(", "));
    }

    if !o.hotspots.is_empty() {
        let _ = writeln!(out, "\nLargest Files:");
        for h in &o.hotspots {
            let flag = if h.exceeds_threshold { " !" } else { "" };
            let _ = writeln!(
                out,
                "  {:>6} L  ~{:>7} tok  [{}] {}{flag}",
                h.lines, h.tokens, h.role, h.path
            );
        }
    }

    out
}

fn format_overview_md(o: &ProjectOverview) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "# {} — Overview", o.name);
    let _ = writeln!(out);
    let branch = o.branch.as_deref().unwrap_or("n/a");
    let dirty = match o.is_dirty {
        Some(true) => "dirty",
        Some(false) => "clean",
        None => "n/a",
    };
    let _ = writeln!(
        out,
        "- **Root:** `{}`\n- **Git:** `{branch}` ({dirty})\n- **Totals:** {} files · {} lines · ~{} tokens ({} ms)",
        o.root, o.total_files, o.total_lines, o.total_tokens, o.scan_ms
    );

    if !o.top_languages.is_empty() {
        let _ = writeln!(out, "\n## Languages\n");
        let _ = writeln!(out, "| Language | Files | Lines | Tokens |");
        let _ = writeln!(out, "| --- | ---: | ---: | ---: |");
        for l in &o.top_languages {
            let _ = writeln!(
                out,
                "| {} | {} | {} | ~{} |",
                l.language.display_name(),
                l.files,
                l.lines,
                l.tokens
            );
        }
    }

    if !o.by_role.is_empty() {
        let _ = writeln!(out, "\n## Roles\n");
        let _ = writeln!(out, "| Role | Files | Lines | Tokens |");
        let _ = writeln!(out, "| --- | ---: | ---: | ---: |");
        for r in &o.by_role {
            let _ = writeln!(
                out,
                "| {} | {} | {} | ~{} |",
                r.role, r.files, r.lines, r.tokens
            );
        }
    }

    if !o.hotspots.is_empty() {
        let _ = writeln!(out, "\n## Hotspots\n");
        for h in &o.hotspots {
            let warn = if h.exceeds_threshold {
                " (over threshold)"
            } else {
                ""
            };
            let _ = writeln!(
                out,
                "- `{}` — {} L, ~{} tok [{}]{warn}",
                h.path, h.lines, h.tokens, h.role
            );
        }
    }

    out
}

fn format_stats_text(s: &RepoStats) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "Repository: {}", s.root);
    let _ = writeln!(
        out,
        "Totals: {} files | {} lines | {} bytes | ~{} tokens ({} ms)",
        s.total_files, s.total_lines, s.total_bytes, s.total_tokens, s.scan_ms
    );

    let _ = writeln!(out, "\nBy Language:");
    for l in &s.by_language {
        let _ = writeln!(
            out,
            "  {:<12} {:>5} files {:>8} L  ~{:>8} tok",
            l.language.display_name(),
            l.files,
            l.lines,
            l.tokens
        );
    }

    let _ = writeln!(out, "\nBy Role:");
    for r in &s.by_role {
        let _ = writeln!(
            out,
            "  {:<12} {:>5} files {:>8} L  ~{:>8} tok",
            r.role.as_str(),
            r.files,
            r.lines,
            r.tokens
        );
    }

    let _ = writeln!(out, "\nHotspots (threshold: {} L):", s.line_threshold);
    for h in &s.hotspots {
        let marker = if h.exceeds_threshold { " [OVER]" } else { "" };
        let _ = writeln!(
            out,
            "  {:>6} L  ~{:>7} tok  [{:<6}] {}{marker}",
            h.lines,
            h.tokens,
            h.role.as_str(),
            h.path
        );
    }

    out
}
