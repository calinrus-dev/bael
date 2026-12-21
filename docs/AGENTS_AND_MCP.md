# Agents & MCP Integration

Bael exposes identical repository intelligence to **Antigravity**, **Codex**, and **Claude Code** via a native JSON-RPC 2.0 stdio MCP server (`bael mcp`) and deterministic CLI output (`--json` / `--md`).

## Exposed MCP Tools (14 Tools)

| Tool | Purpose | Key Parameters |
| --- | --- | --- |
| `bael_overview` | Compact ~400-token repository digest | `path`, `top_hotspots?`, `line_threshold?` |
| `bael_tree` | Filtered Unicode directory tree with line counts & roles | `path`, `depth?`, `roles?` |
| `bael_stats` | Full language/role breakdown, directory tree, and hotspots | `path`, `top?`, `threshold?` |
| `bael_pack` | Token-budgeted Markdown (`full`, `skeleton`, `tree`, or `diff`) | `path`, `paths?`, `globs?`, `roles?`, `preset?`, `mode?`, `budget?`, `toc?`, `diff_base?` |
| `bael_outline` | Structural AST/scanner symbol outline with 1-based line ranges | `path`, `file` |
| `bael_slice` | Exact 1-based line-numbered source snippet for a symbol | `path`, `file`, `symbol` |
| `bael_graph` | Intra-repo dependency DAG, Tarjan cycles, and orphan modules | `path`, `cycles_only?`, `orphans_only?`, `limit?` |
| `bael_impact` | Reverse-dependency blast radius and affected tests | `path`, `target`, `max_depth?` |
| `bael_audit` | Engineering audit (file/fn size, cycles, layer rules, markers) | `path`, `rules_path?`, `limit?` |
| `bael_git_status` | Git branch, HEAD SHA, ahead/behind, staged/modified/untracked files | `path` |
| `bael_gh_status` | Open GitHub PRs, issues, and recent Actions workflow runs | `path`, `limit?` |
| `bael_ci_failures` | Surgical extraction of compiler/test/lint errors from failed CI logs | `path`, `pr_or_run?`, `max_lines?` |
| `bael_memory_query` | BM25-ranked search across `.bael/memory/` with path-prefix boost | `path`, `query?`, `kind?`, `paths?`, `limit?` |
| `bael_memory_add` | Persist a decision, invariant, pitfall, or note to `.bael/memory/` | `path`, `title`, `kind`, `tags?`, `paths?`, `body`, `author?`, `id?` |

All tool input schemas are derived directly from Rust structs using `schemars`, preventing drift between documentation, schema, and runtime validation.

## Automated Installation

Preview what will be installed without writing files:

```bash
bael agent install --target all --dry-run
```

Install adapters for one or all runtimes:

```bash
bael agent install --target antigravity
bael agent install --target codex
bael agent install --target claude
bael agent install --target all
```

Verify installation state:

```bash
bael agent doctor
```

## Adapter Sources

- Antigravity skill: [agents/antigravity/SKILL.md](../agents/antigravity/SKILL.md)
- Codex instructions snippet: [agents/codex/AGENTS_SNIPPET.md](../agents/codex/AGENTS_SNIPPET.md)
- Claude Code skill: [agents/claude/SKILL.md](../agents/claude/SKILL.md)
