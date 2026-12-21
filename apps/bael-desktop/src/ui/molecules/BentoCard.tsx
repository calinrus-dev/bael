import type { ReactNode } from "react";

export interface BentoCardProps {
  title?: string;
  subtitle?: string;
  icon?: ReactNode;
  actions?: ReactNode;
  padded?: boolean;
  className?: string;
  bodyClassName?: string;
  children: ReactNode;
}

export function BentoCard({
  title,
  subtitle,
  icon,
  actions,
  padded = true,
  className = "",
  bodyClassName = "",
  children,
}: BentoCardProps) {
  return (
    <section
      className={`flex flex-col min-h-0 rounded-[10px] bg-[var(--bg-card)] border border-[var(--border-subtle)] hover:border-[var(--border-hover)] transition-colors duration-150 ${className}`}
    >
      {title || actions ? (
        <header className="flex items-center justify-between gap-2 px-3.5 py-2.5 border-b border-[var(--border-subtle)] shrink-0">
          <div className="flex items-center gap-2 min-w-0">
            {icon ? (
              <span className="inline-flex shrink-0 text-[var(--text-secondary)]">{icon}</span>
            ) : null}
            <div className="min-w-0">
              {title ? (
                <h2 className="m-0 text-[12px] font-semibold uppercase tracking-[0.06em] text-[var(--text-primary)] truncate">
                  {title}
                </h2>
              ) : null}
              {subtitle ? (
                <p className="m-0 text-[11px] text-[var(--text-muted)] truncate">{subtitle}</p>
              ) : null}
            </div>
          </div>
          {actions ? <div className="flex items-center gap-1.5 shrink-0">{actions}</div> : null}
        </header>
      ) : null}
      <div className={`flex-1 min-h-0 ${padded ? "p-3.5" : ""} ${bodyClassName}`}>{children}</div>
    </section>
  );
}
