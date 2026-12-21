import { useMemo, useState } from "react";
import { formatCompact, formatNumber, LANGUAGE_META, ROLE_META } from "../../lib/format";
import type { DirStats, LanguageStats, RoleStats } from "../../lib/types";

export interface RoleBarChartProps {
  roles: RoleStats[];
  totalLines: number;
}

export function RoleBarChart({ roles, totalLines }: RoleBarChartProps) {
  const safeTotal = Math.max(1, totalLines);
  let cursor = 0;
  const segments = roles
    .filter((r) => r.lines > 0)
    .map((r) => {
      const width = (r.lines / safeTotal) * 100;
      const seg = { ...r, x: cursor, width, meta: ROLE_META[r.role] };
      cursor += width;
      return seg;
    });

  return (
    <div className="flex flex-col gap-3">
      <svg
        viewBox="0 0 600 22"
        className="w-full h-[22px] rounded-[6px] overflow-hidden bg-[var(--bg-canvas)]"
        role="img"
        aria-label="Repository lines distribution by role"
      >
        {segments.map((seg) => (
          <rect
            key={seg.role}
            x={(seg.x / 100) * 600}
            y={0}
            width={Math.max(2, (seg.width / 100) * 600 - 1.5)}
            height={22}
            rx={2}
            fill={seg.meta.color}
          >
            <title>
              {seg.meta.label}: {formatNumber(seg.lines)} L ({seg.width.toFixed(1)}%)
            </title>
          </rect>
        ))}
      </svg>

      <div className="grid grid-cols-2 sm:grid-cols-3 gap-2">
        {segments.map((seg) => (
          <div
            key={seg.role}
            className="flex items-center justify-between gap-2 rounded-[6px] bg-[var(--bg-panel)] border border-[var(--border-subtle)] px-2.5 py-1.5"
          >
            <div className="flex items-center gap-2 min-w-0">
              <span
                className="h-2.5 w-2.5 rounded-[3px] shrink-0"
                style={{ backgroundColor: seg.meta.color }}
              />
              <span className="text-[12px] text-[var(--text-primary)] truncate">
                {seg.meta.label}
              </span>
            </div>
            <div className="text-right font-mono-tabular text-[11px] shrink-0">
              <div className="text-[var(--text-primary)]">{formatCompact(seg.lines)} L</div>
              <div className="text-[10px] text-[var(--text-muted)]">
                {seg.width.toFixed(0)}% · {seg.files}f
              </div>
            </div>
          </div>
        ))}
      </div>
    </div>
  );
}

export interface LanguageBarChartProps {
  languages: LanguageStats[];
  totalLines: number;
}

export function LanguageBarChart({ languages, totalLines }: LanguageBarChartProps) {
  const safeTotal = Math.max(1, totalLines);
  const top = languages.slice(0, 10);
  const maxLines = Math.max(1, top[0]?.lines ?? 1);

  return (
    <div className="flex flex-col gap-2">
      {top.map((item) => {
        const meta = LANGUAGE_META[item.language];
        const sharePct = (item.lines / safeTotal) * 100;
        const barPct = (item.lines / maxLines) * 100;

        return (
          <div key={item.language} className="grid grid-cols-[92px_1fr_118px] items-center gap-3">
            <div className="flex items-center gap-2 min-w-0">
              <span
                className="h-2 w-2 rounded-full shrink-0"
                style={{ backgroundColor: meta.color }}
              />
              <span className="text-[12px] text-[var(--text-primary)] truncate">{meta.label}</span>
            </div>

            <svg
              viewBox="0 0 240 12"
              className="w-full h-3 overflow-visible"
              aria-hidden="true"
            >
              <rect x={0} y={2} width={240} height={8} rx={4} fill="#090c10" />
              <rect
                x={0}
                y={2}
                width={Math.max(4, (barPct / 100) * 240)}
                height={8}
                rx={4}
                fill={meta.color}
                fillOpacity={0.88}
              />
            </svg>

            <div className="text-right font-mono-tabular text-[11px] text-[var(--text-secondary)]">
              <span className="text-[var(--text-primary)]">{formatCompact(item.lines)} L</span>{" "}
              <span className="text-[var(--text-muted)]">({sharePct.toFixed(0)}%)</span>
            </div>
          </div>
        );
      })}
    </div>
  );
}

interface TreemapTile {
  path: string;
  lines: number;
  tokens: number;
  files: number;
  x: number;
  y: number;
  w: number;
  h: number;
  color: string;
}

const TREEMAP_PALETTE = [
  "#10b981",
  "#38bdf8",
  "#f59e0b",
  "#a78bfa",
  "#fb7185",
  "#14b8a6",
  "#60a5fa",
  "#34d399",
];

function layoutTreemap(
  items: Array<{ path: string; lines: number; tokens: number; files: number; color: string }>,
  x: number,
  y: number,
  w: number,
  h: number,
): TreemapTile[] {
  if (items.length === 0 || w <= 0 || h <= 0) return [];
  if (items.length === 1) {
    const only = items[0];
    if (!only) return [];
    return [{ ...only, x, y, w, h }];
  }

  const total = items.reduce((s, i) => s + Math.max(1, i.lines), 0);
  let acc = 0;
  let splitIdx = 1;
  for (let i = 0; i < items.length - 1; i += 1) {
    acc += Math.max(1, items[i]?.lines ?? 1);
    splitIdx = i + 1;
    if (acc >= total / 2) break;
  }

  const first = items.slice(0, splitIdx);
  const rest = items.slice(splitIdx);
  const firstSum = first.reduce((s, i) => s + Math.max(1, i.lines), 0);
  const ratio = firstSum / total;

  if (w >= h) {
    const w1 = w * ratio;
    return [
      ...layoutTreemap(first, x, y, w1, h),
      ...layoutTreemap(rest, x + w1, y, w - w1, h),
    ];
  }
  const h1 = h * ratio;
  return [
    ...layoutTreemap(first, x, y, w, h1),
    ...layoutTreemap(rest, x, y + h1, w, h - h1),
  ];
}

