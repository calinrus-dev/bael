# Testing Strategy

Bael enforces **real, high-signal verification** with zero artificial filesystem mocks or trivial getter tests.

## Test Layers

1. **Polyglot Real Fixture (`tests/fixtures/sample_polyglot/`)**
   - Contains real `.mojo`, `.rs`, `.c`, `.h`, `.slang`, `.glsl`, `.py`, `.ts`, `.md`, `.toml`, `.gitignore`, `.bael/config.toml`, and `tests/`.
   - Validates language detection, role classification (`code`, `shader`, `test`, `doc`, `script`, `config`, `asset`), `.gitignore` honoring, binary skipping, directory rollups, and preset loading.

2. **Property-Based Tests (`proptest`)**
   - `bael-model`: `RepoPath` normalization parity between `\` and `/`, idempotence, rejection of `..`, leading `/`/`\`, and Windows drive prefixes; `TokenBudget` positive parsing; `LineRange` ordering; `PresetName` syntax.
   - `bael-scan`: `estimate_tokens` CRLF/LF invariance and prefix monotonicity.
   - `bael-pack`: strict `TokenBudget` monotonicity (`B1 <= B2` implies monotonic included file count and `total_tokens <= budget`).

3. **Golden Snapshot Tests (`insta`)**
   - Byte-exact Markdown snapshots in `crates/bael-pack/tests/snapshots/` covering `## dir/file.ext` headings, accurate language fences, table of contents, Unicode tree output, `.bael/config.toml` presets, and deterministic budget truncation.

4. **Real Temporary Git Repository Diff Tests**
   - Initializes a real temporary `git` repo (`git init -b main`), commits baseline files, edits tracked files, and verifies both working-tree `--mode diff` and `--diff-base HEAD~1`.

5. **End-to-End Stdio MCP Subprocess Tests**
   - Spawns the compiled `bael` binary with `mcp`, drives `initialize`, `notifications/initialized`, `tools/list`, and `tools/call` for all four tools (`bael_overview`, `bael_tree`, `bael_stats`, `bael_pack`) over real stdin/stdout pipes.

## Running Verification Gates

```bash
cargo test -p bael-model
cargo test -p bael-scan
cargo test -p bael-pack
cargo test -p bael-mcp
cargo test -p bael-cli
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
```
