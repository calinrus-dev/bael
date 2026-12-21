import { invoke } from "@tauri-apps/api/core";
import { open, save } from "@tauri-apps/plugin-dialog";
import type {
  AgentIntegrationInfo,
  AuditReport,
  CiFailuresReport,
  CommitEntry,
  DependencyGraph,
  FileOutline,
  GitHubStatusReport,
  GitStatusReport,
  ImpactReport,
  MemoryEntry,
  MemoryKind,
  MemoryQueryHit,
  NewMemoryEntryArgs,
  PackCommandArgs,
  PackOutput,
  ProjectCardData,
  ProjectDocContent,
  ProjectDocSummary,
  ProjectRecord,
  SymbolSlice,
  WorkspaceSnapshot,
} from "./types";
import {
  previewAddProject,
  previewAgentInfo,
  previewBuildGraph,
  previewComputeImpact,
  previewListProjects,
  previewLoadSnapshot,
  previewOutlineFile,
  previewPackContext,
  previewRemoveProject,
  previewRunAudit,
  previewSliceSymbol,
} from "./previewFixture";
import {
  previewGhCiFailures,
  previewGhStatus,
  previewGitStatus,
  previewGitTimeline,
  previewListProjectDocs,
  previewMemoryAdd,
  previewMemoryDelete,
  previewMemoryList,
  previewMemoryQuery,
  previewReadProjectDoc,
} from "./previewFixtureGitMemory";

declare global {
  interface Window {
    __TAURI_INTERNALS__?: unknown;
  }
}

export function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && Boolean(window.__TAURI_INTERNALS__);
}

export async function listProjects(): Promise<ProjectCardData[]> {
  if (!isTauriRuntime()) {
    return previewListProjects();
  }
  return invoke<ProjectCardData[]>("list_projects");
}

export async function addProject(path: string, name?: string): Promise<ProjectRecord> {
  if (!isTauriRuntime()) {
    return previewAddProject(path, name);
  }
  return invoke<ProjectRecord>("add_project", { path, name: name ?? null });
}

export async function removeProject(target: string): Promise<void> {
  if (!isTauriRuntime()) {
    previewRemoveProject(target);
    return;
  }
  await invoke<void>("remove_project", { target });
}

export async function loadWorkspaceSnapshot(
  root: string,
  lineThreshold?: number,
  topHotspots?: number,
): Promise<WorkspaceSnapshot> {
  if (!isTauriRuntime()) {
    return previewLoadSnapshot(root, lineThreshold, topHotspots);
  }
  return invoke<WorkspaceSnapshot>("load_workspace_snapshot", {
    root,
    lineThreshold: lineThreshold ?? null,
    topHotspots: topHotspots ?? null,
  });
}

export async function packContext(args: PackCommandArgs): Promise<PackOutput> {
  if (!isTauriRuntime()) {
    return previewPackContext(args);
  }
  return invoke<PackOutput>("pack_context", { args });
}

export async function copyMarkdown(text: string): Promise<void> {
  if (!isTauriRuntime()) {
    if (navigator.clipboard) {
      await navigator.clipboard.writeText(text);
    }
    return;
  }
  await invoke<void>("copy_markdown", { text });
}

