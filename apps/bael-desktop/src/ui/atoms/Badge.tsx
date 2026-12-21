import type { ReactNode } from "react";

export type BadgeTone = "neutral" | "emerald" | "amber" | "cyan" | "coral" | "violet";

export interface BadgeProps {
  tone?: BadgeTone;
  mono?: boolean;
  className?: string;
  children: ReactNode;
}

const TONE_CLASSES: Record<BadgeTone, string> = {
  neutral:
    "bg-[rgba(148,163,184,0.12)] text-[var(--text-secondary)] border-[var(--border-subtle)]",
  emerald:
    "bg-[var(--accent-emerald-soft)] text-[#34d399] border-[var(--accent-emerald-border)]",
  amber:
    "bg-[var(--accent-amber-soft)] text-[#fbbf24] border-[var(--accent-amber-border)]",
  cyan:
    "bg-[var(--accent-cyan-soft)] text-[#7dd3fc] border-[var(--accent-cyan-border)]",
  coral:
    "bg-[var(--accent-coral-soft)] text-[#fda4af] border-[var(--accent-coral-border)]",
  violet:
    "bg-[rgba(167,139,250,0.14)] text-[#c4b5fd] border-[rgba(167,139,250,0.34)]",
};

export function Badge({
  tone = "neutral",
  mono = false,
  className = "",
  children,
}: BadgeProps) {
  return (
    <span
      className={`inline-flex items-center gap-1 rounded-[5px] border px-1.5 py-0.5 text-[11px] leading-tight font-medium whitespace-nowrap ${
        mono ? "font-mono-tabular" : ""
      } ${TONE_CLASSES[tone]} ${className}`}
    >
      {children}
    </span>
  );
}
