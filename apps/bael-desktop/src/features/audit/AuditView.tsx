import { useCallback, useEffect, useMemo, useState } from "react";
import {
  AlertOctagon,
  AlertTriangle,
  CheckCircle2,
  ExternalLink,
  Info,
  RefreshCw,
  Search,
  ShieldCheck,
} from "lucide-react";
import { formatNumber, SEVERITY_META } from "../../lib/format";
import { runAudit } from "../../lib/ipc";
import type { AuditFinding, AuditReport, AuditSeverity, WorkspaceSnapshot } from "../../lib/types";
import { Badge } from "../../ui/atoms/Badge";
import { Button } from "../../ui/atoms/Button";
import { CopyTrigger } from "../../ui/atoms/CopyTrigger";
import { Input } from "../../ui/atoms/Input";
import { BentoCard } from "../../ui/molecules/BentoCard";
import { EmptyState } from "../../ui/molecules/EmptyState";
import { MetricTile } from "../../ui/molecules/MetricTile";

export interface AuditViewProps {
  snapshot: WorkspaceSnapshot | null;
  onInspectFile: (path: string) => void;
}

type SeverityFilter = "all" | AuditSeverity;

const SEVERITY_FILTERS: Array<{ id: SeverityFilter; label: string }> = [
  { id: "all", label: "All" },
  { id: "error", label: "Errors" },
  { id: "warning", label: "Warnings" },
  { id: "info", label: "Info" },
];

function formatLocation(finding: AuditFinding): string {
  if (!finding.path) return "repository";
  return finding.line ? `${finding.path}:${finding.line}` : finding.path;
}

function buildMarkdownAuditSummary(report: AuditReport): string {
  const lines = [
    `# Bael Engineering Audit — ${report.root}`,
    "",
    `> Rules: \`${report.rules_source}\` | Errors: ${report.summary.errors} | Warnings: ${report.summary.warnings} | Info: ${report.summary.info} | Cycles: ${report.summary.cycles_found}`,
    "",
  ];
  for (const f of report.findings) {
    const loc = formatLocation(f);
    lines.push(`- **[${f.severity.toUpperCase()}]** \`${f.rule}\` \`${loc}\` — ${f.message}`);
  }
  return `${lines.join("\n")}\n`;
}

