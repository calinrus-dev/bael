import { useEffect, useMemo, useState } from "react";
import { Download, FileCode, FolderTree, Layers, Sparkles } from "lucide-react";
import { formatCompact, formatNumber } from "../../lib/format";
import { copyMarkdown, packContext, saveMarkdownWithDialog } from "../../lib/ipc";
import type { ExportMode, FileRole, PackOutput, WorkspaceSnapshot } from "../../lib/types";
import { Badge } from "../../ui/atoms/Badge";
import { Button } from "../../ui/atoms/Button";
import { Checkbox } from "../../ui/atoms/Checkbox";
import { CopyTrigger } from "../../ui/atoms/CopyTrigger";
import { BentoCard } from "../../ui/molecules/BentoCard";
import { CodeBlock } from "../../ui/molecules/CodeBlock";
import { EmptyState } from "../../ui/molecules/EmptyState";
import { PresetPill } from "../../ui/molecules/PresetPill";
import { TokenMeter, type RoleTokenSlice } from "../../ui/molecules/TokenMeter";
import { FileTree } from "../../ui/organisms/FileTree";

export interface ExporterViewProps {
  snapshot: WorkspaceSnapshot | null;
  initialPreset: string | null;
  initialFolderFilter: string | null;
  onClearInitialPreset: () => void;
}

const BUDGET_OPTIONS: Array<{ label: string; value: number | null }> = [
  { label: "No Cap", value: null },
  { label: "32k", value: 32_000 },
  { label: "128k", value: 128_000 },
  { label: "200k", value: 200_000 },
];

const MODE_OPTIONS: Array<{ id: ExportMode; label: string }> = [
  { id: "full", label: "Full" },
  { id: "skeleton", label: "Skeleton" },
  { id: "tree", label: "Tree" },
  { id: "diff", label: "Diff" },
];

function resolveInitialMode(): ExportMode {
  if (typeof window === "undefined") return "full";
  const param = new URLSearchParams(window.location.search).get("mode");
  if (param === "full" || param === "skeleton" || param === "tree" || param === "diff") {
    return param;
  }
  return "full";
}

