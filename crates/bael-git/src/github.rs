use std::path::Path;

use bael_model::{
    BaelError, CiFailuresReport, CiRunSummary, GitHubStatusReport, IssueSummary, PrSummary, Result,
};
use serde::Deserialize;

use crate::ci_extract::extract_failure_blocks;
use crate::runner::{run_gh, run_git_optional, verify_git_repo};

#[derive(Debug, Deserialize)]
struct GhAuthor {
    login: Option<String>,
}

#[derive(Debug, Deserialize)]
struct GhLabel {
    name: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GhPrRaw {
    number: u64,
    title: String,
    state: String,
    author: Option<GhAuthor>,
    head_ref_name: String,
    base_ref_name: String,
    is_draft: bool,
    url: String,
    updated_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GhIssueRaw {
    number: u64,
    title: String,
    state: String,
    author: Option<GhAuthor>,
    #[serde(default)]
    labels: Vec<GhLabel>,
    url: String,
    updated_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GhRunRaw {
    database_id: u64,
    display_title: String,
    workflow_name: String,
    status: String,
    conclusion: Option<String>,
    head_branch: String,
    event: String,
    url: String,
    created_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GhPrBranchView {
    head_ref_name: String,
    #[serde(default)]
    head_ref_oid: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GhRunLookup {
    database_id: u64,
    conclusion: Option<String>,
    url: String,
    #[serde(default)]
    head_sha: Option<String>,
}

#[derive(Debug, Deserialize)]
struct GhRunUrlView {
    url: String,
}

/// Fetch open PRs, open issues, and recent GitHub Actions runs via `gh`.
pub fn gh_status(root: &Path, limit: usize) -> Result<GitHubStatusReport> {
    verify_git_repo(root)?;
    let repo = resolve_github_repo(root)?;
    let bounded = limit.max(1).to_string();

    let pr_json = run_gh(
        root,
        &[
            "pr",
            "list",
            "--state",
            "open",
            "--limit",
            &bounded,
            "--json",
            "number,title,state,author,headRefName,baseRefName,isDraft,url,updatedAt",
        ],
    )?;
    let issue_json = run_gh(
        root,
        &[
            "issue",
            "list",
            "--state",
            "open",
            "--limit",
            &bounded,
            "--json",
            "number,title,state,author,labels,url,updatedAt",
        ],
    )?;
    let run_json = run_gh(
        root,
        &[
            "run",
            "list",
            "--limit",
            &bounded,
            "--json",
            "databaseId,displayTitle,workflowName,status,conclusion,headBranch,event,url,createdAt",
        ],
    )?;

    let raw_prs: Vec<GhPrRaw> = parse_gh_json("pr list", &pr_json)?;
    let raw_issues: Vec<GhIssueRaw> = parse_gh_json("issue list", &issue_json)?;
    let raw_runs: Vec<GhRunRaw> = parse_gh_json("run list", &run_json)?;

    let open_prs = raw_prs
        .into_iter()
        .map(|p| PrSummary {
            number: p.number,
            title: p.title,
            state: p.state,
            author: p
                .author
                .and_then(|a| a.login)
                .unwrap_or_else(|| "unknown".to_owned()),
            head_ref: p.head_ref_name,
            base_ref: p.base_ref_name,
            is_draft: p.is_draft,
            url: p.url,
            updated_at: p.updated_at,
        })
        .collect();

    let open_issues = raw_issues
        .into_iter()
        .map(|i| IssueSummary {
            number: i.number,
            title: i.title,
            state: i.state,
            author: i
                .author
                .and_then(|a| a.login)
                .unwrap_or_else(|| "unknown".to_owned()),
            labels: i.labels.into_iter().map(|l| l.name).collect(),
            url: i.url,
            updated_at: i.updated_at,
        })
        .collect();

    let recent_runs = raw_runs
        .into_iter()
        .map(|r| CiRunSummary {
            id: r.database_id,
            name: r.display_title,
            workflow: r.workflow_name,
            status: r.status,
            conclusion: r.conclusion.filter(|c| !c.is_empty()),
            branch: r.head_branch,
            event: r.event,
            url: r.url,
            created_at: r.created_at,
        })
        .collect();

    Ok(GitHubStatusReport {
        repo,
        open_prs,
        open_issues,
        recent_runs,
    })
}

/// Resolve a failed GitHub Actions run (by PR, explicit run ID, or current branch),
/// fetch `--log-failed`, and surgically extract only real failure blocks.
pub fn gh_ci_failures(
    root: &Path,
    pr_or_run: Option<&str>,
    max_lines: usize,
) -> Result<CiFailuresReport> {
    verify_git_repo(root)?;
    let _repo = resolve_github_repo(root)?;

    let (run_id, run_url) = resolve_failed_run(root, pr_or_run)?;
    let run_id_str = run_id.to_string();
    let raw_log = run_gh(root, &["run", "view", &run_id_str, "--log-failed"])?;

    let total_raw_lines = raw_log.lines().count();
    let blocks = extract_failure_blocks(&raw_log, max_lines);
    let extracted_lines = blocks.iter().map(|b| b.line_count).sum();

    Ok(CiFailuresReport {
        run_id,
        run_url,
        total_raw_lines,
        extracted_lines,
        blocks,
    })
}

fn resolve_github_repo(root: &Path) -> Result<String> {
    let remote = run_git_optional(root, &["config", "--get", "remote.origin.url"]);
    match remote {
        Some(url) => {
            if let Some(slug) = parse_github_slug(&url) {
                return Ok(slug);
            }
            if !url.contains("://") && !url.contains('@') {
                return Err(BaelError::GitHub {
                    message: format!("remote `origin` (`{url}`) is not a GitHub repository"),
                });
            }
            // Fall back to `gh repo view` for custom GitHub Enterprise remotes.
            let viewed = run_gh(
                root,
                &[
                    "repo",
                    "view",
                    "--json",
                    "nameWithOwner",
                    "-q",
                    ".nameWithOwner",
                ],
            )?;
            let slug = viewed.trim().to_owned();
            if slug.is_empty() {
                return Err(BaelError::GitHub {
                    message: format!("could not resolve GitHub repository from remote `{url}`"),
                });
            }
            Ok(slug)
        }
        None => Err(BaelError::GitHub {
            message: format!(
                "repository `{}` has no `origin` GitHub remote configured",
                root.display()
            ),
        }),
    }
}

fn parse_github_slug(remote_url: &str) -> Option<String> {
    let trimmed = remote_url.trim().trim_end_matches('/');
    let after_host = if let Some(idx) = trimmed.find("github.com/") {
        &trimmed[idx + "github.com/".len()..]
    } else {
        let idx = trimmed.find("github.com:")?;
        &trimmed[idx + "github.com:".len()..]
    };
    let clean = after_host.strip_suffix(".git").unwrap_or(after_host);
    let mut parts = clean.split('/');
    let owner = parts.next()?;
    let repo = parts.next()?;
    if owner.is_empty() || repo.is_empty() {
        return None;
    }
    Some(format!("{owner}/{repo}"))
}

fn resolve_failed_run(root: &Path, pr_or_run: Option<&str>) -> Result<(u64, String)> {
    let Some(raw) = pr_or_run.map(str::trim).filter(|s| !s.is_empty()) else {
        let branch = run_git_optional(root, &["rev-parse", "--abbrev-ref", "HEAD"])
            .filter(|b| b != "HEAD")
            .ok_or_else(|| BaelError::GitHub {
                message: "HEAD is detached; pass an explicit PR number or CI run ID".to_owned(),
            })?;
        return find_latest_failed_run_for_branch(root, &branch, None);
    };

    if let Some(pr_str) = raw.strip_prefix("pr:").or_else(|| raw.strip_prefix('#')) {
        let pr_num = parse_u64_id("PR number", pr_str)?;
        return resolve_failed_run_for_pr(root, pr_num);
    }

    if let Some(run_str) = raw.strip_prefix("run:") {
        let run_id = parse_u64_id("run ID", run_str)?;
        return fetch_run_url(root, run_id);
    }

    let numeric = parse_u64_id("PR number or run ID", raw)?;
    // GitHub Actions run IDs are large (>= 1_000_000); PR numbers are typically smaller.
    if numeric < 1_000_000
        && let Ok(found) = resolve_failed_run_for_pr(root, numeric)
    {
        return Ok(found);
    }
    fetch_run_url(root, numeric)
}

fn resolve_failed_run_for_pr(root: &Path, pr_number: u64) -> Result<(u64, String)> {
    let num_str = pr_number.to_string();
    let pr_json = run_gh(
        root,
        &["pr", "view", &num_str, "--json", "headRefName,headRefOid"],
    )?;
    let pr: GhPrBranchView = parse_gh_json("pr view", &pr_json)?;
    find_latest_failed_run_for_branch(root, &pr.head_ref_name, pr.head_ref_oid.as_deref())
}

fn find_latest_failed_run_for_branch(
    root: &Path,
    branch: &str,
    preferred_sha: Option<&str>,
) -> Result<(u64, String)> {
    let runs_json = run_gh(
        root,
        &[
            "run",
            "list",
            "--branch",
            branch,
            "--limit",
            "20",
            "--json",
            "databaseId,conclusion,url,headSha",
        ],
    )?;
    let runs: Vec<GhRunLookup> = parse_gh_json("run list", &runs_json)?;

    let is_failed = |r: &GhRunLookup| {
        matches!(
            r.conclusion.as_deref(),
            Some("failure" | "timed_out" | "startup_failure")
        )
    };

    if let Some(sha) = preferred_sha
        && let Some(hit) = runs
            .iter()
            .find(|r| is_failed(r) && r.head_sha.as_deref() == Some(sha))
    {
        return Ok((hit.database_id, hit.url.clone()));
    }

    if let Some(hit) = runs.into_iter().find(is_failed) {
        return Ok((hit.database_id, hit.url));
    }

    Err(BaelError::GitHub {
        message: format!("no failed GitHub Actions runs found for branch `{branch}`"),
    })
}

fn fetch_run_url(root: &Path, run_id: u64) -> Result<(u64, String)> {
    let id_str = run_id.to_string();
    let raw = run_gh(root, &["run", "view", &id_str, "--json", "url"])?;
    let parsed: GhRunUrlView = parse_gh_json("run view", &raw)?;
    Ok((run_id, parsed.url))
}

fn parse_u64_id(label: &str, raw: &str) -> Result<u64> {
    raw.trim().parse::<u64>().map_err(|_| BaelError::GitHub {
        message: format!("invalid {label} `{raw}`: expected positive integer"),
    })
}

fn parse_gh_json<T: for<'de> Deserialize<'de>>(op: &str, raw: &str) -> Result<T> {
    serde_json::from_str(raw).map_err(|err| BaelError::GitHub {
        message: format!("failed to parse `gh {op}` JSON output: {err}"),
    })
}
