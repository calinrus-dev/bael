# Standalone Crates Guide

Every crate in `crates/` is designed to be consumed independently without pulling Tauri, CLI, or MCP dependencies.

## `bael-model`

Zero-IO domain types, validated value objects, error taxonomy (`BaelError`), and `schemars`-annotated DTOs.

- **Key types:** `RepoPath`, `TokenBudget`, `LineRange`, `PresetName`, `SymbolId`, `AuditRule`, `Language`, `FileRole`, `ExportMode`, `FileOutline`, `Symbol`, `SymbolSlice`, `RawImport`, `DependencyGraph`, `ImpactReport`, `AuditConfig`, `AuditReport`.
- **Dependencies:** `serde`, `schemars`, `thiserror`.

## `bael-scan`

Parallel `.gitignore`-respecting scanner and repository analyzer.

- **Key APIs:** `scan_repo`, `scan_repo_with_options`, `build_stats`, `build_overview`, `detect_language`, `classify_role`, `estimate_tokens`.
- **Dependencies:** `bael-model`, `ignore`, `rayon`.

## `bael-ast`

Multi-language AST analysis, structural outlines, exact symbol slicing, import extraction, and signature-only skeleton compression.

- **Backends:** `tree-sitter` for Rust, C, C++, Python, and TypeScript/JavaScript; dedicated indent/brace-aware structural scanners for **Mojo 1.3** (`.mojo`, `.🔥`), **Vulkan Shaders** (Slang, GLSL, HLSL, WGSL), and **Markdown**.
- **Key APIs:** `outline_file`, `slice_symbol`, `skeleton_file`, `extract_imports`.
- **Dependencies:** `bael-model`, `tree-sitter`, `tree-sitter-rust`, `tree-sitter-c`, `tree-sitter-cpp`, `tree-sitter-python`, `tree-sitter-typescript`.

## `bael-graph`

Intra-repository dependency DAG builder, Tarjan SCC cycle detector, orphan module detector, and reverse-dependency blast radius engine.

- **Key APIs:** `build_graph(root, &scan) -> Result<DependencyGraph>`, `impact(&graph, &target, max_depth) -> Result<ImpactReport>`.
- **Dependencies:** `bael-model`, `bael-scan`, `bael-ast`.

## `bael-audit`

Real engineering audit engine loading optional `.bael/rules.toml` (falling back to `warn_file_lines = 500`, `max_file_lines = 800`, `max_function_lines = 120`).

- **Checks:** file length hotspots, oversized functions via `bael-ast`, dependency cycles and `[[layer_rules]]` boundary violations via `bael-graph`, and `TODO`/`FIXME`/`HACK`/`XXX` comment markers with exact `path:line`.
- **Key APIs:** `audit_repo`, `audit_scan`, `load_rules`, `compile_rules`.
- **Dependencies:** `bael-model`, `bael-scan`, `bael-graph`, `bael-ast`, `globset`, `toml`.

## `bael-pack`

Deterministic Markdown (`full`, `skeleton`, `tree`, `diff`) context exporter with preset loading and optional clipboard & AST skeleton support.

- **Default features:** `clipboard` (`arboard`), `ast-skeleton` (`bael-ast`).
- **Lean build:** `cargo test -p bael-pack --no-default-features` compiles and passes with **zero** `tree-sitter` or `arboard` dependencies; invoking `ExportMode::Skeleton` without `ast-skeleton` returns `BaelError::FeatureDisabled`.

## `bael-mcp`

Stateless JSON-RPC 2.0 stdio MCP server exposing 9 tools (`bael_overview`, `bael_tree`, `bael_stats`, `bael_pack`, `bael_outline`, `bael_slice`, `bael_graph`, `bael_impact`, `bael_audit`) with `schemars`-generated input schemas.

## `bael-cli`

Single binary `bael` exposing:
- `bael overview [path] [--json|--md]`
- `bael tree [path] [--depth N] [--roles ...] [--copy] [--json]`
- `bael stats [path] [--top N] [--threshold N] [--json]`
- `bael pack [path] [--paths ...] [--globs ...] [--roles ...] [--preset NAME] [--mode full|skeleton|tree|diff] [--budget N] [--toc] [--copy] [-o FILE] [--json]`
- `bael outline <path> <file> [--json]`
- `bael slice <path> <file> <symbol> [--json]`
- `bael graph [path] [--cycles-only] [--orphans-only] [--limit N] [--json]`
- `bael impact <path> <target> [--max-depth N] [--json]`
- `bael audit [path] [--rules FILE] [--limit N] [--json]`
- `bael projects [add|list|remove]`
- `bael mcp`
- `bael agent install --target antigravity|codex|claude|all [--dry-run]`
- `bael agent doctor`