export function ExporterView({
  snapshot,
  initialPreset,
  initialFolderFilter,
  onClearInitialPreset,
}: ExporterViewProps) {
  const [selectedPaths, setSelectedPaths] = useState<Set<string>>(() => new Set());
  const [selectedRoles, setSelectedRoles] = useState<FileRole[]>([]);
  const [activePreset, setActivePreset] = useState<string | null>(null);
  const [mode, setMode] = useState<ExportMode>(resolveInitialMode);
  const [includeToc, setIncludeToc] = useState<boolean>(true);
  const [budget, setBudget] = useState<number | null>(128_000);
  const [packOutput, setPackOutput] = useState<PackOutput | null>(null);
  const [packing, setPacking] = useState(false);
  const [packError, setPackError] = useState<string | null>(null);
  const [saveFeedback, setSaveFeedback] = useState<string | null>(null);
  const [treeCopyStatus, setTreeCopyStatus] = useState(false);

  // Reset selection when repository changes.
  useEffect(() => {
    if (!snapshot) return;
    setActivePreset(null);
    setSelectedRoles([]);
    if (initialFolderFilter) {
      const folderPrefix = `${initialFolderFilter.replace(/\/$/, "")}/`;
      const matching = snapshot.files
        .filter((f) => f.path.startsWith(folderPrefix))
        .map((f) => f.path);
      setSelectedPaths(new Set(matching));
    } else {
      setSelectedPaths(new Set(snapshot.files.map((f) => f.path)));
    }
  }, [snapshot?.overview.root, initialFolderFilter]);

  // Apply preset requested from Projects Hub or Command Palette.
  useEffect(() => {
    if (!snapshot || !initialPreset) return;
    applyPreset(initialPreset);
    onClearInitialPreset();
  }, [snapshot, initialPreset]);

  function applyPreset(name: string) {
    if (!snapshot) return;
    if (activePreset === name) {
      setActivePreset(null);
      setSelectedRoles([]);
      setSelectedPaths(new Set(snapshot.files.map((f) => f.path)));
      return;
    }

    const preset = snapshot.config.presets.find((p) => p.name === name);
    if (!preset) return;

    setActivePreset(preset.name);
    setSelectedRoles([...preset.roles]);
    setMode(preset.mode);
    setIncludeToc(preset.include_toc);
    if (preset.budget !== undefined && preset.budget !== null) {
      setBudget(preset.budget);
    }

    const matched = snapshot.files
      .filter((f) => {
        const pathOk =
          preset.paths.length === 0 ||
          preset.paths.some((p) => f.path === p || f.path.startsWith(`${p.replace(/\/$/, "")}/`));
        const roleOk = preset.roles.length === 0 || preset.roles.includes(f.role);
        return pathOk && roleOk;
      })
      .map((f) => f.path);
    setSelectedPaths(new Set(matched));
  }

  const explicitPaths = useMemo(() => {
    if (!snapshot) return [];
    if (selectedPaths.size === snapshot.files.length) {
      return [];
    }
    return [...selectedPaths].sort();
  }, [snapshot, selectedPaths]);

  useEffect(() => {
    if (!snapshot) {
      setPackOutput(null);
      return;
    }

    if (mode !== "diff" && selectedPaths.size === 0 && !activePreset) {
      setPackOutput({
        mode,
        markdown: "# No files selected\n\nCheck one or more files or folders on the left to build a context pack.\n",
        included_files: [],
        omitted_files: [],
        total_files: 0,
        total_lines: 0,
        total_tokens: 0,
        truncated: false,
      });
      return;
    }

    let cancelled = false;
    setPacking(true);
    setPackError(null);

    const timer = window.setTimeout(() => {
      void packContext({
        root: snapshot.overview.root,
        paths: activePreset ? [] : explicitPaths,
        globs: [],
        roles: activePreset ? [] : selectedRoles,
        preset: activePreset,
        mode,
        budget,
        include_toc: includeToc,
        diff_base: null,
        max_depth: null,
      })
        .then((res) => {
          if (!cancelled) setPackOutput(res);
        })
        .catch((err: unknown) => {
          if (!cancelled) {
            setPackError(err instanceof Error ? err.message : String(err));
          }
        })
        .finally(() => {
          if (!cancelled) setPacking(false);
        });
    }, 60);

    return () => {
      cancelled = true;
      window.clearTimeout(timer);
    };
  }, [snapshot, explicitPaths, selectedRoles, activePreset, mode, budget, includeToc, selectedPaths.size]);

  const roleBreakdown = useMemo<RoleTokenSlice[]>(() => {
    const map = new Map<FileRole, number>();
    for (const f of packOutput?.included_files ?? []) {
      map.set(f.role, (map.get(f.role) ?? 0) + f.tokens);
    }
    return [...map.entries()]
      .map(([role, tokens]) => ({ role, tokens }))
      .sort((a, b) => b.tokens - a.tokens);
  }, [packOutput]);

  const skeletonSavings = useMemo(() => {
    if (mode !== "skeleton" || !snapshot || !packOutput) return null;
    const rawByPath = new Map(snapshot.files.map((f) => [f.path, f.tokens]));
    let fullTokens = 0;
    for (const inc of packOutput.included_files) {
      fullTokens += rawByPath.get(inc.path) ?? inc.tokens;
    }
    if (fullTokens <= 0) return null;
    const saved = Math.max(0, fullTokens - packOutput.total_tokens);
    const pct = Math.round((saved / fullTokens) * 100);
    return { saved, pct, fullTokens };
  }, [mode, snapshot, packOutput]);

  async function handleCopyTree() {
    if (!snapshot) return;
    const out = await packContext({
      root: snapshot.overview.root,
      paths: activePreset ? [] : explicitPaths,
      globs: [],
      roles: activePreset ? [] : selectedRoles,
      preset: activePreset,
      mode: "tree",
      budget: null,
      include_toc: false,
      diff_base: null,
      max_depth: null,
    });
    await copyMarkdown(out.markdown);
    setTreeCopyStatus(true);
    window.setTimeout(() => setTreeCopyStatus(false), 1800);
  }

  async function handleSaveMarkdown() {
    if (!snapshot || !packOutput) return;
    const fileName = `${snapshot.overview.name}-context.md`;
    const savedPath = await saveMarkdownWithDialog(fileName, packOutput.markdown);
    if (savedPath) {
      setSaveFeedback(`Saved ${fileName}`);
      window.setTimeout(() => setSaveFeedback(null), 2400);
    }
  }

  if (!snapshot) {
    return (
      <EmptyState
        icon={<FileCode size={20} />}
        title="Select a project to export context"
        description="Open any local repository from the Projects Hub to inspect its tree and pack deterministic Markdown."
      />
    );
  }

  return (
    <div className="grid grid-cols-1 lg:grid-cols-[360px_1fr] gap-3 h-full min-h-0">
      {/* Left Bento Column: Presets + Tri-State File Tree */}
      <BentoCard
        title="Repository Tree & Filters"
        subtitle={`${formatNumber(snapshot.overview.total_files)} files · ${snapshot.overview.name}`}
        icon={<FolderTree size={14} />}
        bodyClassName="flex flex-col gap-2.5 min-h-0"
      >
        {snapshot.config.presets.length > 0 ? (
          <div className="flex flex-wrap items-center gap-1.5 pb-2 border-b border-[var(--border-subtle)] shrink-0">
            <span className="inline-flex items-center gap-1 text-[10px] font-semibold uppercase tracking-[0.08em] text-[var(--text-muted)] mr-1">
              <Sparkles size={11} />
              Presets
            </span>
            {snapshot.config.presets.map((preset) => (
              <PresetPill
                key={preset.name}
                name={preset.name}
                description={preset.description}
                active={activePreset === preset.name}
                onClick={() => applyPreset(preset.name)}
              />
            ))}
          </div>
        ) : null}

        <div className="flex-1 min-h-0">
          <FileTree
            files={snapshot.files}
            selectedPaths={selectedPaths}
            onChangeSelectedPaths={(next) => {
              setActivePreset(null);
              setSelectedPaths(next);
            }}
            selectedRoles={selectedRoles}
            onToggleRole={(role) => {
              setActivePreset(null);
              setSelectedRoles((prev) =>
                prev.includes(role) ? prev.filter((r) => r !== role) : [...prev, role],
              );
            }}
            onClearRoles={() => {
              setActivePreset(null);
              setSelectedRoles([]);
            }}
          />
        </div>
      </BentoCard>

      {/* Right Bento Column: Controls + TokenMeter + Markdown Preview */}
      <BentoCard
        title="Context Exporter"
        subtitle={
          packOutput
            ? `${packOutput.total_files} files · ${formatNumber(packOutput.total_lines)} L · ~${formatCompact(packOutput.total_tokens)} tok`
            : "Packing..."
        }
        icon={<Layers size={14} />}
        actions={
          <div className="flex items-center gap-1.5">
            {skeletonSavings ? (
              <Badge tone="emerald" mono>
                -{skeletonSavings.pct}% tokens (~{formatCompact(skeletonSavings.saved)} saved)
              </Badge>
            ) : null}
            {packing ? <Badge tone="cyan">Syncing</Badge> : null}
            {saveFeedback ? <Badge tone="emerald">{saveFeedback}</Badge> : null}
            <Button
              size="sm"
              variant="secondary"
              icon={<FolderTree size={13} />}
              onClick={() => void handleCopyTree()}
            >
              {treeCopyStatus ? "Tree Copied" : "Copy Tree"}
            </Button>
            <Button
              size="sm"
              variant="secondary"
              icon={<Download size={13} />}
              disabled={!packOutput?.markdown}
              onClick={() => void handleSaveMarkdown()}
            >
              Save .md
            </Button>
            <CopyTrigger
              text={packOutput?.markdown ?? ""}
              variant="primary"
              size="sm"
              label="Copy Markdown"
              copiedLabel={`Copied · ~${formatCompact(packOutput?.total_tokens ?? 0)}`}
            />
          </div>
        }
        bodyClassName="flex flex-col gap-3 min-h-0"
      >
        {/* Export Mode / Budget / TOC Toolbar */}
        <div className="flex flex-wrap items-center justify-between gap-2.5 shrink-0">
          <div className="flex items-center gap-1 p-0.5 rounded-[7px] bg-[var(--bg-panel)] border border-[var(--border-subtle)]">
            {MODE_OPTIONS.map((opt) => (
              <button
                key={opt.id}
                type="button"
                aria-pressed={mode === opt.id}
                onClick={() => {
                  setActivePreset(null);
                  setMode(opt.id);
                }}
                className={`h-6 px-2.5 rounded-[5px] text-[12px] font-medium cursor-pointer transition-colors border-0 ${
                  mode === opt.id
                    ? "bg-[var(--bg-active)] text-[var(--text-primary)]"
                    : "bg-transparent text-[var(--text-secondary)] hover:text-[var(--text-primary)]"
                }`}
              >
                {opt.label}
              </button>
            ))}
          </div>

          <div className="flex flex-wrap items-center gap-3">
            <Checkbox
              checked={includeToc}
              onChange={(checked) => {
                setActivePreset(null);
                setIncludeToc(checked);
              }}
              label="Include TOC"
              disabled={mode !== "full" && mode !== "skeleton"}
            />

            <div className="flex items-center gap-1.5">
              <span className="text-[11px] uppercase tracking-wider text-[var(--text-muted)]">
                Budget
              </span>
              <div className="flex items-center gap-1 p-0.5 rounded-[7px] bg-[var(--bg-panel)] border border-[var(--border-subtle)]">
                {BUDGET_OPTIONS.map((opt) => (
                  <button
                    key={opt.label}
                    type="button"
                    aria-pressed={budget === opt.value}
                    onClick={() => {
                      setActivePreset(null);
                      setBudget(opt.value);
                    }}
                    className={`h-6 px-2 rounded-[5px] font-mono-tabular text-[11px] cursor-pointer transition-colors border-0 ${
                      budget === opt.value
                        ? "bg-[var(--accent-cyan-soft)] text-[#7dd3fc]"
                        : "bg-transparent text-[var(--text-secondary)] hover:text-[var(--text-primary)]"
                    }`}
                  >
                    {opt.label}
                  </button>
                ))}
              </div>
            </div>
          </div>
        </div>

        <TokenMeter
          usedTokens={packOutput?.total_tokens ?? 0}
          budget={budget}
          truncated={packOutput?.truncated ?? false}
          omittedCount={packOutput?.omitted_files.length ?? 0}
          roleBreakdown={roleBreakdown}
        />

        {packError ? (
          <div className="rounded-[8px] border border-[var(--accent-coral-border)] bg-[var(--accent-coral-soft)] px-3 py-2 text-[12px] text-[var(--accent-coral)]">
            {packError}
          </div>
        ) : null}

        <div className="flex-1 min-h-0">
          <CodeBlock
            title={`${snapshot.overview.name} (${mode})`}
            subtitle={activePreset ? `preset: ${activePreset}` : undefined}
            content={packOutput?.markdown ?? ""}
            language="markdown"
            highlightMarkdownHeaders
          />
        </div>
      </BentoCard>
    </div>
  );
}
