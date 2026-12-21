import { AlertTriangle, BarChart3, Code2, Cpu, FileWarning, FolderTree } from "lucide-react";
import { formatBytes, formatCompact, formatNumber, LANGUAGE_META, ROLE_META } from "../../lib/format";
import type { WorkspaceSnapshot } from "../../lib/types";
import { Badge } from "../../ui/atoms/Badge";
import { BentoCard } from "../../ui/molecules/BentoCard";
import { EmptyState } from "../../ui/molecules/EmptyState";
import { MetricTile } from "../../ui/molecules/MetricTile";
import {
  FolderTreemap,
  LanguageBarChart,
  RoleBarChart,
} from "../../ui/organisms/BreakdownCharts";

export interface AnalyticsViewProps {
  snapshot: WorkspaceSnapshot | null;
  lineThreshold: number;
  onChangeLineThreshold: (nextThreshold: number) => void;
  onOpenFolderInExporter: (folderPath: string) => void;
}

const THRESHOLD_PRESETS = [20, 300, 500, 800];

export function AnalyticsView({
  snapshot,
  lineThreshold,
  onChangeLineThreshold,
  onOpenFolderInExporter,
}: AnalyticsViewProps) {
  if (!snapshot) {
    return (
      <EmptyState
        icon={<BarChart3 size={20} />}
        title="No repository selected"
        description="Select a tracked repository to inspect its role breakdown, language distribution, folder treemap, and hotspots."
      />
    );
  }

  const { stats, overview } = snapshot;
  const overThresholdCount = stats.hotspots.filter((h) => h.exceeds_threshold).length;
  const shaderRole = stats.by_role.find((r) => r.role === "shader");

  return (
    <div className="flex flex-col h-full min-h-0 gap-3 overflow-y-auto bael-scroll pr-0.5 pb-2">
      {/* KPI Bento Row */}
      <div className="grid grid-cols-2 lg:grid-cols-4 gap-3 shrink-0">
        <MetricTile
          label="Total Files"
          value={formatNumber(stats.total_files)}
          detail={`${formatBytes(stats.total_bytes)} · ${stats.scan_ms} ms scan`}
          accent="emerald"
          icon={<FolderTree size={15} />}
        />
        <MetricTile
          label="Total Lines"
          value={formatNumber(stats.total_lines)}
          detail={`${stats.by_language.length} languages detected`}
          accent="cyan"
          icon={<Code2 size={15} />}
        />
        <MetricTile
          label="Estimated Tokens"
          value={`~${formatCompact(stats.total_tokens)}`}
          detail={
            shaderRole
              ? `Shaders: ${shaderRole.files} files (${shaderRole.lines} L)`
              : `${overview.by_role.length} roles classified`
          }
          accent="amber"
          icon={<Cpu size={15} />}
        />
        <MetricTile
          label="Hotspot Alerts"
          value={String(overThresholdCount)}
          detail={`Files exceeding > ${lineThreshold} L`}
          accent={overThresholdCount > 0 ? "coral" : "emerald"}
          icon={<FileWarning size={15} />}
        />
      </div>

      {/* Role Breakdown + Language Breakdown */}
      <div className="grid grid-cols-1 xl:grid-cols-2 gap-3 shrink-0">
        <BentoCard
          title="Role Breakdown"
          subtitle="Code · Shaders · Tests · Docs · Scripts · Config"
          icon={<BarChart3 size={14} />}
        >
          <RoleBarChart roles={stats.by_role} totalLines={stats.total_lines} />
        </BentoCard>

        <BentoCard
          title="Language Distribution"
          subtitle="Lines of code and relative share across detected languages"
          icon={<Code2 size={14} />}
        >
          <LanguageBarChart languages={stats.by_language} totalLines={stats.total_lines} />
        </BentoCard>
      </div>

      {/* Folder Treemap + Top Hotspots */}
      <div className="grid grid-cols-1 xl:grid-cols-[1.05fr_1fr] gap-3 shrink-0">
        <BentoCard
          title="Folder Treemap"
          subtitle="Deterministic SVG footprint weighted by line count"
          icon={<FolderTree size={14} />}
        >
          <FolderTreemap tree={stats.tree} onSelectFolder={onOpenFolderInExporter} />
        </BentoCard>

        <BentoCard
          title="Top Hotspots"
          subtitle="Largest files ranked by line count"
          icon={<AlertTriangle size={14} />}
          actions={
            <div className="flex items-center gap-1">
              <span className="text-[11px] text-[var(--text-muted)] mr-1">Threshold:</span>
              {THRESHOLD_PRESETS.map((val) => (
                <button
                  key={val}
                  type="button"
                  aria-pressed={lineThreshold === val}
                  onClick={() => onChangeLineThreshold(val)}
                  className={`h-6 px-2 rounded-[5px] font-mono-tabular text-[11px] cursor-pointer border transition-colors ${
                    lineThreshold === val
                      ? "bg-[var(--accent-amber-soft)] text-[#fbbf24] border-[var(--accent-amber-border)]"
                      : "bg-[var(--bg-panel)] text-[var(--text-secondary)] border-[var(--border-subtle)] hover:text-[var(--text-primary)]"
                  }`}
                >
                  &gt;{val}L
                </button>
              ))}
            </div>
          }
          padded={false}
        >
          <div className="overflow-x-auto bael-scroll max-h-[268px] overflow-y-auto">
            <table className="w-full border-collapse text-left">
              <thead className="sticky top-0 bg-[var(--bg-panel)] border-b border-[var(--border-subtle)] text-[10px] uppercase tracking-[0.07em] text-[var(--text-muted)]">
                <tr>
                  <th className="py-2 px-3 font-semibold">Path</th>
                  <th className="py-2 px-2 font-semibold">Role</th>
                  <th className="py-2 px-2 font-semibold text-right">Lines</th>
                  <th className="py-2 px-3 font-semibold text-right">Tokens</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-[var(--border-subtle)] font-mono-tabular text-[12px]">
                {stats.hotspots.map((item) => (
                  <tr
                    key={item.path}
                    className="hover:bg-[var(--bg-hover)] transition-colors"
                  >
                    <td className="py-1.5 px-3 max-w-[260px]">
                      <div className="flex items-center gap-2 min-w-0">
                        <span
                          className="h-2 w-2 rounded-full shrink-0"
                          style={{ backgroundColor: LANGUAGE_META[item.language].color }}
                        />
                        <span
                          className="truncate text-[var(--text-primary)]"
                          title={item.path}
                        >
                          {item.path}
                        </span>
                      </div>
                    </td>
                    <td className="py-1.5 px-2">
                      <Badge tone={ROLE_META[item.role].badgeTone}>
                        {ROLE_META[item.role].label}
                      </Badge>
                    </td>
                    <td className="py-1.5 px-2 text-right">
                      <span
                        className={
                          item.exceeds_threshold
                            ? "text-[var(--accent-coral)] font-semibold"
                            : "text-[var(--text-primary)]"
                        }
                      >
                        {formatNumber(item.lines)}
                      </span>
                      {item.exceeds_threshold ? (
                        <Badge tone="coral" className="ml-1.5">
                          OVER
                        </Badge>
                      ) : null}
                    </td>
                    <td className="py-1.5 px-3 text-right text-[var(--text-secondary)]">
                      ~{formatCompact(item.tokens)}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </BentoCard>
      </div>
    </div>
  );
}
