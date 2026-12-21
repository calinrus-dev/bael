import { useState } from "react";
import {
  ArrowUpRight,
  FolderOpen,
  FolderPlus,
  GitBranch,
  Layers,
  Plus,
  Sparkles,
  Trash2,
} from "lucide-react";
import { formatCompact, formatNumber, LANGUAGE_META } from "../../lib/format";
import { isTauriRuntime, pickProjectFolder } from "../../lib/ipc";
import type { ProjectCardData } from "../../lib/types";
import { Badge } from "../../ui/atoms/Badge";
import { Button } from "../../ui/atoms/Button";
import { IconButton } from "../../ui/atoms/IconButton";
import { Input } from "../../ui/atoms/Input";
import { StatusDot } from "../../ui/atoms/StatusDot";
import { BentoCard } from "../../ui/molecules/BentoCard";
import { EmptyState } from "../../ui/molecules/EmptyState";
import { MetricTile } from "../../ui/molecules/MetricTile";

export interface ProjectsViewProps {
  projects: ProjectCardData[];
  activeProjectPath: string | null;
  error: string | null;
  onAddProject: (path: string, name?: string) => Promise<void>;
  onRemoveProject: (target: string) => Promise<void>;
  onOpenProject: (path: string, initialPreset?: string) => void;
}

