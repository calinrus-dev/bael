import { useCallback, useEffect, useState } from "react";
import { BookOpen, Brain, Columns2, RefreshCw } from "lucide-react";
import {
  addMemoryEntry,
  deleteMemoryEntry,
  listMemoryEntries,
  listProjectDocs,
  queryMemoryEntries,
  readProjectDoc,
} from "../../lib/ipc";
import type {
  MemoryEntry,
  MemoryQueryHit,
  NewMemoryEntryArgs,
  ProjectDocContent,
  ProjectDocSummary,
  WorkspaceSnapshot,
} from "../../lib/types";
import { Badge } from "../../ui/atoms/Badge";
import { Button } from "../../ui/atoms/Button";
import { EmptyState } from "../../ui/molecules/EmptyState";
import { DocsPanel } from "./DocsPanel";
import { MemoryEntryModal } from "./MemoryEntryModal";
import { type KindFilter, MemoryPanel } from "./MemoryPanel";

export interface BrainViewProps {
  snapshot: WorkspaceSnapshot | null;
}

type BrainLayout = "split" | "memory" | "docs";

export function BrainView({ snapshot }: BrainViewProps) {
  const root = snapshot?.overview.root ?? null;

  const [layout, setLayout] = useState<BrainLayout>("split");
  const [modalOpen, setModalOpen] = useState(false);

  // Memory state
  const [entries, setEntries] = useState<MemoryEntry[]>([]);
  const [hits, setHits] = useState<MemoryQueryHit[] | null>(null);
  const [searchQuery, setSearchQuery] = useState("");
  const [kindFilter, setKindFilter] = useState<KindFilter>("all");
  const [memoryLoading, setMemoryLoading] = useState(false);
  const [memoryError, setMemoryError] = useState<string | null>(null);

  // Docs state
  const [docs, setDocs] = useState<ProjectDocSummary[]>([]);
  const [selectedDocPath, setSelectedDocPath] = useState<string | null>(null);
  const [docContent, setDocContent] = useState<ProjectDocContent | null>(null);
  const [docsLoading, setDocsLoading] = useState(false);
  const [docsError, setDocsError] = useState<string | null>(null);

  const loadMemory = useCallback(async () => {
    if (!root) return;
    setMemoryLoading(true);
    setMemoryError(null);
    const kind = kindFilter === "all" ? null : kindFilter;
    try {
      if (searchQuery.trim()) {
        const res = await queryMemoryEntries(root, searchQuery.trim(), kind, null, 30);
        setHits(res);
      } else {
        setHits(null);
        const list = await listMemoryEntries(root, kind, null);
        setEntries(list);
      }
    } catch (err: unknown) {
      setMemoryError(err instanceof Error ? err.message : String(err));
    } finally {
      setMemoryLoading(false);
    }
  }, [root, kindFilter, searchQuery]);

  const loadDocs = useCallback(async () => {
    if (!root) return;
    setDocsLoading(true);
    setDocsError(null);
    try {
      const discovered = await listProjectDocs(root);
      setDocs(discovered);
      setSelectedDocPath((prev) => {
        if (prev && discovered.some((d) => d.path === prev)) return prev;
        return discovered[0]?.path ?? null;
      });
    } catch (err: unknown) {
      setDocsError(err instanceof Error ? err.message : String(err));
    } finally {
      setDocsLoading(false);
    }
  }, [root]);

  useEffect(() => {
    if (!root) {
      setEntries([]);
      setHits(null);
      setDocs([]);
      setSelectedDocPath(null);
      setDocContent(null);
      return;
    }
    const timer = window.setTimeout(() => {
      void loadMemory();
    }, 120);
    return () => window.clearTimeout(timer);
  }, [root, loadMemory]);

  useEffect(() => {
    if (!root) return;
    void loadDocs();
  }, [root, loadDocs]);

  useEffect(() => {
    if (!root || !selectedDocPath) {
      setDocContent(null);
      return;
    }
    let cancelled = false;
    setDocsLoading(true);
    setDocsError(null);
    void readProjectDoc(root, selectedDocPath)
      .then((content) => {
        if (!cancelled) setDocContent(content);
      })
      .catch((err: unknown) => {
        if (!cancelled) setDocsError(err instanceof Error ? err.message : String(err));
      })
      .finally(() => {
        if (!cancelled) setDocsLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [root, selectedDocPath]);

  async function handleAddEntry(args: NewMemoryEntryArgs) {
    if (!root) return;
    await addMemoryEntry(root, args);
    await loadMemory();
  }

  async function handleDeleteEntry(id: string) {
    if (!root) return;
    setMemoryError(null);
    try {
      await deleteMemoryEntry(root, id);
      await loadMemory();
    } catch (err: unknown) {
      setMemoryError(err instanceof Error ? err.message : String(err));
    }
  }

  if (!snapshot) {
    return (
      <EmptyState
        icon={<BookOpen size={20} />}
        title="Select a project to open Docs & Brain"
        description="Open a local repository from Projects Hub to search shared `.bael/memory/` notes and browse project Markdown documentation."
      />
    );
  }

  return (
    <div className="flex flex-col h-full min-h-0 gap-3">
      {/* Compact Workspace Switcher Strip */}
      <div className="flex flex-wrap items-center justify-between gap-2 rounded-[10px] bg-[var(--bg-card)] border border-[var(--border-subtle)] px-3.5 py-2 shrink-0">
        <div className="flex flex-wrap items-center gap-2">
          <div
            className="flex items-center gap-1 p-0.5 rounded-[7px] bg-[var(--bg-panel)] border border-[var(--border-subtle)]"
            role="tablist"
            aria-label="Docs and Brain workspace layout"
          >
            <button
              type="button"
              role="tab"
              aria-selected={layout === "split"}
              onClick={() => setLayout("split")}
              className={`inline-flex items-center gap-1.5 h-6 px-2.5 rounded-[5px] text-[12px] font-medium cursor-pointer border-0 transition-colors ${
                layout === "split"
                  ? "bg-[var(--bg-active)] text-[var(--text-primary)]"
                  : "bg-transparent text-[var(--text-secondary)] hover:text-[var(--text-primary)]"
              }`}
            >
              <Columns2 size={12} />
              Split Bento
            </button>
            <button
              type="button"
              role="tab"
              aria-selected={layout === "memory"}
              onClick={() => setLayout("memory")}
              className={`inline-flex items-center gap-1.5 h-6 px-2.5 rounded-[5px] text-[12px] font-medium cursor-pointer border-0 transition-colors ${
                layout === "memory"
                  ? "bg-[var(--bg-active)] text-[var(--text-primary)]"
                  : "bg-transparent text-[var(--text-secondary)] hover:text-[var(--text-primary)]"
              }`}
            >
              <Brain size={12} />
              Shared Memory
            </button>
            <button
              type="button"
              role="tab"
              aria-selected={layout === "docs"}
              onClick={() => setLayout("docs")}
              className={`inline-flex items-center gap-1.5 h-6 px-2.5 rounded-[5px] text-[12px] font-medium cursor-pointer border-0 transition-colors ${
                layout === "docs"
                  ? "bg-[var(--bg-active)] text-[var(--text-primary)]"
                  : "bg-transparent text-[var(--text-secondary)] hover:text-[var(--text-primary)]"
              }`}
            >
              <BookOpen size={12} />
              Project Docs
            </button>
          </div>

          <Badge tone="emerald" mono>
            {hits ? hits.length : entries.length} memory
          </Badge>
          <Badge tone="amber" mono>
            {docs.length} docs
          </Badge>
        </div>

        <Button
          size="sm"
          variant="secondary"
          disabled={memoryLoading || docsLoading}
          icon={
            <RefreshCw
              size={12}
              className={memoryLoading || docsLoading ? "animate-spin" : ""}
            />
          }
          onClick={() => {
            void loadMemory();
            void loadDocs();
          }}
        >
          Refresh
        </Button>
      </div>

      {/* Main Split / Focused Bento Panels */}
      <div
        className={`flex-1 min-h-0 grid gap-3 ${
          layout === "split" ? "grid-cols-1 xl:grid-cols-2" : "grid-cols-1"
        }`}
      >
        {layout !== "docs" ? (
          <MemoryPanel
            entries={entries}
            hits={hits}
            searchQuery={searchQuery}
            onChangeSearchQuery={setSearchQuery}
            kindFilter={kindFilter}
            onChangeKindFilter={setKindFilter}
            loading={memoryLoading}
            error={memoryError}
            onOpenNewModal={() => setModalOpen(true)}
            onDeleteEntry={handleDeleteEntry}
            expandedGrid={layout === "memory"}
          />
        ) : null}

        {layout !== "memory" ? (
          <DocsPanel
            docs={docs}
            selectedPath={selectedDocPath}
            onSelectDoc={setSelectedDocPath}
            docContent={docContent}
            loading={docsLoading}
            error={docsError}
            expandedLayout={layout === "docs"}
          />
        ) : null}
      </div>

      <MemoryEntryModal
        open={modalOpen}
        onClose={() => setModalOpen(false)}
        onSubmit={handleAddEntry}
      />
    </div>
  );
}
