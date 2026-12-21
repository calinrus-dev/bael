use std::collections::BTreeMap;

use bael_model::{FileEntry, ImportKind, Language, RawImport, RepoPath};

const MOJO_SEARCH_ROOTS: &[&str] = &["", "packages", "src", "modules", "sdk", "runtime"];
const PYTHON_SEARCH_ROOTS: &[&str] = &["", "src", "packages", "scripts"];
const C_SEARCH_ROOTS: &[&str] = &["", "include", "src", "pal", "runtime", "deps"];
const SHADER_SEARCH_ROOTS: &[&str] = &["", "shaders", "src/shaders"];

/// Fast deterministic lookup index over all scanned [`RepoPath`]s.
pub(crate) struct PathIndex {
    by_path: BTreeMap<String, usize>,
    paths: Vec<RepoPath>,
    by_file_name: BTreeMap<String, Vec<usize>>,
}

impl PathIndex {
    pub(crate) fn from_entries(entries: &[FileEntry]) -> Self {
        let mut by_path = BTreeMap::new();
        let mut paths = Vec::with_capacity(entries.len());
        let mut by_file_name: BTreeMap<String, Vec<usize>> = BTreeMap::new();

        for (idx, entry) in entries.iter().enumerate() {
            by_path.insert(entry.path.as_str().to_owned(), idx);
            by_file_name
                .entry(entry.path.file_name().to_owned())
                .or_default()
                .push(idx);
            paths.push(entry.path.clone());
        }

        Self {
            by_path,
            paths,
            by_file_name,
        }
    }

    pub(crate) fn index_of(&self, path: &RepoPath) -> Option<usize> {
        self.by_path.get(path.as_str()).copied()
    }

    fn lookup(&self, candidate: &str) -> Option<RepoPath> {
        let normalized = normalize_rel_candidate(candidate)?;
        let idx = *self.by_path.get(&normalized)?;
        Some(self.paths[idx].clone())
    }

    pub(crate) fn resolve(
        &self,
        from: &RepoPath,
        language: Language,
        import: &RawImport,
    ) -> Option<RepoPath> {
        match language {
            Language::Mojo => self.resolve_mojo(from, import),
            Language::Rust => self.resolve_rust(from, import),
            Language::C | Language::Cpp => self.resolve_c_cpp(from, import),
            Language::Slang | Language::Glsl | Language::Hlsl | Language::Wgsl => {
                self.resolve_shader(from, import)
            }
            Language::Python => self.resolve_python(from, import),
            Language::TypeScript | Language::JavaScript => self.resolve_ts_js(from, import),
            _ => None,
        }
    }

    fn resolve_mojo(&self, from: &RepoPath, import: &RawImport) -> Option<RepoPath> {
        let spec = import.specifier.trim();
        if spec.is_empty()
            || spec.starts_with("std.")
            || spec == "std"
            || spec.starts_with("builtin.")
            || spec.starts_with("testing.")
            || spec.starts_with("sys.")
        {
            return None;
        }

        if spec.starts_with('.') {
            let dots = spec.bytes().take_while(|&b| b == b'.').count();
            let rest = &spec[dots..];
            let base = ascend_dir(from.parent(), dots.saturating_sub(1))?;
            let rel_mod = rest.replace('.', "/");
            let joined = join_parts(&base, &rel_mod);
            return self.try_mojo_module(&joined);
        }

        let mod_path = spec.replace('.', "/");
        for root in MOJO_SEARCH_ROOTS {
            let joined = join_parts(root, &mod_path);
            if let Some(found) = self.try_mojo_module(&joined) {
                return Some(found);
            }
        }
        // Fallback: try dropping trailing symbol segment if `from pkg.mod import ...` had an item.
        if let Some((parent_mod, _)) = mod_path.rsplit_once('/') {
            for root in MOJO_SEARCH_ROOTS {
                let joined = join_parts(root, parent_mod);
                if let Some(found) = self.try_mojo_module(&joined) {
                    return Some(found);
                }
            }
        }
        None
    }

    fn try_mojo_module(&self, base: &str) -> Option<RepoPath> {
        if base.is_empty() {
            return None;
        }
        for candidate in [
            format!("{base}.mojo"),
            format!("{base}.🔥"),
            format!("{base}/__init__.mojo"),
            format!("{base}/__init__.🔥"),
        ] {
            if let Some(found) = self.lookup(&candidate) {
                return Some(found);
            }
        }
        None
    }

