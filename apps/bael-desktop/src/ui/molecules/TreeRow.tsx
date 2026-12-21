import { ChevronDown, ChevronRight, FileCode2, Folder, FolderOpen } from "lucide-react";
import { formatCompact, LANGUAGE_META, ROLE_META } from "../../lib/format";
import type { FileRole, Language } from "../../lib/types";
import { Badge } from "../atoms/Badge";
import { Checkbox } from "../atoms/Checkbox";

export interface TreeRowProps {
  name: string;
  depth: number;
  isDir: boolean;
  expanded?: boolean;
  checked: boolean;
  indeterminate?: boolean;
  lines: number;
  tokens: number;
  role?: FileRole;
  language?: Language;
  fileCount?: number;
  onToggleExpand?: () => void;
  onToggleCheck: (nextChecked: boolean) => void;
}

export function TreeRow({
  name,
  depth,
  isDir,
  expanded = false,
  checked,
  indeterminate = false,
  lines,
  tokens,
  role,
  language,
  fileCount,
  onToggleExpand,
  onToggleCheck,
}: TreeRowProps) {
  const indentPx = 8 + depth * 16;

  return (
    <div
      className="group flex items-center gap-2 h-7 pr-2.5 rounded-[5px] hover:bg-[var(--bg-hover)] transition-colors duration-75 select-none cursor-pointer"
      style={{ paddingLeft: indentPx }}
      onClick={() => {
        if (isDir && onToggleExpand) {
          onToggleExpand();
        } else {
          onToggleCheck(!checked);
        }
      }}
    >
      {isDir ? (
        <button
          type="button"
          aria-label={expanded ? `Collapse ${name}` : `Expand ${name}`}
          onClick={(e) => {
            e.stopPropagation();
            onToggleExpand?.();
          }}
          className="inline-flex h-4 w-4 shrink-0 items-center justify-center text-[var(--text-muted)] hover:text-[var(--text-primary)] cursor-pointer bg-transparent border-0 p-0"
        >
          {expanded ? <ChevronDown size={13} /> : <ChevronRight size={13} />}
        </button>
      ) : (
        <span className="inline-block w-4 shrink-0" />
      )}

      <Checkbox
        checked={checked}
        indeterminate={indeterminate}
        ariaLabel={`Select ${name}`}
        onChange={onToggleCheck}
      />

      {isDir ? (
        expanded ? (
          <FolderOpen size={14} className="shrink-0 text-[var(--accent-amber)]" />
        ) : (
          <Folder size={14} className="shrink-0 text-[var(--accent-amber)]" />
        )
      ) : (
        <FileCode2
          size={13}
          className="shrink-0"
          style={{ color: language ? LANGUAGE_META[language].color : "var(--text-muted)" }}
        />
      )}

      <span
        className={`truncate font-mono-tabular text-[12px] ${
          isDir ? "font-medium text-[var(--text-primary)]" : "text-[var(--text-secondary)] group-hover:text-[var(--text-primary)]"
        }`}
        title={name}
      >
        {isDir ? `${name}/` : name}
      </span>

      <div className="ml-auto flex items-center gap-2 shrink-0">
        {isDir && fileCount !== undefined ? (
          <span className="font-mono-tabular text-[10px] text-[var(--text-muted)]">
            {fileCount}f
          </span>
        ) : null}
        {!isDir && role ? (
          <Badge tone={ROLE_META[role].badgeTone} className="text-[10px] py-0 px-1">
            {ROLE_META[role].label}
          </Badge>
        ) : null}
        <span className="w-12 text-right font-mono-tabular text-[11px] text-[var(--text-secondary)]">
          {formatCompact(lines)} L
        </span>
        <span className="w-14 text-right font-mono-tabular text-[11px] text-[var(--text-muted)]">
          ~{formatCompact(tokens)}
        </span>
      </div>
    </div>
  );
}
