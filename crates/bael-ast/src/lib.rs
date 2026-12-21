//! Multi-language AST analysis, structural outlines, symbol slicing, import
//! extraction, and signature-only skeleton compression for Bael.
//!
//! Uses `tree-sitter` for Rust, C, C++, Python, and TypeScript/JavaScript, and
//! dedicated indent/brace-aware structural scanners for Mojo 1.3, Vulkan
//! shaders (Slang, GLSL, HLSL, WGSL), and Markdown.

mod markdown;
mod mojo;
mod shader;
mod ts_c_cpp;
mod ts_common;
mod ts_python;
mod ts_rust;
mod ts_typescript;

use std::fmt::Write;

use bael_model::{
    BaelError, FileOutline, Language, RawImport, RepoPath, Result, Symbol, SymbolId, SymbolSlice,
};

/// Extract a deterministic structural symbol outline for a source file.
pub fn outline_file(path: &RepoPath, language: Language, source: &str) -> FileOutline {
    let normalized = normalize_newlines(source);
    let total_lines = count_lines(&normalized);
    let symbols = match language {
        Language::Rust => ts_rust::extract_symbols(&normalized),
        Language::C => ts_c_cpp::extract_symbols(&normalized, false),
        Language::Cpp => ts_c_cpp::extract_symbols(&normalized, true),
        Language::Python => ts_python::extract_symbols(&normalized),
        Language::TypeScript | Language::JavaScript => {
            ts_typescript::extract_symbols(path, &normalized)
        }
        Language::Mojo => mojo::extract_symbols(&normalized),
        Language::Slang | Language::Glsl | Language::Hlsl | Language::Wgsl => {
            shader::extract_symbols(&normalized, language)
        }
        Language::Markdown => markdown::extract_symbols(&normalized),
        _ => Vec::new(),
    };

    FileOutline {
        path: path.clone(),
        language,
        total_lines,
        symbols,
    }
}

/// Extract exact 1-based line-numbered source snippets for symbols matching `query`.
///
/// Matching priority:
/// 1. Exact `qualified_name` match
/// 2. Exact `name` match or `::name` / `.name` suffix match
/// 3. Case-insensitive exact `qualified_name` or `name` match
pub fn slice_symbol(
    path: &RepoPath,
    language: Language,
    source: &str,
    query: &SymbolId,
) -> Result<Vec<SymbolSlice>> {
    let normalized = normalize_newlines(source);
    let outline = outline_file(path, language, &normalized);
    let q = query.as_str();

    let mut matched: Vec<Symbol> = outline
        .symbols
        .iter()
        .filter(|sym| sym.qualified_name == q)
        .cloned()
        .collect();

    if matched.is_empty() {
        let colon_suffix = format!("::{q}");
        let dot_suffix = format!(".{q}");
        matched = outline
            .symbols
            .iter()
            .filter(|sym| {
                sym.name == q
                    || sym.qualified_name.ends_with(&colon_suffix)
                    || sym.qualified_name.ends_with(&dot_suffix)
            })
            .cloned()
            .collect();
    }

    if matched.is_empty() {
        let lower = q.to_ascii_lowercase();
        matched = outline
            .symbols
            .iter()
            .filter(|sym| {
                sym.qualified_name.to_ascii_lowercase() == lower
                    || sym.name.to_ascii_lowercase() == lower
            })
            .cloned()
            .collect();
    }

    if matched.is_empty() {
        return Err(BaelError::SymbolNotFound {
            file: path.to_string(),
            symbol: q.to_owned(),
        });
    }

    let lines: Vec<&str> = normalized.lines().collect();
    let mut slices = Vec::with_capacity(matched.len());
    for sym in matched {
        let code = format_numbered_slice(&lines, sym.range.start(), sym.range.end());
        slices.push(SymbolSlice {
            path: path.clone(),
            language,
            symbol: sym,
            code,
        });
    }

    Ok(slices)
}

/// Produce a signature-only skeleton view of a source file with function/method
/// bodies collapsed (`{ /* ... */ }` or `...`) while preserving imports and types.
pub fn skeleton_file(path: &RepoPath, language: Language, source: &str) -> String {
    let normalized = normalize_newlines(source);
    match language {
        Language::Rust => ts_rust::skeleton(&normalized),
        Language::C => ts_c_cpp::skeleton(&normalized, false),
        Language::Cpp => ts_c_cpp::skeleton(&normalized, true),
        Language::Python => ts_python::skeleton(&normalized),
        Language::TypeScript | Language::JavaScript => ts_typescript::skeleton(path, &normalized),
        Language::Mojo => mojo::skeleton(&normalized),
        Language::Slang | Language::Glsl | Language::Hlsl | Language::Wgsl => {
            shader::skeleton(&normalized, language)
        }
        Language::Markdown => markdown::skeleton(&normalized),
        _ => normalized,
    }
}

/// Extract module, header, and package import directives with 1-based line numbers.
pub fn extract_imports(path: &RepoPath, language: Language, source: &str) -> Vec<RawImport> {
    let normalized = normalize_newlines(source);
    let mut imports = match language {
        Language::Rust => ts_rust::extract_imports(&normalized),
        Language::C => ts_c_cpp::extract_imports(&normalized, false),
        Language::Cpp => ts_c_cpp::extract_imports(&normalized, true),
        Language::Python => ts_python::extract_imports(&normalized),
        Language::TypeScript | Language::JavaScript => {
            ts_typescript::extract_imports(path, &normalized)
        }
        Language::Mojo => mojo::extract_imports(&normalized),
        Language::Slang | Language::Glsl | Language::Hlsl | Language::Wgsl => {
            shader::extract_imports(&normalized, language)
        }
        _ => Vec::new(),
    };
    imports.sort();
    imports.dedup();
    imports
}

pub(crate) fn normalize_newlines(source: &str) -> String {
    if source.contains("\r\n") {
        source.replace("\r\n", "\n")
    } else {
        source.to_owned()
    }
}

pub(crate) fn count_lines(text: &str) -> usize {
    if text.is_empty() {
        0
    } else {
        text.lines().count()
    }
}

fn format_numbered_slice(lines: &[&str], start: usize, end: usize) -> String {
    let start_idx = start.saturating_sub(1).min(lines.len());
    let end_idx = end.min(lines.len());
    let width = end_idx.max(1).to_string().len().max(3);
    let mut out = String::new();
    for (offset, line) in lines[start_idx..end_idx].iter().enumerate() {
        let line_no = start_idx + offset + 1;
        let _ = writeln!(out, "{line_no:>width$} | {line}");
    }
    out
}
