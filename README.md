# Bael

**Bael** is a cross-platform (Linux & Windows 11) engineering workbench, AST/dependency analyzer, and multi-project context engine built in **Rust 2024**, with full parity across **CLI**, **native MCP stdio server (9 tools)**, and **Tauri v2 Desktop UI**.

## Highlights

- **Fast parallel repository scanning (`bael-scan`)**: `.gitignore`-aware walker powered by `ignore` + `rayon`, classifying code, shaders (Slang/GLSL/HLSL/WGSL), tests, docs, scripts, configs, and assets with exact line counts and BPE-calibrated token estimates.
- **Multi-language AST outline, symbol slicing & Skeleton compression (`bael-ast`)**: `tree-sitter` parsers for Rust, C, C++, Python, and TypeScript/JavaScript plus dedicated structural scanners for **Mojo 1.3**, **Vulkan shaders (Slang, GLSL, HLSL, WGSL)**, and Markdown. Extract exact line-numbered symbol slices (`bael slice`) and signature-only skeletons (`bael pack --mode skeleton`).
- **Dependency graph & Blast Radius (`bael-graph`)**: deterministic intra-repository import resolution across polyglot languages, Tarjan SCC cycle detection, orphan analysis, and reverse-dependency blast radius with affected test detection (`bael graph`, `bael impact`).
- **Engineering quality audit (`bael-audit`)**: `.bael/rules.toml`-driven checks for file length limits, oversized AST functions, dependency cycles, architectural layer boundaries, and `TODO`/`FIXME`/`HACK`/`XXX` markers with exact `path:line` locations (`bael audit`).
- **Deterministic Markdown context packing (`bael-pack`)**: exports full files, AST **Skeleton** summaries, Unicode trees, or Git diffs with `.bael/config.toml` presets, strict `TokenBudget` enforcement, and cross-platform clipboard support.
- **Win11 Fluent Obsidian Bento Desktop App (`apps/bael-desktop`)**: thin Tauri v2 + React 19 + TypeScript strict + Tailwind CSS v4 shell with native Mica Alt backdrop on Windows 11, crisp dark surface on Linux WebKitGTK 4.1, **Projects Hub**, **Context Exporter** (`Full | Skeleton | Tree | Diff`, token-savings badge, tri-state tree, role filters, presets), **Graph & AST Explorer** (interactive pan/zoom SVG dependency graph, Blast Radius highlighting, AST outline & 1-click Symbol Slice), **Analytics & X-Ray**, **Quality Audit**, and **Agents & MCP**.
- **First-class AI agent integration (`bael-mcp` + `bael agent`)**: native JSON-RPC 2.0 stdio MCP server exposing all **9 live tools** (`bael_overview`, `bael_tree`, `bael_stats`, `bael_pack`, `bael_outline`, `bael_slice`, `bael_graph`, `bael_impact`, `bael_audit`), plus installers for Antigravity, Codex, and Claude Code.
- **Standalone modular crates**: 8 isolated workspace crates with strict unidirectional dependencies and zero `unsafe` code (`unsafe_code = "forbid"`).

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
bael graph /path/to/repo --cycles --orphans
bael impact /path/to/repo src/sim.rs
bael audit /path/to/repo

# Manage tracked local projects (shared with the desktop app)
bael projects add /path/to/repo
bael projects list

# Start the stdio MCP server (9 tools)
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
| `crates/bael-model` | Zero-IO validated domain types (`RepoPath`, `TokenBudget`, `LineRange`, `PresetName`, `SymbolId`, `AuditRule`, DTOs) |
| `crates/bael-scan` | Parallel `.gitignore`-respecting scanner, polyglot language/role classifier, LOC/token metrics, hotspots |
| `crates/bael-ast` | Multi-language AST outline, line-numbered symbol slicing, import extraction & Skeleton compression (Mojo, Rust, C/C++, Vulkan shaders, Python, TS/JS, Markdown) |
| `crates/bael-graph` | Intra-repository dependency graph, Tarjan SCC cycle detection, orphan detection & reverse-dependency blast radius |
| `crates/bael-audit` | `.bael/rules.toml` engineering audit engine (file/function length, cycles, architectural layer rules, TODO/FIXME markers) |
| `crates/bael-pack` | Deterministic Full/Skeleton/Tree/Diff exporter, `.bael/config.toml` presets, `TokenBudget` truncation, clipboard |
| `crates/bael-mcp` | Native JSON-RPC 2.0 stdio MCP server exposing 9 tools with `schemars`-generated input schemas |
| `crates/bael-cli` | Single `bael` binary uniting CLI, AST/graph/audit commands, `projects` registry, `mcp` server, and `agent` installer |
| `apps/bael-desktop` | Thin Tauri v2 desktop shell + Win11 Fluent Obsidian Bento atomic UI |

## Documentation

- [Architecture](docs/ARCHITECTURE.md)
- [Standalone Crates Guide](docs/CRATES.md)
- [Agents & MCP Integration](docs/AGENTS_AND_MCP.md)
- [Testing Strategy](docs/TESTING.md)
- [Desktop UI Design System](docs/UI_DESIGN_SYSTEM.md)

## License

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE).
