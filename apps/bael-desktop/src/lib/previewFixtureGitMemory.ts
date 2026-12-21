// Portable browser-preview bridge for Phase 3 (Git & GitHub, CI Failure Extraction,
// Shared Agent Memory, and Project Docs). Never executed inside Tauri runtime.

import {
  FIXTURE_CI_FAILURES,
  FIXTURE_COMMITS,
  FIXTURE_DOCS,
  FIXTURE_GH_STATUS,
  FIXTURE_GIT_STATUS,
  INITIAL_FIXTURE_MEMORY,
} from "./previewFixtureGitMemoryData";
import type {
  CiFailuresReport,
  CommitEntry,
  GitHubStatusReport,
  GitStatusReport,
  MemoryEntry,
  MemoryKind,
  MemoryQueryHit,
  NewMemoryEntryArgs,
  ProjectDocContent,
  ProjectDocSummary,
} from "./types";

let previewMemoryStore: MemoryEntry[] = [...INITIAL_FIXTURE_MEMORY];

export function previewGitStatus(): GitStatusReport {
  return FIXTURE_GIT_STATUS;
}

export function previewGitTimeline(limit = 20): CommitEntry[] {
  return FIXTURE_COMMITS.slice(0, Math.max(0, limit));
}

export function previewGhStatus(limit = 10): GitHubStatusReport {
  const n = Math.max(1, limit);
  return {
    repo: FIXTURE_GH_STATUS.repo,
    open_prs: FIXTURE_GH_STATUS.open_prs.slice(0, n),
    open_issues: FIXTURE_GH_STATUS.open_issues.slice(0, n),
    recent_runs: FIXTURE_GH_STATUS.recent_runs.slice(0, n),
  };
}

export function previewGhCiFailures(prOrRun?: string | null): CiFailuresReport {
  if (prOrRun && /^\d+$/.test(prOrRun.trim())) {
    const id = Number(prOrRun.trim());
    return {
      ...FIXTURE_CI_FAILURES,
      run_id: id,
      run_url: `https://github.com/acme/sample-polyglot/actions/runs/${id}`,
    };
  }
  return FIXTURE_CI_FAILURES;
}

export function previewMemoryList(kind?: MemoryKind | null, tag?: string | null): MemoryEntry[] {
  const cleanTag = tag?.trim().toLowerCase() ?? "";
  return [...previewMemoryStore]
    .filter((entry) => {
      if (kind && entry.kind !== kind) return false;
      if (cleanTag && !entry.tags.some((t) => t.toLowerCase() === cleanTag)) return false;
      return true;
    })
    .sort((a, b) => b.updated.localeCompare(a.updated) || a.id.localeCompare(b.id));
}

export function previewMemoryQuery(
  query: string,
  kind?: MemoryKind | null,
  paths?: string[] | null,
  limit = 25,
): MemoryQueryHit[] {
  const terms = query
    .toLowerCase()
    .split(/[^a-z0-9]+/)
    .filter(Boolean);
  const cleanPaths = (paths ?? []).map((p) => p.trim()).filter(Boolean);
  const entries = previewMemoryList(kind, null);

  if (terms.length === 0 && cleanPaths.length === 0) {
    return entries.slice(0, limit).map((entry) => ({
      entry,
      score: 1.0,
      matched_terms: [],
      path_boosted: false,
    }));
  }

  const hits: MemoryQueryHit[] = [];
  for (const entry of entries) {
    let score = 0;
    const matched: string[] = [];
    const titleLow = entry.title.toLowerCase();
    const tagsLow = entry.tags.join(" ").toLowerCase();
    const pathsLow = entry.paths.join(" ").toLowerCase();
    const bodyLow = entry.body.toLowerCase();

    for (const term of terms) {
      let termScore = 0;
      if (titleLow.includes(term)) termScore += 3.0;
      if (tagsLow.includes(term)) termScore += 2.5;
      if (pathsLow.includes(term)) termScore += 2.0;
      if (bodyLow.includes(term)) termScore += 1.0;
      if (termScore > 0) {
        score += termScore;
        matched.push(term);
      }
    }

    const pathBoosted =
      cleanPaths.length > 0 &&
      cleanPaths.some((q) => entry.paths.some((p) => p.startsWith(q) || q.startsWith(p)));
    if (pathBoosted) score += 5.0;

    if (score > 0) {
      hits.push({
        entry,
        score: Math.round(score * 100) / 100,
        matched_terms: matched,
        path_boosted: pathBoosted,
      });
    }
  }

  hits.sort(
    (a, b) =>
      b.score - a.score ||
      b.entry.updated.localeCompare(a.entry.updated) ||
      a.entry.id.localeCompare(b.entry.id),
  );
  return hits.slice(0, limit);
}

export function previewMemoryAdd(args: NewMemoryEntryArgs): MemoryEntry {
  const title = args.title.trim();
  const body = args.body.trim();
  if (!title) throw new Error("memory entry title cannot be empty");
  if (!body) throw new Error("memory entry body cannot be empty");

  const baseSlug =
    args.id?.trim() ||
    title
      .toLowerCase()
      .replace(/[^a-z0-9]+/g, "-")
      .replace(/^-+|-+$/g, "")
      .slice(0, 56) ||
    "note";

  let slug = baseSlug;
  let suffix = 2;
  while (previewMemoryStore.some((e) => e.id === slug)) {
    slug = `${baseSlug.slice(0, 58)}-${suffix}`;
    suffix += 1;
  }

  const now = new Date().toISOString().replace(/\.\d{3}Z$/, "Z");
  const entry: MemoryEntry = {
    id: slug,
    title,
    kind: args.kind,
    tags: [...new Set(args.tags.map((t) => t.trim().toLowerCase()).filter(Boolean))],
    paths: [...new Set(args.paths.map((p) => p.trim()).filter(Boolean))],
    author: args.author?.trim() || null,
    created: now,
    updated: now,
    body,
  };
  previewMemoryStore = [entry, ...previewMemoryStore];
  return entry;
}

export function previewMemoryDelete(id: string): void {
  const exists = previewMemoryStore.some((e) => e.id === id);
  if (!exists) throw new Error(`memory entry not found: ${id}`);
  previewMemoryStore = previewMemoryStore.filter((e) => e.id !== id);
}

export function previewListProjectDocs(): ProjectDocSummary[] {
  return FIXTURE_DOCS.map((d) => d.summary);
}

export function previewReadProjectDoc(path: string): ProjectDocContent {
  const found = FIXTURE_DOCS.find((d) => d.summary.path === path);
  if (!found) {
    throw new Error(`document not found: ${path}`);
  }
  return found;
}
