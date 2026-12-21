use std::fmt::Write as _;

use bael_git::{gh_ci_failures, gh_status, git_status, git_timeline};
use bael_memory::{
    add_entry, delete_entry, list_entries, list_project_docs, query_memory, read_project_doc,
};
use bael_model::{
    BaelError, CiFailuresReport, CommitEntry, GitHubStatusReport, GitStatusReport, MemoryEntry,
    MemoryQueryHit, NewMemoryEntry, ProjectDocSummary, RepoPath, Result,
};

use crate::cli::{
    CiErrorsCmd, DocsCmd, GhAction, GhCmd, GitAction, GitCmd, MemoryAction, MemoryCmd,
};

pub fn run_git(cmd: GitCmd) -> Result<()> {
    match cmd.action {
        GitAction::Status { path, json } => {
            let report = git_status(&path)?;
            if json {
                print_json(&report)?;
            } else {
                print!("{}", format_git_status(&report));
            }
            Ok(())
        }
        GitAction::Timeline { path, limit, json } => {
            let commits = git_timeline(&path, limit)?;
            if json {
                print_json(&commits)?;
            } else {
                print!("{}", format_timeline(&commits));
            }
            Ok(())
        }
    }
}

pub fn run_gh(cmd: GhCmd) -> Result<()> {
    match cmd.action {
        GhAction::Status { path, limit, json } => {
            let report = gh_status(&path, limit)?;
            if json {
                print_json(&report)?;
            } else {
                print!("{}", format_gh_status(&report));
            }
            Ok(())
        }
    }
}

pub fn run_ci_errors(cmd: CiErrorsCmd) -> Result<()> {
    let spec = match (cmd.pr, cmd.run) {
        (Some(pr), None) => Some(format!("pr:{pr}")),
        (None, Some(run)) => Some(format!("run:{run}")),
        _ => None,
    };
    let report = gh_ci_failures(&cmd.path, spec.as_deref(), cmd.max_lines)?;
    if cmd.json {
        print_json(&report)?;
    } else {
        print!("{}", format_ci_failures(&report));
    }
    Ok(())
}

pub fn run_memory(cmd: MemoryCmd) -> Result<()> {
    match cmd.action {
        MemoryAction::List {
            path,
            kind,
            tag,
            json,
        } => {
            let entries = list_entries(&path, kind, tag.as_deref())?;
            if json {
                print_json(&entries)?;
            } else {
                print!("{}", format_memory_list(&entries));
            }
            Ok(())
        }
        MemoryAction::Search {
            path,
            query,
            kind,
            paths,
            limit,
            json,
        } => {
            let mut parsed_paths = Vec::with_capacity(paths.len());
            for raw in paths {
                parsed_paths.push(RepoPath::parse(&raw)?);
            }
            let hits = query_memory(&path, &query, kind, &parsed_paths, limit)?;
            if json {
                print_json(&hits)?;
            } else {
                print!("{}", format_memory_hits(&query, &hits));
            }
            Ok(())
        }
        MemoryAction::Add {
            path,
            title,
            kind,
            tags,
            paths,
            body,
            author,
            id,
            json,
        } => {
            let mut parsed_paths = Vec::with_capacity(paths.len());
            for raw in paths {
                parsed_paths.push(RepoPath::parse(&raw)?);
            }
            let entry = add_entry(
                &path,
                NewMemoryEntry {
                    id,
                    title,
                    kind,
                    tags,
                    paths: parsed_paths,
                    author,
                    body,
                },
            )?;
            if json {
                print_json(&entry)?;
            } else {
                println!(
                    "Saved memory [{}] {} -> .bael/memory/{}.md",
                    entry.kind, entry.title, entry.id
                );
            }
            Ok(())
        }
        MemoryAction::Delete { path, id, json } => {
            delete_entry(&path, &id)?;
            if json {
                print_json(&serde_json::json!({ "deleted": id.as_str() }))?;
            } else {
                println!("Deleted memory entry `{id}`");
            }
            Ok(())
        }
    }
}

