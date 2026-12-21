use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use bael_model::{BaelError, MemoryEntry, MemoryId, MemoryKind, NewMemoryEntry, RepoPath, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
struct Frontmatter {
    id: MemoryId,
    title: String,
    kind: MemoryKind,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    paths: Vec<RepoPath>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    author: Option<String>,
    created: String,
    updated: String,
}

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

fn memory_dir(root: &Path) -> PathBuf {
    root.join(".bael").join("memory")
}

/// List all shared memory entries in `<root>/.bael/memory/`, optionally filtered
/// by `kind` and/or case-insensitive `tag`, sorted by `updated` desc then `id` asc.
pub fn list_entries(
    root: &Path,
    kind: Option<MemoryKind>,
    tag: Option<&str>,
) -> Result<Vec<MemoryEntry>> {
    validate_root(root)?;
    let dir = memory_dir(root);
    if !dir.is_dir() {
        return Ok(Vec::new());
    }

    let read_dir = fs::read_dir(&dir).map_err(|source| BaelError::Io {
        path: dir.clone(),
        source,
    })?;

    let normalized_tag = tag.map(|t| t.trim().to_ascii_lowercase());
    let mut entries = Vec::new();

    for entry_res in read_dir {
        let dir_entry = entry_res.map_err(|source| BaelError::Io {
            path: dir.clone(),
            source,
        })?;
        let path = dir_entry.path();
        if !path.is_file() {
            continue;
        }
        let is_md = path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case("md"));
        if !is_md {
            continue;
        }

        let raw = fs::read_to_string(&path).map_err(|source| BaelError::Io {
            path: path.clone(),
            source,
        })?;
        let parsed = parse_entry_markdown(&path, &raw)?;

        if let Some(filter_kind) = kind
            && parsed.kind != filter_kind
        {
            continue;
        }
        if let Some(filter_tag) = &normalized_tag
            && !filter_tag.is_empty()
            && !parsed
                .tags
                .iter()
                .any(|t| t.eq_ignore_ascii_case(filter_tag))
        {
            continue;
        }

        entries.push(parsed);
    }

    entries.sort_by(|a, b| b.updated.cmp(&a.updated).then_with(|| a.id.cmp(&b.id)));
    Ok(entries)
}

/// Persist a new shared memory entry to `<root>/.bael/memory/<id>.md`.
pub fn add_entry(root: &Path, new_entry: NewMemoryEntry) -> Result<MemoryEntry> {
    validate_root(root)?;

    let title = new_entry.title.trim().to_owned();
    if title.is_empty() {
        return Err(BaelError::Parse {
            path: ".bael/memory".to_owned(),
            message: "memory entry title cannot be empty".to_owned(),
        });
    }
    let body = new_entry.body.trim().to_owned();
    if body.is_empty() {
        return Err(BaelError::Parse {
            path: ".bael/memory".to_owned(),
            message: "memory entry body cannot be empty".to_owned(),
        });
    }

    let dir = memory_dir(root);
    fs::create_dir_all(&dir).map_err(|source| BaelError::Io {
        path: dir.clone(),
        source,
    })?;

    let id = match new_entry.id {
        Some(explicit) => explicit,
        None => unique_slug(&dir, &MemoryId::from_title_slug(&title)?)?,
    };

    let mut seen_tags = BTreeSet::new();
    let tags: Vec<String> = new_entry
        .tags
        .into_iter()
        .map(|t| t.trim().to_ascii_lowercase())
        .filter(|t| !t.is_empty() && seen_tags.insert(t.clone()))
        .collect();

    let mut seen_paths = BTreeSet::new();
    let paths: Vec<RepoPath> = new_entry
        .paths
        .into_iter()
        .filter(|p| seen_paths.insert(p.clone()))
        .collect();

    let author = new_entry
        .author
        .map(|a| a.trim().to_owned())
        .filter(|a| !a.is_empty());

    let now = now_utc_iso8601();
    let entry = MemoryEntry {
        id: id.clone(),
        title,
        kind: new_entry.kind,
        tags,
        paths,
        author,
        created: now.clone(),
        updated: now,
        body,
    };

    let file_path = dir.join(format!("{}.md", id.as_str()));
    let rendered = render_entry_markdown(&entry)?;
    fs::write(&file_path, rendered).map_err(|source| BaelError::Io {
        path: file_path,
        source,
    })?;

    Ok(entry)
}

