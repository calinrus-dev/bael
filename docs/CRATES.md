# Standalone Crates Guide

Every crate in `crates/` is designed to be consumed independently without pulling Tauri, CLI, or MCP dependencies.

## `bael-model`

Zero-IO domain types, validated value objects, error taxonomy (`BaelError`), and `schemars`-annotated DTOs.

- **Key types:** `RepoPath`, `TokenBudget`, `LineRange`, `PresetName`, `Language`, `FileRole`, `FileEntry`, `RepoStats`, `ProjectOverview`, `PackRequest`, `PackOutput`, `BaelConfig`.
- **Dependencies:** `serde`, `schemars`, `thiserror`.

## `bael-scan`

Parallel `.gitignore`-respecting scanner and repository analyzer.

```rust
use std::path::Path;
use bael_scan::{build_stats, scan_repo};

let scan = scan_repo(Path::new("/path/to/repo"))?;
let stats = build_stats(&scan, 10, 500);
println!("{} files, ~{} tokens in {} ms", stats.total_files, stats.total_tokens, stats.scan_ms);
```

- **Dependencies:** `bael-model`, `ignore`, `rayon`.

## `bael-pack`

Deterministic Markdown, Unicode tree, and Git diff context exporter with preset loading and optional clipboard support.

- **Default feature:** `clipboard` (`arboard`). Disable with `default-features = false` for headless server environments (as `bael-mcp` does).

```rust
use std::path::PathBuf;
use bael_model::{ExportMode, PackRequest, TokenBudget};
use bael_pack::pack;

let mut req = PackRequest::new(PathBuf::from("/path/to/repo"));
req.paths = vec!["src".into()];
req.budget = Some(TokenBudget::new(24_000)?);
req.include_toc = true;
req.mode = ExportMode::Full;

let output = pack(&req)?;
println!("{}", output.markdown);
```

## `bael-mcp`

Stateless JSON-RPC 2.0 stdio MCP server exposing `bael_overview`, `bael_tree`, `bael_stats`, and `bael_pack`. Input schemas are generated directly from Rust argument structs via `schemars`.

## `bael-cli`

Single binary `bael` exposing:
- `bael overview [path] [--json|--md]`
- `bael tree [path] [--depth N] [--roles ...] [--copy] [--json]`
- `bael stats [path] [--top N] [--threshold N] [--json]`
- `bael pack [path] [--paths ...] [--globs ...] [--roles ...] [--preset NAME] [--mode full|tree|diff] [--budget N] [--toc] [--copy] [-o FILE] [--json]`
- `bael projects [add|list|remove]`
- `bael mcp`
- `bael agent install --target antigravity|codex|claude|all [--dry-run]`
- `bael agent doctor`
