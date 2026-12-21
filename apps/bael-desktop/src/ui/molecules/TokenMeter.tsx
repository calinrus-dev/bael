import { AlertTriangle } from "lucide-react";
import { formatCompact, formatNumber, ROLE_META } from "../../lib/format";
import type { FileRole } from "../../lib/types";
import { Badge } from "../atoms/Badge";

export interface RoleTokenSlice {
  role: FileRole;
  tokens: number;
}

export interface TokenMeterProps {
  usedTokens: number;
  budget: number | null;
  truncated?: boolean;
  omittedCount?: number;
  roleBreakdown: RoleTokenSlice[];
}

const MARKERS = [
  { label: "32k", value: 32_000 },
  { label: "128k", value: 128_000 },
  { label: "200k", value: 200_000 },
];

export function TokenMeter({
  usedTokens,
  budget,
  truncated = false,
  omittedCount = 0,
  roleBreakdown,
}: TokenMeterProps) {
  const scaleMax = Math.max(budget ?? 200_000, usedTokens, 32_000);
  const ratio = budget ? usedTokens / budget : usedTokens / 200_000;
  const statusTone =
    truncated || ratio > 1 ? "coral" : ratio > 0.8 ? "amber" : "emerald";

  const activeSlices = roleBreakdown.filter((s) => s.tokens > 0);
  const totalSliceTokens = activeSlices.reduce((sum, s) => sum + s.tokens, 0);

  return (
    <div className="flex flex-col gap-2 rounded-[8px] bg-[var(--bg-panel)] border border-[var(--border-subtle)] px-3 py-2.5">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div className="flex items-center gap-2">
          <span className="text-[11px] font-semibold uppercase tracking-[0.06em] text-[var(--text-secondary)]">
            Context Budget
          </span>
          <Badge tone={statusTone} mono>
            ~{formatCompact(usedTokens)} tok
          </Badge>
          {budget !== null ? (
            <span className="font-mono-tabular text-[11px] text-[var(--text-muted)]">
              / {formatCompact(budget)} limit
            </span>
          ) : (
            <span className="font-mono-tabular text-[11px] text-[var(--text-muted)]">
              no cap ({formatNumber(usedTokens)} exact)
            </span>
          )}
        </div>
        {truncated ? (
          <Badge tone="coral">
            <AlertTriangle size={11} />
            Truncated ({omittedCount} omitted)
          </Badge>
        ) : null}
      </div>

      {/* Stacked role bar with 32k / 128k / 200k reference markers */}
      <div className="relative h-2.5 w-full rounded-full bg-[var(--bg-canvas)] border border-[var(--border-subtle)] overflow-hidden">
        <div className="flex h-full w-full">
          {totalSliceTokens > 0
            ? activeSlices.map((slice) => {
                const widthPct = Math.min(100, (slice.tokens / scaleMax) * 100);
                return (
                  <div
                    key={slice.role}
                    title={`${ROLE_META[slice.role].label}: ~${formatNumber(slice.tokens)} tokens`}
                    style={{
                      width: `${widthPct.toFixed(2)}%`,
                      backgroundColor: ROLE_META[slice.role].color,
                    }}
                    className="h-full transition-[width] duration-150 first:rounded-l-full"
                  />
                );
              })
            : null}
        </div>
        {MARKERS.filter((m) => m.value <= scaleMax).map((m) => {
          const leftPct = (m.value / scaleMax) * 100;
          if (leftPct <= 2 || leftPct >= 99) return null;
          return (
            <span
              key={m.label}
              aria-hidden="true"
              style={{ left: `${leftPct.toFixed(2)}%` }}
              className="pointer-events-none absolute top-0 bottom-0 w-px bg-[rgba(255,255,255,0.28)]"
            />
          );
        })}
      </div>

      <div className="flex flex-wrap items-center justify-between gap-2 text-[11px]">
        <div className="flex flex-wrap items-center gap-2.5">
          {activeSlices.slice(0, 5).map((slice) => (
            <span
              key={slice.role}
              className="inline-flex items-center gap-1.5 text-[var(--text-secondary)]"
            >
              <span
                className="h-2 w-2 rounded-[2px] shrink-0"
                style={{ backgroundColor: ROLE_META[slice.role].color }}
              />
              <span>{ROLE_META[slice.role].label}</span>
              <span className="font-mono-tabular text-[var(--text-muted)]">
                {formatCompact(slice.tokens)}
              </span>
            </span>
          ))}
        </div>
        <div className="flex items-center gap-2 font-mono-tabular text-[10px] text-[var(--text-muted)]">
          {MARKERS.map((m) => (
            <span
              key={m.label}
              className={
                budget === m.value ? "text-[var(--accent-cyan)] font-semibold" : undefined
              }
            >
              {m.label}
            </span>
          ))}
        </div>
      </div>
    </div>
  );
}
