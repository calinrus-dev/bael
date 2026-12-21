import type { ReactNode } from "react";

export interface KbdProps {
  children: ReactNode;
  className?: string;
}

export function Kbd({ children, className = "" }: KbdProps) {
  return (
    <kbd
      className={`inline-flex items-center justify-center rounded-[4px] border border-[var(--border-hover)] bg-[var(--bg-canvas)] px-1.5 py-[1px] font-mono-tabular text-[11px] leading-tight text-[var(--text-secondary)] ${className}`}
    >
      {children}
    </kbd>
  );
}
