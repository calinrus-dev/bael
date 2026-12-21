import { BookOpen, GitBranch, Network } from "lucide-react";
import { Badge } from "../../ui/atoms/Badge";
import { BentoCard } from "../../ui/molecules/BentoCard";

export type RoadmapKind = "graph" | "git" | "brain";

export interface RoadmapViewProps {
  kind: RoadmapKind;
}

const ROADMAP_SPECS: Record<
  RoadmapKind,
  {
    phase: "Phase 2" | "Phase 3";
    title: string;
    subtitle: string;
    crates: string[];
    cliCommands: string[];
    mcpTools: string[];
    summary: string;
  }
> = {
  graph: {
    phase: "Phase 2",
    title: "Graph & AST Intelligence",
    subtitle: "Tree-sitter multi-language outlines, symbol slicing, dependency DAG & Blast Radius",
    crates: ["bael-ast", "bael-graph", "bael-audit"],
    cliCommands: [
      "bael outline <file>",
      "bael slice <file::symbol>",
      "bael graph --cycles --orphans",
      "bael impact <path|symbol>",
      "bael audit --rules .bael/rules.toml",
    ],
    mcpTools: ["bael_outline", "bael_slice", "bael_graph", "bael_impact", "bael_audit"],
    summary:
      "Scheduled for Phase 2. This view will render real Tree-sitter symbol outlines (Rust, C/C++, Mojo, Slang/GLSL/WGSL, Python, TypeScript), interactive dependency graphs, cycle alerts, and Blast Radius highlighting powered exclusively by Rust crates.",
  },
  git: {
    phase: "Phase 3",
    title: "Git & GitHub CI Watch",
    subtitle: "Pure-Rust gitoxide inspection + GitHub PRs, Issues, and surgical CI failure extraction",
    crates: ["bael-git"],
    cliCommands: [
      "bael git status",
      "bael gh prs",
      "bael gh ci --watch",
      "bael ci-errors <pr>",
    ],
    mcpTools: ["bael_gh_status", "bael_ci_failures"],
    summary:
      "Scheduled for Phase 3. Will integrate `gix` (gitoxide) for zero-C-dependency Git inspection alongside your authenticated `gh` session for live PR checks and surgical CI log failure extraction.",
  },
  brain: {
    phase: "Phase 3",
    title: "Docs & Project Brain (.bael/memory/)",
    subtitle: "Versioned ADRs, architectural invariants, pitfalls, timeline & BM25 search",
    crates: ["bael-memory"],
    cliCommands: [
      "bael memory list",
      "bael memory search <query>",
      "bael memory add --kind decision",
      "bael timeline",
    ],
    mcpTools: ["bael_memory_query", "bael_memory_add"],
    summary:
      "Scheduled for Phase 3. Will manage human-readable Markdown notes with YAML frontmatter in `.bael/memory/` so Antigravity, Codex, and Claude Code share durable architectural decisions across sessions.",
  },
};

export function RoadmapView({ kind }: RoadmapViewProps) {
  const spec = ROADMAP_SPECS[kind];
  const Icon = kind === "graph" ? Network : kind === "git" ? GitBranch : BookOpen;

  return (
    <div className="flex flex-col h-full min-h-0 gap-3 max-w-4xl">
      <BentoCard
        title={spec.title}
        subtitle={spec.subtitle}
        icon={<Icon size={15} />}
        actions={<Badge tone={spec.phase === "Phase 2" ? "cyan" : "amber"}>{spec.phase}</Badge>}
      >
        <div className="flex flex-col gap-4">
          <p className="m-0 text-[13px] text-[var(--text-secondary)] leading-relaxed">
            {spec.summary}
          </p>

          <div className="grid grid-cols-1 md:grid-cols-3 gap-3">
            <div className="rounded-[8px] bg-[var(--bg-panel)] border border-[var(--border-subtle)] p-3">
              <div className="text-[11px] font-semibold uppercase tracking-wider text-[var(--text-muted)] mb-2">
                Planned Rust Crates
              </div>
              <div className="flex flex-wrap gap-1.5">
                {spec.crates.map((crateName) => (
                  <Badge key={crateName} tone="emerald" mono>
                    {crateName}
                  </Badge>
                ))}
              </div>
            </div>

            <div className="rounded-[8px] bg-[var(--bg-panel)] border border-[var(--border-subtle)] p-3">
              <div className="text-[11px] font-semibold uppercase tracking-wider text-[var(--text-muted)] mb-2">
                Planned CLI Parity
              </div>
              <ul className="m-0 pl-0 list-none space-y-1 font-mono-tabular text-[11px] text-[var(--text-secondary)]">
                {spec.cliCommands.map((cmd) => (
                  <li key={cmd}>{cmd}</li>
                ))}
              </ul>
            </div>

            <div className="rounded-[8px] bg-[var(--bg-panel)] border border-[var(--border-subtle)] p-3">
              <div className="text-[11px] font-semibold uppercase tracking-wider text-[var(--text-muted)] mb-2">
                Planned MCP Tools
              </div>
              <div className="flex flex-wrap gap-1.5">
                {spec.mcpTools.map((tool) => (
                  <Badge key={tool} tone="cyan" mono>
                    {tool}
                  </Badge>
                ))}
              </div>
            </div>
          </div>

          <div className="rounded-[8px] border border-dashed border-[var(--border-hover)] bg-[var(--bg-canvas)] px-3.5 py-2.5 text-[12px] text-[var(--text-muted)]">
            Zero simulated metrics are displayed here. This module activates automatically as soon as its corresponding Rust crate ships in {spec.phase}.
          </div>
        </div>
      </BentoCard>
    </div>
  );
}