/// Delete a shared memory entry by validated [`MemoryId`].
pub fn delete_entry(root: &Path, id: &MemoryId) -> Result<()> {
    validate_root(root)?;
    let file_path = memory_dir(root).join(format!("{}.md", id.as_str()));
    if !file_path.is_file() {
        return Err(BaelError::MemoryNotFound { id: id.to_string() });
    }
    fs::remove_file(&file_path).map_err(|source| BaelError::Io {
        path: file_path,
        source,
    })
}

fn unique_slug(dir: &Path, base: &MemoryId) -> Result<MemoryId> {
    if !dir.join(format!("{}.md", base.as_str())).exists() {
        return Ok(base.clone());
    }
    for n in 2usize..=9999 {
        let suffix = format!("-{n}");
        let max_prefix = 64usize.saturating_sub(suffix.len());
        let prefix = if base.as_str().len() > max_prefix {
            base.as_str()[..max_prefix].trim_end_matches('-')
        } else {
            base.as_str()
        };
        let candidate = MemoryId::parse(&format!("{prefix}{suffix}"))?;
        if !dir.join(format!("{}.md", candidate.as_str())).exists() {
            return Ok(candidate);
        }
    }
    Err(BaelError::Parse {
        path: dir.display().to_string(),
        message: format!("unable to allocate unique memory id for `{base}`"),
    })
}

fn render_entry_markdown(entry: &MemoryEntry) -> Result<String> {
    let fm = Frontmatter {
        id: entry.id.clone(),
        title: entry.title.clone(),
        kind: entry.kind,
        tags: entry.tags.clone(),
        paths: entry.paths.clone(),
        author: entry.author.clone(),
        created: entry.created.clone(),
        updated: entry.updated.clone(),
    };
    let toml_str = toml::to_string_pretty(&fm).map_err(|err| BaelError::Parse {
        path: format!(".bael/memory/{}.md", entry.id),
        message: format!("failed to serialize TOML frontmatter: {err}"),
    })?;

    Ok(format!("+++\n{toml_str}+++\n\n{}\n", entry.body.trim()))
}

fn parse_entry_markdown(path: &Path, raw: &str) -> Result<MemoryEntry> {
    let normalized = raw.replace("\r\n", "\n");
    let Some(rest) = normalized.strip_prefix("+++\n") else {
        return Err(BaelError::Parse {
            path: path.display().to_string(),
            message: "expected TOML frontmatter starting with `+++`".to_owned(),
        });
    };

    let Some((toml_block, body_raw)) = rest
        .split_once("\n+++\n")
        .or_else(|| rest.strip_suffix("\n+++").map(|head| (head, "")))
    else {
        return Err(BaelError::Parse {
            path: path.display().to_string(),
            message: "missing closing `+++` TOML frontmatter delimiter".to_owned(),
        });
    };

    let fm: Frontmatter = toml::from_str(toml_block).map_err(|err| BaelError::Parse {
        path: path.display().to_string(),
        message: format!("invalid memory TOML frontmatter: {err}"),
    })?;

    Ok(MemoryEntry {
        id: fm.id,
        title: fm.title,
        kind: fm.kind,
        tags: fm.tags,
        paths: fm.paths,
        author: fm.author,
        created: fm.created,
        updated: fm.updated,
        body: body_raw.trim().to_owned(),
    })
}

/// Format current UTC wall-clock time as `YYYY-MM-DDTHH:MM:SSZ` without external crates.
fn now_utc_iso8601() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    let days = (secs / 86_400) as i64;
    let sod = secs % 86_400;
    let hour = sod / 3600;
    let minute = (sod % 3600) / 60;
    let second = sod % 60;

    // Howard Hinnant's civil-from-days algorithm (exact proleptic Gregorian calendar).
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if month <= 2 { y + 1 } else { y };

    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
}
