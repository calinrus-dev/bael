import { useCallback, useEffect, useMemo, useState } from "react";
import { AgentsView } from "./features/agents/AgentsView";
import { AnalyticsView } from "./features/analytics/AnalyticsView";
import { AuditView } from "./features/audit/AuditView";
import { BrainView } from "./features/brain/BrainView";
import { ExporterView } from "./features/exporter/ExporterView";
import { GitHubView } from "./features/git/GitHubView";
import { GraphView } from "./features/graph/GraphView";
import { ProjectsView } from "./features/projects/ProjectsView";
import {
  addProject,
  getAgentStatus,
  isTauriRuntime,
  listProjects,
  loadWorkspaceSnapshot,
  removeProject,
} from "./lib/ipc";
import type {
  AgentIntegrationInfo,
  NavViewId,
  ProjectCardData,
  WorkspaceSnapshot,
} from "./lib/types";
import { AppShell } from "./ui/organisms/AppShell";
import { CommandPalette, type PaletteAction } from "./ui/organisms/CommandPalette";

function resolveInitialView(): NavViewId {
  if (typeof window === "undefined") return "exporter";
  const param = new URLSearchParams(window.location.search).get("view");
  const valid: NavViewId[] = [
    "projects",
    "exporter",
    "graph",
    "analytics",
    "audit",
    "agents",
    "git",
    "brain",
  ];
  if (param && valid.includes(param as NavViewId)) {
    return param as NavViewId;
  }
  return "exporter";
}

