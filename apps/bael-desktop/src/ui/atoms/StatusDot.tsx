export type StatusTone = "emerald" | "amber" | "cyan" | "coral" | "muted";

export interface StatusDotProps {
  tone?: StatusTone;
  pulse?: boolean;
  label?: string;
}

const DOT_COLORS: Record<StatusTone, string> = {
  emerald: "bg-[var(--accent-emerald)]",
  amber: "bg-[var(--accent-amber)]",
  cyan: "bg-[var(--accent-cyan)]",
  coral: "bg-[var(--accent-coral)]",
  muted: "bg-[var(--text-muted)]",
};

export function StatusDot({ tone = "emerald", pulse = false, label }: StatusDotProps) {
  return (
    <span className="inline-flex items-center gap-1.5">
      <span className="relative inline-flex h-2 w-2 shrink-0">
        {pulse ? (
          <span
            className={`absolute inline-flex h-full w-full rounded-full opacity-60 animate-ping ${DOT_COLORS[tone]}`}
          />
        ) : null}
        <span className={`relative inline-flex h-2 w-2 rounded-full ${DOT_COLORS[tone]}`} />
      </span>
      {label ? <span className="text-[12px] text-[var(--text-secondary)]">{label}</span> : null}
    </span>
  );
}
