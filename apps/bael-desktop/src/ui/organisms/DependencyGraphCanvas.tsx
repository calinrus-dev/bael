import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { Maximize2, Minus, Plus, RotateCcw } from "lucide-react";
import { LANGUAGE_META } from "../../lib/format";
import type { DependencyGraph, ImpactReport } from "../../lib/types";
import { IconButton } from "../atoms/IconButton";
import {
  computeLayeredLayout,
  GRAPH_PAD,
  resolveNodeVisualState,
  splitNodePath,
  truncateLabel,
  type GraphFilterMode,
} from "./graphLayout";

export type { GraphFilterMode };

export interface DependencyGraphCanvasProps {
  graph: DependencyGraph;
  filterMode: GraphFilterMode;
  search: string;
  selectedPath: string | null;
  impact: ImpactReport | null;
  onSelectNode: (path: string) => void;
}

const ARROW_MARKERS = [
  ["default", "#4b5c75"],
  ["emerald", "#10b981"],
  ["cyan", "#38bdf8"],
  ["amber", "#f59e0b"],
  ["violet", "#a78bfa"],
  ["coral", "#f43f5e"],
] as const;

export function DependencyGraphCanvas({
  graph,
  filterMode,
  search,
  selectedPath,
  impact,
  onSelectNode,
}: DependencyGraphCanvasProps) {
  const containerRef = useRef<HTMLDivElement | null>(null);
  const [viewport, setViewport] = useState({ width: 720, height: 480 });
  const [transform, setTransform] = useState({ x: 16, y: 16, scale: 1 });
  const [dragging, setDragging] = useState(false);
  const dragOriginRef = useRef<{ px: number; py: number; tx: number; ty: number } | null>(null);

  const layout = useMemo(
    () => computeLayeredLayout(graph, filterMode, search, impact),
    [graph, filterMode, search, impact],
  );

  const cycleNodes = useMemo(() => {
    const s = new Set<string>();
    for (const c of graph.cycles) for (const p of c) s.add(p);
    return s;
  }, [graph.cycles]);

  const cycleEdgeKeys = useMemo(() => {
    const s = new Set<string>();
    for (const c of graph.cycles) {
      for (let i = 0; i < c.length; i++) {
        const a = c[i];
        const b = c[(i + 1) % c.length];
        if (a && b) s.add(`${a}->${b}`);
      }
    }
    return s;
  }, [graph.cycles]);

  const orphanSet = useMemo(() => new Set(graph.orphans), [graph.orphans]);

  const impactMap = useMemo(() => {
    const map = new Map<string, { depth: number; isTest: boolean }>();
    if (!impact) return map;
    map.set(impact.target, { depth: 0, isTest: false });
    for (const n of impact.nodes) {
      map.set(n.path, { depth: n.depth, isTest: n.is_test });
    }
    return map;
  }, [impact]);

  const fitToView = useCallback(() => {
    const pad = 20;
    const availW = Math.max(200, viewport.width - pad * 2);
    const availH = Math.max(180, viewport.height - pad * 2);
    const scale = Math.min(
      1.08,
      Math.max(0.45, Math.min(availW / layout.width, availH / layout.height)),
    );
    const x = Math.round((viewport.width - layout.width * scale) / 2);
    const y = Math.round(Math.max(12, (viewport.height - layout.height * scale) / 2));
    setTransform({ x, y, scale });
  }, [layout.width, layout.height, viewport.width, viewport.height]);

  useEffect(() => {
    const el = containerRef.current;
    if (!el) return;
    const ro = new ResizeObserver((entries) => {
      const rect = entries[0]?.contentRect;
      if (rect && rect.width > 0 && rect.height > 0) {
        setViewport({ width: rect.width, height: rect.height });
      }
    });
    ro.observe(el);
    return () => ro.disconnect();
  }, []);

  useEffect(() => {
    fitToView();
  }, [fitToView]);

  function zoomBy(factor: number) {
    setTransform((prev) => {
      const nextScale = Math.min(2.2, Math.max(0.35, Number((prev.scale * factor).toFixed(3))));
      const cx = viewport.width / 2;
      const cy = viewport.height / 2;
      const ratio = nextScale / prev.scale;
      return {
        scale: nextScale,
        x: cx - (cx - prev.x) * ratio,
        y: cy - (cy - prev.y) * ratio,
      };
    });
  }

  function handleWheel(e: React.WheelEvent<SVGSVGElement>) {
    e.preventDefault();
    zoomBy(e.deltaY < 0 ? 1.12 : 0.89);
  }

  function handlePointerDown(e: React.PointerEvent<SVGSVGElement>) {
    if ((e.target as HTMLElement).closest("[data-graph-node='true']")) return;
    e.currentTarget.setPointerCapture(e.pointerId);
    setDragging(true);
    dragOriginRef.current = { px: e.clientX, py: e.clientY, tx: transform.x, ty: transform.y };
  }

  function handlePointerMove(e: React.PointerEvent<SVGSVGElement>) {
    if (!dragging || !dragOriginRef.current) return;
    const origin = dragOriginRef.current;
    setTransform((prev) => ({
      ...prev,
      x: origin.tx + (e.clientX - origin.px),
      y: origin.ty + (e.clientY - origin.py),
    }));
  }

  function handlePointerUp(e: React.PointerEvent<SVGSVGElement>) {
    if (!dragging) return;
    setDragging(false);
    dragOriginRef.current = null;
    if (e.currentTarget.hasPointerCapture(e.pointerId)) {
      e.currentTarget.releasePointerCapture(e.pointerId);
    }
  }

  return (
    <div className="relative flex flex-col h-full min-h-0 rounded-[8px] bg-[var(--bg-canvas)] border border-[var(--border-subtle)] overflow-hidden">
      <div className="absolute top-2.5 right-2.5 z-10 flex items-center gap-1 rounded-[7px] bg-[var(--bg-panel)]/95 border border-[var(--border-subtle)] px-1.5 py-1 shadow-sm">
        <IconButton label="Zoom out" size="sm" onClick={() => zoomBy(0.85)}>
          <Minus size={13} />
        </IconButton>
        <span className="font-mono-tabular text-[11px] text-[var(--text-secondary)] w-10 text-center select-none">
          {Math.round(transform.scale * 100)}%
        </span>
        <IconButton label="Zoom in" size="sm" onClick={() => zoomBy(1.18)}>
          <Plus size={13} />
        </IconButton>
        <IconButton label="Fit graph to view" size="sm" onClick={fitToView}>
          <Maximize2 size={13} />
        </IconButton>
        <IconButton
          label="Reset 100% view"
          size="sm"
          onClick={() => setTransform({ x: 16, y: 16, scale: 1 })}
        >
          <RotateCcw size={13} />
        </IconButton>
      </div>

      <div ref={containerRef} className="flex-1 min-h-0 relative">
        {layout.nodes.length === 0 ? (
          <div className="flex items-center justify-center h-full text-[12px] text-[var(--text-muted)] px-6 text-center">
            {filterMode === "cycles"
              ? "Zero dependency cycles detected — clean DAG."
              : filterMode === "orphans"
                ? "No orphan modules match the current filter."
                : "No graph nodes match the current filter."}
          </div>
        ) : (
          <svg
            role="group"
            aria-label={`Dependency graph showing ${layout.nodes.length} nodes and ${layout.edges.length} edges`}
            width="100%"
            height="100%"
            className={`block select-none ${dragging ? "cursor-grabbing" : "cursor-grab"}`}
            onWheel={handleWheel}
            onPointerDown={handlePointerDown}
            onPointerMove={handlePointerMove}
            onPointerUp={handlePointerUp}
          >
            <defs>
              <pattern id="bael-grid-dots" width="24" height="24" patternUnits="userSpaceOnUse">
                <circle cx="1" cy="1" r="1" fill="rgba(148,163,184,0.12)" />
              </pattern>
              {ARROW_MARKERS.map(([id, color]) => (
                <marker
                  key={id}
                  id={`bael-arrow-${id}`}
                  viewBox="0 0 10 10"
                  refX="9"
                  refY="5"
                  markerWidth="6"
                  markerHeight="6"
                  orient="auto-start-reverse"
                >
                  <path d="M 0 1.5 L 10 5 L 0 8.5 z" fill={color} />
                </marker>
              ))}
            </defs>

            <rect width="100%" height="100%" fill="url(#bael-grid-dots)" />

            <g transform={`translate(${transform.x}, ${transform.y}) scale(${transform.scale})`}>
              {layout.standaloneDividerY !== null ? (
                <g>
                  <line
                    x1={GRAPH_PAD}
                    y1={layout.standaloneDividerY}
                    x2={Math.max(layout.width - GRAPH_PAD, 420)}
                    y2={layout.standaloneDividerY}
                    stroke="rgba(255,255,255,0.09)"
                    strokeDasharray="4 4"
                  />
                  <text
                    x={GRAPH_PAD}
                    y={layout.standaloneDividerY + 14}
                    fill="#8494ad"
                    fontSize="10"
                    fontFamily="var(--font-mono)"
                    letterSpacing="0.06em"
                  >
                    STANDALONE &amp; CONFIG MODULES
                  </text>
                </g>
              ) : null}

              {layout.edges.map((edge) => {
                const fromPos = layout.byPath.get(edge.from);
                const toPos = layout.byPath.get(edge.to);
                if (!fromPos || !toPos) return null;

                const x1 = fromPos.x + fromPos.width;
                const y1 = fromPos.y + fromPos.height / 2;
                const x2 = toPos.x;
                const y2 = toPos.y + toPos.height / 2;
                const dx = Math.max(36, Math.abs(x2 - x1) * 0.45);
                const d =
                  x2 >= x1
                    ? `M ${x1} ${y1} C ${x1 + dx} ${y1}, ${x2 - dx} ${y2}, ${x2 - 2} ${y2}`
                    : `M ${fromPos.x} ${y1} C ${fromPos.x - 42} ${y1 - 32}, ${toPos.x + toPos.width + 42} ${y2 - 32}, ${toPos.x + toPos.width + 2} ${y2}`;

                const isCycleEdge = cycleEdgeKeys.has(`${edge.from}->${edge.to}`);
                const fromImp = impactMap.get(edge.from);
                const toImp = impactMap.get(edge.to);
                const isBlastEdge = Boolean(fromImp && toImp && fromImp.depth > toImp.depth);

                let stroke = "#4b5c75";
                let marker = "default";
                let strokeWidth = 1.4;
                let opacity = selectedPath && impactMap.size > 1 ? 0.32 : 0.78;

                if (isCycleEdge) {
                  stroke = "#f43f5e";
                  marker = "coral";
                  strokeWidth = 2.1;
                  opacity = 1;
                } else if (isBlastEdge && fromImp) {
                  if (fromImp.isTest) {
                    stroke = "#a78bfa";
                    marker = "violet";
                  } else if (fromImp.depth === 1) {
                    stroke = "#38bdf8";
                    marker = "cyan";
                  } else {
                    stroke = "#f59e0b";
                    marker = "amber";
                  }
                  strokeWidth = 2.1;
                  opacity = 1;
                } else if (edge.from === selectedPath || edge.to === selectedPath) {
                  stroke = "#10b981";
                  marker = "emerald";
                  strokeWidth = 1.9;
                  opacity = 0.92;
                }

                return (
                  <path
                    key={`${edge.from}->${edge.to}:${edge.line}`}
                    d={d}
                    fill="none"
                    stroke={stroke}
                    strokeWidth={strokeWidth}
                    strokeOpacity={opacity}
                    strokeDasharray={isCycleEdge ? "5 3" : undefined}
                    markerEnd={`url(#bael-arrow-${marker})`}
                  />
                );
              })}

              {layout.nodes.map(({ node, x, y, width, height }) => {
                const { file, dir } = splitNodePath(node.path);
                const langMeta = LANGUAGE_META[node.language];
                const isSelected = node.path === selectedPath;
                const isCycle = cycleNodes.has(node.path);
                const isOrphan = orphanSet.has(node.path);
                const imp = impactMap.get(node.path);
                const visual = resolveNodeVisualState(node.path, {
                  selectedPath,
                  isCycle,
                  isOrphan,
                  filterMode,
                  impact: imp,
                });

                const dimmed =
                  selectedPath !== null &&
                  impactMap.size > 1 &&
                  !isSelected &&
                  !imp &&
                  !isCycle &&
                  filterMode === "all";

                return (
                  <g
                    key={node.path}
                    data-graph-node="true"
                    role="button"
                    tabIndex={0}
                    aria-label={`${node.path} (${langMeta.label}, in ${node.in_degree}, out ${node.out_degree})`}
                    aria-pressed={isSelected}
                    transform={`translate(${x}, ${y})`}
                    opacity={dimmed ? 0.45 : 1}
                    className="cursor-pointer focus:outline-none"
                    onClick={(e) => {
                      e.stopPropagation();
                      onSelectNode(node.path);
                    }}
                    onKeyDown={(e) => {
                      if (e.key === "Enter" || e.key === " ") {
                        e.preventDefault();
                        onSelectNode(node.path);
                      }
                    }}
                  >
                    <title>{`${node.path} — ${langMeta.label} (${node.role}) · in:${node.in_degree} out:${node.out_degree}`}</title>
                    <rect
                      x="0"
                      y="0"
                      width={width}
                      height={height}
                      rx="8"
                      fill={visual.fill}
                      stroke={visual.stroke}
                      strokeWidth={visual.emphasized ? 1.8 : 1.1}
                    />
                    <rect x="1" y="7" width="3.5" height={height - 14} rx="2" fill={langMeta.color} />
                    <text
                      x="13"
                      y="21"
                      fill="#eef2f8"
                      fontSize="12"
                      fontWeight="600"
                      fontFamily="var(--font-mono)"
                    >
                      {truncateLabel(file, visual.badgeText ? 16 : 22)}
                    </text>
                    <text x="13" y="40" fill="#8494ad" fontSize="10.5" fontFamily="var(--font-mono)">
                      {truncateLabel(dir, 17)}
                    </text>
                    <text
                      x={width - 10}
                      y="40"
                      textAnchor="end"
                      fill="#a4b1c7"
                      fontSize="10"
                      fontFamily="var(--font-mono)"
                    >
                      {`↓${node.in_degree} ↑${node.out_degree}`}
                    </text>
                    {visual.badgeText ? (
                      <g transform={`translate(${width - 62}, 7)`}>
                        <rect width="54" height="16" rx="4" fill={visual.badgeBg} />
                        <text
                          x="27"
                          y="11.5"
                          textAnchor="middle"
                          fill={visual.badgeFg}
                          fontSize="8.5"
                          fontWeight="700"
                          fontFamily="var(--font-mono)"
                        >
                          {visual.badgeText}
                        </text>
                      </g>
                    ) : null}
                  </g>
                );
              })}
            </g>
          </svg>
        )}
      </div>

      <div className="flex flex-wrap items-center justify-between gap-2 px-3 py-1.5 bg-[var(--bg-panel)] border-t border-[var(--border-subtle)] text-[10.5px] font-mono-tabular text-[var(--text-secondary)] shrink-0">
        <div className="flex flex-wrap items-center gap-3">
          <span className="inline-flex items-center gap-1.5">
            <span className="h-2 w-2 rounded-full bg-[#10b981]" /> Target
          </span>
          <span className="inline-flex items-center gap-1.5">
            <span className="h-2 w-2 rounded-full bg-[#38bdf8]" /> Direct
          </span>
          <span className="inline-flex items-center gap-1.5">
            <span className="h-2 w-2 rounded-full bg-[#f59e0b]" /> Transitive
          </span>
          <span className="inline-flex items-center gap-1.5">
            <span className="h-2 w-2 rounded-full bg-[#a78bfa]" /> Affected Test
          </span>
          <span className="inline-flex items-center gap-1.5">
            <span className="h-2 w-2 rounded-full bg-[#f43f5e]" /> Cycle
          </span>
        </div>
        <span className="text-[var(--text-muted)]">
          Drag to pan · Scroll to zoom · Click node for Blast Radius &amp; AST
        </span>
      </div>
    </div>
  );
}
