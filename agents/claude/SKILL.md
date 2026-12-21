---
name: bael
description: Fast repository overview, AST outlines/slices, dependency graph & blast radius, engineering audit, and token-budgeted Full/Skeleton Markdown packing using the local Bael MCP server or CLI.
---

# Using Bael in Claude Code

Start repository exploration with `bael_overview` and `bael_outline`/`bael_slice` instead of broad recursive reads.

## MCP Tools (9 Live Tools)

- `bael_overview(path, top_hotspots?, line_threshold?)`: compact repo digest (languages, roles, top dirs, presets, hotspots).
- `bael_tree(path, depth?, roles?)`: Unicode tree with line counts and role tags.
- `bael_stats(path, top?, threshold?)`: complete statistical x-ray and hotspot list.
- `bael_pack(path, paths?, globs?, roles?, preset?, mode?, budget?, toc?, diff_base?)`: deterministic Markdown pack (`full`, `skeleton`, `tree`, `diff`) with strict token budget enforcement.
- `bael_outline(path, file)`: structural symbol outline with visibility, signatures, and 1-based line ranges.
- `bael_slice(path, file, symbol)`: exact 1-based line-numbered source snippet for a symbol or qualified name.
- `bael_graph(path, cycles_only?, orphans_only?, limit?)`: polyglot dependency DAG, Tarjan SCC cycles, and orphan modules.
- `bael_impact(path, target, max_depth?)`: reverse-dependency blast radius separating direct dependents, transitive dependents, and affected tests.
- `bael_audit(path, rules_path?, limit?)`: file/function size hotspots, cycles, `.bael/rules.toml` layer boundary checks, and `TODO`/`FIXME` markers.

## CLI Usage

```bash
bael overview . --md
bael outline . src/main.rs
bael slice . src/main.rs integrate_step
bael impact . src/math.h
bael audit .
bael pack . --preset core --mode skeleton --budget 32k --toc
bael pack . --mode diff
```
