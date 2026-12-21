import type { ReactNode } from "react";

export interface EmptyStateProps {
  icon: ReactNode;
  title: string;
  description: string;
  action?: ReactNode;
}

export function EmptyState({ icon, title, description, action }: EmptyStateProps) {
  return (
    <div className="flex flex-col items-center justify-center text-center gap-3 p-8 rounded-[10px] border border-dashed border-[var(--border-hover)] bg-[var(--bg-panel)]">
      <div className="inline-flex h-10 w-10 items-center justify-center rounded-[10px] bg-[var(--bg-card)] border border-[var(--border-subtle)] text-[var(--text-secondary)]">
        {icon}
      </div>
      <div className="max-w-md space-y-1">
        <h3 className="m-0 text-[14px] font-semibold text-[var(--text-primary)]">{title}</h3>
        <p className="m-0 text-[12px] text-[var(--text-secondary)]">{description}</p>
      </div>
      {action ? <div className="pt-1">{action}</div> : null}
    </div>
  );
}
