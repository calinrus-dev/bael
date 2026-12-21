export type ProgressTone = "emerald" | "amber" | "cyan" | "coral";

export interface ProgressBarProps {
  value: number;
  max: number;
  tone?: ProgressTone;
  height?: number;
  label?: string;
}

const BAR_COLORS: Record<ProgressTone, string> = {
  emerald: "bg-[var(--accent-emerald)]",
  amber: "bg-[var(--accent-amber)]",
  cyan: "bg-[var(--accent-cyan)]",
  coral: "bg-[var(--accent-coral)]",
};

export function ProgressBar({
  value,
  max,
  tone = "emerald",
  height = 6,
  label,
}: ProgressBarProps) {
  const safeMax = max > 0 ? max : 1;
  const pct = Math.max(0, Math.min(100, (value / safeMax) * 100));

  return (
    <div
      role="progressbar"
      aria-label={label ?? "Progress"}
      aria-valuenow={Math.round(value)}
      aria-valuemin={0}
      aria-valuemax={Math.round(safeMax)}
      className="w-full overflow-hidden rounded-full bg-[var(--bg-canvas)] border border-[var(--border-subtle)]"
      style={{ height }}
    >
      <div
        className={`h-full rounded-full transition-[width] duration-150 ${BAR_COLORS[tone]}`}
        style={{ width: `${pct.toFixed(2)}%` }}
      />
    </div>
  );
}
