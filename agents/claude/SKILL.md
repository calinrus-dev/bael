---
name: bael
description: Fast repository overview, filtered tree, hotspot stats, and token-budgeted Markdown packing using the local Bael MCP server or CLI.
---

# Using Bael in Claude Code

Start repository exploration with `bael_overview` instead of broad recursive reads.

## MCP Tools

- `bael_overview(path, top_hotspots?, line_threshold?)`: compact repo digest (languages, roles, top dirs, presets, hotspots).
- `bael_tree(path, depth?, roles?)`: Unicode tree with line counts and role tags.
- `bael_stats(path, top?, threshold?)`: complete statistical x-ray and hotspot list.
- `bael_pack(path, paths?, globs?, roles?, preset?, mode?, budget?, toc?, diff_base?)`: deterministic Markdown pack with strict token budget enforcement.

## CLI Usage

```bash
bael overview . --md
bael stats . --top 10
bael pack . --preset core --budget 32k --toc
bael pack . --mode diff
```