export async function saveMarkdownWithDialog(
  defaultFileName: string,
  content: string,
): Promise<string | null> {
  if (!isTauriRuntime()) {
    const blob = new Blob([content], { type: "text/markdown;charset=utf-8" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = defaultFileName;
    a.click();
    URL.revokeObjectURL(url);
    return defaultFileName;
  }

  const target = await save({
    title: "Save Bael Markdown Export",
    defaultPath: defaultFileName,
    filters: [{ name: "Markdown", extensions: ["md"] }],
  });
  if (!target) {
    return null;
  }
  await invoke<void>("save_markdown", { path: target, content });
  return target;
}

export async function pickProjectFolder(): Promise<string | null> {
  if (!isTauriRuntime()) {
    return null;
  }
  const selected = await open({
    directory: true,
    multiple: false,
    title: "Select Local Repository Folder",
  });
  return typeof selected === "string" ? selected : null;
}

export async function getAgentStatus(): Promise<AgentIntegrationInfo> {
  if (!isTauriRuntime()) {
    return previewAgentInfo();
  }
  return invoke<AgentIntegrationInfo>("get_agent_status");
}

export async function outlineFile(root: string, file: string): Promise<FileOutline> {
  if (!isTauriRuntime()) {
    return previewOutlineFile(file);
  }
  return invoke<FileOutline>("outline_file", { root, file });
}

export async function sliceSymbol(
  root: string,
  file: string,
  symbol: string,
): Promise<SymbolSlice[]> {
  if (!isTauriRuntime()) {
    return previewSliceSymbol(file, symbol);
  }
  return invoke<SymbolSlice[]>("slice_symbol", { root, file, symbol });
}

export async function buildGraph(root: string): Promise<DependencyGraph> {
  if (!isTauriRuntime()) {
    return previewBuildGraph();
  }
  return invoke<DependencyGraph>("build_graph", { root });
}

export async function computeImpact(
  root: string,
  target: string,
  maxDepth?: number | null,
): Promise<ImpactReport> {
  if (!isTauriRuntime()) {
    return previewComputeImpact(target, maxDepth);
  }
  return invoke<ImpactReport>("compute_impact", {
    root,
    target,
    maxDepth: maxDepth ?? null,
  });
}

export async function runAudit(
  root: string,
  rulesPath?: string | null,
): Promise<AuditReport> {
  if (!isTauriRuntime()) {
    return previewRunAudit();
  }
  return invoke<AuditReport>("run_audit", {
    root,
    rulesPath: rulesPath ?? null,
  });
}

// ============================================================================
// Phase 3: Git & GitHub, CI Failure Extraction, Shared Memory & Project Docs
// ============================================================================

export async function getGitStatus(root: string): Promise<GitStatusReport> {
  if (!isTauriRuntime()) {
    return previewGitStatus();
  }
  return invoke<GitStatusReport>("git_status", { root });
}

export async function getGitTimeline(root: string, limit = 20): Promise<CommitEntry[]> {
  if (!isTauriRuntime()) {
    return previewGitTimeline(limit);
  }
  return invoke<CommitEntry[]>("git_timeline", { root, limit });
}

export async function getGhStatus(root: string, limit = 10): Promise<GitHubStatusReport> {
  if (!isTauriRuntime()) {
    return previewGhStatus(limit);
  }
  return invoke<GitHubStatusReport>("gh_status", { root, limit });
}

export async function getGhCiFailures(
  root: string,
  prOrRun?: string | null,
  maxLines = 120,
): Promise<CiFailuresReport> {
  if (!isTauriRuntime()) {
    return previewGhCiFailures(prOrRun);
  }
  return invoke<CiFailuresReport>("gh_ci_failures", {
    root,
    prOrRun: prOrRun?.trim() ? prOrRun.trim() : null,
    maxLines,
  });
}

export async function listMemoryEntries(
  root: string,
  kind?: MemoryKind | null,
  tag?: string | null,
): Promise<MemoryEntry[]> {
  if (!isTauriRuntime()) {
    return previewMemoryList(kind, tag);
  }
  return invoke<MemoryEntry[]>("memory_list", {
    root,
    kind: kind ?? null,
    tag: tag?.trim() ? tag.trim() : null,
  });
}

export async function queryMemoryEntries(
  root: string,
  query: string,
  kind?: MemoryKind | null,
  paths?: string[] | null,
  limit = 25,
): Promise<MemoryQueryHit[]> {
  if (!isTauriRuntime()) {
    return previewMemoryQuery(query, kind, paths, limit);
  }
  return invoke<MemoryQueryHit[]>("memory_query", {
    root,
    query,
    kind: kind ?? null,
    paths: paths && paths.length > 0 ? paths : null,
    limit,
  });
}

export async function addMemoryEntry(
  root: string,
  args: NewMemoryEntryArgs,
): Promise<MemoryEntry> {
  if (!isTauriRuntime()) {
    return previewMemoryAdd(args);
  }
  return invoke<MemoryEntry>("memory_add", { root, args });
}

export async function deleteMemoryEntry(root: string, id: string): Promise<void> {
  if (!isTauriRuntime()) {
    previewMemoryDelete(id);
    return;
  }
  await invoke<void>("memory_delete", { root, id });
}

export async function listProjectDocs(root: string): Promise<ProjectDocSummary[]> {
  if (!isTauriRuntime()) {
    return previewListProjectDocs();
  }
  return invoke<ProjectDocSummary[]>("list_project_docs", { root });
}

export async function readProjectDoc(root: string, path: string): Promise<ProjectDocContent> {
  if (!isTauriRuntime()) {
    return previewReadProjectDoc(path);
  }
  return invoke<ProjectDocContent>("read_project_doc", { root, path });
}
