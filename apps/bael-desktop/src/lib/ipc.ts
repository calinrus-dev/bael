import { invoke } from "@tauri-apps/api/core";
import { open, save } from "@tauri-apps/plugin-dialog";
import type {
  AgentIntegrationInfo,
  AuditReport,
  DependencyGraph,
  FileOutline,
  ImpactReport,
  PackCommandArgs,
  PackOutput,
  ProjectCardData,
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
