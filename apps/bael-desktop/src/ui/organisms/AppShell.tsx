import type { ReactNode } from "react";
import {
  BarChart3,
  BookOpen,
  Bot,
  ChevronDown,
  FileCode,
  FolderKanban,
  GitBranch,
  Network,
  PanelLeftClose,
  PanelLeftOpen,
  RefreshCw,
  Search,
  ShieldCheck,
} from "lucide-react";
import { formatCompact, formatNumber } from "../../lib/format";
import type { NavViewId, ProjectCardData, WorkspaceSnapshot } from "../../lib/types";
import { Badge } from "../atoms/Badge";
import { IconButton } from "../atoms/IconButton";
import { Kbd } from "../atoms/Kbd";
import { StatusDot } from "../atoms/StatusDot";

export interface AppShellProps {
  activeView: NavViewId;
  onSelectView: (view: NavViewId) => void;
  sidebarCollapsed: boolean;
  onToggleSidebar: () => void;
  projects: ProjectCardData[];
  activeProjectPath: string | null;
  onSelectProject: (path: string) => void;
  snapshot: WorkspaceSnapshot | null;
  loading: boolean;
  onRefresh: () => void;
  onOpenCommandPalette: () => void;
  mcpToolCount: number;
  isBrowserPreview: boolean;
  children: ReactNode;
}

interface NavItem {
  id: NavViewId;
  label: string;
  icon: ReactNode;
  phase?: "P3";
}

const PRIMARY_NAV: NavItem[] = [
  { id: "projects", label: "Projects Hub", icon: <FolderKanban size={16} strokeWidth={1.75} /> },
  { id: "exporter", label: "Context Exporter", icon: <FileCode size={16} strokeWidth={1.75} /> },
  { id: "graph", label: "Graph & AST", icon: <Network size={16} strokeWidth={1.75} /> },
  { id: "analytics", label: "Analytics & X-Ray", icon: <BarChart3 size={16} strokeWidth={1.75} /> },
  { id: "audit", label: "Quality Audit", icon: <ShieldCheck size={16} strokeWidth={1.75} /> },
  { id: "agents", label: "Agents & MCP", icon: <Bot size={16} strokeWidth={1.75} /> },
];

const ROADMAP_NAV: NavItem[] = [
  { id: "git", label: "Git & GitHub", icon: <GitBranch size={16} strokeWidth={1.75} />, phase: "P3" },
  { id: "brain", label: "Docs & Brain", icon: <BookOpen size={16} strokeWidth={1.75} />, phase: "P3" },
];

