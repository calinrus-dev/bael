use std::fs;
use std::path::Path;

use bael_model::{BaelConfig, BaelError, Result};

/// Relative path to the repository Bael configuration file.
pub const CONFIG_REL_PATH: &str = ".bael/config.toml";

/// Load `.bael/config.toml` from `root`.
///
/// Returns [`BaelConfig::default`] when the file does not exist. Returns a typed
/// [`BaelError::ConfigParse`] if the file exists but cannot be parsed or fails
/// domain validation.
pub fn load_config(root: &Path) -> Result<BaelConfig> {
    let config_path = root.join(CONFIG_REL_PATH);
    if !config_path.exists() {
        return Ok(BaelConfig::default());
    }

    let raw = fs::read_to_string(&config_path).map_err(|source| BaelError::Io {
        path: config_path.clone(),
        source,
    })?;

    toml::from_str::<BaelConfig>(&raw).map_err(|err| BaelError::ConfigParse {
        path: config_path,
        message: err.to_string(),
    })
}
