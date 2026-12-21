import { Sparkles } from "lucide-react";

export interface PresetPillProps {
  name: string;
  description?: string | null;
  active?: boolean;
  onClick: () => void;
}

export function PresetPill({
  name,
  description,
  active = false,
  onClick,
}: PresetPillProps) {
  return (
    <button
      type="button"
      title={description ?? `Apply preset ${name}`}
      aria-pressed={active}
      onClick={onClick}
      className={`inline-flex items-center gap-1.5 h-6 px-2.5 rounded-[6px] border font-mono-tabular text-[11px] cursor-pointer transition-colors duration-100 ${
        active
          ? "bg-[var(--accent-emerald-soft)] text-[#34d399] border-[var(--accent-emerald-border)]"
          : "bg-[var(--bg-panel)] text-[var(--text-secondary)] border-[var(--border-subtle)] hover:bg-[var(--bg-hover)] hover:text-[var(--text-primary)]"
      }`}
    >
      <Sparkles size={11} className={active ? "text-[#34d399]" : "text-[var(--text-muted)]"} />
      <span>{name}</span>
    </button>
  );
}
