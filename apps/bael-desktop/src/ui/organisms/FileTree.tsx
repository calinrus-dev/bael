import { useMemo, useState } from "react";
import { ChevronsDownUp, ChevronsUpDown, Search, X } from "lucide-react";
import type { FileEntry, FileRole } from "../../lib/types";
import { Button } from "../atoms/Button";
import { Input } from "../atoms/Input";
import { FilterChipGroup } from "../molecules/FilterChipGroup";
import { TreeRow } from "../molecules/TreeRow";

interface TreeNode {
  id: string;
  name: string;
  isDir: boolean;
  lines: number;
  tokens: number;
  fileCount: number;
  file?: FileEntry;
  children: TreeNode[];
  leafPaths: string[];
}

export interface FileTreeProps {
  files: FileEntry[];
  selectedPaths: Set<string>;
  onChangeSelectedPaths: (next: Set<string>) => void;
  selectedRoles: FileRole[];
  onToggleRole: (role: FileRole) => void;
  onClearRoles: () => void;
}

function buildTree(entries: FileEntry[]): TreeNode[] {
  const dirMap = new Map<string, TreeNode>();
  const roots: TreeNode[] = [];

  function ensureDir(dirPath: string): TreeNode {
    const existing = dirMap.get(dirPath);
    if (existing) return existing;

    const parts = dirPath.split("/");
    const name = parts[parts.length - 1] ?? dirPath;
    const node: TreeNode = {
      id: dirPath,
      name,
      isDir: true,
      lines: 0,
      tokens: 0,
      fileCount: 0,
      children: [],
      leafPaths: [],
    };
    dirMap.set(dirPath, node);

    if (parts.length === 1) {
      roots.push(node);
    } else {
      const parentPath = parts.slice(0, -1).join("/");
      ensureDir(parentPath).children.push(node);
    }
    return node;
  }

  for (const entry of entries) {
    const parts = entry.path.split("/");
    const fileName = parts[parts.length - 1] ?? entry.path;
    const fileNode: TreeNode = {
      id: entry.path,
      name: fileName,
      isDir: false,
      lines: entry.lines,
      tokens: entry.tokens,
      fileCount: 1,
      file: entry,
      children: [],
      leafPaths: [entry.path],
    };

    if (parts.length === 1) {
      roots.push(fileNode);
    } else {
      const parentPath = parts.slice(0, -1).join("/");
      ensureDir(parentPath).children.push(fileNode);
      for (let i = 1; i < parts.length; i += 1) {
        const ancestor = ensureDir(parts.slice(0, i).join("/"));
        ancestor.lines += entry.lines;
        ancestor.tokens += entry.tokens;
        ancestor.fileCount += 1;
        ancestor.leafPaths.push(entry.path);
      }
    }
  }

  function sortNodes(list: TreeNode[]) {
    list.sort((a, b) => {
      if (a.isDir !== b.isDir) return a.isDir ? -1 : 1;
      return a.name.localeCompare(b.name);
    });
    for (const node of list) {
      if (node.children.length > 0) sortNodes(node.children);
    }
  }

  sortNodes(roots);
  return roots;
}

