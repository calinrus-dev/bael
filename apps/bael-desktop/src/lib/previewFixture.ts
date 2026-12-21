// Browser-only preview bridge backed by real `bael` output from `tests/fixtures/sample_polyglot`.
// Never executed inside the Tauri desktop runtime (`window.__TAURI_INTERNALS__`).

import {
  buildPreviewAgentInfo,
  FIXTURE_CONFIG,
  FIXTURE_FILES,
  FIXTURE_ROOT,
  type FixtureFile,
} from "./previewFixtureData";
import type {
  AgentIntegrationInfo,
  DirStats,
  FileEntry,
  Hotspot,
  LanguageStats,
  PackCommandArgs,
  PackOutput,
  ProjectCardData,
  ProjectOverview,
  ProjectRecord,
  RoleStats,
  WorkspaceSnapshot,
} from "./types";

let previewProjects: ProjectRecord[] = [
  { name: "sample_polyglot", path: FIXTURE_ROOT },
];

function computeSnapshot(
  root: string,
  lineThreshold = FIXTURE_CONFIG.line_threshold,
  topHotspots = 20,
): WorkspaceSnapshot {
  const files: FileEntry[] = FIXTURE_FILES.map(({ content: _c, fence: _f, ...rest }) => rest);
  const total_files = files.length;
  const total_lines = files.reduce((s, f) => s + f.lines, 0);
  const total_bytes = files.reduce((s, f) => s + f.bytes, 0);
  const total_tokens = files.reduce((s, f) => s + f.tokens, 0);

  const langMap = new Map<FileEntry["language"], LanguageStats>();
  const roleMap = new Map<FileEntry["role"], RoleStats>();
  const dirMap = new Map<string, DirStats>();

  for (const f of files) {
    const l = langMap.get(f.language) ?? {
      language: f.language,
      files: 0,
      lines: 0,
      tokens: 0,
      bytes: 0,
    };
    l.files += 1;
    l.lines += f.lines;
    l.tokens += f.tokens;
    l.bytes += f.bytes;
    langMap.set(f.language, l);

    const r = roleMap.get(f.role) ?? {
      role: f.role,
      files: 0,
      lines: 0,
      tokens: 0,
      bytes: 0,
    };
    r.files += 1;
    r.lines += f.lines;
    r.tokens += f.tokens;
    r.bytes += f.bytes;
    roleMap.set(f.role, r);

    const topDir = f.path.includes("/") ? f.path.split("/")[0] ?? "" : "";
    if (topDir) {
      const d = dirMap.get(topDir) ?? {
        path: topDir,
        file_count: 0,
        lines: 0,
        bytes: 0,
        tokens: 0,
        children: [],
      };
      d.file_count += 1;
      d.lines += f.lines;
      d.bytes += f.bytes;
      d.tokens += f.tokens;
      dirMap.set(topDir, d);
    }
  }

  const by_language = [...langMap.values()].sort(
    (a, b) => b.lines - a.lines || a.language.localeCompare(b.language),
  );
  const by_role = [...roleMap.values()].sort(
    (a, b) => b.lines - a.lines || a.role.localeCompare(b.role),
  );
  const hotspots: Hotspot[] = [...files]
    .sort((a, b) => b.lines - a.lines || a.path.localeCompare(b.path))
    .slice(0, topHotspots)
    .map((f) => ({
      path: f.path,
      language: f.language,
      role: f.role,
      lines: f.lines,
      tokens: f.tokens,
      exceeds_threshold: f.lines > lineThreshold,
    }));

  const children = [...dirMap.values()].sort((a, b) => a.path.localeCompare(b.path));
  const tree: DirStats = {
    path: "",
    file_count: total_files,
    lines: total_lines,
    bytes: total_bytes,
    tokens: total_tokens,
    children,
  };

  const name = root.split("/").filter(Boolean).pop() ?? "sample_polyglot";
  const overview: ProjectOverview = {
    name,
    root,
    branch: "main",
    is_dirty: false,
    total_files,
    total_lines,
    total_tokens,
    scan_ms: 4,
    top_languages: by_language.slice(0, 8),
    by_role,
    top_dirs: [...children]
      .sort((a, b) => b.lines - a.lines)
      .map((c) => ({ path: c.path, files: c.file_count, lines: c.lines, tokens: c.tokens })),
    presets: FIXTURE_CONFIG.presets.map((p) => p.name),
    hotspots: hotspots.slice(0, 8),
  };

  return {
    overview,
    stats: {
      root,
      total_files,
      total_lines,
      total_bytes,
      total_tokens,
      scan_ms: 4,
      line_threshold: lineThreshold,
      by_language,
      by_role,
      hotspots,
      tree,
    },
    files,
    config: FIXTURE_CONFIG,
  };
}

export function previewListProjects(): ProjectCardData[] {
  return previewProjects.map((record) => ({
    record,
    exists: true,
    overview: computeSnapshot(record.path).overview,
  }));
}

