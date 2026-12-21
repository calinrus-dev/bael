# Bael

**Bael** is a cross-platform (Linux & Windows 11) engineering workbench and multi-project context engine built in **Rust 2024**, with full parity across **CLI**, **native MCP stdio server**, and **Tauri v2 Desktop UI**.

## Highlights

- **Fast parallel repository scanning (`bael-scan`)**: `.gitignore`-aware walker powered by `ignore` + `rayon`, classifying code, shaders (Slang/GLSL/HLSL/WGSL), tests, docs, scripts, configs, and assets with exact line counts and BPE-calibrated token estimates.
- **Deterministic Markdown context packing (`bael-pack`)**: exports full files (`## path/to/file.ext` with accurate language fences), Unicode trees, or Git diffs with saved `.bael/config.toml` presets, strict `TokenBudget` enforcement, and cross-platform clipboard support.
- **Win11 Fluent Obsidian Bento Desktop App (`apps/bael-desktop`)**: thin Tauri v2 + React 19 + TypeScript strict + Tailwind CSS v4 shell with native Mica Alt backdrop on Windows 11, crisp dark surface on Linux WebKitGTK 4.1, **Projects Hub**, **Context Exporter** (tri-state tree, role filters, presets, token budget meter, 1-click Copy/Save), **Analytics & X-Ray** (pure SVG role/language charts, folder treemap, configurable hotspots), and **Agents & MCP**.
- **First-class AI agent integration (`bael-mcp` + `bael agent`)**: native JSON-RPC 2.0 stdio MCP server exposing `bael_overview`, `bael_tree`, `bael_stats`, and `bael_pack`, plus installers for Antigravity, Codex, and Claude Code.
- **Standalone modular crates**: every crate has strict unidirectional dependencies and zero `unsafe` code (`unsafe_code = "forbid"`).

## Quick Start

### CLI & MCP

```bash
# Build the CLI binary
cargo build --release -p bael-cli

# Inspect a repository
bael overview /path/to/repo
bael stats /path/to/repo --top 10
bael tree /path/to/repo --depth 3 --roles code,shader

# Pack files into deterministic Markdown
bael pack /path/to/repo --paths src/ shaders/ --budget 32k --toc --copy
bael pack /path/to/repo --mode diff -o diff.md

# Manage tracked local projects (shared with the desktop app)
bael projects add /path/to/repo
bael projects list

# Start the stdio MCP server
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
| `crates/bael-model` | Zero-IO validated domain types (`RepoPath`, `TokenBudget`, `LineRange`, `PresetName`, `BaelError`, DTOs) |
| `crates/bael-scan` | Parallel `.gitignore`-respecting scanner, polyglot language/role classifier, LOC/token metrics, hotspots |
| `crates/bael-pack` | Deterministic Markdown/Tree/Diff exporter, `.bael/config.toml` presets, `TokenBudget` truncation, clipboard |
| `crates/bael-mcp` | Native JSON-RPC 2.0 stdio MCP server with `schemars`-generated input schemas |
| `crates/bael-cli` | Single `bael` binary uniting CLI, `projects` registry, `mcp` server, and `agent` installer |
| `apps/bael-desktop` | Thin Tauri v2 desktop shell + Win11 Fluent Obsidian Bento atomic UI |

## Documentation

- [Architecture](docs/ARCHITECTURE.md)
- [Standalone Crates Guide](docs/CRATES.md)
- [Agents & MCP Integration](docs/AGENTS_AND_MCP.md)
- [Testing Strategy](docs/TESTING.md)
- [Desktop UI Design System](docs/UI_DESIGN_SYSTEM.md)

## License

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE).
