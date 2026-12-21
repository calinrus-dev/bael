# Bael

**Bael** is a cross-platform (Linux & Windows 11) engineering workbench, AST/dependency analyzer, Git/CI surgical triage engine, and shared agent-memory platform built in **Rust 2024**, with full parity across **CLI**, **native MCP stdio server (14 tools)**, and **Tauri v2 Desktop UI**.

## Highlights

- **Fast parallel repository scanning (`bael-scan`)**: `.gitignore`-aware walker powered by `ignore` + `rayon`, classifying code, shaders (Slang/GLSL/HLSL/WGSL), tests, docs, scripts, configs, and assets with exact line counts and BPE-calibrated token estimates.
- **Multi-language AST outline, symbol slicing & Skeleton compression (`bael-ast`)**: `tree-sitter` parsers for Rust, C, C++, Python, and TypeScript/JavaScript plus dedicated structural scanners for **Mojo 1.3**, **Vulkan shaders (Slang, GLSL, HLSL, WGSL)**, and Markdown. Extract exact line-numbered symbol slices (`bael slice`) and signature-only skeletons (`bael pack --mode skeleton`).
- **Dependency graph & Blast Radius (`bael-graph`)**: deterministic intra-repository import resolution across polyglot languages, Tarjan SCC cycle detection, orphan analysis, and reverse-dependency blast radius with affected test detection (`bael graph`, `bael impact`).
- **Engineering quality audit (`bael-audit`)**: `.bael/rules.toml`-driven checks for file length limits, oversized AST functions, dependency cycles, architectural layer boundaries, and `TODO`/`FIXME`/`HACK`/`XXX` markers with exact `path:line` locations (`bael audit`).
- **Git, GitHub CLI & Surgical CI Failure Extraction (`bael-git`)**: zero C/OpenSSL/`libgit2` dependencies for clean Linux & Windows MSVC builds. Inspect branch/working-tree status, commit timelines, open PRs, open issues, recent GitHub Actions runs, and extract focused compiler/test/lint failure blocks from `--log-failed` with 90–98% noise reduction (`bael git`, `bael gh`, `bael ci-errors`).
- **Shared Agent Memory & Project Docs (`bael-memory`)**: human-readable TOML-frontmatter Markdown notes (`+++ ... +++`) stored in `.bael/memory/<id>.md` with deterministic BM25 field-weighted search (`title 3×`, `tags 2.5×`, `paths 2×`, `body 1×`) and path-prefix boosting, plus zero-config discovery of `README.md`, `ROADMAP.md`, `CHANGELOG.md`, `AGENTS.md`, and `docs/**/*.md` (`bael memory`, `bael docs`).
- **Deterministic Markdown context packing (`bael-pack`)**: exports full files, AST **Skeleton** summaries, Unicode trees, or Git diffs with `.bael/config.toml` presets, strict `TokenBudget` enforcement, and cross-platform clipboard support.
- **Win11 Fluent Obsidian Bento Desktop App (`apps/bael-desktop`)**: thin Tauri v2 + React 19 + TypeScript strict + Tailwind CSS v4 shell with native Mica Alt backdrop on Windows 11, crisp dark surface on Linux WebKitGTK 4.1, and all **8 live Workbench views** (zero Roadmap placeholders): **Projects Hub**, **Context Exporter**, **Graph & AST**, **Analytics & X-Ray**, **Quality Audit**, **Git & GitHub** (30s CI Watch + Surgical Failure Extractor), **Docs & Brain** (Shared `.bael/memory/` + Project Docs reader), and **Agents & MCP**.
- **First-class AI agent integration (`bael-mcp` + `bael agent`)**: native JSON-RPC 2.0 stdio MCP server exposing all **14 live tools** (`bael_overview`, `bael_tree`, `bael_stats`, `bael_pack`, `bael_outline`, `bael_slice`, `bael_graph`, `bael_impact`, `bael_audit`, `bael_git_status`, `bael_gh_status`, `bael_ci_failures`, `bael_memory_query`, `bael_memory_add`), plus installers for Antigravity, Codex, and Claude Code.
- **Standalone modular crates**: 10 isolated workspace crates with strict unidirectional dependencies and zero `unsafe` code (`unsafe_code = "forbid"`).

## Quick Start

### CLI & MCP