export interface FolderTreemapProps {
  tree: DirStats;
  onSelectFolder?: (folderPath: string) => void;
}

export function FolderTreemap({ tree, onSelectFolder }: FolderTreemapProps) {
  const [hovered, setHovered] = useState<TreemapTile | null>(null);

  const tiles = useMemo(() => {
    const dirs = [...tree.children]
      .filter((c) => c.lines > 0)
      .sort((a, b) => b.lines - a.lines || a.path.localeCompare(b.path));

    const dirLines = dirs.reduce((s, d) => s + d.lines, 0);
    const rootOnlyLines = Math.max(0, tree.lines - dirLines);
    const dirFiles = dirs.reduce((s, d) => s + d.file_count, 0);
    const rootOnlyFiles = Math.max(0, tree.file_count - dirFiles);
    const dirTokens = dirs.reduce((s, d) => s + d.tokens, 0);
    const rootOnlyTokens = Math.max(0, tree.tokens - dirTokens);

    const entries = dirs.map((d, idx) => ({
      path: `${d.path}/`,
      lines: d.lines,
      tokens: d.tokens,
      files: d.file_count,
      color: TREEMAP_PALETTE[idx % TREEMAP_PALETTE.length] ?? "#10b981",
    }));

    if (rootOnlyLines > 0) {
      entries.push({
        path: "(root)",
        lines: rootOnlyLines,
        tokens: rootOnlyTokens,
        files: rootOnlyFiles,
        color: "#64748b",
      });
    }

    return layoutTreemap(entries, 0, 0, 600, 210);
  }, [tree]);

  return (
    <div className="flex flex-col gap-2">
      <svg
        viewBox="0 0 600 210"
        className="w-full h-[210px] rounded-[8px] bg-[var(--bg-canvas)] border border-[var(--border-subtle)]"
        role="img"
        aria-label="Folder treemap weighted by line count"
      >
        {tiles.map((tile, idx) => {
          const pad = 2;
          const rw = Math.max(0, tile.w - pad * 2);
          const rh = Math.max(0, tile.h - pad * 2);
          const isHovered = hovered?.path === tile.path;
          const showLabel = rw >= 60 && rh >= 28;
          const showFullStats = rw >= 122 && rh >= 46;
          const showCompactStats = !showFullStats && rw >= 66 && rh >= 46;
          const clipId = `bael-tm-clip-${idx}`;

          return (
            <g
              key={tile.path}
              className={onSelectFolder && tile.path !== "(root)" ? "cursor-pointer" : undefined}
              onMouseEnter={() => setHovered(tile)}
              onMouseLeave={() => setHovered(null)}
              onClick={() => {
                if (onSelectFolder && tile.path !== "(root)") {
                  onSelectFolder(tile.path.replace(/\/$/, ""));
                }
              }}
            >
              <defs>
                <clipPath id={clipId}>
                  <rect x={tile.x + pad + 4} y={tile.y + pad} width={Math.max(0, rw - 8)} height={rh} rx={4} />
                </clipPath>
              </defs>
              <rect
                x={tile.x + pad}
                y={tile.y + pad}
                width={rw}
                height={rh}
                rx={6}
                fill={tile.color}
                fillOpacity={isHovered ? 0.34 : 0.2}
                stroke={tile.color}
                strokeOpacity={isHovered ? 0.95 : 0.55}
                strokeWidth={isHovered ? 1.5 : 1}
              />
              <g clipPath={`url(#${clipId})`}>
                {showLabel ? (
                  <text
                    x={tile.x + pad + 9}
                    y={tile.y + pad + 20}
                    fill="#eef2f8"
                    fontSize={12}
                    fontWeight={600}
                    fontFamily="var(--font-mono)"
                  >
                    {tile.path}
                  </text>
                ) : null}
                {showFullStats ? (
                  <text
                    x={tile.x + pad + 9}
                    y={tile.y + pad + 37}
                    fill="#9aa7bd"
                    fontSize={10.5}
                    fontFamily="var(--font-mono)"
                  >
                    {formatCompact(tile.lines)} L · ~{formatCompact(tile.tokens)} tok
                  </text>
                ) : showCompactStats ? (
                  <text
                    x={tile.x + pad + 9}
                    y={tile.y + pad + 37}
                    fill="#9aa7bd"
                    fontSize={10.5}
                    fontFamily="var(--font-mono)"
                  >
                    {formatCompact(tile.lines)} L
                  </text>
                ) : null}
              </g>
              <title>
                {tile.path}: {formatNumber(tile.lines)} lines, {tile.files} files, ~
                {formatNumber(tile.tokens)} tokens
              </title>
            </g>
          );
        })}
      </svg>

      <div className="flex items-center justify-between text-[11px] font-mono-tabular text-[var(--text-muted)]">
        {hovered ? (
          <span className="text-[var(--text-primary)]">
            {hovered.path} — {formatNumber(hovered.lines)} L · {hovered.files} files · ~
            {formatNumber(hovered.tokens)} tok
          </span>
        ) : (
          <span>Hover a folder block for exact totals; click to open in Exporter.</span>
        )}
        <span>{tiles.length} segments</span>
      </div>
    </div>
  );
}
