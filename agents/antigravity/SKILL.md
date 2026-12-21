---
name: bael
description: Inspect repositories, extract AST outlines/slices, trace dependency graphs & blast radius, audit architectural rules, inspect Git/GitHub/CI failures, query shared agent memory, and pack deterministic token-budgeted Full or Skeleton Markdown context via Bael MCP or CLI.
---

# Bael Context Engine

Use Bael to inspect any local repository rapidly without dumping unbounded files into context.

## Preferred MCP Tools (`bael mcp`) — 14 Tools

1. **`bael_overview`** — Call first on an unfamiliar repo (`{ "path": "<repo>" }`). Returns branch/dirty state, file/line/token totals, language/role breakdown, top directories, presets, and largest files (~400 tokens).
2. **`bael_tree`** — Filter structure by `depth` and `roles` (`code`, `shader`, `test`, `doc`, `script`, `config`, `asset`).
3. **`bael_stats`** — Full language/role distribution and files exceeding a line threshold (`top`, `threshold`).
4. **`bael_pack`** — Export deterministic Markdown (`mode`: `full` | `skeleton` | `tree` | `diff`) scoped by `paths`, `globs`, `roles`, or `preset`, always setting `budget` (e.g. `16000` or `32000`) to protect context window. Use `mode: "skeleton"` for 5–10× token compression with signatures & types intact.
5. **`bael_outline`** — Extract structural symbol outline (`path`, `file`) across Rust, C/C++, Python, TypeScript/JS, Mojo 1.3, Vulkan shaders (Slang/GLSL/HLSL/WGSL), and Markdown.
6. **`bael_slice`** — Slice exact line-numbered source code for a single symbol (`path`, `file`, `symbol`) without reading the whole file.
7. **`bael_graph`** — Build intra-repository dependency DAG with Tarjan cycle detection and orphan analysis (`path`, `cycles_only?`, `orphans_only?`, `limit?`).
8. **`bael_impact`** — Compute reverse-dependency blast radius for a file (`path`, `target`, `max_depth?`): direct dependents, transitive dependents, and affected tests.
9. **`bael_audit`** — Run engineering audit (`path`, `rules_path?`, `limit?`): file/function length hotspots, dependency cycles, `.bael/rules.toml` layer boundary violations, and `TODO`/`FIXME`/`HACK`/`XXX` markers.
10. **`bael_git_status`** — Inspect Git branch, HEAD SHA, ahead/behind counts, staged/modified/untracked files, and origin remote (`path`).
11. **`bael_gh_status`** — Fetch open PRs, open issues, and recent GitHub Actions runs via `gh` (`path`, `limit?`).
12. **`bael_ci_failures`** — Surgically extract only real compiler/test/lint failure blocks from a failed GitHub Actions run (`path`, `pr_or_run?`, `max_lines?`), reducing CI log noise by 90–98%.
13. **`bael_memory_query`** — Search shared repository agent memory in `.bael/memory/` (`path`, `query?`, `kind?`, `paths?`, `limit?`) with BM25 field weights and path-prefix boosting.
14. **`bael_memory_add`** — Persist a new architectural decision, invariant, pitfall, or note into `.bael/memory/<id>.md` (`path`, `title`, `kind`, `tags?`, `paths?`, `body`, `author?`).

## CLI Fallback (Shell Agents)

```bash
bael overview /path/to/repo --md
bael tree /path/to/repo --depth 3 --roles code,shader
bael stats /path/to/repo --top 10 --json
bael outline /path/to/repo packages/physics/world.mojo
bael slice /path/to/repo packages/physics/world.mojo PhysicsWorld.empty
bael graph /path/to/repo --cycles-only
bael impact /path/to/repo pal/pal_watcher.h
bael audit /path/to/repo
bael git status /path/to/repo
bael git timeline /path/to/repo --limit 10
bael gh status /path/to/repo --limit 5
bael ci-errors /path/to/repo --max-lines 120
bael memory search /path/to/repo -q "vulkan descriptor" --paths shaders/pbr.slang
bael docs /path/to/repo
bael pack /path/to/repo --paths src/ --mode skeleton --budget 24k --toc
bael pack /path/to/repo --mode diff
```
