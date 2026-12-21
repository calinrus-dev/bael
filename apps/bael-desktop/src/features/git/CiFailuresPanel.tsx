import { useMemo } from "react";
import { AlertOctagon, Activity, ExternalLink, Search, Sparkles } from "lucide-react";
import { formatNumber, formatShortTimestamp } from "../../lib/format";
import type { CiFailuresReport, CiRunSummary } from "../../lib/types";
import { Badge, type BadgeTone } from "../../ui/atoms/Badge";
import { Button } from "../../ui/atoms/Button";
import { CopyTrigger } from "../../ui/atoms/CopyTrigger";
import { Input } from "../../ui/atoms/Input";
import { StatusDot } from "../../ui/atoms/StatusDot";
import { BentoCard } from "../../ui/molecules/BentoCard";

export interface CiFailuresPanelProps {
  runs: CiRunSummary[];
  ghError: string | null;
  autoWatch: boolean;
  onToggleAutoWatch: () => void;
  manualTarget: string;
  onChangeManualTarget: (value: string) => void;
  onInspectFailures: (target?: string) => void;
  failuresLoading: boolean;
  failuresError: string | null;
  failures: CiFailuresReport | null;
}

export function resolveRunPresentation(run: CiRunSummary): {
  label: string;
  tone: BadgeTone;
  dotTone: "emerald" | "coral" | "amber" | "muted";
  pulsing: boolean;
  failed: boolean;
} {
  if (run.status === "in_progress" || run.status === "queued" || run.status === "pending") {
    return {
      label: run.status === "queued" ? "queued" : "in_progress",
      tone: "amber",
      dotTone: "amber",
      pulsing: true,
      failed: false,
    };
  }
  switch (run.conclusion) {
    case "success":
      return {
        label: "success",
        tone: "emerald",
        dotTone: "emerald",
        pulsing: false,
        failed: false,
      };
    case "failure":
    case "timed_out":
    case "startup_failure":
      return {
        label: run.conclusion,
        tone: "coral",
        dotTone: "coral",
        pulsing: false,
        failed: true,
      };
    default:
      return {
        label: run.conclusion ?? run.status,
        tone: "neutral",
        dotTone: "muted",
        pulsing: false,
        failed: false,
      };
  }
}

function buildErrorSummaryMarkdown(report: CiFailuresReport): string {
  const reduction = computeReductionPct(report.total_raw_lines, report.extracted_lines);
  const lines = [
    `# CI Failure Summary — Run #${report.run_id}`,
    "",
    `> URL: ${report.run_url} | Extracted ${report.extracted_lines} / ${report.total_raw_lines} lines (${reduction}% noise removed) | Blocks: ${report.blocks.length}`,
    "",
  ];
  for (const block of report.blocks) {
    lines.push(`## ${block.job} · ${block.step}`, "", `**${block.headline}**`, "", "```text");
    lines.push(...block.lines, "```", "");
  }
  return `${lines.join("\n")}\n`;
}

function computeReductionPct(raw: number, extracted: number): number {
  if (raw <= 0) return 0;
  return Math.max(0, Math.min(99, Math.round((1 - extracted / raw) * 100)));
}