export function App() {
  const [activeView, setActiveView] = useState<NavViewId>(resolveInitialView);
  const [sidebarCollapsed, setSidebarCollapsed] = useState(false);
  const [paletteOpen, setPaletteOpen] = useState(false);

  const [projects, setProjects] = useState<ProjectCardData[]>([]);
  const [activeProjectPath, setActiveProjectPath] = useState<string | null>(null);
  const [snapshot, setSnapshot] = useState<WorkspaceSnapshot | null>(null);
  const [agentInfo, setAgentInfo] = useState<AgentIntegrationInfo | null>(null);
  const [lineThreshold, setLineThreshold] = useState<number>(500);
  const [loading, setLoading] = useState(false);
  const [projectError, setProjectError] = useState<string | null>(null);
  const [pendingPreset, setPendingPreset] = useState<string | null>(null);
  const [folderFilter, setFolderFilter] = useState<string | null>(null);
  const [graphInspectFile, setGraphInspectFile] = useState<string | null>(null);

  const isBrowserPreview = !isTauriRuntime();

  const refreshProjects = useCallback(async () => {
    const list = await listProjects();
    setProjects(list);
    setActiveProjectPath((current) => {
      if (current && list.some((p) => p.record.path === current)) return current;
      const firstValid = list.find((p) => p.exists) ?? list[0];
      return firstValid?.record.path ?? null;
    });
  }, []);

  const refreshSnapshot = useCallback(
    async (root: string, customThreshold?: number) => {
      setLoading(true);
      try {
        const snap = await loadWorkspaceSnapshot(root, customThreshold, 20);
        setSnapshot(snap);
        setLineThreshold(snap.stats.line_threshold);
      } catch (err: unknown) {
        setProjectError(err instanceof Error ? err.message : String(err));
      } finally {
        setLoading(false);
      }
    },
    [],
  );

  useEffect(() => {
    void refreshProjects();
    void getAgentStatus().then(setAgentInfo).catch(() => {});
  }, [refreshProjects]);

  useEffect(() => {
    if (!activeProjectPath) {
      setSnapshot(null);
      return;
    }
    void refreshSnapshot(activeProjectPath);
  }, [activeProjectPath, refreshSnapshot]);

  // Global Ctrl+K / Cmd+K shortcut for Command Palette.
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        setPaletteOpen((prev) => !prev);
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, []);

  async function handleAddProject(path: string, name?: string) {
    setProjectError(null);
    try {
      const added = await addProject(path, name);
      await refreshProjects();
      setActiveProjectPath(added.path);
    } catch (err: unknown) {
      setProjectError(err instanceof Error ? err.message : String(err));
    }
  }

  async function handleRemoveProject(target: string) {
    setProjectError(null);
    try {
      await removeProject(target);
      await refreshProjects();
    } catch (err: unknown) {
      setProjectError(err instanceof Error ? err.message : String(err));
    }
  }

  function handleOpenProject(path: string, preset?: string) {
    setFolderFilter(null);
    setActiveProjectPath(path);
    if (preset) {
      setPendingPreset(preset);
    }
    setActiveView("exporter");
  }

  function handleChangeThreshold(nextThreshold: number) {
    setLineThreshold(nextThreshold);
    if (activeProjectPath) {
      void refreshSnapshot(activeProjectPath, nextThreshold);
    }
  }

  function handleInspectFileInGraph(filePath: string) {
    setGraphInspectFile(filePath);
    setActiveView("graph");
  }

  const paletteActions = useMemo<PaletteAction[]>(() => {
    const navItems: PaletteAction[] = [
      {
        id: "nav-projects",
        group: "Navigation",
        label: "Projects Hub",
        detail: "Manage local repositories",
        onSelect: () => setActiveView("projects"),
      },
      {
        id: "nav-exporter",
        group: "Navigation",
        label: "Context Exporter",
        detail: "Pack Full / Skeleton / Tree / Diff",
        onSelect: () => setActiveView("exporter"),
      },
      {
        id: "nav-graph",
        group: "Navigation",
        label: "Graph & AST",
        detail: "Dependency graph, Blast Radius & AST symbol slices",
        onSelect: () => setActiveView("graph"),
      },
      {
        id: "nav-analytics",
        group: "Navigation",
        label: "Analytics & X-Ray",
        detail: "Roles, languages, treemap & hotspots",
        onSelect: () => setActiveView("analytics"),
      },
      {
        id: "nav-audit",
        group: "Navigation",
        label: "Quality Audit",
        detail: "Rules, cycles, layer boundaries & markers",
        onSelect: () => setActiveView("audit"),
      },
      {
        id: "nav-git",
        group: "Navigation",
        label: "Git & GitHub",
        detail: "Working tree, PRs, Issues, CI Watch & surgical failure logs",
        onSelect: () => setActiveView("git"),
      },
      {
        id: "nav-brain",
        group: "Navigation",
        label: "Docs & Brain",
        detail: "Shared .bael/memory/ BM25 search & project Markdown docs",
        onSelect: () => setActiveView("brain"),
      },
      {
        id: "nav-agents",
        group: "Navigation",
        label: "Agents & MCP",
        detail: "Antigravity, Codex, Claude Code (14 tools)",
        onSelect: () => setActiveView("agents"),
      },
    ];

    const projectItems: PaletteAction[] = projects.map((p) => ({
      id: `proj-${p.record.path}`,
      group: "Project",
      label: p.record.name,
      detail: p.record.path,
      onSelect: () => handleOpenProject(p.record.path),
    }));

    const presetItems: PaletteAction[] = (snapshot?.config.presets ?? []).map((preset) => ({
      id: `preset-${preset.name}`,
      group: "Preset",
      label: `Apply preset: ${preset.name}`,
      detail: preset.description ?? preset.mode,
      onSelect: () => {
        setPendingPreset(preset.name);
        setActiveView("exporter");
      },
    }));

    const utilItems: PaletteAction[] = [
      {
        id: "act-rescan",
        group: "Action",
        label: "Rescan active repository",
        detail: activeProjectPath ?? "none",
        onSelect: () => {
          if (activeProjectPath) void refreshSnapshot(activeProjectPath, lineThreshold);
        },
      },
      {
        id: "act-sidebar",
        group: "Action",
        label: sidebarCollapsed ? "Expand navigation rail" : "Collapse navigation rail",
        onSelect: () => setSidebarCollapsed((v) => !v),
      },
    ];

    return [...navItems, ...projectItems, ...presetItems, ...utilItems];
  }, [projects, snapshot, activeProjectPath, lineThreshold, sidebarCollapsed, refreshSnapshot]);

  return (
    <>
      <AppShell
        activeView={activeView}
        onSelectView={setActiveView}
        sidebarCollapsed={sidebarCollapsed}
        onToggleSidebar={() => setSidebarCollapsed((v) => !v)}
        projects={projects}
        activeProjectPath={activeProjectPath}
        onSelectProject={(path) => {
          setFolderFilter(null);
          setActiveProjectPath(path);
        }}
        snapshot={snapshot}
        loading={loading}
        onRefresh={() => {
          if (activeProjectPath) void refreshSnapshot(activeProjectPath, lineThreshold);
        }}
        onOpenCommandPalette={() => setPaletteOpen(true)}
        mcpToolCount={agentInfo?.tools.length ?? 14}
        isBrowserPreview={isBrowserPreview}
      >
        {activeView === "projects" ? (
          <ProjectsView
            projects={projects}
            activeProjectPath={activeProjectPath}
            error={projectError}
            onAddProject={handleAddProject}
            onRemoveProject={handleRemoveProject}
            onOpenProject={handleOpenProject}
          />
        ) : activeView === "exporter" ? (
          <ExporterView
            snapshot={snapshot}
            initialPreset={pendingPreset}
            initialFolderFilter={folderFilter}
            onClearInitialPreset={() => setPendingPreset(null)}
          />
        ) : activeView === "graph" ? (
          <GraphView
            snapshot={snapshot}
            initialFile={graphInspectFile}
            onClearInitialFile={() => setGraphInspectFile(null)}
          />
        ) : activeView === "analytics" ? (
          <AnalyticsView
            snapshot={snapshot}
            lineThreshold={lineThreshold}
            onChangeLineThreshold={handleChangeThreshold}
            onOpenFolderInExporter={(folder) => {
              setFolderFilter(folder);
              setActiveView("exporter");
            }}
          />
        ) : activeView === "audit" ? (
          <AuditView snapshot={snapshot} onInspectFile={handleInspectFileInGraph} />
        ) : activeView === "git" ? (
          <GitHubView snapshot={snapshot} />
        ) : activeView === "brain" ? (
          <BrainView snapshot={snapshot} />
        ) : (
          <AgentsView agentInfo={agentInfo} />
        )}
      </AppShell>

      <CommandPalette
        open={paletteOpen}
        onClose={() => setPaletteOpen(false)}
        actions={paletteActions}
      />
    </>
  );
}
