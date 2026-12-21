# Testing Strategy

Bael enforces **real, high-signal verification** with zero artificial filesystem mocks or trivial getter tests.

## Test Layers

1. **Polyglot Real Fixture (`tests/fixtures/sample_polyglot/`)**
   - Contains real `.mojo`, `.rs`, `.c`, `.h`, `.slang`, `.glsl`, `.py`, `.ts`, `.md`, `.toml`, `.gitignore`, `.bael/config.toml`, `.bael/rules.toml`, cross-file imports, a deliberate `packages/** -> runtime/**` layer rule violation, and `tests/`.
   - Validates language detection, role classification, `.gitignore` honoring, AST extraction, dependency resolution, blast radius, audit rules, project docs discovery, and Full vs Skeleton packing.

2. **Property-Based Tests (`proptest`)**
   - `bael-model`: `RepoPath` normalization parity between `\` and `/`, idempotence, traversal/absolute rejection; `TokenBudget`; `LineRange`; `PresetName`; `SymbolId`; `AuditRule`; `MemoryId`.
   - `bael-scan`: `estimate_tokens` CRLF/LF invariance and prefix monotonicity.
   - `bael-pack`: strict `TokenBudget` monotonicity (`B1 <= B2` implies monotonic included file count and `total_tokens <= budget`).

3. **AST, Graph, Audit, Git & Memory Integration Suites**
   - `bael-ast`: multi-language outline, qualified symbol slicing, import extraction, and skeleton body elision across Rust, C, C++, Python, TypeScript/JS, Mojo 1.3, Vulkan shaders (Slang/GLSL/HLSL/WGSL), and Markdown.
   - `bael-graph`: multi-language import resolution, Tarjan SCC cycle detection, orphan detection, and blast-radius hop depth & test separation.
   - `bael-audit`: file length hotspots, AST oversized functions, dependency cycles, `.bael/rules.toml` layer boundary rules, and `TODO`/`FIXME`/`HACK`/`XXX` marker extraction.
   - `bael-git`: temporary `git init` repository with commits, tags, tricky quote/pipe commit subjects, staged/modified/untracked files, typed GitHub remote error handling, and polyglot `extract_failure_blocks` verification (Rust `error[E0308]`, Mojo `error:`, MSVC `error C2065`, TS `error TS2322`, pytest `FAILED`) with ANSI/timestamp stripping and strict `max_lines` caps.
   - `bael-memory`: full `add -> list -> query (ranking + path-prefix boost) -> delete` roundtrip on isolated temp dirs plus `list_project_docs` / `read_project_doc` on `tests/fixtures/sample_polyglot/` and canonical root/docs layouts.

4. **Golden Snapshot Tests (`insta`) & Feature-Flag Isolation**
   - Byte-exact Markdown snapshots in `crates/bael-pack/tests/snapshots/` covering Full mode, **Skeleton mode** token reduction, Tree mode, presets, and deterministic budget truncation.
   - Verified both with default features and with `--no-default-features` (zero `tree-sitter` / `arboard`).

5. **Real Temporary Git Repository & Stdio MCP Subprocess Tests**
   - Initializes real temporary `git` repos (`git init -b main`) to test `--mode diff`, `git status`, `git timeline`, and `bael_git_status`.
   - Spawns the compiled `bael` binary with `mcp`, exercising `initialize`, `tools/list` (all 14 tools), live `tools/call` across scanning, AST, audit, Git, and shared memory, and all CLI subcommands end-to-end.

## Running Verification Gates

```bash
cargo test -p bael-model
cargo test -p bael-scan
cargo test -p bael-ast
cargo test -p bael-graph
cargo test -p bael-audit
cargo test -p bael-git
cargo test -p bael-memory
cargo test -p bael-pack
cargo test -p bael-pack --no-default-features
cargo test -p bael-mcp
cargo test -p bael-cli
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
```
