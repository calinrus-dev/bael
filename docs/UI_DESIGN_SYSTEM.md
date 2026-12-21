# Desktop UI Design System — Win11 Fluent Obsidian Bento

This document specifies the visual language and atomic component contract for `apps/bael-desktop` (Tauri v2 + React 19 + TypeScript strict + Tailwind CSS v4) on Linux and Windows 11.

## Color Tokens

| Token | Hex / Value | Usage |
| --- | --- | --- |
| `--bg-canvas` | `#090c10` | Application root surface |
| `--bg-panel` | `#0f131a` | Navigation rail & inspector panels |
| `--bg-card` | `#131822` | Bento cards |
| `--bg-hover` | `#19202d` | Interactive row / control hover |
| `--border-subtle` | `rgba(255, 255, 255, 0.07)` | Bento grid dividers & card outlines |
| `--border-hover` | `rgba(255, 255, 255, 0.14)` | Focused / hovered borders |
| `--accent-emerald` | `#10b981` | Primary actions, healthy status, copy confirmation |
| `--accent-amber` | `#f59e0b` | Warnings, hotspot threshold alerts |
| `--accent-cyan` | `#38bdf8` | Active filters, symbols, graph edges |
| `--accent-coral` | `#f43f5e` | Errors, budget overflow, failed checks |

## Typography & Layout

- **UI sans:** `Segoe UI Variable`, `Inter`, system sans.
- **Monospace:** `JetBrains Mono` with `font-variant-numeric: tabular-nums` for file paths, line counts, token estimates, and code blocks.
- **Grid:** `12px` Bento gap, `10px` card radius, `6px` control radius, `1px` crisp borders.
- **Window chrome:** Native Mica Alt translucency on Windows 11 with clean dark obsidian fallback on Linux Wayland/X11.

## Atomic Component Hierarchy (`apps/bael-desktop/src/ui/`)

- **Atoms:** `Button`, `IconButton`, `Checkbox` (tri-state), `Switch`, `Input`, `Badge`, `StatusDot`, `Kbd`, `Divider`, `Tooltip`, `ProgressBar`, `CopyTrigger`.
- **Molecules:** `BentoCard`, `MetricTile`, `TokenMeter`, `FilterChipGroup`, `TreeRow`, `CodeBlock`, `PresetPill`, `SectionHeader`, `EmptyState`.
- **Organisms:** `AppShell` (frameless titlebar + collapsible `NavigationView` + compact `StatusBar`), `CommandPalette` (`Ctrl+K`), `VirtualizedFileTree`, `MarkdownExportWorkbench`, `RepoTreemap` & `BreakdownCharts`.

## Zero Business Logic in TypeScript

All repository scanning, classification, token counting, Markdown packing, preset resolution, and clipboard writes execute inside Rust crates (`bael-scan`, `bael-pack`) exposed through thin typed Tauri commands.
