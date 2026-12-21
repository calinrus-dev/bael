# AGENTS.md — Engineering Rules for Bael

These rules apply to every human and AI agent contributing to `bael`.

## Core Principles

1. **Rust 2024 Edition & Strict Lints**
   - Workspace enforces `unsafe_code = "forbid"`, `clippy::unwrap_used = "deny"`, `clippy::expect_used = "deny"`, `clippy::dbg_macro = "deny"`, and `clippy::todo = "deny"`.
   - Avoid `.unwrap()` and `.expect()` in tests as well; return `Result<(), Box<dyn std::error::Error>>` and use `?` or explicit assertions.

2. **Parse, Don't Validate — Zero Defensive Bloat**
   - Validate untrusted input once at boundaries (CLI args, MCP JSON params, config files, filesystem paths) into strong domain types (`RepoPath`, `TokenBudget`, `LineRange`, `PresetName`).
   - Inside domain logic, trust those invariants. Do not add redundant null/empty checks, silent `unwrap_or_default()` fallbacks that mask errors, or dead code.

3. **Strict Crate DAG**
   - `bael-model` has zero filesystem/network I/O.
   - `bael-scan` depends only on `bael-model`.
   - `bael-pack` depends only on `bael-model` + `bael-scan` (and optional `clipboard` feature).
   - `bael-mcp` depends on `bael-model`, `bael-scan`, `bael-pack`.
   - `bael-cli` composes all workspace crates into the `bael` binary.

4. **File Size & Focus**
   - Keep every source file focused and `<= 500` lines.

5. **Real Tests Only**
   - Test against real polyglot fixtures (`tests/fixtures/sample_polyglot/`), temporary `git init` repos, golden snapshots (`insta`), property tests (`proptest`), and real stdio subprocess calls to `bael mcp`.
   - Do not write trivial getter/setter tests or fake filesystem mocks.

6. **Verification Gate**
   - Every change must pass:
     ```bash
     cargo test -p bael-model
     cargo test -p bael-scan
     cargo test -p bael-pack
     cargo test -p bael-mcp
     cargo test -p bael-cli
     cargo fmt --all -- --check
     cargo clippy --workspace --all-targets -- -D warnings
     ```
