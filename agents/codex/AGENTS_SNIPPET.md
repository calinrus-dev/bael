## Bael Repository Context (`bael`)

When exploring or packing code from a local repository, prefer Bael over manual `cat`/`find` loops:

- **MCP server (`bael mcp`)** exposes `bael_overview`, `bael_tree`, `bael_stats`, and `bael_pack`.
- **CLI equivalents** (deterministic `--json` / `--md`):
  - `bael overview <path> --md` — fast repo summary (~400 tokens).
  - `bael tree <path> --depth 3 --roles code,shader` — filtered directory tree.
  - `bael stats <path> --top 10 --threshold 500 --json` — language/role metrics & hotspots.
  - `bael pack <path> --paths <dir> --budget 24k --toc` — token-budgeted Markdown pack.
  - `bael pack <path> --mode diff` — Markdown-formatted Git diff.
