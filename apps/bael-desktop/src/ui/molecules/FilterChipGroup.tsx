import { FILTERABLE_ROLES, ROLE_META } from "../../lib/format";
import type { FileRole } from "../../lib/types";

export interface FilterChipGroupProps {
  selectedRoles: FileRole[];
  roleCounts?: Partial<Record<FileRole, number>>;
  onToggleRole: (role: FileRole) => void;
  onClear?: () => void;
}

export function FilterChipGroup({
  selectedRoles,
  roleCounts,
  onToggleRole,
  onClear,
}: FilterChipGroupProps) {
  return (
    <div className="flex flex-wrap items-center gap-1.5" role="group" aria-label="Filter by role">
      {FILTERABLE_ROLES.map((role) => {
        const active = selectedRoles.includes(role);
        const meta = ROLE_META[role];
        const count = roleCounts?.[role];

        return (
          <button
            key={role}
            type="button"
            aria-pressed={active}
            onClick={() => onToggleRole(role)}
            className={`inline-flex items-center gap-1.5 h-6 px-2 rounded-[6px] border text-[11px] font-medium cursor-pointer transition-colors duration-100 ${
              active
                ? "bg-[var(--accent-cyan-soft)] text-[var(--text-primary)] border-[var(--accent-cyan-border)]"
                : "bg-[var(--bg-panel)] text-[var(--text-secondary)] border-[var(--border-subtle)] hover:bg-[var(--bg-hover)] hover:text-[var(--text-primary)]"
            }`}
          >
            <span
              className="h-1.5 w-1.5 rounded-full shrink-0"
              style={{ backgroundColor: meta.color }}
            />
            <span>{meta.label}</span>
            {count !== undefined ? (
              <span className="font-mono-tabular text-[10px] text-[var(--text-muted)]">
                {count}
              </span>
            ) : null}
          </button>
        );
      })}
      {selectedRoles.length > 0 && onClear ? (
        <button
          type="button"
          onClick={onClear}
          className="h-6 px-1.5 rounded-[5px] text-[11px] text-[var(--text-muted)] hover:text-[var(--text-primary)] cursor-pointer"
        >
          Reset
        </button>
      ) : null}
    </div>
  );
}