export function ProjectsView({
  projects,
  activeProjectPath,
  error,
  onAddProject,
  onRemoveProject,
  onOpenProject,
}: ProjectsViewProps) {
  const [pathInput, setPathInput] = useState("");
  const [nameInput, setNameInput] = useState("");
  const [submitting, setSubmitting] = useState(false);

  const totalFiles = projects.reduce((s, p) => s + (p.overview?.total_files ?? 0), 0);
  const totalLines = projects.reduce((s, p) => s + (p.overview?.total_lines ?? 0), 0);
  const totalTokens = projects.reduce((s, p) => s + (p.overview?.total_tokens ?? 0), 0);

  async function handleAddSubmit(e: React.FormEvent) {
    e.preventDefault();
    if (!pathInput.trim()) return;
    setSubmitting(true);
    try {
      await onAddProject(pathInput.trim(), nameInput.trim() || undefined);
      setPathInput("");
      setNameInput("");
    } finally {
      setSubmitting(false);
    }
  }

  async function handleBrowseFolder() {
    const selected = await pickProjectFolder();
    if (selected) {
      setSubmitting(true);
      try {
        await onAddProject(selected);
      } finally {
        setSubmitting(false);
      }
    }
  }

  return (
    <div className="flex flex-col h-full min-h-0 gap-3 overflow-y-auto bael-scroll pr-0.5">
      {/* Top KPI Row */}
      <div className="grid grid-cols-2 lg:grid-cols-4 gap-3 shrink-0">
        <MetricTile
          label="Tracked Repos"
          value={String(projects.length)}
          detail="Shared with `bael projects`"
          accent="emerald"
          icon={<Layers size={15} />}
        />
        <MetricTile
          label="Indexed Files"
          value={formatNumber(totalFiles)}
          detail="Across active workspaces"
          accent="cyan"
        />
        <MetricTile
          label="Total Lines"
          value={formatCompact(totalLines)}
          detail={`${formatNumber(totalLines)} LOC`}
          accent="amber"
        />
        <MetricTile
          label="Estimated Tokens"
          value={`~${formatCompact(totalTokens)}`}
          detail="BPE-calibrated total"
          accent="neutral"
        />
      </div>

      {/* Add Local Repository Bar */}
      <BentoCard
        title="Register Local Repository"
        subtitle="Persisted in the shared Bael registry (`projects.toml`) used by CLI and MCP."
        icon={<FolderPlus size={14} />}
        className="shrink-0"
      >
        <form
          onSubmit={(e) => void handleAddSubmit(e)}
          className="flex flex-wrap items-center gap-2"
        >
          <Input
            value={pathInput}
            onChange={(e) => setPathInput(e.target.value)}
            placeholder="/path/to/local/repository"
            mono
            className="flex-1 min-w-[240px]"
          />
          <Input
            value={nameInput}
            onChange={(e) => setNameInput(e.target.value)}
            placeholder="Alias (optional)"
            className="w-44"
          />
          {isTauriRuntime() ? (
            <Button
              variant="secondary"
              icon={<FolderOpen size={14} />}
              disabled={submitting}
              onClick={() => void handleBrowseFolder()}
            >
              Browse...
            </Button>
          ) : null}
          <Button
            type="submit"
            variant="primary"
            icon={<Plus size={14} />}
            disabled={submitting || !pathInput.trim()}
          >
            Add Project
          </Button>
        </form>
        {error ? (
          <p className="mt-2 mb-0 text-[12px] text-[var(--accent-coral)]">{error}</p>
        ) : null}
      </BentoCard>

      {/* Bento Grid of Registered Projects */}
      {projects.length === 0 ? (
        <EmptyState
          icon={<FolderOpen size={20} />}
          title="No local repositories registered yet"
          description="Add a local folder above or run `bael projects add /path/to/repo` from your terminal to populate the Projects Hub."
        />
      ) : (
        <div className="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-3 gap-3 pb-2">
          {projects.map((item) => {
            const isActive = item.record.path === activeProjectPath;
            const ov = item.overview;

            return (
              <article
                key={item.record.path}
                className={`flex flex-col justify-between gap-3 rounded-[10px] p-4 bg-[var(--bg-card)] border transition-colors ${
                  isActive
                    ? "border-[var(--accent-emerald-border)]"
                    : "border-[var(--border-subtle)] hover:border-[var(--border-hover)]"
                }`}
              >
                <div className="flex flex-col gap-2.5">
                  <div className="flex items-start justify-between gap-2">
                    <div className="min-w-0">
                      <div className="flex items-center gap-2">
                        <StatusDot tone={item.exists ? "emerald" : "coral"} />
                        <h3 className="m-0 text-[15px] font-semibold text-[var(--text-primary)] truncate">
                          {item.record.name}
                        </h3>
                        {isActive ? <Badge tone="emerald">Active</Badge> : null}
                      </div>
                      <p
                        className="mt-1 mb-0 font-mono-tabular text-[11px] text-[var(--text-muted)] truncate"
                        title={item.record.path}
                      >
                        {item.record.path}
                      </p>
                    </div>
                    <IconButton
                      label={`Remove ${item.record.name}`}
                      size="sm"
                      onClick={() => void onRemoveProject(item.record.name)}
                    >
                      <Trash2 size={13} />
                    </IconButton>
                  </div>

                  {ov ? (
                    <>
                      <div className="grid grid-cols-3 gap-2 rounded-[7px] bg-[var(--bg-panel)] border border-[var(--border-subtle)] px-2.5 py-2 font-mono-tabular">
                        <div>
                          <div className="text-[10px] uppercase text-[var(--text-muted)]">Files</div>
                          <div className="text-[13px] font-semibold text-[var(--text-primary)]">
                            {formatNumber(ov.total_files)}
                          </div>
                        </div>
                        <div>
                          <div className="text-[10px] uppercase text-[var(--text-muted)]">Lines</div>
                          <div className="text-[13px] font-semibold text-[var(--text-primary)]">
                            {formatCompact(ov.total_lines)}
                          </div>
                        </div>
                        <div>
                          <div className="text-[10px] uppercase text-[var(--text-muted)]">Tokens</div>
                          <div className="text-[13px] font-semibold text-[var(--accent-cyan)]">
                            ~{formatCompact(ov.total_tokens)}
                          </div>
                        </div>
                      </div>

                      <div className="flex flex-wrap items-center gap-1.5">
                        {ov.branch ? (
                          <Badge tone={ov.is_dirty ? "amber" : "emerald"} mono>
                            <GitBranch size={10} />
                            {ov.branch}
                            {ov.is_dirty ? "*" : ""}
                          </Badge>
                        ) : null}
                        {ov.top_languages.slice(0, 4).map((l) => (
                          <Badge key={l.language} mono>
                            <span
                              className="h-1.5 w-1.5 rounded-full"
                              style={{ backgroundColor: LANGUAGE_META[l.language].color }}
                            />
                            {LANGUAGE_META[l.language].label}
                          </Badge>
                        ))}
                      </div>
                    </>
                  ) : (
                    <Badge tone="coral">Directory missing on disk</Badge>
                  )}
                </div>

                <div className="flex flex-wrap items-center justify-between gap-2 pt-2 border-t border-[var(--border-subtle)]">
                  <div className="flex flex-wrap items-center gap-1">
                    {ov?.presets.slice(0, 2).map((preset) => (
                      <Button
                        key={preset}
                        size="sm"
                        variant="ghost"
                        icon={<Sparkles size={11} className="text-[var(--accent-emerald)]" />}
                        onClick={() => onOpenProject(item.record.path, preset)}
                      >
                        {preset}
                      </Button>
                    ))}
                  </div>
                  <Button
                    size="sm"
                    variant={isActive ? "primary" : "secondary"}
                    trailing={<ArrowUpRight size={13} />}
                    disabled={!item.exists}
                    onClick={() => onOpenProject(item.record.path)}
                  >
                    Open Exporter
                  </Button>
                </div>
              </article>
            );
          })}
        </div>
      )}
    </div>
  );
}