export function AuditView({ snapshot, onInspectFile }: AuditViewProps) {
  const [report, setReport] = useState<AuditReport | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [severityFilter, setSeverityFilter] = useState<SeverityFilter>("all");
  const [ruleFilter, setRuleFilter] = useState<string>("all");
  const [search, setSearch] = useState("");

  const root = snapshot?.overview.root ?? null;

  const loadAudit = useCallback(async () => {
    if (!root) return;
    setLoading(true);
    setError(null);
    try {
      const next = await runAudit(root);
      setReport(next);
    } catch (err: unknown) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setLoading(false);
    }
  }, [root]);

  useEffect(() => {
    if (!root) {
      setReport(null);
      return;
    }
    void loadAudit();
  }, [root, loadAudit]);

  const availableRules = useMemo(() => {
    const set = new Set<string>();
    for (const f of report?.findings ?? []) set.add(f.rule);
    return [...set].sort();
  }, [report]);

  const filteredFindings = useMemo(() => {
    const q = search.trim().toLowerCase();
    return (report?.findings ?? []).filter((f) => {
      if (severityFilter !== "all" && f.severity !== severityFilter) return false;
      if (ruleFilter !== "all" && f.rule !== ruleFilter) return false;
      if (q) {
        const hay = `${f.rule} ${f.path ?? ""} ${f.symbol ?? ""} ${f.message}`.toLowerCase();
        if (!hay.includes(q)) return false;
      }
      return true;
    });
  }, [report, severityFilter, ruleFilter, search]);

  const markdownSummary = useMemo(
    () => (report ? buildMarkdownAuditSummary(report) : ""),
    [report],
  );

  if (!snapshot) {
    return (
      <EmptyState
        icon={<ShieldCheck size={20} />}
        title="Select a project to run Quality Audit"
        description="Open a local repository from Projects Hub to evaluate `.bael/rules.toml`, file/function size limits, dependency cycles, layer boundaries, and markers."
      />
    );
  }

  const summary = report?.summary;

  return (
    <div className="flex flex-col h-full min-h-0 gap-3">
      {/* KPI Bento Row */}
      <div className="grid grid-cols-2 lg:grid-cols-4 gap-3 shrink-0">
        <MetricTile
          label="Errors"
          value={String(summary?.errors ?? 0)}
          detail="File limits, cycles & layer rules"
          accent={(summary?.errors ?? 0) > 0 ? "coral" : "emerald"}
          icon={<AlertOctagon size={15} />}
        />
        <MetricTile
          label="Warnings"
          value={String(summary?.warnings ?? 0)}
          detail="Line warnings & oversized AST functions"
          accent={(summary?.warnings ?? 0) > 0 ? "amber" : "emerald"}
          icon={<AlertTriangle size={15} />}
        />
        <MetricTile
          label="Info & Markers"
          value={String(summary?.info ?? 0)}
          detail="TODO / FIXME / HACK / XXX markers"
          accent="cyan"
          icon={<Info size={15} />}
        />
        <MetricTile
          label="Files Scanned"
          value={formatNumber(summary?.files_scanned ?? snapshot.overview.total_files)}
          detail={
            summary
              ? `${summary.cycles_found} dependency ${summary.cycles_found === 1 ? "cycle" : "cycles"}`
              : "Evaluating rules..."
          }
          accent={(summary?.cycles_found ?? 0) > 0 ? "coral" : "emerald"}
          icon={<ShieldCheck size={15} />}
        />
      </div>

      {error ? (
        <div className="rounded-[8px] border border-[var(--accent-coral-border)] bg-[var(--accent-coral-soft)] px-3 py-2 text-[12px] text-[var(--accent-coral)] shrink-0">
          {error}
        </div>
      ) : null}

      {/* Main Findings BentoCard */}
      <BentoCard
        title="Engineering Audit Findings"
        subtitle={
          report
            ? `Rules source: ${report.rules_source} · ${filteredFindings.length} of ${report.summary.total} findings shown`
            : "Running audit..."
        }
        icon={<ShieldCheck size={14} />}
        actions={
          <div className="flex items-center gap-1.5">
            {report ? (
              <Badge tone="neutral" mono>
                {report.rules_source}
              </Badge>
            ) : null}
            <Button
              size="sm"
              variant="secondary"
              disabled={loading}
              icon={<RefreshCw size={13} className={loading ? "animate-spin" : ""} />}
              onClick={() => void loadAudit()}
            >
              Re-run
            </Button>
            <CopyTrigger
              text={markdownSummary}
              variant="primary"
              size="sm"
              label="Copy Report"
              copiedLabel="Report Copied"
              disabled={!report}
            />
          </div>
        }
        className="flex-1 min-h-0"
        bodyClassName="flex flex-col gap-2.5 min-h-0"
        padded={false}
      >
        {/* Filter Toolbar */}
        <div className="flex flex-wrap items-center justify-between gap-2 px-3.5 pt-3 shrink-0">
          <div className="flex flex-wrap items-center gap-2">
            <div className="flex items-center gap-1 p-0.5 rounded-[7px] bg-[var(--bg-panel)] border border-[var(--border-subtle)]">
              {SEVERITY_FILTERS.map((opt) => (
                <button
                  key={opt.id}
                  type="button"
                  aria-pressed={severityFilter === opt.id}
                  onClick={() => setSeverityFilter(opt.id)}
                  className={`h-6 px-2.5 rounded-[5px] text-[12px] font-medium cursor-pointer transition-colors border-0 ${
                    severityFilter === opt.id
                      ? "bg-[var(--bg-active)] text-[var(--text-primary)]"
                      : "bg-transparent text-[var(--text-secondary)] hover:text-[var(--text-primary)]"
                  }`}
                >
                  {opt.label}
                </button>
              ))}
            </div>

            {availableRules.length > 0 ? (
              <div className="flex flex-wrap items-center gap-1">
                <button
                  type="button"
                  aria-pressed={ruleFilter === "all"}
                  onClick={() => setRuleFilter("all")}
                  className={`h-6 px-2 rounded-[5px] font-mono-tabular text-[11px] cursor-pointer border transition-colors ${
                    ruleFilter === "all"
                      ? "bg-[var(--accent-cyan-soft)] text-[#7dd3fc] border-[var(--accent-cyan-border)]"
                      : "bg-[var(--bg-panel)] text-[var(--text-secondary)] border-[var(--border-subtle)] hover:text-[var(--text-primary)]"
                  }`}
                >
                  all-rules
                </button>
                {availableRules.map((rule) => (
                  <button
                    key={rule}
                    type="button"
                    aria-pressed={ruleFilter === rule}
                    onClick={() => setRuleFilter((cur) => (cur === rule ? "all" : rule))}
                    className={`h-6 px-2 rounded-[5px] font-mono-tabular text-[11px] cursor-pointer border transition-colors ${
                      ruleFilter === rule
                        ? "bg-[var(--accent-cyan-soft)] text-[#7dd3fc] border-[var(--accent-cyan-border)]"
                        : "bg-[var(--bg-panel)] text-[var(--text-secondary)] border-[var(--border-subtle)] hover:text-[var(--text-primary)]"
                    }`}
                  >
                    {rule}
                  </button>
                ))}
              </div>
            ) : null}
          </div>

          <Input
            value={search}
            onChange={(e) => setSearch(e.target.value)}
            placeholder="Filter by path, rule, symbol..."
            icon={<Search size={13} />}
            className="w-60"
            aria-label="Filter audit findings"
          />
        </div>

        {/* Accessible Responsive Table Region */}
        <div
          tabIndex={0}
          role="region"
          aria-labelledby="bael-audit-findings-caption"
          className="flex-1 min-h-0 overflow-auto bael-scroll border-t border-[var(--border-subtle)]"
        >
          {filteredFindings.length === 0 ? (
            <div className="flex flex-col items-center justify-center gap-2 py-12 px-6 text-center">
              <CheckCircle2 size={24} className="text-[var(--accent-emerald)]" />
              <div className="text-[13px] font-medium text-[var(--text-primary)]">
                {report?.summary.total === 0
                  ? "Clean audit — zero findings detected"
                  : "No findings match the current filter"}
              </div>
              <div className="text-[12px] text-[var(--text-muted)]">
                Rules evaluated: file length, AST function length, dependency cycles, layer boundaries, and markers.
              </div>
            </div>
          ) : (
            <table className="w-full border-collapse text-left">
              <caption id="bael-audit-findings-caption" className="sr-only">
                Engineering audit findings with severity, rule, path, line, and copy actions
              </caption>
              <thead className="sticky top-0 z-10 bg-[var(--bg-panel)] border-b border-[var(--border-subtle)] text-[10px] uppercase tracking-[0.07em] text-[var(--text-muted)]">
                <tr>
                  <th scope="col" className="py-2 px-3.5 font-semibold w-24">
                    Severity
                  </th>
                  <th scope="col" className="py-2 px-2.5 font-semibold w-40">
                    Rule
                  </th>
                  <th scope="col" className="py-2 px-2.5 font-semibold w-64">
                    Location
                  </th>
                  <th scope="col" className="py-2 px-2.5 font-semibold">
                    Finding
                  </th>
                  <th scope="col" className="py-2 px-3.5 font-semibold text-right w-40">
                    Actions
                  </th>
                </tr>
              </thead>
              <tbody className="divide-y divide-[var(--border-subtle)] text-[12px]">
                {filteredFindings.map((finding, idx) => {
                  const sev = SEVERITY_META[finding.severity];
                  const loc = formatLocation(finding);
                  return (
                    <tr
                      key={`${finding.rule}:${loc}:${idx}`}
                      className="hover:bg-[var(--bg-hover)] transition-colors align-middle"
                    >
                      <td className="py-2 px-3.5 whitespace-nowrap">
                        <Badge tone={sev.tone} mono>
                          {sev.label}
                        </Badge>
                      </td>
                      <td className="py-2 px-2.5 whitespace-nowrap">
                        <Badge tone="neutral" mono>
                          {finding.rule}
                        </Badge>
                      </td>
                      <td className="py-2 px-2.5 max-w-[260px]">
                        <div className="flex flex-col gap-0.5 min-w-0">
                          <span
                            className="font-mono-tabular text-[12px] text-[var(--text-primary)] truncate"
                            title={loc}
                          >
                            {loc}
                          </span>
                          {finding.symbol ? (
                            <span className="font-mono-tabular text-[10.5px] text-[var(--accent-cyan)] truncate">
                              {finding.symbol}
                            </span>
                          ) : null}
                        </div>
                      </td>
                      <td className="py-2 px-2.5 text-[var(--text-secondary)]">
                        {finding.message}
                      </td>
                      <td className="py-2 px-3.5 whitespace-nowrap">
                        <div className="flex items-center justify-end gap-1.5">
                          <CopyTrigger
                            text={loc}
                            size="sm"
                            variant="ghost"
                            label="Copy"
                            copiedLabel="Copied"
                          />
                          {finding.path ? (
                            <Button
                              size="sm"
                              variant="ghost"
                              icon={<ExternalLink size={12} />}
                              onClick={() => {
                                if (finding.path) onInspectFile(finding.path);
                              }}
                            >
                              AST
                            </Button>
                          ) : null}
                        </div>
                      </td>
                    </tr>
                  );
                })}
              </tbody>
            </table>
          )}
        </div>
      </BentoCard>
    </div>
  );
}