export function FileTree({
  files,
  selectedPaths,
  onChangeSelectedPaths,
  selectedRoles,
  onToggleRole,
  onClearRoles,
}: FileTreeProps) {
  const [search, setSearch] = useState("");
  const [expandedDirs, setExpandedDirs] = useState<Set<string>>(() => new Set());
  const [defaultExpanded, setDefaultExpanded] = useState(true);

  const roleCounts = useMemo(() => {
    const counts: Partial<Record<FileRole, number>> = {};
    for (const f of files) {
      counts[f.role] = (counts[f.role] ?? 0) + 1;
    }
    return counts;
  }, [files]);

  const visibleFiles = useMemo(() => {
    const q = search.trim().toLowerCase();
    return files.filter((f) => {
      const roleMatch = selectedRoles.length === 0 || selectedRoles.includes(f.role);
      const searchMatch = !q || f.path.toLowerCase().includes(q);
      return roleMatch && searchMatch;
    });
  }, [files, selectedRoles, search]);

  const visibleSelectedCount = useMemo(
    () => visibleFiles.filter((f) => selectedPaths.has(f.path)).length,
    [visibleFiles, selectedPaths],
  );

  const roots = useMemo(() => buildTree(visibleFiles), [visibleFiles]);

  const allDirIds = useMemo(() => {
    const ids: string[] = [];
    const walk = (nodes: TreeNode[]) => {
      for (const n of nodes) {
        if (n.isDir) {
          ids.push(n.id);
          walk(n.children);
        }
      }
    };
    walk(roots);
    return ids;
  }, [roots]);

  function isDirExpanded(id: string): boolean {
    if (search.trim().length > 0) return true;
    return defaultExpanded ? !expandedDirs.has(id) : expandedDirs.has(id);
  }

  function toggleExpand(id: string) {
    setExpandedDirs((prev) => {
      const next = new Set(prev);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });
  }

  function toggleNodeSelection(node: TreeNode, nextChecked: boolean) {
    const next = new Set(selectedPaths);
    for (const p of node.leafPaths) {
      if (nextChecked) next.add(p);
      else next.delete(p);
    }
    onChangeSelectedPaths(next);
  }

  function selectAllVisible() {
    const next = new Set(selectedPaths);
    for (const f of visibleFiles) next.add(f.path);
    onChangeSelectedPaths(next);
  }

  function clearSelection() {
    onChangeSelectedPaths(new Set());
  }

  const rows: Array<{ node: TreeNode; depth: number }> = [];
  const flatten = (nodes: TreeNode[], depth: number) => {
    for (const node of nodes) {
      rows.push({ node, depth });
      if (node.isDir && isDirExpanded(node.id)) {
        flatten(node.children, depth + 1);
      }
    }
  };
  flatten(roots, 0);

  return (
    <div className="flex flex-col h-full min-h-0 gap-2.5">
      <Input
        value={search}
        onChange={(e) => setSearch(e.target.value)}
        placeholder="Filter paths (e.g. shaders/, .mojo, main)..."
        icon={<Search size={13} />}
        trailing={
          search ? (
            <button
              type="button"
              aria-label="Clear filter"
              onClick={() => setSearch("")}
              className="text-[var(--text-muted)] hover:text-[var(--text-primary)] bg-transparent border-0 p-0 cursor-pointer"
            >
              <X size={13} />
            </button>
          ) : null
        }
        mono
      />

      <FilterChipGroup
        selectedRoles={selectedRoles}
        roleCounts={roleCounts}
        onToggleRole={onToggleRole}
        onClear={onClearRoles}
      />

      <div className="flex items-center justify-between gap-2 text-[11px] text-[var(--text-muted)]">
        <span className="font-mono-tabular">
          {visibleSelectedCount} / {visibleFiles.length} visible selected
          {selectedPaths.size !== visibleSelectedCount ? ` (${selectedPaths.size} total)` : ""}
        </span>
        <div className="flex items-center gap-1">
          <Button size="sm" variant="ghost" onClick={selectAllVisible}>
            All
          </Button>
          <Button size="sm" variant="ghost" onClick={clearSelection}>
            None
          </Button>
          {allDirIds.length > 0 ? (
            <Button
              size="sm"
              variant="ghost"
              icon={defaultExpanded ? <ChevronsDownUp size={12} /> : <ChevronsUpDown size={12} />}
              onClick={() => {
                setDefaultExpanded((v) => !v);
                setExpandedDirs(new Set());
              }}
            >
              {defaultExpanded ? "Fold" : "Expand"}
            </Button>
          ) : null}
        </div>
      </div>

      <div className="flex-1 min-h-0 overflow-y-auto bael-scroll rounded-[8px] bg-[var(--bg-panel)] border border-[var(--border-subtle)] p-1">
        {rows.length === 0 ? (
          <div className="py-8 text-center text-[12px] text-[var(--text-muted)]">
            No files match the current filter.
          </div>
        ) : (
          rows.map(({ node, depth }) => {
            let selectedCount = 0;
            for (const p of node.leafPaths) {
              if (selectedPaths.has(p)) selectedCount += 1;
            }
            const checked = node.leafPaths.length > 0 && selectedCount === node.leafPaths.length;
            const indeterminate = selectedCount > 0 && selectedCount < node.leafPaths.length;

            return (
              <TreeRow
                key={node.id}
                name={node.name}
                depth={depth}
                isDir={node.isDir}
                expanded={node.isDir ? isDirExpanded(node.id) : false}
                checked={checked}
                indeterminate={indeterminate}
                lines={node.lines}
                tokens={node.tokens}
                role={node.file?.role}
                language={node.file?.language}
                fileCount={node.isDir ? node.fileCount : undefined}
                onToggleExpand={node.isDir ? () => toggleExpand(node.id) : undefined}
                onToggleCheck={(nextChecked) => toggleNodeSelection(node, nextChecked)}
              />
            );
          })
        )}
      </div>
    </div>
  );
}
