import { useState } from "react";
import { Brain, FileCode2, Plus, Search, Sparkles, Tag, Trash2 } from "lucide-react";
import { formatShortTimestamp, MEMORY_KIND_META } from "../../lib/format";
import type { MemoryEntry, MemoryKind, MemoryQueryHit } from "../../lib/types";
import { Badge } from "../../ui/atoms/Badge";
import { Button } from "../../ui/atoms/Button";
import { CopyTrigger } from "../../ui/atoms/CopyTrigger";
import { Input } from "../../ui/atoms/Input";
import { BentoCard } from "../../ui/molecules/BentoCard";

export type KindFilter = "all" | MemoryKind;

export interface MemoryPanelProps {
  entries: MemoryEntry[];
  hits: MemoryQueryHit[] | null;
  searchQuery: string;
  onChangeSearchQuery: (q: string) => void;
  kindFilter: KindFilter;
  onChangeKindFilter: (k: KindFilter) => void;
  loading: boolean;
  error: string | null;
  onOpenNewModal: () => void;
  onDeleteEntry: (id: string) => Promise<void>;
  expandedGrid: boolean;
}

const KIND_FILTERS: Array<{ id: KindFilter; label: string }> = [
  { id: "all", label: "All" },
  { id: "decision", label: "Decision" },
  { id: "invariant", label: "Invariant" },
  { id: "pitfall", label: "Pitfall" },
  { id: "note", label: "Note" },
];

function formatEntryMarkdown(entry: MemoryEntry): string {
  const meta: string[] = [`kind: ${entry.kind}`];
  if (entry.tags.length > 0) meta.push(`tags: ${entry.tags.join(", ")}`);
  if (entry.paths.length > 0) meta.push(`paths: ${entry.paths.join(", ")}`);
  if (entry.author) meta.push(`author: ${entry.author}`);
  return `# ${entry.title}\n\n> ${meta.join(" | ")}\n\n${entry.body}\n`;
}

