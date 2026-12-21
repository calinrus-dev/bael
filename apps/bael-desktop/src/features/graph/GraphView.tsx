import { useEffect, useMemo, useState } from "react";
import { AlertCircle, Braces, GitFork, Network, Search, Zap } from "lucide-react";
import { buildGraph, computeImpact } from "../../lib/ipc";
import type { DependencyGraph, ImpactReport, WorkspaceSnapshot } from "../../lib/types";
import { Badge } from "../../ui/atoms/Badge";
import { Input } from "../../ui/atoms/Input";
import { BentoCard } from "../../ui/molecules/BentoCard";
import { EmptyState } from "../../ui/molecules/EmptyState";
import {
  DependencyGraphCanvas,
  type GraphFilterMode,
} from "../../ui/organisms/DependencyGraphCanvas";
import { AstPanel } from "./AstPanel";

export interface GraphViewProps {
  snapshot: WorkspaceSnapshot | null;
  initialFile?: string | null;
  onClearInitialFile?: () => void;
}

const FILTER_OPTIONS: Array<{ id: GraphFilterMode; label: string }> = [
  { id: "all", label: "All" },
  { id: "cycles", label: "Cycles" },
  { id: "orphans", label: "Orphans" },
  { id: "blast", label: "Blast Radius" },
];

