# Standalone Crates Guide (10 Crates)

Every crate in `crates/` is designed to be consumed independently without pulling Tauri, CLI, or MCP dependencies.

## `bael-model`

Zero-IO domain types, validated value objects, error taxonomy (`BaelError`), and `schemars`-annotated DTOs.

- **Key types:** `RepoPath`, `TokenBudget`, `LineRange`, `PresetName`, `SymbolId`, `AuditRule`, `MemoryId`, `MemoryKind`, `Language`, `FileRole`, `ExportMode`, `FileOutline`, `Symbol`, `SymbolSlice`, `RawImport`, `DependencyGraph`, `ImpactReport`, `AuditConfig`, `AuditReport`, `GitStatusReport`, `CommitEntry`, `GitHubStatusReport`, `CiFailureBlock`, `CiFailuresReport`, `MemoryEntry`, `NewMemoryEntry`, `MemoryQueryHit`, `ProjectDocSummary`, `ProjectDocContent`.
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

## `bael-git`

Cross-platform Git status/timeline, GitHub CLI (`gh`) status, and surgical CI failure log extraction with zero OpenSSL/libgit2/CMake build requirements.

- **Key APIs:** `git_status`, `git_timeline`, `gh_status`, `gh_ci_failures`, `extract_failure_blocks`.
- **Failure extraction:** strips ANSI escapes and GitHub Actions timestamps, detects compiler/test/lint anchors across Rust, Mojo, C/C++/MSVC, TypeScript, Python/pytest, and generic runners, merges overlapping `-2/+4` context windows, and caps strictly at `max_lines`.
- **Dependencies:** `bael-model`, `serde`, `serde_json`, `thiserror`.

## `bael-memory`

Shared repository agent memory (`.bael/memory/<id>.md`) and project Markdown docs index with zero git, tree-sitter, or UI dependencies.

- **Key APIs:** `list_entries`, `add_entry`, `delete_entry`, `query_memory`, `list_project_docs`, `read_project_doc`.
- **Ranking:** BM25-weighted scoring across title (`3×`), tags (`2.5×`), paths (`2×`), and body (`1×`) with path-prefix overlap boosting and deterministic `updated desc, id asc` tie-breaking.
- **Dependencies:** `bael-model`, `serde`, `toml`, `thiserror`.

## `bael-pack`

Deterministic Markdown (`full`, `skeleton`, `tree`, `diff`) context exporter with preset loading and optional clipboard & AST skeleton support.

- **Default features:** `clipboard` (`arboard`), `ast-skeleton` (`bael-ast`).
- **Lean build:** `cargo test -p bael-pack --no-default-features` compiles and passes with **zero** `tree-sitter` or `arboard` dependencies; invoking `ExportMode::Skeleton` without `ast-skeleton` returns `BaelError::FeatureDisabled`.

## `bael-mcp`

Stateless JSON-RPC 2.0 stdio MCP server exposing 14 live tools (`bael_overview`, `bael_tree`, `bael_stats`, `bael_pack`, `bael_outline`, `bael_slice`, `bael_graph`, `bael_impact`, `bael_audit`, `bael_git_status`, `bael_gh_status`, `bael_ci_failures`, `bael_memory_query`, `bael_memory_add`) with `schemars`-generated input schemas.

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
- `bael git status [path] [--json]`
- `bael git timeline [path] [--limit N] [--json]`
- `bael gh status [path] [--limit N] [--json]`
- `bael ci-errors [path] [--pr N | --run ID] [--max-lines N] [--json]`
- `bael memory list|search|add|delete [path]`
- `bael docs [path] [--read FILE] [--json]`
- `bael projects [add|list|remove]`
- `bael mcp`
- `bael agent install --target antigravity|codex|claude|all [--dry-run]`
- `bael agent doctor`