    fn resolve_rust(&self, from: &RepoPath, import: &RawImport) -> Option<RepoPath> {
        let spec = import.specifier.trim();
        let parent = from.parent();

        if import.kind == ImportKind::RustMod {
            for candidate in [
                join_parts(parent, &format!("{spec}.rs")),
                join_parts(parent, &format!("{spec}/mod.rs")),
            ] {
                if let Some(found) = self.lookup(&candidate) {
                    return Some(found);
                }
            }
            if let Some(stem) = file_stem(from.file_name())
                && stem != "lib"
                && stem != "main"
                && stem != "mod"
            {
                let nested = join_parts(parent, &format!("{stem}/{spec}.rs"));
                if let Some(found) = self.lookup(&nested) {
                    return Some(found);
                }
            }
            return None;
        }

        if let Some(rest) = spec.strip_prefix("crate::") {
            let crate_src = find_rust_crate_src(from);
            return self.try_rust_path_prefixes(&crate_src, rest);
        }

        if let Some(rest) = spec.strip_prefix("self::") {
            return self.try_rust_path_prefixes(parent, rest);
        }

        if spec.starts_with("super::") {
            let mut rest = spec;
            let mut ups = 0usize;
            while let Some(next) = rest.strip_prefix("super::") {
                ups += 1;
                rest = next;
            }
            let base = ascend_dir(parent, ups)?;
            return self.try_rust_path_prefixes(&base, rest);
        }

        // Cross-crate workspace reference like `bael_model::RepoPath` -> `crates/bael-model/src/lib.rs`
        let mut segs = spec.split("::");
        let first = segs.next()?;
        let dashed = first.replace('_', "-");
        for prefix in [
            format!("crates/{dashed}/src"),
            format!("crates/{first}/src"),
        ] {
            let remaining: Vec<&str> = segs.clone().collect();
            if !remaining.is_empty()
                && let Some(found) = self.try_rust_path_prefixes(&prefix, &remaining.join("::"))
            {
                return Some(found);
            }
            if let Some(found) = self.lookup(&format!("{prefix}/lib.rs")) {
                return Some(found);
            }
        }

        None
    }

    fn try_rust_path_prefixes(&self, base_dir: &str, rust_path: &str) -> Option<RepoPath> {
        let parts: Vec<&str> = rust_path.split("::").filter(|s| !s.is_empty()).collect();
        for len in (1..=parts.len()).rev() {
            let rel = parts[..len].join("/");
            for candidate in [
                join_parts(base_dir, &format!("{rel}.rs")),
                join_parts(base_dir, &format!("{rel}/mod.rs")),
            ] {
                if let Some(found) = self.lookup(&candidate) {
                    return Some(found);
                }
            }
        }
        None
    }

    fn resolve_c_cpp(&self, from: &RepoPath, import: &RawImport) -> Option<RepoPath> {
        if import.kind == ImportKind::IncludeSystem {
            // Only resolve system-angle includes if an exact repo path matches.
            let spec = import.specifier.replace('\\', "/");
            for root in C_SEARCH_ROOTS {
                if let Some(found) = self.lookup(&join_parts(root, &spec)) {
                    return Some(found);
                }
            }
            return None;
        }

        let spec = import.specifier.replace('\\', "/");
        if let Some(found) = self.lookup(&join_parts(from.parent(), &spec)) {
            return Some(found);
        }

        for root in C_SEARCH_ROOTS {
            if let Some(found) = self.lookup(&join_parts(root, &spec)) {
                return Some(found);
            }
        }

        // Unique suffix / basename fallback for nested include dirs.
        let suffix = format!("/{spec}");
        let mut suffix_matches = self
            .paths
            .iter()
            .filter(|p| p.as_str() == spec || p.as_str().ends_with(&suffix));
        if let Some(first) = suffix_matches.next()
            && suffix_matches.next().is_none()
        {
            return Some(first.clone());
        }

        let base_name = spec.rsplit('/').next().unwrap_or(&spec);
        if let Some(indices) = self.by_file_name.get(base_name)
            && indices.len() == 1
        {
            return Some(self.paths[indices[0]].clone());
        }

        None
    }

