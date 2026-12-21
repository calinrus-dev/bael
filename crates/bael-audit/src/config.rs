use std::fs;
use std::path::{Path, PathBuf};

use bael_model::{AuditConfig, BaelError, LayerRule, Result};
use globset::{Glob, GlobMatcher};

/// Loaded and compiled audit rules ready for deterministic evaluation.
pub struct CompiledAuditRules {
    pub config: AuditConfig,
    pub source_label: String,
    pub(crate) layer_rules: Vec<CompiledLayerRule>,
}

pub(crate) struct CompiledLayerRule {
    pub(crate) from: GlobMatcher,
    pub(crate) forbid_to: GlobMatcher,
    pub(crate) from_raw: String,
    pub(crate) forbid_to_raw: String,
    pub(crate) reason: String,
}

/// Load `.bael/rules.toml` (or an explicit `rules_path`) and compile all glob rules.
pub fn load_rules(root: &Path, rules_path: Option<&Path>) -> Result<CompiledAuditRules> {
    let (config, source_label) = match rules_path {
        Some(custom) => {
            let resolved = if custom.is_absolute() {
                custom.to_path_buf()
            } else {
                root.join(custom)
            };
            let cfg = read_rules_file(&resolved)?;
            (cfg, resolved.display().to_string())
        }
        None => {
            let default_path = root.join(".bael").join("rules.toml");
            if default_path.is_file() {
                let cfg = read_rules_file(&default_path)?;
                (cfg, ".bael/rules.toml".to_owned())
            } else {
                (AuditConfig::default(), "defaults".to_owned())
            }
        }
    };

    compile_rules(config, source_label)
}

pub fn compile_rules(config: AuditConfig, source_label: String) -> Result<CompiledAuditRules> {
    let mut compiled = Vec::with_capacity(config.layer_rules.len());
    for rule in &config.layer_rules {
        compiled.push(compile_layer_rule(rule)?);
    }
    Ok(CompiledAuditRules {
        config,
        source_label,
        layer_rules: compiled,
    })
}

fn read_rules_file(path: &PathBuf) -> Result<AuditConfig> {
    let raw = fs::read_to_string(path).map_err(|source| BaelError::Io {
        path: path.clone(),
        source,
    })?;
    toml::from_str(&raw).map_err(|err| BaelError::ConfigParse {
        path: path.clone(),
        message: err.to_string(),
    })
}

fn compile_layer_rule(rule: &LayerRule) -> Result<CompiledLayerRule> {
    let from = Glob::new(&rule.from)
        .map_err(|err| BaelError::InvalidGlob {
            pattern: rule.from.clone(),
            message: err.to_string(),
        })?
        .compile_matcher();
    let forbid_to = Glob::new(&rule.forbid_to)
        .map_err(|err| BaelError::InvalidGlob {
            pattern: rule.forbid_to.clone(),
            message: err.to_string(),
        })?
        .compile_matcher();

    Ok(CompiledLayerRule {
        from,
        forbid_to,
        from_raw: rule.from.clone(),
        forbid_to_raw: rule.forbid_to.clone(),
        reason: rule.reason.clone(),
    })
}