export function GraphView({ snapshot, initialFile, onClearInitialFile }: GraphViewProps) {
  const [graph, setGraph] = useState<DependencyGraph | null>(null);
  const [graphLoading, setGraphLoading] = useState(false);
  const [graphError, setGraphError] = useState<string | null>(null);

  const [filterMode, setFilterMode] = useState<GraphFilterMode>("all");
  const [search, setSearch] = useState("");
  const [selectedPath, setSelectedPath] = useState<string | null>(null);
  const [impact, setImpact] = useState<ImpactReport | null>(null);

  const root = snapshot?.overview.root ?? null;

  useEffect(() => {
    if (!root) {
      setGraph(null);
      setSelectedPath(null);
      setImpact(null);
      return;
    }

    let cancelled = false;
    setGraphLoading(true);
    setGraphError(null);

    void buildGraph(root)
      .then((res) => {
        if (cancelled) return;
        setGraph(res);
        setSelectedPath((curr) => {
          if (initialFile && res.nodes.some((n) => n.path === initialFile)) {
            return initialFile;
          }
          if (curr && res.nodes.some((n) => n.path === curr)) return curr;
          // Prefer a core `src/` dependency node with incoming edges so Blast Radius & AST shine immediately.
          const bestTarget =
            res.nodes.find((n) => n.in_degree > 0 && n.path.startsWith("src/") && n.language === "mojo") ??
            res.nodes.find((n) => n.in_degree > 0 && n.path.startsWith("src/")) ??
            res.nodes.find((n) => n.in_degree > 0 && n.role === "code") ??
            res.nodes.find((n) => n.in_degree > 0) ??
            res.nodes[0];
          return bestTarget?.path ?? null;
        });
      })
      .catch((err: unknown) => {
        if (!cancelled) {
          setGraphError(err instanceof Error ? err.message : String(err));
        }
      })
      .finally(() => {
        if (!cancelled) setGraphLoading(false);
      });

    return () => {
      cancelled = true;
    };
  }, [root, initialFile]);

  useEffect(() => {
    if (initialFile && graph?.nodes.some((n) => n.path === initialFile)) {
      setSelectedPath(initialFile);
      onClearInitialFile?.();
    }
  }, [initialFile, graph, onClearInitialFile]);

  useEffect(() => {
    if (!root || !selectedPath) {
      setImpact(null);
      return;
    }

    let cancelled = false;
    void computeImpact(root, selectedPath)
      .then((rep) => {
        if (!cancelled) setImpact(rep);
      })
      .catch(() => {
        if (!cancelled) setImpact(null);
      });

    return () => {
      cancelled = true;
    };
  }, [root, selectedPath]);

  const cycleNodeCount = useMemo(() => {
    const s = new Set<string>();
    for (const c of graph?.cycles ?? []) for (const p of c) s.add(p);
    return s.size;
  }, [graph]);

  if (!snapshot) {
    return (
      <EmptyState
        icon={<Network size={20} />}
        title="Select a project to explore Graph & AST"
        description="Open a local repository from Projects Hub to inspect its dependency graph, blast radius, and Tree-sitter symbol outlines."
      />
    );
  }

  return (
    <div className="flex flex-col h-full min-h-0 gap-3">
      {/* Compact Top Control Bar */}
      <div className="flex flex-wrap items-center justify-between gap-2.5 rounded-[10px] bg-[var(--bg-card)] border border-[var(--border-subtle)] px-3 py-2 shrink-0">
        <div className="flex flex-wrap items-center gap-2">
          <div className="flex items-center gap-1 p-0.5 rounded-[7px] bg-[var(--bg-panel)] border border-[var(--border-subtle)]">
            {FILTER_OPTIONS.map((opt) => (
              <button
                key={opt.id}
                type="button"
                aria-pressed={filterMode === opt.id}
                onClick={() => setFilterMode(opt.id)}
                className={`h-6 px-2.5 rounded-[5px] text-[12px] font-medium cursor-pointer transition-colors border-0 ${
                  filterMode === opt.id
                    ? "bg-[var(--bg-active)] text-[var(--text-primary)]"
                    : "bg-transparent text-[var(--text-secondary)] hover:text-[var(--text-primary)]"
                }`}
              >
                {opt.label}
              </button>
            ))}
          </div>

          <Input
            value={search}
            onChange={(e) => setSearch(e.target.value)}
            placeholder="Search graph nodes..."
            icon={<Search size={13} />}
            className="w-56"
            aria-label="Search dependency graph nodes"
          />
        </div>

        <div className="flex flex-wrap items-center gap-1.5">
          <Badge tone="neutral" mono>
            <GitFork size={11} />
            {graph?.nodes.length ?? 0} nodes · {graph?.edges.length ?? 0} edges
          </Badge>
          <Badge tone={(graph?.cycles.length ?? 0) > 0 ? "coral" : "emerald"} mono>
            {graph?.cycles.length ?? 0} cycles{cycleNodeCount > 0 ? ` (${cycleNodeCount})` : ""}
          </Badge>
          <Badge tone={(graph?.orphans.length ?? 0) > 0 ? "amber" : "neutral"} mono>
            {graph?.orphans.length ?? 0} orphans
          </Badge>
          {impact ? (
            <Badge tone={impact.total_affected > 0 ? "cyan" : "neutral"} mono>
              <Zap size={11} />
              Blast: {impact.total_affected} affected
            </Badge>
          ) : null}
        </div>
      </div>

      {graphError ? (
        <div className="flex items-center gap-2 rounded-[8px] border border-[var(--accent-coral-border)] bg-[var(--accent-coral-soft)] px-3 py-2 text-[12px] text-[var(--accent-coral)] shrink-0">
          <AlertCircle size={14} />
          {graphError}
        </div>
      ) : null}

      {/* Main Bento Split: Left Interactive Dependency Graph | Right AST Outline & Slice */}
      <div className="grid grid-cols-1 xl:grid-cols-[1.35fr_1fr] gap-3 flex-1 min-h-0">
        <BentoCard
          title="Dependency Graph & Blast Radius"
          subtitle={
            selectedPath
              ? `Selected: ${selectedPath}`
              : "Deterministic topological layout across polyglot imports"
          }
          icon={<Network size={14} />}
          actions={
            impact ? (
              <div className="flex items-center gap-1.5">
                <Badge tone="cyan" mono>
                  {impact.direct_dependents.length} direct
                </Badge>
                <Badge tone="amber" mono>
                  {impact.transitive_dependents.length} trans
                </Badge>
                <Badge tone="violet" mono>
                  {impact.affected_tests.length} tests
                </Badge>
              </div>
            ) : null
          }
          bodyClassName="flex flex-col gap-2 min-h-0"
        >
          <div className="flex-1 min-h-0">
            {graphLoading || !graph ? (
              <div className="flex items-center justify-center h-full text-[12px] text-[var(--text-muted)]">
                Building intra-repository dependency graph...
              </div>
            ) : (
              <DependencyGraphCanvas
                graph={graph}
                filterMode={filterMode}
                search={search}
                selectedPath={selectedPath}
                impact={impact}
                onSelectNode={(path) => setSelectedPath(path)}
              />
            )}
          </div>

          {impact && impact.total_affected > 0 ? (
            <div className="flex flex-wrap items-center gap-1.5 rounded-[7px] bg-[var(--bg-panel)] border border-[var(--border-subtle)] px-2.5 py-1.5 shrink-0">
              <span className="font-mono-tabular text-[10.5px] uppercase tracking-wider text-[var(--text-muted)] mr-1">
                Impacted:
              </span>
              {impact.nodes.slice(0, 8).map((n) => (
                <button
                  key={n.path}
                  type="button"
                  onClick={() => setSelectedPath(n.path)}
                  className="cursor-pointer bg-transparent border-0 p-0"
                >
                  <Badge tone={n.is_test ? "violet" : n.depth === 1 ? "cyan" : "amber"} mono>
                    {n.path} (d{n.depth})
                  </Badge>
                </button>
              ))}
              {impact.nodes.length > 8 ? (
                <span className="font-mono-tabular text-[10.5px] text-[var(--text-muted)]">
                  +{impact.nodes.length - 8} more
                </span>
              ) : null}
            </div>
          ) : null}
        </BentoCard>

        <BentoCard
          title="AST Outline & Symbol Slice"
          subtitle="Tree-sitter + Mojo/Vulkan structural extractor"
          icon={<Braces size={14} />}
          bodyClassName="flex flex-col min-h-0"
        >
          <AstPanel
            root={snapshot.overview.root}
            files={snapshot.files}
            selectedFile={selectedPath}
            onSelectFile={(path) => setSelectedPath(path)}
          />
        </BentoCard>
      </div>
    </div>
  );
}