    fn resolve_shader(&self, from: &RepoPath, import: &RawImport) -> Option<RepoPath> {
        let spec = import.specifier.replace('\\', "/");
        if matches!(
            import.kind,
            ImportKind::IncludeLocal | ImportKind::IncludeSystem
        ) {
            if let Some(found) = self.lookup(&join_parts(from.parent(), &spec)) {
                return Some(found);
            }
            for root in SHADER_SEARCH_ROOTS {
                if let Some(found) = self.lookup(&join_parts(root, &spec)) {
                    return Some(found);
                }
            }
            return None;
        }

        // Slang module import: `import lighting.brdf;` -> `lighting/brdf.slang`
        let rel = spec.replace('.', "/");
        for base in [from.parent(), "shaders", ""] {
            for ext in ["slang", "hlsl", "hlsli", "glsl", "wgsl"] {
                if let Some(found) = self.lookup(&join_parts(base, &format!("{rel}.{ext}"))) {
                    return Some(found);
                }
            }
        }
        None
    }

    fn resolve_python(&self, from: &RepoPath, import: &RawImport) -> Option<RepoPath> {
        let spec = import.specifier.trim();
        if spec.is_empty() {
            return None;
        }

        if spec.starts_with('.') {
            let dots = spec.bytes().take_while(|&b| b == b'.').count();
            let rest = &spec[dots..];
            let base = ascend_dir(from.parent(), dots.saturating_sub(1))?;
            let rel = rest.replace('.', "/");
            let joined = join_parts(&base, &rel);
            return self.try_python_module(&joined);
        }

        let mod_path = spec.replace('.', "/");
        for root in PYTHON_SEARCH_ROOTS {
            let joined = join_parts(root, &mod_path);
            if let Some(found) = self.try_python_module(&joined) {
                return Some(found);
            }
        }
        None
    }

    fn try_python_module(&self, base: &str) -> Option<RepoPath> {
        if base.is_empty() {
            return None;
        }
        for candidate in [
            format!("{base}.py"),
            format!("{base}.pyi"),
            format!("{base}/__init__.py"),
        ] {
            if let Some(found) = self.lookup(&candidate) {
                return Some(found);
            }
        }
        None
    }

    fn resolve_ts_js(&self, from: &RepoPath, import: &RawImport) -> Option<RepoPath> {
        let spec = import.specifier.trim();
        let raw_base = if spec.starts_with('.') {
            join_parts(from.parent(), spec)
        } else {
            let rest = spec.strip_prefix("@/")?;
            join_parts("src", rest)
        };

        let mut candidates = vec![raw_base.clone()];
        // ESM TypeScript imports often write `./foo.js` pointing to `./foo.ts`.
        let stripped = raw_base
            .strip_suffix(".js")
            .or_else(|| raw_base.strip_suffix(".jsx"))
            .or_else(|| raw_base.strip_suffix(".mjs"))
            .unwrap_or(&raw_base);

        for ext in [
            ".ts",
            ".tsx",
            ".mts",
            ".js",
            ".jsx",
            ".mjs",
            "/index.ts",
            "/index.tsx",
            "/index.js",
            "/index.jsx",
        ] {
            candidates.push(format!("{stripped}{ext}"));
        }

        for candidate in candidates {
            if let Some(found) = self.lookup(&candidate) {
                return Some(found);
            }
        }
        None
    }
}

fn find_rust_crate_src(from: &RepoPath) -> String {
    let s = from.as_str();
    if let Some(pos) = s.rfind("/src/") {
        return s[..pos + 4].to_owned();
    }
    if s.starts_with("src/") {
        return "src".to_owned();
    }
    from.parent().to_owned()
}

fn file_stem(file_name: &str) -> Option<&str> {
    file_name.rsplit_once('.').map(|(stem, _)| stem)
}

fn ascend_dir(dir: &str, levels: usize) -> Option<String> {
    let mut parts: Vec<&str> = if dir.is_empty() {
        Vec::new()
    } else {
        dir.split('/').collect()
    };
    if levels > parts.len() {
        return None;
    }
    parts.truncate(parts.len() - levels);
    Some(parts.join("/"))
}

fn join_parts(a: &str, b: &str) -> String {
    if a.is_empty() {
        b.to_owned()
    } else if b.is_empty() {
        a.to_owned()
    } else {
        format!("{a}/{b}")
    }
}

fn normalize_rel_candidate(raw: &str) -> Option<String> {
    let replaced = raw.replace('\\', "/");
    let mut stack: Vec<&str> = Vec::new();
    for seg in replaced.split('/') {
        match seg {
            "" | "." => continue,
            ".." => {
                stack.pop()?;
            }
            other => stack.push(other),
        }
    }
    if stack.is_empty() {
        None
    } else {
        Some(stack.join("/"))
    }
}
