## Bael Repository Context (`bael`)

When exploring, slicing, auditing, or packing code from a local repository, prefer Bael over manual `cat`/`find` loops:

- **MCP server (`bael mcp`)** exposes 9 tools: `bael_overview`, `bael_tree`, `bael_stats`, `bael_pack` (`full` | `skeleton` | `tree` | `diff`), `bael_outline`, `bael_slice`, `bael_graph`, `bael_impact`, and `bael_audit`.
- **CLI equivalents** (deterministic `--json` / `--md`):
  - `bael overview <path> --md` — fast repo summary (~400 tokens).
  - `bael tree <path> --depth 3 --roles code,shader` — filtered directory tree.
  - `bael stats <path> --top 10 --threshold 500 --json` — language/role metrics & hotspots.
  - `bael outline <path> <file>` — AST symbol outline (Rust, C/C++, Python, TS/JS, Mojo 1.3, Vulkan shaders, Markdown).
  - `bael slice <path> <file> <symbol>` — exact line-numbered symbol source snippet.
  - `bael graph <path> [--cycles-only|--orphans-only]` — dependency DAG, Tarjan SCC cycles, and orphans.
  - `bael impact <path> <target> [--max-depth N]` — reverse-dependency blast radius and affected tests.
  - `bael audit <path> [--rules FILE]` — file/function hotspots, cycles, layer rules, and marker comments.
  - `bael pack <path> --paths <dir> --mode skeleton --budget 24k --toc` — signature-only compressed Markdown pack.
  - `bael pack <path> --mode diff` — Markdown-formatted Git diff.
