import type { InputHTMLAttributes, ReactNode } from "react";

export interface InputProps extends InputHTMLAttributes<HTMLInputElement> {
  icon?: ReactNode;
  trailing?: ReactNode;
  mono?: boolean;
}

export function Input({
  icon,
  trailing,
  mono = false,
  className = "",
  ...rest
}: InputProps) {
  return (
    <div
      className={`flex items-center gap-2 h-8 px-2.5 rounded-[6px] bg-[var(--bg-panel)] border border-[var(--border-subtle)] focus-within:border-[var(--accent-cyan)] transition-colors ${className}`}
    >
      {icon ? (
        <span className="inline-flex shrink-0 text-[var(--text-muted)]">{icon}</span>
      ) : null}
      <input
        className={`w-full min-w-0 bg-transparent text-[13px] text-[var(--text-primary)] placeholder:text-[var(--text-muted)] focus:outline-none ${
          mono ? "font-mono-tabular" : ""
        }`}
        {...rest}
      />
      {trailing ? <span className="inline-flex shrink-0 items-center">{trailing}</span> : null}
    </div>
  );
}