```bash
# Build the CLI binary
cargo build --release -p bael-cli

# Inspect a repository
bael overview /path/to/repo
bael stats /path/to/repo --top 10
bael tree /path/to/repo --depth 3 --roles code,shader

# Pack files into deterministic Markdown (full, skeleton, tree, or diff)
bael pack /path/to/repo --paths src/ shaders/ --mode skeleton --budget 32k --toc --copy
bael pack /path/to/repo --mode diff -o diff.md

# AST outline, surgical symbol slicing, dependency graph, blast radius & audit
bael outline /path/to/repo src/vec.mojo
bael slice /path/to/repo src/vec.mojo Vec3.length_sq
bael graph /path/to/repo --cycles-only
bael impact /path/to/repo src/sim.rs
bael audit /path/to/repo

# Git status, timeline, GitHub PRs/Issues/Actions & surgical CI failure logs
bael git status /path/to/repo
bael git timeline /path/to/repo --limit 20
bael gh status /path/to/repo --limit 10
bael ci-errors /path/to/repo --pr 2

# Shared repository agent memory (.bael/memory/) & project Markdown docs
bael memory add /path/to/repo --title "No libgit2" --kind decision --tags rust,ci --paths crates/bael-git --body "Shell out to git/gh CLIs."
bael memory search /path/to/repo -q "libgit2" --paths crates/bael-git
bael memory list /path/to/repo
bael docs /path/to/repo --read README.md

# Manage tracked local projects (shared with the desktop app)
bael projects add /path/to/repo
bael projects list

# Start the stdio MCP server (14 tools)
bael mcp

# Install or verify agent adapters (Antigravity, Codex, Claude Code)
bael agent install --target all --dry-run
bael agent doctor
```

### Desktop App (`apps/bael-desktop`)

```bash
# Build frontend assets
cd apps/bael-desktop
pnpm install
pnpm build

# Build the native Tauri v2 desktop binary
cd src-tauri
cargo build --release
```

### Packaging & Installers

- **Linux (`~/.local/bin` + `.desktop` launcher + icon):**
  ```bash
  ./packaging/linux/install-desktop.sh
  ```
- **Windows 11 (`%LOCALAPPDATA%\Bael\bin` + Start Menu shortcut):**
  ```powershell
  powershell -NoProfile -ExecutionPolicy Bypass -File packaging/windows/install.ps1
  ```

## Workspace Crates & Apps

| Component | Responsibility |
| --- | --- |
| `crates/bael-model` | Zero-IO validated domain types (`RepoPath`, `TokenBudget`, `LineRange`, `PresetName`, `SymbolId`, `AuditRule`, `MemoryId`, `MemoryKind`, DTOs) |
| `crates/bael-scan` | Parallel `.gitignore`-respecting scanner, polyglot language/role classifier, LOC/token metrics, hotspots |
| `crates/bael-ast` | Multi-language AST outline, line-numbered symbol slicing, import extraction & Skeleton compression (Mojo, Rust, C/C++, Vulkan shaders, Python, TS/JS, Markdown) |
| `crates/bael-graph` | Intra-repository dependency graph, Tarjan SCC cycle detection, orphan detection & reverse-dependency blast radius |
| `crates/bael-audit` | `.bael/rules.toml` engineering audit engine (file/function length, cycles, architectural layer rules, TODO/FIXME markers) |
| `crates/bael-git` | Cross-platform Git status/timeline, GitHub CLI PR/Issue/CI status & surgical CI failure block extraction (zero C/OpenSSL deps) |
| `crates/bael-memory` | Shared repository memory (`.bael/memory/<id>.md` TOML frontmatter + BM25 search + path boost) & Markdown docs discovery |
| `crates/bael-pack` | Deterministic Full/Skeleton/Tree/Diff exporter, `.bael/config.toml` presets, `TokenBudget` truncation, clipboard |
| `crates/bael-mcp` | Native JSON-RPC 2.0 stdio MCP server exposing 14 tools with `schemars`-generated input schemas |
| `crates/bael-cli` | Single `bael` binary uniting CLI, AST/graph/audit/git/gh/ci-errors/memory/docs commands, `projects` registry, `mcp` server, and `agent` installer |
| `apps/bael-desktop` | Thin Tauri v2 desktop shell + Win11 Fluent Obsidian Bento atomic UI (8 live views) |

## Documentation

- [Architecture](docs/ARCHITECTURE.md)
- [Standalone Crates Guide](docs/CRATES.md)
- [Agents & MCP Integration](docs/AGENTS_AND_MCP.md)
- [Testing Strategy](docs/TESTING.md)
- [Desktop UI Design System](docs/UI_DESIGN_SYSTEM.md)

## License

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE).
