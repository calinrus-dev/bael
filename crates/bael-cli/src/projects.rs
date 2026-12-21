use std::fs;
use std::path::{Path, PathBuf};

use bael_model::{BaelError, ProjectRecord, Result};
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};

use crate::cli::{ProjectsAction, ProjectsCmd};

#[derive(Debug, Default, Serialize, Deserialize)]
struct ProjectRegistry {
    #[serde(default)]
    projects: Vec<ProjectRecord>,
}

pub fn run_projects(cmd: ProjectsCmd) -> Result<()> {
    let action = cmd.action.unwrap_or(ProjectsAction::List { json: false });
    match action {
        ProjectsAction::Add { path, name } => add_project(&path, name),
        ProjectsAction::List { json } => list_projects(json),
        ProjectsAction::Remove { target } => remove_project(&target),
    }
}

fn registry_path() -> Result<PathBuf> {
    if let Ok(override_dir) = std::env::var("BAEL_CONFIG_DIR")
        && !override_dir.is_empty()
    {
        return Ok(PathBuf::from(override_dir).join("projects.toml"));
    }

    let dirs = ProjectDirs::from("dev", "calinrus", "bael").ok_or_else(|| BaelError::Io {
        path: PathBuf::from("projects.toml"),
        source: std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "could not determine OS configuration directory",
        ),
    })?;
    Ok(dirs.config_dir().join("projects.toml"))
}

fn load_registry(path: &Path) -> Result<ProjectRegistry> {
    if !path.exists() {
        return Ok(ProjectRegistry::default());
    }
    let raw = fs::read_to_string(path).map_err(|source| BaelError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    toml::from_str(&raw).map_err(|err| BaelError::ConfigParse {
        path: path.to_path_buf(),
        message: err.to_string(),
    })
}

fn save_registry(path: &Path, registry: &ProjectRegistry) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|source| BaelError::Io {
            path: parent.to_path_buf(),
            source,
        })?;
    }
    let encoded = toml::to_string_pretty(registry).map_err(|err| BaelError::ConfigParse {
        path: path.to_path_buf(),
        message: err.to_string(),
    })?;
    fs::write(path, encoded).map_err(|source| BaelError::Io {
        path: path.to_path_buf(),
        source,
    })
}

fn add_project(raw_path: &Path, custom_name: Option<String>) -> Result<()> {
    if !raw_path.exists() {
        return Err(BaelError::RootNotFound {
            path: raw_path.to_path_buf(),
        });
    }
    if !raw_path.is_dir() {
        return Err(BaelError::NotADirectory {
            path: raw_path.to_path_buf(),
        });
    }

    let canonical = fs::canonicalize(raw_path).map_err(|source| BaelError::Io {
        path: raw_path.to_path_buf(),
        source,
    })?;

    let name = match custom_name {
        Some(n) if !n.trim().is_empty() => n.trim().to_owned(),
        _ => canonical
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("project")
            .to_owned(),
    };

    let reg_path = registry_path()?;
    let mut registry = load_registry(&reg_path)?;

    if let Some(existing) = registry
        .projects
        .iter_mut()
        .find(|p| p.path == canonical || p.name == name)
    {
        existing.name = name.clone();
        existing.path = canonical.clone();
    } else {
        registry.projects.push(ProjectRecord {
            name: name.clone(),
            path: canonical.clone(),
        });
    }

    registry.projects.sort_by(|a, b| a.name.cmp(&b.name));
    save_registry(&reg_path, &registry)?;
    println!("Added project `{name}` -> {}", canonical.display());
    Ok(())
}

fn list_projects(json: bool) -> Result<()> {
    let reg_path = registry_path()?;
    let registry = load_registry(&reg_path)?;

    if json {
        let encoded = serde_json::to_string_pretty(&registry.projects).map_err(|err| {
            BaelError::Protocol {
                code: -32603,
                message: err.to_string(),
            }
        })?;
        println!("{encoded}");
        return Ok(());
    }

    if registry.projects.is_empty() {
        println!("No projects registered. Run `bael projects add <path>` to register one.");
        return Ok(());
    }

    for project in &registry.projects {
        let exists = if project.path.is_dir() {
            "ok"
        } else {
            "missing"
        };
        println!(
            "{:<20} [{:<7}] {}",
            project.name,
            exists,
            project.path.display()
        );
    }
    Ok(())
}

fn remove_project(target: &str) -> Result<()> {
    let reg_path = registry_path()?;
    let mut registry = load_registry(&reg_path)?;

    let target_canonical = fs::canonicalize(target).ok();
    let before = registry.projects.len();
    registry.projects.retain(|p| {
        p.name != target
            && p.path.to_string_lossy() != target
            && target_canonical.as_ref() != Some(&p.path)
    });

    if registry.projects.len() == before {
        return Err(BaelError::RootNotFound {
            path: PathBuf::from(target),
        });
    }

    save_registry(&reg_path, &registry)?;
    println!("Removed project `{target}`");
    Ok(())
}
