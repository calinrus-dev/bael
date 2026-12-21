import type { ReactNode } from "react";

export interface MetricTileProps {
  label: string;
  value: string;
  detail?: string;
  accent?: "emerald" | "cyan" | "amber" | "coral" | "neutral";
  icon?: ReactNode;
}

const ACCENT_TOP: Record<NonNullable<MetricTileProps["accent"]>, string> = {
  emerald: "text-[var(--accent-emerald)]",
  cyan: "text-[var(--accent-cyan)]",
  amber: "text-[var(--accent-amber)]",
  coral: "text-[var(--accent-coral)]",
  neutral: "text-[var(--text-secondary)]",
};

export function MetricTile({
  label,
  value,
  detail,
  accent = "neutral",
  icon,
}: MetricTileProps) {
  return (
    <div className="flex flex-col justify-between gap-1.5 rounded-[10px] bg-[var(--bg-card)] border border-[var(--border-subtle)] px-3.5 py-3">
      <div className="flex items-center justify-between gap-2">
        <span className="text-[11px] font-medium uppercase tracking-[0.06em] text-[var(--text-muted)]">
          {label}
        </span>
        {icon ? <span className={`inline-flex ${ACCENT_TOP[accent]}`}>{icon}</span> : null}
      </div>
      <div className="font-mono-tabular text-[22px] font-semibold leading-none tracking-[-0.02em] text-[var(--text-primary)]">
        {value}
      </div>
      {detail ? (
        <div className="text-[11px] font-mono-tabular text-[var(--text-secondary)] truncate">
          {detail}
        </div>
      ) : null}
    </div>
  );
}