export function previewAddProject(path: string, name?: string): ProjectRecord {
  const clean = path.trim() || FIXTURE_ROOT;
  const resolvedName = name?.trim() || clean.split("/").filter(Boolean).pop() || "project";
  const rec: ProjectRecord = { name: resolvedName, path: clean };
  previewProjects = [...previewProjects.filter((p) => p.path !== clean), rec];
  return rec;
}

export function previewRemoveProject(target: string): void {
  previewProjects = previewProjects.filter((p) => p.name !== target && p.path !== target);
}

export function previewLoadSnapshot(
  root: string,
  lineThreshold?: number,
  topHotspots?: number,
): WorkspaceSnapshot {
  return computeSnapshot(root, lineThreshold, topHotspots);
}

export function previewPackContext(args: PackCommandArgs): PackOutput {
  const preset = args.preset
    ? FIXTURE_CONFIG.presets.find((p) => p.name === args.preset)
    : undefined;
  const paths = args.paths.length > 0 ? args.paths : (preset?.paths ?? []);
  const roles = args.roles.length > 0 ? args.roles : (preset?.roles ?? []);
  const mode = args.mode;
  const budget = args.budget ?? preset?.budget ?? null;
  const includeToc = args.include_toc || (preset?.include_toc ?? false);

  const filtered = FIXTURE_FILES.filter((f) => {
    const pathOk =
      paths.length === 0 ||
      paths.some((p) => f.path === p || f.path.startsWith(`${p.replace(/\/$/, "")}/`));
    const roleOk = roles.length === 0 || roles.includes(f.role);
    return pathOk && roleOk;
  });

  if (mode === "diff") {
    return {
      mode: "diff",
      markdown:
        "# sample_polyglot — Git Diff\n\n> Mode: `diff` | Working tree is clean (run inside Tauri desktop app on a Git repository to pack live diffs).\n",
      included_files: [],
      omitted_files: [],
      total_files: 0,
      total_lines: 0,
      total_tokens: 0,
      truncated: false,
    };
  }

  if (mode === "tree") {
    const total_lines = filtered.reduce((s, f) => s + f.lines, 0);
    const total_tokens = filtered.reduce((s, f) => s + f.tokens, 0);
    const lines = [
      `# sample_polyglot — Repository Tree`,
      "",
      `> Mode: \`tree\` | Files: ${filtered.length} | Lines: ${total_lines} | Estimated tokens: ~${total_tokens}`,
      "",
      "```text",
      `. (${filtered.length} files, ${total_lines} L, ~${total_tokens} tok)`,
      ...filtered.map(
        (f, i) => `${i === filtered.length - 1 ? "└──" : "├──"} ${f.path} [${f.role} · ${f.lines} L]`,
      ),
      "```",
      "",
    ];
    return {
      mode: "tree",
      markdown: lines.join("\n"),
      included_files: filtered.map(({ content: _c, fence: _f, bytes: _b, ...rest }) => rest),
      omitted_files: [],
      total_files: filtered.length,
      total_lines,
      total_tokens,
      truncated: false,
    };
  }

  const included: FixtureFile[] = [];
  const omitted: PackOutput["omitted_files"] = [];
  let usedTokens = 0;
  let truncated = false;
  for (const f of filtered) {
    if (truncated || (budget !== null && usedTokens + f.tokens > budget)) {
      truncated = true;
      omitted.push({ path: f.path, tokens: f.tokens, reason: "budget_exceeded" });
      continue;
    }
    usedTokens += f.tokens;
    included.push(f);
  }

  const total_lines = included.reduce((s, f) => s + f.lines, 0);
  const md: string[] = [
    "# sample_polyglot — Context Pack",
    "",
    `> Mode: \`full\` | Files: ${included.length} | Lines: ${total_lines} | Estimated tokens: ~${usedTokens}`,
  ];
  if (includeToc && included.length > 0) {
    md.push("", "## Table of Contents", "");
    for (const f of included) {
      md.push(`- \`${f.path}\` (${f.role}, ${f.lines} L, ~${f.tokens} tok)`);
    }
  }
  for (const f of included) {
    md.push("", `## ${f.path}`, "", `\`\`\`${f.fence}`, f.content, "```");
  }
  if (omitted.length > 0) {
    md.push("", "## Omitted Files", "");
    for (const o of omitted) {
      md.push(`- \`${o.path}\` (~${o.tokens} tok, budget exceeded)`);
    }
  }
  md.push("");

  return {
    mode: "full",
    markdown: md.join("\n"),
    included_files: included.map(({ content: _c, fence: _f, bytes: _b, ...rest }) => rest),
    omitted_files: omitted,
    total_files: included.length,
    total_lines,
    total_tokens: usedTokens,
    truncated,
  };
}

export function previewAgentInfo(): AgentIntegrationInfo {
  return buildPreviewAgentInfo();
}
