import type { DependencyGraph, GraphEdge, GraphNode, ImpactReport } from "../../lib/types";

export type GraphFilterMode = "all" | "cycles" | "orphans" | "blast";

export interface PositionedNode {
  node: GraphNode;
  x: number;
  y: number;
  width: number;
  height: number;
  connected: boolean;
}

export interface LayoutResult {
  nodes: PositionedNode[];
  byPath: Map<string, PositionedNode>;
  edges: GraphEdge[];
  width: number;
  height: number;
  standaloneDividerY: number | null;
}

export const GRAPH_NODE_W = 204;
export const GRAPH_NODE_H = 54;
export const GRAPH_PAD = 32;
const COL_GAP = 86;
const ROW_GAP = 16;

export function splitNodePath(path: string): { file: string; dir: string } {
  const idx = path.lastIndexOf("/");
  if (idx === -1) return { file: path, dir: "." };
  return { file: path.slice(idx + 1), dir: path.slice(0, idx) };
}

export function truncateLabel(text: string, max: number): string {
  if (text.length <= max) return text;
  return `${text.slice(0, max - 1)}…`;
}

export function computeLayeredLayout(
  graph: DependencyGraph,
  filterMode: GraphFilterMode,
  search: string,
  impact: ImpactReport | null,
): LayoutResult {
  const cycleSet = new Set<string>();
  for (const cycle of graph.cycles) {
    for (const p of cycle) cycleSet.add(p);
  }
  const orphanSet = new Set(graph.orphans);
  const blastSet = new Set<string>();
  if (impact) {
    blastSet.add(impact.target);
    for (const n of impact.nodes) blastSet.add(n.path);
  }

  const q = search.trim().toLowerCase();
  const visibleNodes = graph.nodes.filter((n) => {
    if (filterMode === "cycles" && !cycleSet.has(n.path)) return false;
    if (filterMode === "orphans" && !orphanSet.has(n.path)) return false;
    if (filterMode === "blast" && blastSet.size > 0 && !blastSet.has(n.path)) return false;
    if (q && !n.path.toLowerCase().includes(q) && !n.language.toLowerCase().includes(q)) {
      return false;
    }
    return true;
  });

  const visibleSet = new Set(visibleNodes.map((n) => n.path));
  const visibleEdges = graph.edges.filter(
    (e) => visibleSet.has(e.from) && visibleSet.has(e.to),
  );

  const connectedSet = new Set<string>();
  for (const e of visibleEdges) {
    connectedSet.add(e.from);
    connectedSet.add(e.to);
  }

  const connectedNodes = visibleNodes.filter((n) => connectedSet.has(n.path));
  const standaloneNodes = visibleNodes.filter((n) => !connectedSet.has(n.path));

  const outAdj = new Map<string, string[]>();
  const inDeg = new Map<string, number>();
  for (const n of connectedNodes) {
    outAdj.set(n.path, []);
    inDeg.set(n.path, 0);
  }
  for (const e of visibleEdges) {
    outAdj.get(e.from)?.push(e.to);
    inDeg.set(e.to, (inDeg.get(e.to) ?? 0) + 1);
  }
  for (const list of outAdj.values()) list.sort();

  const layerMap = new Map<string, number>();
  const queue = connectedNodes
    .filter((n) => (inDeg.get(n.path) ?? 0) === 0)
    .map((n) => n.path)
    .sort();
  for (const p of queue) layerMap.set(p, 0);

  const maxLayerCap = Math.max(1, connectedNodes.length);
  const visitedCount = new Map<string, number>();
  while (queue.length > 0) {
    const curr = queue.shift();
    if (!curr) break;
    const currLayer = layerMap.get(curr) ?? 0;
    for (const next of outAdj.get(curr) ?? []) {
      const visits = (visitedCount.get(next) ?? 0) + 1;
      if (visits > maxLayerCap) continue;
      visitedCount.set(next, visits);
      const candidate = Math.min(currLayer + 1, maxLayerCap);
      if ((layerMap.get(next) ?? -1) < candidate) {
        layerMap.set(next, candidate);
        queue.push(next);
      }
    }
  }

  for (const n of connectedNodes) {
    if (!layerMap.has(n.path)) layerMap.set(n.path, 0);
  }

  const columns = new Map<number, GraphNode[]>();
  for (const n of connectedNodes) {
    const col = layerMap.get(n.path) ?? 0;
    const list = columns.get(col) ?? [];
    list.push(n);
    columns.set(col, list);
  }

  const sortedCols = [...columns.keys()].sort((a, b) => a - b);
  const positioned: PositionedNode[] = [];
  const rowIndexByPath = new Map<string, number>();
  const inAdj = new Map<string, string[]>();
  for (const e of visibleEdges) {
    const list = inAdj.get(e.to) ?? [];
    list.push(e.from);
    inAdj.set(e.to, list);
  }
  let maxConnectedY = GRAPH_PAD;
  let maxConnectedX = GRAPH_PAD + GRAPH_NODE_W;

  for (let colIdx = 0; colIdx < sortedCols.length; colIdx++) {
    const colKey = sortedCols[colIdx] ?? 0;
    const rawCol = [...(columns.get(colKey) ?? [])];
    const colNodes =
      colIdx === 0
        ? rawCol.sort((a, b) => a.role.localeCompare(b.role) || a.path.localeCompare(b.path))
        : rawCol.sort((a, b) => {
            const avg = (p: string) => {
              const preds = (inAdj.get(p) ?? [])
                .map((src) => rowIndexByPath.get(src))
                .filter((v): v is number => v !== undefined);
              if (preds.length === 0) return Number.MAX_SAFE_INTEGER;
              return preds.reduce((s, v) => s + v, 0) / preds.length;
            };
            return avg(a.path) - avg(b.path) || a.path.localeCompare(b.path);
          });
    const x = GRAPH_PAD + colIdx * (GRAPH_NODE_W + COL_GAP);
    for (let rowIdx = 0; rowIdx < colNodes.length; rowIdx++) {
      const node = colNodes[rowIdx];
      if (!node) continue;
      rowIndexByPath.set(node.path, rowIdx);
      const y = GRAPH_PAD + rowIdx * (GRAPH_NODE_H + ROW_GAP);
      positioned.push({ node, x, y, width: GRAPH_NODE_W, height: GRAPH_NODE_H, connected: true });
      maxConnectedY = Math.max(maxConnectedY, y + GRAPH_NODE_H);
      maxConnectedX = Math.max(maxConnectedX, x + GRAPH_NODE_W);
    }
  }

  let standaloneDividerY: number | null = null;
  let totalHeight = maxConnectedY + GRAPH_PAD;
  let totalWidth = maxConnectedX + GRAPH_PAD;

  if (standaloneNodes.length > 0) {
    const sortedStandalone = [...standaloneNodes].sort(
      (a, b) => a.role.localeCompare(b.role) || a.path.localeCompare(b.path),
    );
    const startY = connectedNodes.length > 0 ? maxConnectedY + 46 : GRAPH_PAD;
    if (connectedNodes.length > 0) {
      standaloneDividerY = maxConnectedY + 24;
    }
    const cols = Math.max(2, Math.min(4, Math.ceil(Math.sqrt(sortedStandalone.length))));
    const gapX = 18;
    for (let i = 0; i < sortedStandalone.length; i++) {
      const node = sortedStandalone[i];
      if (!node) continue;
      const col = i % cols;
      const row = Math.floor(i / cols);
      const x = GRAPH_PAD + col * (GRAPH_NODE_W + gapX);
      const y = startY + row * (GRAPH_NODE_H + ROW_GAP);
      positioned.push({ node, x, y, width: GRAPH_NODE_W, height: GRAPH_NODE_H, connected: false });
      totalWidth = Math.max(totalWidth, x + GRAPH_NODE_W + GRAPH_PAD);
      totalHeight = Math.max(totalHeight, y + GRAPH_NODE_H + GRAPH_PAD);
    }
  }

  const byPath = new Map(positioned.map((p) => [p.node.path, p]));
  return {
    nodes: positioned,
    byPath,
    edges: visibleEdges,
    width: Math.max(totalWidth, 420),
    height: Math.max(totalHeight, 260),
    standaloneDividerY,
  };
}

