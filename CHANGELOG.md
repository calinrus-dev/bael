# Changelog

All notable changes to Bael are documented in this file.

## [0.1.0] - 2026-12-21

### Added
- Rust 2024 workspace with strict lints (`unsafe_code = "forbid"`, `unwrap_used = "deny"`, `expect_used = "deny"`).
- `bael-model`: validated domain types (`RepoPath`, `TokenBudget`, `LineRange`, `PresetName`), polyglot `Language` and `FileRole` taxonomies, typed `BaelError`, and JSON-Schema-annotated DTOs.
- `bael-scan`: parallel `.gitignore`-aware repository scanner, language/role classifier (Mojo, Rust, C/C++, Slang/GLSL/HLSL/WGSL, Python, TS/JS, docs, configs), exact line counter, BPE-calibrated token estimator, directory rollups, and hotspot detection.
- `bael-pack`: deterministic Markdown exporter (`Full`, `Tree`, `Diff` modes), `.bael/config.toml` presets, glob/path/role filtering, `TokenBudget` truncation, and optional cross-platform clipboard support (`arboard`).
- `bael-mcp`: native JSON-RPC 2.0 stdio MCP server exposing `bael_overview`, `bael_tree`, `bael_stats`, and `bael_pack`.
- `bael-cli`: `bael` binary with `overview`, `tree`, `stats`, `pack`, `projects`, `mcp`, and `agent install|doctor` commands.
- Polyglot test fixtures, golden snapshots, `proptest` invariants, real `git` diff tests, and end-to-end stdio MCP tests.
- Agent adapters for Antigravity, Codex, and Claude Code, plus architecture and crate documentation.
