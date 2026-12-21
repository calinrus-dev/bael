# Bael

**Bael** is a cross-platform (Linux & Windows 11) engineering workbench and multi-project context engine built in **Rust 2024**, with full parity across **CLI**, **native MCP stdio server**, and **desktop UI**.

## Highlights

- **Fast parallel repository scanning (`bael-scan`)**: `.gitignore`-aware walker powered by `ignore` + `rayon`, classifying code, shaders (Slang/GLSL/HLSL/WGSL), tests, docs, scripts, configs, and assets with exact line counts and BPE-calibrated token estimates.
- **Deterministic Markdown context packing (`bael-pack`)**: exports full files (`## path/to/file.ext` with accurate language fences), Unicode trees, or Git diffs with saved `.bael/config.toml` presets, strict `TokenBudget` enforcement, and cross-platform clipboard support.
- **First-class AI agent integration (`bael-mcp` + `bael agent`)**: native JSON-RPC 2.0 stdio MCP server exposing `bael_overview`, `bael_tree`, `bael_stats`, and `bael_pack`, plus installers for Antigravity, Codex, and Claude Code.
- **Standalone modular crates**: every crate has strict unidirectional dependencies and zero `unsafe` code (`unsafe_code = "forbid"`).

## Quick Start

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

# Manage tracked local projects
bael projects add /path/to/repo
bael projects list

# Start the stdio MCP server
bael mcp

# Install or verify agent adapters (Antigravity, Codex, Claude Code)
bael agent install --target all --dry-run
bael agent doctor
```

## Workspace Crates

| Crate | Responsibility |
| --- | --- |
| `bael-model` | Zero-IO validated domain types (`RepoPath`, `TokenBudget`, `LineRange`, `PresetName`, `BaelError`, DTOs) |
| `bael-scan` | Parallel `.gitignore`-respecting scanner, polyglot language/role classifier, LOC/token metrics, hotspots |
| `bael-pack` | Deterministic Markdown/Tree/Diff exporter, `.bael/config.toml` presets, `TokenBudget` truncation, clipboard |
| `bael-mcp` | Native JSON-RPC 2.0 stdio MCP server with `schemars`-generated input schemas |
| `bael-cli` | Single `bael` binary uniting CLI, `projects` registry, `mcp` server, and `agent` installer |

## Documentation

- [Architecture](docs/ARCHITECTURE.md)
- [Standalone Crates Guide](docs/CRATES.md)
- [Agents & MCP Integration](docs/AGENTS_AND_MCP.md)
- [Testing Strategy](docs/TESTING.md)
- [Desktop UI Design System](docs/UI_DESIGN_SYSTEM.md)

## License

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE).
