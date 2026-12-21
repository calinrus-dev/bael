# Bael Architecture

Bael is a cross-platform (Linux & Windows 11) engineering workbench and context engine written in **Rust 2024**, built around a strict directed acyclic graph (DAG) of 10 standalone workspace crates.

## Crate Dependency DAG (Phase 3)

```mermaid
flowchart TD
    model["bael-model\n(Zero-IO domain types, RepoPath, SymbolId, AuditRule, MemoryId, Errors)"]
    scan["bael-scan\n(Parallel ignore + rayon walker, classifier, LOC/tokens)"]
    ast["bael-ast\n(tree-sitter + Mojo 1.3 / Shader / Markdown outlines, slices, skeletons)"]
    graph["bael-graph\n(Polyglot dependency DAG, Tarjan cycles, orphans, blast radius)"]
    audit["bael-audit\n(File/function hotspots, cycles, layer rules, TODO markers)"]
    git["bael-git\n(Git status/timeline, GitHub CLI status, surgical CI failure extractor)"]
    memory["bael-memory\n(Shared .bael/memory/ BM25 search + project Markdown docs index)"]
    pack["bael-pack\n(Full / Skeleton / Tree / Diff exporter, presets, optional clipboard & ast-skeleton)"]
    mcp["bael-mcp\n(Native JSON-RPC 2.0 stdio MCP server — 14 tools)"]
    cli["bael-cli\n(Single `bael` binary: CLI + MCP + projects + agent)"]
    ui["apps/bael-desktop\n(Tauri v2 shell + Win11 Fluent Obsidian UI)"]

    scan --> model
    ast --> model
    git --> model
    memory --> model
    graph --> model
    graph --> scan
    graph --> ast
    audit --> model
    audit --> scan
    audit --> graph
    audit --> ast
    pack --> model
    pack --> scan
    pack -. "optional ast-skeleton" .-> ast
    mcp --> model
    mcp --> scan
    mcp --> ast
    mcp --> graph
    mcp --> audit
    mcp --> git
    mcp --> memory
    mcp --> pack
    cli --> model
    cli --> scan
    cli --> ast
    cli --> graph
    cli --> audit
    cli --> git
    cli --> memory
    cli --> pack
    cli --> mcp
    ui --> model
    ui --> scan
    ui --> pack
```

## Design Invariants

1. **Parse, don't validate:** untrusted inputs from CLI flags, MCP JSON payloads, `.bael/config.toml`, `.bael/rules.toml`, `.bael/memory/*.md`, and filesystem walks are parsed at boundaries into strong types (`RepoPath`, `TokenBudget`, `LineRange`, `PresetName`, `SymbolId`, `AuditRule`, `MemoryId`, `MemoryKind`). Internal functions assume valid domain invariants.
2. **Strict crate independence:** `bael-ast` depends only on `bael-model` + tree-sitter grammars; `bael-git` depends only on `bael-model` + `serde`/`serde_json`/`thiserror` (zero OpenSSL/libgit2/CMake); `bael-memory` depends only on `bael-model` + `serde`/`toml`/`thiserror` (zero git/tree-sitter/UI); `bael-pack --no-default-features` compiles and passes with zero `tree-sitter` or clipboard dependencies.
3. **Cross-platform determinism:** all repository paths normalize `\` to `/`, strip duplicate separators, reject `..` and absolute/drive paths, and sort lexicographically by UTF-8 `RepoPath`. Token estimation, cycles, orphans, impact nodes, audit findings, CI failure blocks, and memory search rankings are deterministic across Linux and Windows.
4. **Zero `unsafe` & explicit errors:** workspace lints forbid `unsafe_code` and deny `unwrap_used`, `expect_used`, `dbg_macro`, and `todo`. Every library crate returns typed `bael_model::BaelError` values.
5. **Full parity (CLI · MCP · UI):** all interfaces call the exact same Rust workspace crates.

## Repository Configuration (`.bael/`)

- `.bael/config.toml` — optional per-repo configuration for `line_threshold` and named `[[presets]]`.
- `.bael/rules.toml` — optional per-repo engineering audit thresholds (`warn_file_lines`, `max_file_lines`, `max_function_lines`) and architectural `[[layer_rules]]`.
- `.bael/memory/<id>.md` — human-readable TOML-frontmatter (`+++ ... +++`) Markdown notes shared across humans and AI agents.
- `.bael/local/` — gitignored local cache directory automatically pruned by `bael-scan`.