export function MemoryPanel({
  entries,
  hits,
  searchQuery,
  onChangeSearchQuery,
  kindFilter,
  onChangeKindFilter,
  loading,
  error,
  onOpenNewModal,
  onDeleteEntry,
  expandedGrid,
}: MemoryPanelProps) {
  const [confirmDeleteId, setConfirmDeleteId] = useState<string | null>(null);
  const [deletingId, setDeletingId] = useState<string | null>(null);

  const isRankedSearch = searchQuery.trim().length > 0 && hits !== null;
  const displayItems: Array<{ entry: MemoryEntry; hit?: MemoryQueryHit }> = isRankedSearch
    ? hits.map((hit) => ({ entry: hit.entry, hit }))
    : entries.map((entry) => ({ entry }));

  async function handleConfirmDelete(id: string) {
    setDeletingId(id);
    try {
      await onDeleteEntry(id);
      setConfirmDeleteId(null);
    } finally {
      setDeletingId(null);
    }
  }

  return (
    <BentoCard
      title="Shared Agent Memory"
      subtitle={`.bael/memory/ · ${displayItems.length} ${displayItems.length === 1 ? "entry" : "entries"}${isRankedSearch ? " (BM25 ranked)" : ""}`}
      icon={<Brain size={14} />}
      actions={
        <Button
          size="sm"
          variant="primary"
          icon={<Plus size={13} />}
          onClick={onOpenNewModal}
        >
          New Entry
        </Button>
      }
      className="h-full min-h-0"
      bodyClassName="flex flex-col gap-2.5 min-h-0"
    >
      {/* Kind Filter Pills & Live Ranked Search */}
      <div className="flex flex-wrap items-center justify-between gap-2 shrink-0">
        <div
          className="flex flex-wrap items-center gap-1 p-0.5 rounded-[7px] bg-[var(--bg-panel)] border border-[var(--border-subtle)]"
          role="group"
          aria-label="Filter memory by kind"
        >
          {KIND_FILTERS.map((opt) => (
            <button
              key={opt.id}
              type="button"
              aria-pressed={kindFilter === opt.id}
              onClick={() => onChangeKindFilter(opt.id)}
              className={`h-6 px-2.5 rounded-[5px] text-[11.5px] font-medium cursor-pointer transition-colors border-0 ${
                kindFilter === opt.id
                  ? "bg-[var(--bg-active)] text-[var(--text-primary)]"
                  : "bg-transparent text-[var(--text-secondary)] hover:text-[var(--text-primary)]"
              }`}
            >
              {opt.label}
            </button>
          ))}
        </div>

        <Input
          value={searchQuery}
          onChange={(e) => onChangeSearchQuery(e.target.value)}
          placeholder="Search memory (BM25 ranked)..."
          icon={<Search size={13} />}
          aria-label="Search shared agent memory"
          className="flex-1 min-w-[200px] max-w-xs h-7"
        />
      </div>

      {error ? (
        <div className="rounded-[6px] border border-[var(--accent-coral-border)] bg-[var(--accent-coral-soft)] px-3 py-2 text-[12px] text-[#fda4af] shrink-0">
          {error}
        </div>
      ) : null}

      {/* Memory Entry Cards */}
      <div className="flex-1 min-h-0 overflow-y-auto bael-scroll pr-0.5">
        {loading && displayItems.length === 0 ? (
          <div className="py-10 text-center text-[12px] text-[var(--text-muted)]">
            Loading `.bael/memory/` entries...
          </div>
        ) : displayItems.length === 0 ? (
          <div className="py-10 px-4 text-center rounded-[8px] border border-dashed border-[var(--border-hover)] bg-[var(--bg-panel)]">
            <div className="text-[13px] font-medium text-[var(--text-primary)]">
              {searchQuery.trim()
                ? `No memory entries matched “${searchQuery.trim()}”`
                : "No shared memory entries yet"}
            </div>
            <p className="mt-1 mb-0 text-[12px] text-[var(--text-muted)]">
              Record architectural decisions, invariants, and pitfalls in `.bael/memory/` so every AI agent starts informed.
            </p>
          </div>
        ) : (
          <div
            className={`grid gap-2.5 ${
              expandedGrid ? "grid-cols-1 lg:grid-cols-2" : "grid-cols-1"
            }`}
          >
            {displayItems.map(({ entry, hit }) => {
              const kindMeta = MEMORY_KIND_META[entry.kind];
              const confirming = confirmDeleteId === entry.id;
              return (
                <article
                  key={entry.id}
                  className="flex flex-col gap-2 rounded-[8px] bg-[var(--bg-panel)] border border-[var(--border-subtle)] hover:border-[var(--border-hover)] p-3 transition-colors"
                >
                  <div className="flex items-start justify-between gap-2">
                    <div className="flex flex-col gap-1 min-w-0">
                      <div className="flex flex-wrap items-center gap-1.5">
                        <Badge tone={kindMeta.tone} mono>
                          {kindMeta.label}
                        </Badge>
                        {hit ? (
                          <Badge tone="violet" mono>
                            <Sparkles size={10} />
                            score {hit.score.toFixed(2)}
                          </Badge>
                        ) : null}
                        {hit?.path_boosted ? (
                          <Badge tone="cyan" mono>
                            path-boost
                          </Badge>
                        ) : null}
                      </div>
                      <h3 className="m-0 text-[13px] font-semibold text-[var(--text-primary)] leading-snug">
                        {entry.title}
                      </h3>
                    </div>

                    <div className="flex items-center gap-1 shrink-0">
                      <CopyTrigger
                        text={formatEntryMarkdown(entry)}
                        size="sm"
                        variant="ghost"
                        label="Copy"
                        copiedLabel="Copied"
                      />
                      {confirming ? (
                        <Button
                          size="sm"
                          variant="danger"
                          disabled={deletingId === entry.id}
                          onClick={() => void handleConfirmDelete(entry.id)}
                        >
                          {deletingId === entry.id ? "..." : "Confirm"}
                        </Button>
                      ) : (
                        <Button
                          size="sm"
                          variant="ghost"
                          aria-label={`Delete memory entry ${entry.title}`}
                          icon={<Trash2 size={12} />}
                          onClick={() => setConfirmDeleteId(entry.id)}
                        />
                      )}
                    </div>
                  </div>

                  <p className="m-0 text-[12px] text-[var(--text-secondary)] whitespace-pre-line leading-relaxed">
                    {entry.body}
                  </p>

                  {entry.paths.length > 0 ? (
                    <div className="flex flex-wrap items-center gap-1.5">
                      {entry.paths.map((p) => (
                        <Badge key={p} tone="cyan" mono>
                          <FileCode2 size={10} />
                          {p}
                        </Badge>
                      ))}
                    </div>
                  ) : null}

                  <div className="flex flex-wrap items-center justify-between gap-2 pt-1.5 border-t border-[var(--border-subtle)] text-[10.5px] font-mono-tabular text-[var(--text-muted)]">
                    <div className="flex flex-wrap items-center gap-1">
                      {entry.tags.map((t) => (
                        <span
                          key={t}
                          className="inline-flex items-center gap-0.5 rounded-[4px] bg-[var(--bg-card)] px-1.5 py-0.5 text-[var(--text-secondary)]"
                        >
                          <Tag size={9} />
                          {t}
                        </span>
                      ))}
                    </div>
                    <span>
                      {entry.author ? `${entry.author} · ` : ""}
                      {formatShortTimestamp(entry.updated)}
                    </span>
                  </div>
                </article>
              );
            })}
          </div>
        )}
      </div>
    </BentoCard>
  );
}