export function AppShell({
  activeView,
  onSelectView,
  sidebarCollapsed,
  onToggleSidebar,
  projects,
  activeProjectPath,
  onSelectProject,
  snapshot,
  loading,
  onRefresh,
  onOpenCommandPalette,
  mcpToolCount,
  isBrowserPreview,
  children,
}: AppShellProps) {
  const overview = snapshot?.overview ?? null;
  const hotspotAlerts =
    snapshot?.stats.hotspots.filter((h) => h.exceeds_threshold).length ?? 0;

  return (
    <div className="flex flex-col h-full w-full bg-[var(--bg-canvas)] text-[var(--text-primary)] overflow-hidden">
      {/* Top Bar */}
      <header className="flex items-center justify-between gap-3 h-11 px-3 bg-[var(--bg-panel)] border-b border-[var(--border-subtle)] shrink-0">
        <div className="flex items-center gap-2.5 min-w-0">
          <IconButton
            label={sidebarCollapsed ? "Expand navigation" : "Collapse navigation"}
            size="sm"
            onClick={onToggleSidebar}
          >
            {sidebarCollapsed ? <PanelLeftOpen size={15} /> : <PanelLeftClose size={15} />}
          </IconButton>

          {/* Brand Emblem */}
          <div className="flex items-center gap-2 select-none">
            <svg
              width="20"
              height="20"
              viewBox="0 0 256 256"
              aria-hidden="true"
              className="shrink-0"
            >
              <polygon
                points="128,24 222,78 222,178 128,232 34,178 34,78"
                fill="#131822"
                stroke="#243042"
                strokeWidth="12"
              />
              <polygon points="128,24 222,78 128,132 34,78" fill="#10b981" />
              <polygon points="128,132 222,78 222,178 128,232" fill="#10b981" fillOpacity="0.35" />
            </svg>
            <span className="font-semibold tracking-[0.12em] text-[12px] text-[var(--text-primary)]">
              BAEL
            </span>
          </div>

          <span className="h-4 w-px bg-[var(--border-subtle)] mx-0.5" aria-hidden="true" />

          {/* Active Project Switcher */}
          <div className="relative flex items-center">
            <label htmlFor="bael-project-switcher" className="sr-only">
              Active repository
            </label>
            <select
              id="bael-project-switcher"
              value={activeProjectPath ?? ""}
              onChange={(e) => {
                if (e.target.value) onSelectProject(e.target.value);
              }}
              className="appearance-none h-7 pl-2.5 pr-7 rounded-[6px] bg-[var(--bg-card)] border border-[var(--border-subtle)] hover:border-[var(--border-hover)] text-[12px] font-medium text-[var(--text-primary)] font-mono-tabular cursor-pointer focus:border-[var(--accent-cyan)]"
            >
              {projects.length === 0 ? (
                <option value="">No project selected</option>
              ) : (
                projects.map((p) => (
                  <option
                    key={p.record.path}
                    value={p.record.path}
                    className="bg-[#0f131a] text-[#eef2f8]"
                  >
                    {p.record.name}
                  </option>
                ))
              )}
            </select>
            <ChevronDown
              size={13}
              className="pointer-events-none absolute right-2 text-[var(--text-muted)]"
            />
          </div>

          {overview?.branch ? (
            <Badge tone={overview.is_dirty ? "amber" : "emerald"} mono>
              <GitBranch size={11} />
              {overview.branch}
              {overview.is_dirty ? "*" : ""}
            </Badge>
          ) : null}
        </div>

        {/* Center/Right Controls */}
        <div className="flex items-center gap-2 shrink-0">
          <button
            type="button"
            onClick={onOpenCommandPalette}
            className="flex items-center justify-between gap-2 h-7 px-2.5 w-64 rounded-[6px] bg-[var(--bg-canvas)] border border-[var(--border-subtle)] hover:border-[var(--border-hover)] text-[12px] text-[var(--text-muted)] cursor-pointer transition-colors"
          >
            <span className="inline-flex items-center gap-2 truncate">
              <Search size={13} className="shrink-0" />
              <span>Command palette...</span>
            </span>
            <Kbd>Ctrl+K</Kbd>
          </button>

          <IconButton
            label="Rescan active repository"
            size="sm"
            disabled={!activeProjectPath || loading}
            onClick={onRefresh}
          >
            <RefreshCw size={14} className={loading ? "animate-spin text-[var(--accent-cyan)]" : ""} />
          </IconButton>
        </div>
      </header>

      {/* Main Split: Collapsible Win11 NavigationView + Workspace */}
      <div className="flex flex-1 min-h-0 overflow-hidden">
        <nav
          aria-label="Primary workbench navigation"
          className={`flex flex-col justify-between shrink-0 bg-[var(--bg-panel)] border-r border-[var(--border-subtle)] py-2.5 px-2 transition-[width] duration-150 ${
            sidebarCollapsed ? "w-14" : "w-52"
          }`}
        >
          <div className="flex flex-col gap-1">
            {!sidebarCollapsed ? (
              <div className="px-2 pb-1 text-[10px] font-semibold uppercase tracking-[0.08em] text-[var(--text-muted)]">
                Workbench
              </div>
            ) : null}
            {PRIMARY_NAV.map((item) => {
              const active = activeView === item.id;
              return (
                <button
                  key={item.id}
                  type="button"
                  aria-current={active ? "page" : undefined}
                  title={sidebarCollapsed ? item.label : undefined}
                  onClick={() => onSelectView(item.id)}
                  className={`relative flex items-center gap-2.5 h-8 px-2.5 rounded-[6px] text-[13px] cursor-pointer transition-colors duration-100 border ${
                    active
                      ? "bg-[var(--bg-active)] text-[var(--text-primary)] font-medium border-[var(--border-hover)]"
                      : "bg-transparent text-[var(--text-secondary)] border-transparent hover:bg-[var(--bg-hover)] hover:text-[var(--text-primary)]"
                  } ${sidebarCollapsed ? "justify-center px-0" : ""}`}
                >
                  {active ? (
                    <span
                      aria-hidden="true"
                      className="absolute left-0 top-1.5 bottom-1.5 w-[3px] rounded-r-full bg-[var(--accent-emerald)]"
                    />
                  ) : null}
                  <span className={active ? "text-[var(--accent-emerald)]" : ""}>{item.icon}</span>
                  {!sidebarCollapsed ? <span className="truncate">{item.label}</span> : null}
                </button>
              );
            })}

            <div className="my-2 h-px bg-[var(--border-subtle)]" />

            {!sidebarCollapsed ? (
              <div className="px-2 pb-1 text-[10px] font-semibold uppercase tracking-[0.08em] text-[var(--text-muted)]">
                Roadmap
              </div>
            ) : null}
            {ROADMAP_NAV.map((item) => {
              const active = activeView === item.id;
              return (
                <button
                  key={item.id}
                  type="button"
                  aria-current={active ? "page" : undefined}
                  title={sidebarCollapsed ? `${item.label} (${item.phase})` : undefined}
                  onClick={() => onSelectView(item.id)}
                  className={`relative flex items-center gap-2.5 h-8 px-2.5 rounded-[6px] text-[12px] cursor-pointer transition-colors duration-100 border ${
                    active
                      ? "bg-[var(--bg-active)] text-[var(--text-primary)] border-[var(--border-hover)]"
                      : "bg-transparent text-[var(--text-muted)] border-transparent hover:bg-[var(--bg-hover)] hover:text-[var(--text-secondary)]"
                  } ${sidebarCollapsed ? "justify-center px-0" : ""}`}
                >
                  <span>{item.icon}</span>
                  {!sidebarCollapsed ? (
                    <>
                      <span className="truncate">{item.label}</span>
                      {item.phase ? (
                        <span className="ml-auto font-mono-tabular text-[10px] text-[var(--text-muted)]">
                          {item.phase}
                        </span>
                      ) : null}
                    </>
                  ) : null}
                </button>
              );
            })}
          </div>

          {!sidebarCollapsed ? (
            <div className="rounded-[8px] bg-[var(--bg-card)] border border-[var(--border-subtle)] p-2.5 text-[11px] text-[var(--text-muted)]">
              <div className="flex items-center justify-between">
                <span className="font-medium text-[var(--text-secondary)]">Bael Core</span>
                <span className="font-mono-tabular">v0.1.0</span>
              </div>
              <div className="mt-1 font-mono-tabular text-[10px] text-[var(--text-muted)]">
                Rust 2024 · Tauri v2
              </div>
            </div>
          ) : null}
        </nav>

        <main className="flex-1 min-w-0 min-h-0 overflow-hidden p-3">
          <h1 className="sr-only">
            Bael — {PRIMARY_NAV.find((n) => n.id === activeView)?.label ?? ROADMAP_NAV.find((n) => n.id === activeView)?.label ?? "Workbench"}
          </h1>
          {children}
        </main>
      </div>

      {/* Compact Bottom StatusBar */}
      <footer className="flex items-center justify-between gap-4 h-7 px-3 bg-[var(--bg-panel)] border-t border-[var(--border-subtle)] text-[11px] text-[var(--text-secondary)] shrink-0">
        <div className="flex items-center gap-3 min-w-0 font-mono-tabular">
          {overview ? (
            <>
              <StatusDot tone="emerald" label={`Indexed ${formatNumber(overview.total_files)} files in ${overview.scan_ms} ms`} />
              <span className="text-[var(--text-muted)]">·</span>
              <span>{formatNumber(overview.total_lines)} L</span>
              <span className="text-[var(--text-muted)]">·</span>
              <span>~{formatCompact(overview.total_tokens)} tok</span>
              <span className="text-[var(--text-muted)]">·</span>
              <span className={hotspotAlerts > 0 ? "text-[var(--accent-amber)]" : "text-[var(--text-muted)]"}>
                {hotspotAlerts} hotspot {hotspotAlerts === 1 ? "alert" : "alerts"}
              </span>
            </>
          ) : (
            <StatusDot tone="muted" label="No active repository loaded" />
          )}
        </div>

        <div className="flex items-center gap-3 shrink-0 font-mono-tabular">
          <StatusDot tone="cyan" label={`MCP stdio ready (${mcpToolCount} tools)`} />
          {isBrowserPreview ? (
            <Badge tone="amber">Browser Preview · sample_polyglot</Badge>
          ) : null}
        </div>
      </footer>
    </div>
  );
}