pub fn run_docs(cmd: DocsCmd) -> Result<()> {
    if let Some(rel_raw) = cmd.read {
        let rel = RepoPath::parse(&rel_raw)?;
        let doc = read_project_doc(&cmd.path, &rel)?;
        if cmd.json {
            print_json(&doc)?;
        } else {
            print!("{}", doc.content);
            if !doc.content.ends_with('\n') {
                println!();
            }
        }
        return Ok(());
    }

    let docs = list_project_docs(&cmd.path)?;
    if cmd.json {
        print_json(&docs)?;
    } else {
        print!("{}", format_project_docs(&docs));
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

fn format_git_status(r: &GitStatusReport) -> String {
    let mut out = String::new();
    let sha_badge = r
        .head_sha
        .as_deref()
        .map(|s| &s[..s.len().min(8)])
        .unwrap_or("unborn");
    let _ = writeln!(
        out,
        "Branch: {} ({sha_badge}) | ahead +{} / behind -{} | dirty: {}",
        r.branch, r.ahead, r.behind, r.dirty_count
    );
    if let Some(remote) = &r.remote_url {
        let _ = writeln!(out, "Remote: {remote}");
    }
    write_path_section(&mut out, "Staged", &r.staged);
    write_path_section(&mut out, "Modified", &r.modified);
    write_path_section(&mut out, "Untracked", &r.untracked);
    if r.dirty_count == 0 {
        let _ = writeln!(out, "Working tree clean.");
    }
    out
}

fn write_path_section(out: &mut String, label: &str, paths: &[RepoPath]) {
    if !paths.is_empty() {
        let _ = writeln!(out, "\n{label} ({}):", paths.len());
        for p in paths {
            let _ = writeln!(out, "  {p}");
        }
    }
}

fn format_timeline(commits: &[CommitEntry]) -> String {
    let mut out = String::new();
    if commits.is_empty() {
        let _ = writeln!(out, "No commits found.");
        return out;
    }
    for c in commits {
        let refs = if c.refs.is_empty() {
            String::new()
        } else {
            format!(" ({})", c.refs.join(", "))
        };
        let _ = writeln!(
            out,
            "{}  {}  {}  {}{refs}",
            c.short_sha, c.timestamp, c.author, c.subject
        );
    }
    out
}

fn format_gh_status(r: &GitHubStatusReport) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "GitHub Repository: {}", r.repo);

    let _ = writeln!(out, "\nOpen PRs ({}):", r.open_prs.len());
    if r.open_prs.is_empty() {
        let _ = writeln!(out, "  (none)");
    } else {
        for pr in &r.open_prs {
            let draft = if pr.is_draft { " [draft]" } else { "" };
            let _ = writeln!(
                out,
                "  #{:<4} {} ({} -> {}, @{}){draft}",
                pr.number, pr.title, pr.head_ref, pr.base_ref, pr.author
            );
        }
    }

    let _ = writeln!(out, "\nOpen Issues ({}):", r.open_issues.len());
    if r.open_issues.is_empty() {
        let _ = writeln!(out, "  (none)");
    } else {
        for issue in &r.open_issues {
            let labels = if issue.labels.is_empty() {
                String::new()
            } else {
                format!(" [{}]", issue.labels.join(", "))
            };
            let _ = writeln!(
                out,
                "  #{:<4} {} (@{}){labels}",
                issue.number, issue.title, issue.author
            );
        }
    }

    let _ = writeln!(out, "\nRecent CI Runs ({}):", r.recent_runs.len());
    if r.recent_runs.is_empty() {
        let _ = writeln!(out, "  (none)");
    } else {
        for run in &r.recent_runs {
            let state = run.conclusion.as_deref().unwrap_or(&run.status);
            let _ = writeln!(
                out,
                "  {:<11} {:<10} [{}] {} ({})",
                run.id, state, run.branch, run.name, run.workflow
            );
        }
    }

    out
}

fn format_ci_failures(r: &CiFailuresReport) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "CI Run {} ({}) — extracted {} / {} raw lines ({} blocks)",
        r.run_id,
        r.run_url,
        r.extracted_lines,
        r.total_raw_lines,
        r.blocks.len()
    );
    for (idx, block) in r.blocks.iter().enumerate() {
        let _ = writeln!(
            out,
            "\n[{}] {} :: {} ({} L) — {}",
            idx + 1,
            block.job,
            block.step,
            block.line_count,
            block.headline
        );
        for line in &block.lines {
            let _ = writeln!(out, "  {line}");
        }
    }
    out
}

fn format_memory_list(entries: &[MemoryEntry]) -> String {
    let mut out = String::new();
    if entries.is_empty() {
        let _ = writeln!(out, "No memory entries in .bael/memory/.");
        return out;
    }
    for e in entries {
        let tags = if e.tags.is_empty() {
            String::new()
        } else {
            format!(" [{}]", e.tags.join(", "))
        };
        let _ = writeln!(
            out,
            "[{:<9}] {:<32} {} — {}{tags}",
            e.kind, e.id, e.updated, e.title
        );
    }
    out
}

fn format_memory_hits(query: &str, hits: &[MemoryQueryHit]) -> String {
    let mut out = String::new();
    if hits.is_empty() {
        let _ = writeln!(out, "No matching memory entries for `{query}`.");
        return out;
    }
    let _ = writeln!(out, "Memory hits ({}):", hits.len());
    for hit in hits {
        let boost = if hit.path_boosted {
            " [path-boost]"
        } else {
            ""
        };
        let _ = writeln!(
            out,
            "  ({:.2}) [{:<9}] {} — {}{boost}",
            hit.score, hit.entry.kind, hit.entry.id, hit.entry.title
        );
        let first_line = hit.entry.body.lines().next().unwrap_or("");
        if !first_line.is_empty() {
            let _ = writeln!(out, "         {first_line}");
        }
    }
    out
}

fn format_project_docs(docs: &[ProjectDocSummary]) -> String {
    let mut out = String::new();
    if docs.is_empty() {
        let _ = writeln!(out, "No project Markdown docs found.");
        return out;
    }
    for doc in docs {
        let _ = writeln!(out, "{:<32} {:>5} L  {}", doc.path, doc.lines, doc.title);
        if !doc.headings.is_empty() {
            let preview: Vec<&str> = doc.headings.iter().take(5).map(String::as_str).collect();
            let _ = writeln!(out, "  headings: {}", preview.join(" · "));
        }
    }
    out
}