export interface NodeVisualState {
  fill: string;
  stroke: string;
  badgeText: string | null;
  badgeBg: string;
  badgeFg: string;
  emphasized: boolean;
}

export function resolveNodeVisualState(
  path: string,
  opts: {
    selectedPath: string | null;
    isCycle: boolean;
    isOrphan: boolean;
    filterMode: GraphFilterMode;
    impact?: { depth: number; isTest: boolean };
  },
): NodeVisualState {
  if (path === opts.selectedPath) {
    return {
      fill: "#0c241d",
      stroke: "#10b981",
      badgeText: "TARGET",
      badgeBg: "rgba(16,185,129,0.22)",
      badgeFg: "#34d399",
      emphasized: true,
    };
  }
  if (opts.isCycle) {
    return {
      fill: "#281019",
      stroke: "#f43f5e",
      badgeText: "CYCLE",
      badgeBg: "rgba(244,63,94,0.22)",
      badgeFg: "#fda4af",
      emphasized: true,
    };
  }
  if (opts.impact && opts.impact.depth > 0) {
    if (opts.impact.isTest) {
      return {
        fill: "#1c1530",
        stroke: "#a78bfa",
        badgeText: `TEST d${opts.impact.depth}`,
        badgeBg: "rgba(167,139,250,0.22)",
        badgeFg: "#c4b5fd",
        emphasized: true,
      };
    }
    if (opts.impact.depth === 1) {
      return {
        fill: "#0c2030",
        stroke: "#38bdf8",
        badgeText: "DIRECT",
        badgeBg: "rgba(56,189,248,0.22)",
        badgeFg: "#7dd3fc",
        emphasized: true,
      };
    }
    return {
      fill: "#261b0b",
      stroke: "#f59e0b",
      badgeText: `TRANS d${opts.impact.depth}`,
      badgeBg: "rgba(245,158,11,0.22)",
      badgeFg: "#fbbf24",
      emphasized: true,
    };
  }
  if (opts.isOrphan && opts.filterMode === "orphans") {
    return {
      fill: "#131822",
      stroke: "#f59e0b",
      badgeText: "ORPHAN",
      badgeBg: "rgba(245,158,11,0.18)",
      badgeFg: "#fbbf24",
      emphasized: false,
    };
  }
  return {
    fill: "#131822",
    stroke: "#263143",
    badgeText: null,
    badgeBg: "rgba(148,163,184,0.16)",
    badgeFg: "#a4b1c7",
    emphasized: false,
  };
}
