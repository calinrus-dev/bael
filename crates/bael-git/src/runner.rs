use std::io::ErrorKind;
use std::path::Path;
use std::process::Command;

use bael_model::{BaelError, Result};

/// Verify that `root` exists and is a directory.
pub(crate) fn validate_root(root: &Path) -> Result<()> {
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
    Ok(())
}

/// Verify that `root` is inside a Git working tree.
pub(crate) fn verify_git_repo(root: &Path) -> Result<()> {
    validate_root(root)?;
    let out = run_git(root, &["rev-parse", "--is-inside-work-tree"])?;
    if out.trim() != "true" {
        return Err(BaelError::Git {
            message: format!("`{}` is not inside a git work tree", root.display()),
        });
    }
    Ok(())
}

/// Execute `git` inside `root` with UTF-8 unquoted paths and return stdout.
pub(crate) fn run_git(root: &Path, args: &[&str]) -> Result<String> {
    let output = Command::new("git")
        .args(["-c", "core.quotepath=false"])
        .args(args)
        .current_dir(root)
        .output()
        .map_err(|err| {
            let message = if err.kind() == ErrorKind::NotFound {
                "git executable not found in PATH".to_owned()
            } else {
                format!("failed to invoke git {}: {err}", args.join(" "))
            };
            BaelError::Git { message }
        })?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(BaelError::Git {
            message: format!("git {} failed: {}", args.join(" "), stderr.trim()),
        });
    }

    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Execute `git` and return `Some(trimmed stdout)` on success or `None` on failure.
pub(crate) fn run_git_optional(root: &Path, args: &[&str]) -> Option<String> {
    let output = Command::new("git")
        .args(["-c", "core.quotepath=false"])
        .args(args)
        .current_dir(root)
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    if text.is_empty() { None } else { Some(text) }
}

/// Execute GitHub CLI (`gh`) inside `root` and return stdout.
pub(crate) fn run_gh(root: &Path, args: &[&str]) -> Result<String> {
    let output = Command::new("gh")
        .args(args)
        .current_dir(root)
        .output()
        .map_err(|err| {
            let message = if err.kind() == ErrorKind::NotFound {
                "GitHub CLI (`gh`) is not installed or not in PATH".to_owned()
            } else {
                format!("failed to invoke gh {}: {err}", args.join(" "))
            };
            BaelError::GitHub { message }
        })?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let trimmed = stderr.trim();
        let lower = trimmed.to_ascii_lowercase();
        let message = if lower.contains("auth login") || lower.contains("not logged") {
            format!("GitHub CLI is not authenticated (`gh auth login`): {trimmed}")
        } else if lower.contains("none of the git remotes")
            || lower.contains("not a github repository")
        {
            format!("repository has no GitHub remote configured: {trimmed}")
        } else {
            format!("gh {} failed: {trimmed}", args.join(" "))
        };
        return Err(BaelError::GitHub { message });
    }

    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}