export function CiFailuresPanel({
  runs,
  ghError,
  autoWatch,
  onToggleAutoWatch,
  manualTarget,
  onChangeManualTarget,
  onInspectFailures,
  failuresLoading,
  failuresError,
  failures,
}: CiFailuresPanelProps) {
  const errorSummaryMarkdown = useMemo(
    () => (failures ? buildErrorSummaryMarkdown(failures) : ""),
    [failures],
  );
  const reductionPct = failures
    ? computeReductionPct(failures.total_raw_lines, failures.extracted_lines)
    : 0;

  return (
    <BentoCard
      title="CI Watch & Surgical Failure Extractor"
      subtitle="GitHub Actions runs & low-noise compiler/test failure extraction"
      icon={<Activity size={14} />}
      actions={
        <div className="flex flex-wrap items-center gap-2">
          <button
            type="button"
            aria-pressed={autoWatch}
            onClick={onToggleAutoWatch}
            className={`inline-flex items-center gap-1.5 h-7 px-2.5 rounded-[6px] border text-[12px] font-medium cursor-pointer transition-colors ${
              autoWatch
                ? "bg-[var(--accent-emerald-soft)] text-[#34d399] border-[var(--accent-emerald-border)]"
                : "bg-[var(--bg-elevated)] text-[var(--text-secondary)] border-[var(--border-subtle)] hover:border-[var(--border-hover)] hover:text-[var(--text-primary)]"
            }`}
          >
            <StatusDot tone={autoWatch ? "emerald" : "muted"} pulse={autoWatch} />
            <span>Auto-Watch (30s)</span>
          </button>

          <form
            className="flex items-center gap-1.5"
            onSubmit={(e) => {
              e.preventDefault();
              onInspectFailures(manualTarget);
            }}
          >
            <Input
              value={manualTarget}
              onChange={(e) => onChangeManualTarget(e.target.value)}
              placeholder="PR # or Run ID..."
              mono
              icon={<Search size={12} />}
              aria-label="PR number or GitHub Actions run ID"
              className="w-48 h-7"
            />
            <Button
              type="submit"
              size="sm"
              variant="secondary"
              disabled={failuresLoading}
              icon={<Sparkles size={12} />}
            >
              {failuresLoading ? "Extracting..." : "Extract"}
            </Button>
          </form>
        </div>
      }
      padded={false}
      bodyClassName="flex flex-col min-h-0"
    >
      {ghError ? (
        <div className="px-3.5 py-3 text-[12px] text-[var(--accent-amber)] bg-[var(--accent-amber-soft)] border-b border-[var(--accent-amber-border)]">
          GitHub CLI unavailable or non-GitHub remote: {ghError}
        </div>
      ) : null}

      {/* Recent GitHub Actions Runs Table */}
      <div
        tabIndex={0}
        role="region"
        aria-labelledby="bael-ci-runs-caption"
        className="overflow-auto bael-scroll max-h-56"
      >
        {runs.length === 0 ? (
          <div className="py-6 px-4 text-center text-[12px] text-[var(--text-muted)]">
            No recent GitHub Actions workflow runs found for this repository.
          </div>
        ) : (
          <table className="w-full border-collapse text-left">
            <caption id="bael-ci-runs-caption" className="sr-only">
              Recent GitHub Actions workflow runs with status, workflow, branch, and failure inspector
            </caption>
            <thead className="sticky top-0 z-10 bg-[var(--bg-panel)] border-b border-[var(--border-subtle)] text-[10px] uppercase tracking-[0.07em] text-[var(--text-muted)]">
              <tr>
                <th scope="col" className="py-2 px-3.5 font-semibold w-32">
                  Status
                </th>
                <th scope="col" className="py-2 px-2.5 font-semibold">
                  Workflow & Run
                </th>
                <th scope="col" className="py-2 px-2.5 font-semibold w-44">
                  Branch
                </th>
                <th scope="col" className="py-2 px-2.5 font-semibold w-28">
                  Event
                </th>
                <th scope="col" className="py-2 px-2.5 font-semibold w-24">
                  Started
                </th>
                <th scope="col" className="py-2 px-3.5 font-semibold text-right w-40">
                  Action
                </th>
              </tr>
            </thead>
            <tbody className="divide-y divide-[var(--border-subtle)] text-[12px]">
              {runs.map((run) => {
                const pres = resolveRunPresentation(run);
                const isInspected = failures?.run_id === run.id;
                return (
                  <tr
                    key={run.id}
                    className={`transition-colors align-middle ${
                      isInspected ? "bg-[var(--bg-active)]" : "hover:bg-[var(--bg-hover)]"
                    }`}
                  >
                    <td className="py-2 px-3.5 whitespace-nowrap">
                      <Badge tone={pres.tone} mono>
                        <StatusDot tone={pres.dotTone} pulse={pres.pulsing} />
                        {pres.label}
                      </Badge>
                    </td>
                    <td className="py-2 px-2.5 max-w-[360px]">
                      <div className="flex flex-col min-w-0">
                        <span className="font-medium text-[var(--text-primary)] truncate" title={run.name}>
                          {run.name}
                        </span>
                        <span className="font-mono-tabular text-[10.5px] text-[var(--text-muted)] truncate">
                          {run.workflow} · #{run.id}
                        </span>
                      </div>
                    </td>
                    <td className="py-2 px-2.5 whitespace-nowrap max-w-[180px]">
                      <span
                        className="block font-mono-tabular text-[11.5px] text-[var(--accent-cyan)] truncate"
                        title={run.branch}
                      >
                        {run.branch}
                      </span>
                    </td>
                    <td className="py-2 px-2.5 whitespace-nowrap">
                      <Badge tone="neutral" mono>
                        {run.event}
                      </Badge>
                    </td>
                    <td className="py-2 px-2.5 whitespace-nowrap font-mono-tabular text-[11px] text-[var(--text-muted)]">
                      {formatShortTimestamp(run.created_at)}
                    </td>
                    <td className="py-2 px-3.5 whitespace-nowrap text-right">
                      {pres.failed ? (
                        <Button
                          size="sm"
                          variant="danger"
                          disabled={failuresLoading}
                          icon={<AlertOctagon size={12} />}
                          onClick={() => onInspectFailures(String(run.id))}
                        >
                          Inspect Failures
                        </Button>
                      ) : (
                        <CopyTrigger
                          text={run.url}
                          size="sm"
                          variant="ghost"
                          label="Copy URL"
                          copiedLabel="Copied"
                        />
                      )}
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        )}
      </div>

      {/* Surgical Failure Extraction Output */}
      {failuresError ? (
        <div className="m-3 rounded-[8px] border border-[var(--accent-coral-border)] bg-[var(--accent-coral-soft)] px-3 py-2 text-[12px] text-[#fda4af]">
          {failuresError}
        </div>
      ) : null}

      {failures ? (
        <div className="border-t border-[var(--border-subtle)] bg-[var(--bg-panel)] p-3.5 flex flex-col gap-2.5">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <div className="flex flex-wrap items-center gap-2 min-w-0">
              <AlertOctagon size={14} className="text-[var(--accent-coral)] shrink-0" />
              <span className="text-[12px] font-semibold text-[var(--text-primary)]">
                Surgical Failure Blocks · Run #{failures.run_id}
              </span>
              <Badge tone="emerald" mono>
                -{reductionPct}% lines
              </Badge>
              <Badge tone="neutral" mono>
                {formatNumber(failures.extracted_lines)} / {formatNumber(failures.total_raw_lines)} L
              </Badge>
              <Badge tone="coral" mono>
                {failures.blocks.length} {failures.blocks.length === 1 ? "block" : "blocks"}
              </Badge>
            </div>

            <div className="flex items-center gap-1.5 shrink-0">
              <CopyTrigger
                text={failures.run_url}
                size="sm"
                variant="ghost"
                label="Run URL"
                copiedLabel="Copied"
              />
              <CopyTrigger
                text={errorSummaryMarkdown}
                size="sm"
                variant="primary"
                label="Copy Error Summary"
                copiedLabel="Summary Copied"
              />
            </div>
          </div>

          {failures.blocks.length === 0 ? (
            <div className="rounded-[8px] border border-[var(--border-subtle)] bg-[var(--bg-card)] px-3.5 py-4 text-[12px] text-[var(--text-secondary)]">
              No structured failure blocks extracted from Run #{failures.run_id}.
            </div>
          ) : (
            <div className="flex flex-col gap-2">
              {failures.blocks.map((block, idx) => {
                const blockText = `## ${block.job} · ${block.step}\n${block.headline}\n\n${block.lines.join("\n")}`;
                return (
                  <details
                    key={`${block.job}:${block.step}:${idx}`}
                    open={idx === 0}
                    className="bael-details rounded-[8px] border border-[var(--border-subtle)] bg-[var(--bg-card)] overflow-hidden"
                  >
                    <summary className="px-3 py-2 hover:bg-[var(--bg-hover)] transition-colors select-none">
                      <div className="flex flex-wrap items-center justify-between gap-2 flex-1 min-w-0">
                        <div className="flex flex-wrap items-center gap-2 min-w-0">
                          <Badge tone="coral" mono>
                            {block.job}
                          </Badge>
                          <Badge tone="neutral" mono>
                            {block.step}
                          </Badge>
                          <span className="font-mono-tabular text-[12px] font-medium text-[var(--text-primary)] truncate">
                            {block.headline}
                          </span>
                        </div>
                        <Badge tone="amber" mono className="shrink-0">
                          {block.line_count} L
                        </Badge>
                      </div>
                    </summary>

                    <div className="border-t border-[var(--border-subtle)] bg-[var(--bg-canvas)]">
                      <div className="flex items-center justify-between gap-2 px-3 py-1.5 bg-[var(--bg-panel)] border-b border-[var(--border-subtle)]">
                        <span className="inline-flex items-center gap-1.5 font-mono-tabular text-[11px] text-[var(--text-muted)]">
                          <ExternalLink size={11} />
                          {block.job} / {block.step}
                        </span>
                        <CopyTrigger
                          text={blockText}
                          size="sm"
                          variant="ghost"
                          label="Copy Block"
                          copiedLabel="Copied"
                        />
                      </div>
                      <div
                        tabIndex={0}
                        aria-label={`Failure log lines for ${block.job} ${block.step}`}
                        className="overflow-x-auto bael-scroll p-2.5 font-mono-tabular text-[11.5px] leading-[1.55]"
                      >
                        <pre className="m-0 whitespace-pre">
                          {block.lines.map((line, lineIdx) => {
                            const isErrorLine =
                              /error(\[|:|\s)|FAILED|panic|assertion/i.test(line);
                            return (
                              <div key={lineIdx} className="flex gap-3">
                                <span
                                  aria-hidden="true"
                                  className="select-none w-7 shrink-0 text-right text-[var(--text-muted)]"
                                >
                                  {lineIdx + 1}
                                </span>
                                <span
                                  className={
                                    isErrorLine
                                      ? "text-[#fda4af] font-medium"
                                      : "text-[var(--text-primary)]"
                                  }
                                >
                                  {line || " "}
                                </span>
                              </div>
                            );
                          })}
                        </pre>
                      </div>
                    </div>
                  </details>
                );
              })}
            </div>
          )}
        </div>
      ) : null}
    </BentoCard>
  );
}
