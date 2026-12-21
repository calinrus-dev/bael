use std::collections::BTreeSet;

use bael_model::{
    BaelConfig, BaelError, ExportMode, FileEntry, FileRole, PackRequest, RepoPath, Result,
    TokenBudget,
};
use globset::{Glob, GlobSet, GlobSetBuilder};

/// Resolved filter and export parameters after merging any referenced preset.
#[derive(Debug, Clone)]
pub(crate) struct ResolvedSpec {
    pub path_prefixes: Vec<RepoPath>,
    pub globs: Option<GlobSet>,
    pub roles: BTreeSet<FileRole>,
    pub mode: ExportMode,
    pub budget: Option<TokenBudget>,
    pub include_toc: bool,
    pub diff_base: Option<String>,
    pub max_depth: Option<usize>,
}

impl ResolvedSpec {
    pub(crate) fn from_request(req: &PackRequest, config: &BaelConfig) -> Result<Self> {
        let mut raw_paths = Vec::new();
        let mut raw_globs = Vec::new();
        let mut roles: BTreeSet<FileRole> = BTreeSet::new();
        let mut mode = req.mode;
        let mut budget = req.budget;
        let mut include_toc = req.include_toc;

        if let Some(preset_name) = &req.preset {
            let preset = config
                .presets
                .iter()
                .find(|p| &p.name == preset_name)
                .ok_or_else(|| BaelError::PresetNotFound {
                    name: preset_name.as_str().to_owned(),
                })?;

            raw_paths.extend(preset.paths.iter().cloned());
            raw_globs.extend(preset.globs.iter().cloned());
            roles.extend(preset.roles.iter().copied());
            if req.mode == ExportMode::Full && preset.mode != ExportMode::Full {
                mode = preset.mode;
            }
            if budget.is_none() {
                budget = preset.budget;
            }
            if !include_toc {
                include_toc = preset.include_toc;
            }
        }

        // Explicit request filters override or extend preset filters.
        if !req.paths.is_empty() {
            raw_paths = req.paths.clone();
        }
        if !req.globs.is_empty() {
            raw_globs = req.globs.clone();
        }
        if !req.roles.is_empty() {
            roles = req.roles.iter().copied().collect();
        }

        let path_prefixes = raw_paths
            .iter()
            .map(|p| RepoPath::parse(p))
            .collect::<Result<Vec<_>>>()?;

        let globs = if raw_globs.is_empty() {
            None
        } else {
            let mut builder = GlobSetBuilder::new();
            for pattern in &raw_globs {
                let glob = Glob::new(pattern).map_err(|err| BaelError::InvalidGlob {
                    pattern: pattern.clone(),
                    message: err.to_string(),
                })?;
                builder.add(glob);
            }
            let set = builder.build().map_err(|err| BaelError::InvalidGlob {
                pattern: raw_globs.join(", "),
                message: err.to_string(),
            })?;
            Some(set)
        };

        Ok(Self {
            path_prefixes,
            globs,
            roles,
            mode,
            budget,
            include_toc,
            diff_base: req.diff_base.clone(),
            max_depth: req.max_depth,
        })
    }

    pub(crate) fn matches_path_and_role(&self, path: &RepoPath, role: FileRole) -> bool {
        if let Some(max_depth) = self.max_depth
            && path.depth() > max_depth
        {
            return false;
        }

        if !self.roles.is_empty() && !self.roles.contains(&role) {
            return false;
        }

        if !self.path_prefixes.is_empty()
            && !self
                .path_prefixes
                .iter()
                .any(|prefix| path.matches_prefix(prefix))
        {
            return false;
        }

        if let Some(globs) = &self.globs
            && !globs.is_match(path.as_str())
        {
            return false;
        }

        true
    }

    pub(crate) fn filter_entries<'a>(&self, entries: &'a [FileEntry]) -> Vec<&'a FileEntry> {
        entries
            .iter()
            .filter(|e| self.matches_path_and_role(&e.path, e.role))
            .collect()
    }
}
