---
name: bael
description: Inspect repositories, inspect directory trees/hotspots, and pack deterministic token-budgeted Markdown context via Bael MCP or CLI.
---

# Bael Context Engine

Use Bael to inspect any local repository rapidly without dumping unbounded files into context.

## Preferred MCP Tools (`bael mcp`)

1. **`bael_overview`** — Call first on an unfamiliar repo (`{ "path": "<repo>" }`). Returns branch/dirty state, file/line/token totals, language/role breakdown, top directories, presets, and largest files (~400 tokens).
2. **`bael_tree`** — Filter structure by `--depth` and `roles` (`code`, `shader`, `test`, `doc`, `script`, `config`, `asset`).
3. **`bael_stats`** — Full language/role distribution and files exceeding a line threshold (`top`, `threshold`).
4. **`bael_pack`** — Export deterministic Markdown (`mode`: `full` | `tree` | `diff`) scoped by `paths`, `globs`, `roles`, or `preset`, always setting `budget` (e.g. `16000` or `32000`) to protect context window.

## CLI Fallback (Shell Agents)

```bash
bael overview /path/to/repo --md
bael tree /path/to/repo --depth 3 --roles code,shader
bael stats /path/to/repo --top 10 --json
bael pack /path/to/repo --paths src/ --budget 24k --toc
bael pack /path/to/repo --mode diff
```
