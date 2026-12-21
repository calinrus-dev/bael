# Bael Architecture

Bael is a cross-platform (Linux & Windows 11) engineering workbench and context engine written in **Rust 2024**, built around a strict directed acyclic graph (DAG) of standalone crates.

## Crate Dependency DAG (Phase 1)

```mermaid
flowchart TD
    model["bael-model\n(Zero-IO domain types, RepoPath, TokenBudget, Errors)"]
    scan["bael-scan\n(Parallel ignore + rayon walker, classifier, LOC/tokens)"]
    pack["bael-pack\n(Markdown / Tree / Diff exporter, presets, clipboard)"]
    mcp["bael-mcp\n(Native JSON-RPC 2.0 stdio MCP server)"]
    cli["bael-cli\n(Single `bael` binary: CLI + MCP + projects + agent)"]
    ui["apps/bael-desktop\n(Tauri v2 shell + Win11 Fluent Obsidian UI)"]

    scan --> model
    pack --> model
    pack --> scan
    mcp --> model
    mcp --> scan
    mcp --> pack
    cli --> model
    cli --> scan
    cli --> pack
    cli --> mcp
    ui --> model
    ui --> scan
    ui --> pack
```

## Design Invariants

1. **Parse, don't validate:** untrusted inputs from CLI flags, MCP JSON payloads, `.bael/config.toml`, and filesystem walks are parsed at boundaries into strong types (`RepoPath`, `TokenBudget`, `LineRange`, `PresetName`). Internal functions assume valid domain invariants.
2. **Cross-platform determinism:** all repository paths normalize `\` to `/`, strip duplicate separators, reject `..` and absolute/drive paths, and sort lexicographically by UTF-8 `RepoPath`. Token estimation normalizes CRLF to LF so Linux and Windows outputs match byte-for-byte.
3. **Zero `unsafe` & explicit errors:** workspace lints forbid `unsafe_code` and deny `unwrap_used`, `expect_used`, `dbg_macro`, and `todo`. Every library crate returns typed `bael_model::BaelError` values.
4. **Full parity (CLI · MCP · UI):** all three interfaces call the exact same Rust crates (`bael-scan` and `bael-pack`).

## Repository Configuration (`.bael/`)

- `.bael/config.toml` — optional per-repo configuration for `line_threshold` and named `[[presets]]`.
- `.bael/local/` — gitignored local cache directory automatically pruned by `bael-scan`.
