use bael_model::{FileRole, Language, RepoPath};

const ASSET_EXTENSIONS: &[&str] = &[
    "png", "jpg", "jpeg", "webp", "gif", "bmp", "ico", "svg", "tiff", "avif", "woff", "woff2",
    "ttf", "otf", "eot", "wav", "ogg", "mp3", "flac", "mp4", "webm", "glb", "gltf", "fbx", "obj",
    "mtl", "bin", "spv", "pdf", "zip", "tar", "gz", "xz", "zst", "7z", "wasm", "dll", "so",
    "dylib", "exe", "lib", "a", "o", "pdb",
];

const CONFIG_FILENAMES: &[&str] = &[
    ".gitignore",
    ".gitattributes",
    ".gitmodules",
    ".editorconfig",
    ".dockerignore",
    ".npmrc",
    ".nvmrc",
    ".prettierrc",
    ".eslintrc",
    "cargo.toml",
    "cargo.lock",
    "pixi.toml",
    "pixi.lock",
    "rust-toolchain.toml",
    "package.json",
    "package-lock.json",
    "pnpm-lock.yaml",
    "tsconfig.json",
    "dockerfile",
    "docker-compose.yml",
    "docker-compose.yaml",
    "flake.nix",
    "flake.lock",
    "meson.build",
    "build.zig.zon",
];

const DOC_PREFIXES: &[&str] = &[
    "readme",
    "changelog",
    "license",
    "licence",
    "contributing",
    "agents",
    "roadmap",
    "security",
    "code_of_conduct",
    "notice",
];

/// Detect the programming, shader, markup, or config language of a [`RepoPath`].
pub fn detect_language(path: &RepoPath) -> Language {
    let name = path.file_name();
    let lower_name = name.to_ascii_lowercase();

    if lower_name == "cmakelists.txt" {
        return Language::CMake;
    }
    if lower_name == "makefile" || lower_name == "justfile" {
        return Language::Shell;
    }

    let Some(ext) = path.extension() else {
        return Language::Other;
    };

    if ext == "🔥" {
        return Language::Mojo;
    }

    match ext.to_ascii_lowercase().as_str() {
        "mojo" => Language::Mojo,
        "rs" => Language::Rust,
        "c" | "h" => Language::C,
        "cpp" | "cc" | "cxx" | "hpp" | "hh" | "hxx" | "ipp" | "inl" | "cu" | "cuh" => Language::Cpp,
        "slang" => Language::Slang,
        "glsl" | "vert" | "frag" | "comp" | "geom" | "tesc" | "tese" | "rgen" | "rmiss"
        | "rchit" | "rahit" | "mesh" | "task" => Language::Glsl,
        "hlsl" | "hlsli" | "fx" => Language::Hlsl,
        "wgsl" => Language::Wgsl,
        "py" | "pyi" => Language::Python,
        "ts" | "tsx" | "mts" | "cts" => Language::TypeScript,
        "js" | "jsx" | "mjs" | "cjs" => Language::JavaScript,
        "md" | "mdx" | "markdown" => Language::Markdown,
        "toml" => Language::Toml,
        "json" | "jsonc" => Language::Json,
        "yaml" | "yml" => Language::Yaml,
        "sh" | "bash" | "zsh" | "fish" | "ps1" | "psm1" | "bat" | "cmd" => Language::Shell,
        "cmake" => Language::CMake,
        _ => Language::Other,
    }
}

/// Classify a file into its high-level engineering [`FileRole`].
pub fn classify_role(path: &RepoPath, language: Language, is_binary: bool) -> FileRole {
    let ext_lower = path.extension().map(str::to_ascii_lowercase);
    if is_binary
        || ext_lower
            .as_deref()
            .is_some_and(|ext| ASSET_EXTENSIONS.contains(&ext))
    {
        return FileRole::Asset;
    }

    if language.is_shader() {
        return FileRole::Shader;
    }

    if is_test_path(path) {
        return FileRole::Test;
    }

    if is_doc_path(path, language) {
        return FileRole::Doc;
    }

    if is_config_path(path, language, ext_lower.as_deref()) {
        return FileRole::Config;
    }

    if is_script_path(path, language) {
        return FileRole::Script;
    }

    match language {
        Language::Mojo
        | Language::Rust
        | Language::C
        | Language::Cpp
        | Language::Python
        | Language::TypeScript
        | Language::JavaScript => FileRole::Code,
        Language::Other => FileRole::Config,
        Language::Slang
        | Language::Glsl
        | Language::Hlsl
        | Language::Wgsl
        | Language::Markdown
        | Language::Toml
        | Language::Json
        | Language::Yaml
        | Language::Shell
        | Language::CMake => unreachable_already_classified(language),
    }
}

fn unreachable_already_classified(language: Language) -> FileRole {
    match language {
        Language::Slang | Language::Glsl | Language::Hlsl | Language::Wgsl => FileRole::Shader,
        Language::Markdown => FileRole::Doc,
        Language::Shell => FileRole::Script,
        _ => FileRole::Config,
    }
}

fn is_test_path(path: &RepoPath) -> bool {
    let in_test_dir = path.segments().any(|seg| {
        matches!(
            seg.to_ascii_lowercase().as_str(),
            "tests" | "test" | "__tests__" | "spec" | "specs" | "benches"
        )
    });
    if in_test_dir {
        return true;
    }

    let name = path.file_name().to_ascii_lowercase();
    let stem = name.rsplit_once('.').map_or(name.as_str(), |(s, _)| s);

    stem.starts_with("test_")
        || stem.ends_with("_test")
        || stem.ends_with("_tests")
        || stem.ends_with(".test")
        || stem.ends_with(".spec")
        || stem.ends_with("_spec")
        || stem.ends_with("_bench")
}

fn is_doc_path(path: &RepoPath, language: Language) -> bool {
    if language == Language::Markdown {
        return true;
    }

    let in_docs_dir = path.segments().any(|seg| {
        matches!(
            seg.to_ascii_lowercase().as_str(),
            "docs" | "doc" | "documentation"
        )
    });
    if in_docs_dir {
        return true;
    }

    let lower = path.file_name().to_ascii_lowercase();
    if DOC_PREFIXES.iter().any(|prefix| {
        lower == *prefix
            || lower.starts_with(&format!("{prefix}."))
            || lower.starts_with(&format!("{prefix}-"))
    }) {
        return true;
    }

    matches!(
        path.extension().map(str::to_ascii_lowercase).as_deref(),
        Some("rst" | "adoc" | "org")
    )
}

fn is_config_path(path: &RepoPath, language: Language, ext_lower: Option<&str>) -> bool {
    if matches!(
        language,
        Language::Toml | Language::Json | Language::Yaml | Language::CMake
    ) {
        return true;
    }

    let lower = path.file_name().to_ascii_lowercase();
    if CONFIG_FILENAMES.contains(&lower.as_str()) || lower.starts_with(".env") {
        return true;
    }

    matches!(
        ext_lower,
        Some("ini" | "cfg" | "conf" | "lock" | "properties" | "plist" | "xml")
    )
}

fn is_script_path(path: &RepoPath, language: Language) -> bool {
    if language == Language::Shell {
        return true;
    }

    let in_scripts_dir = path.segments().any(|seg| {
        matches!(
            seg.to_ascii_lowercase().as_str(),
            "scripts" | "script" | "tools"
        )
    });
    in_scripts_dir
        && matches!(
            language,
            Language::Python | Language::JavaScript | Language::TypeScript | Language::Shell
        )
}
