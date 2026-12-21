// Portable browser-preview static data for Phase 3 (Git, GitHub, CI Failures, Memory, Docs).

import type {
  CiFailuresReport,
  CommitEntry,
  GitHubStatusReport,
  GitStatusReport,
  MemoryEntry,
  ProjectDocContent,
} from "./types";

export const FIXTURE_GIT_STATUS: GitStatusReport = {
  branch: "feat/phase3-git-memory-ci",
  head_sha: "f507e2f8a4c1d903e27b418e5c1f0a6912b4c8d1",
  ahead: 2,
  behind: 0,
  dirty_count: 4,
  staged: ["src/sim.rs"],
  modified: ["shaders/pbr.slang", "web/client.ts"],
  untracked: [".bael/memory/shader-binding-layout.md"],
  remote_url: "https://github.com/acme/sample-polyglot.git",
};

export const FIXTURE_COMMITS: CommitEntry[] = [
  {
    sha: "f507e2f8a4c1d903e27b418e5c1f0a6912b4c8d1",
    short_sha: "f507e2f",
    author: "Elena Vance",
    timestamp: "2026-12-21T13:40:00Z",
    subject: "feat(ci): add surgical failure log extractor and shared memory index",
    refs: ["HEAD -> feat/phase3-git-memory-ci", "origin/feat/phase3-git-memory-ci"],
  },
  {
    sha: "c91b74a20d8e43129a6f820b4c1e9012f3a6b7c8",
    short_sha: "c91b74a",
    author: "Marcus Chen",
    timestamp: "2026-12-21T10:15:00Z",
    subject: "refactor(shaders): normalize tangent basis in pbr.slang fragment entry",
    refs: [],
  },
  {
    sha: "e0e98ed45f12c9b0a1847362e5d4c3b2a1908f7e",
    short_sha: "e0e98ed",
    author: "Elena Vance",
    timestamp: "2026-12-20T18:22:00Z",
    subject: "feat(phase2): AST symbol slicing, dependency graph & quality audit (#1)",
    refs: ["origin/main", "main", "tag: v0.2.0"],
  },
  {
    sha: "8b3e11d72f9a440c6e5b31209876543210fedcba",
    short_sha: "8b3e11d",
    author: "Sora Takahashi",
    timestamp: "2026-12-19T16:04:00Z",
    subject: "perf(mojo): unroll Vec3 dot_product lane reduction for SIMD width 8",
    refs: [],
  },
  {
    sha: "41d0f8c12a34b567c890d123e456f78901234567",
    short_sha: "41d0f8c",
    author: "Marcus Chen",
    timestamp: "2026-12-18T11:50:00Z",
    subject: "chore(rules): forbid freestanding packages from importing runtime host",
    refs: [],
  },
  {
    sha: "19a7c2e56b78d901e234f567a890b123c456d789",
    short_sha: "19a7c2e",
    author: "Elena Vance",
    timestamp: "2026-12-16T09:10:00Z",
    subject: "init: polyglot Rust, Mojo, C, Slang, Python, and TypeScript workspace",
    refs: ["tag: v0.1.0"],
  },
];

export const FIXTURE_GH_STATUS: GitHubStatusReport = {
  repo: "acme/sample-polyglot",
  open_prs: [
    {
      number: 14,
      title: "feat(phase3): Git/GitHub CI watch, surgical failure extractor & shared memory",
      state: "OPEN",
      author: "elena-v",
      head_ref: "feat/phase3-git-memory-ci",
      base_ref: "main",
      is_draft: false,
      url: "https://github.com/acme/sample-polyglot/pull/14",
      updated_at: "2026-12-21T13:52:00Z",
    },
    {
      number: 12,
      title: "wip(shaders): Vulkan push-constant alignment for Slang PBR surface pass",
      state: "OPEN",
      author: "mchen-gpu",
      head_ref: "exp/slang-push-constants",
      base_ref: "main",
      is_draft: true,
      url: "https://github.com/acme/sample-polyglot/pull/12",
      updated_at: "2026-12-20T21:18:00Z",
    },
  ],
  open_issues: [
    {
      number: 27,
      title: "Remove packages/core/physics.mojo import of runtime/host.mojo layer violation",
      state: "OPEN",
      author: "elena-v",
      labels: ["architecture", "audit"],
      url: "https://github.com/acme/sample-polyglot/issues/27",
      updated_at: "2026-12-21T08:30:00Z",
    },
    {
      number: 24,
      title: "Add adaptive sub-stepping to Integrator::advance for high-velocity bodies",
      state: "OPEN",
      author: "sora-t",
      labels: ["physics", "enhancement"],
      url: "https://github.com/acme/sample-polyglot/issues/24",
      updated_at: "2026-12-19T14:11:00Z",
    },
    {
      number: 19,
      title: "Verify Windows MSVC path separator normalization in telemetry client",
      state: "OPEN",
      author: "mchen-gpu",
      labels: ["windows", "ci"],
      url: "https://github.com/acme/sample-polyglot/issues/19",
      updated_at: "2026-12-17T19:45:00Z",
    },
  ],
  recent_runs: [
    {
      id: 1984726104,
      name: "feat(ci): add surgical failure log extractor and shared memory index",
      workflow: "CI",
      status: "in_progress",
      conclusion: null,
      branch: "feat/phase3-git-memory-ci",
      event: "pull_request",
      url: "https://github.com/acme/sample-polyglot/actions/runs/1984726104",
      created_at: "2026-12-21T14:18:00Z",
    },
    {
      id: 1984682910,
      name: "refactor(shaders): normalize tangent basis in pbr.slang fragment entry",
      workflow: "CI",
      status: "completed",
      conclusion: "failure",
      branch: "feat/phase3-git-memory-ci",
      event: "push",
      url: "https://github.com/acme/sample-polyglot/actions/runs/1984682910",
      created_at: "2026-12-21T10:16:00Z",
    },
    {
      id: 1983910455,
      name: "feat(phase2): AST symbol slicing, dependency graph & quality audit (#1)",
      workflow: "CI",
      status: "completed",
      conclusion: "success",
      branch: "main",
      event: "push",
      url: "https://github.com/acme/sample-polyglot/actions/runs/1983910455",
      created_at: "2026-12-20T18:24:00Z",
    },
    {
      id: 1982451092,
      name: "perf(mojo): unroll Vec3 dot_product lane reduction for SIMD width 8",
      workflow: "Nightly Shader Bench",
      status: "completed",
      conclusion: "success",
      branch: "main",
      event: "schedule",
      url: "https://github.com/acme/sample-polyglot/actions/runs/1982451092",
      created_at: "2026-12-20T04:00:00Z",
    },
  ],
};

export const FIXTURE_CI_FAILURES: CiFailuresReport = {
  run_id: 1984682910,
  run_url: "https://github.com/acme/sample-polyglot/actions/runs/1984682910",
  total_raw_lines: 1842,
  extracted_lines: 24,
  blocks: [
    {
      job: "ubuntu-latest (Rust + Tauri v2 + UI)",
      step: "Clippy workspace",
      headline: "error: used `unwrap()` on an `Option` value (deny(clippy::unwrap_used))",
      lines: [
        "error: used `unwrap()` on an `Option` value",
        "  --> src/sim.rs:14:21",
        "   |",
        "14 |     let clamped = vel.partial_cmp(&0.0).unwrap();",
        "   |                   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^",
        "   |",
        "   = help: consider using `unwrap_or` or pattern matching",
        "   = note: `-D clippy::unwrap-used` implied by `-D warnings`",
        "error: could not compile `sample-polyglot` (lib) due to 1 previous error",
      ],
      line_count: 9,
    },
    {
      job: "windows-latest (Rust + Tauri v2 + UI)",
      step: "Crate isolation tests",
      headline: "FAILED tests::layer_boundary_forbids_runtime_import",
      lines: [
        "running 8 tests",
        "test tests::clamp_bounds_hold ... ok",
        "test tests::layer_boundary_forbids_runtime_import ... FAILED",
        "",
        "failures:",
        "---- tests::layer_boundary_forbids_runtime_import stdout ----",
        "assertion `left == right` failed: expected 0 layer violations",
        "  left: 1 (`packages/core/physics.mojo` -> `runtime/host.mojo`)",
        " right: 0",
        "note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace",
        "",
        "test result: FAILED. 7 passed; 1 failed; 0 ignored; 0 measured",
      ],
      line_count: 12,
    },
    {
      job: "ubuntu-latest (Rust + Tauri v2 + UI)",
      step: "Frontend typecheck & production build",
      headline: "TS2322: Type 'string | undefined' is not assignable to type 'string'",
      lines: [
        "web/client.ts(18,5): error TS2322: Type 'string | undefined' is not assignable to type 'string'.",
        "  Property 'gpuLabel' must be checked before returning telemetry frame.",
        "ELIFECYCLE Command failed with exit code 2.",
      ],
      line_count: 3,
    },
  ],
};

export const INITIAL_FIXTURE_MEMORY: MemoryEntry[] = [
  {
    id: "freestanding-packages-boundary",
    title: "Keep packages/ freestanding from runtime/ host APIs",
    kind: "invariant",
    tags: ["architecture", "mojo", "audit"],
    paths: ["packages/core/physics.mojo", ".bael/rules.toml"],
    author: "Elena Vance",
    created: "2026-12-18T11:55:00Z",
    updated: "2026-12-21T09:10:00Z",
    body: "Modules under `packages/**` must remain pure math/simulation kernels with zero dependency on `runtime/**`.\n\nPass host clocks and frame deltas explicitly as `dt: Float32` parameters so kernels compile identically on CPU tests and GPU offload targets.",
  },
  {
    id: "slang-safe-normalize-epsilon",
    title: "Guard zero-length normals in Slang shaders with 1e-6 threshold",
    kind: "pitfall",
    tags: ["shaders", "slang", "vulkan", "nan"],
    paths: ["shaders/common.slang", "shaders/pbr.slang"],
    author: "Marcus Chen",
    created: "2026-12-19T14:20:00Z",
    updated: "2026-12-21T10:12:00Z",
    body: "Degenerate mesh triangles produce `(0, 0, 0)` interpolated normals which propagate `NaN` through `rsqrt(dot(v, v))` on Vulkan drivers.\n\nAlways call `safeNormalize()` from `shaders/common.slang` instead of raw HLSL/Slang `normalize()`.",
  },
  {
    id: "zero-c-deps-for-git-cli",
    title: "Shell out to git and gh CLIs instead of linking libgit2/OpenSSL",
    kind: "decision",
    tags: ["rust", "windows", "build-speed"],
    paths: ["Cargo.toml", "src/main.rs"],
    author: "Elena Vance",
    created: "2026-12-20T16:40:00Z",
    updated: "2026-12-20T16:40:00Z",
    body: "Avoiding `libgit2` and `openssl-sys` keeps Windows MSVC and Linux builds clean, fast, and self-contained while automatically respecting user SSH keys, GPG signing, and `gh auth` credentials.",
  },
  {
    id: "integrator-substep-roadmap",
    title: "Adaptive sub-stepping notes for Integrator::advance",
    kind: "note",
    tags: ["physics", "rust", "simulation"],
    paths: ["src/sim.rs"],
    author: "Sora Takahashi",
    created: "2026-12-19T17:05:00Z",
    updated: "2026-12-19T17:05:00Z",
    body: "When body speed exceeds `40.0 m/s`, subdivide `dt` into at most 4 deterministic sub-steps to prevent tunneling through thin collision planes.",
  },
];

export const FIXTURE_DOCS: ProjectDocContent[] = [
  {
    summary: {
      path: "README.md",
      title: "Sample Polyglot Fixture",
      lines: 22,
      headings: ["Sample Polyglot Fixture", "Layout", "Verification Commands"],
    },
    content: `# Sample Polyglot Fixture

Representative multi-language fixture repository used by Bael's automated test suite and desktop preview.

## Layout

- \`src/\`: Rust, Mojo 1.3, and C simulation sources
- \`shaders/\`: Slang and GLSL GPU kernels
- \`packages/\`: Freestanding physics kernels (\`.bael/rules.toml\` enforced)
- \`scripts/\`: Python deterministic asset manifest helper
- \`web/\`: TypeScript telemetry client
- \`tests/\`: Automated unit and integration tests

## Verification Commands

\`\`\`bash
bael overview .
bael audit .
bael ci-errors .
\`\`\`
`,
  },
  {
    summary: {
      path: "ROADMAP.md",
      title: "Engineering Roadmap",
      lines: 26,
      headings: [
        "Engineering Roadmap",
        "Phase 1 — Core & Context Pack",
        "Phase 2 — AST, Graph & Audit",
        "Phase 3 — Git, CI & Shared Brain",
      ],
    },
    content: `# Engineering Roadmap

All three core phases of the engineering workbench are now live across CLI, MCP stdio, and Tauri v2 Desktop.

## Phase 1 — Core & Context Pack

- Parallel \`.gitignore\`-aware repository scanner with BPE-calibrated token estimates
- Deterministic Full, Tree, and Diff Markdown context exporter with strict token budgets

## Phase 2 — AST, Graph & Audit

- Multi-language AST outline, line-numbered symbol slicing, and Skeleton compression
- Intra-repository dependency graph, Tarjan SCC cycle detection, and Blast Radius
- \`.bael/rules.toml\` architectural audit engine

## Phase 3 — Git, CI & Shared Brain

- Zero-C-dependency Git & GitHub CLI bridge with 30s CI Watch
- Surgical GitHub Actions CI failure log extractor (90–98% noise reduction)
- Shared repository agent memory (\`.bael/memory/\`) with BM25 search + Project Docs reader
`,
  },
  {
    summary: {
      path: "CHANGELOG.md",
      title: "Changelog",
      lines: 18,
      headings: ["Changelog", "v0.3.0 — Phase 3", "v0.2.0 — Phase 2"],
    },
    content: `# Changelog

## v0.3.0 — Phase 3

- Added \`bael-git\` and \`bael-memory\` crates with zero native C/OpenSSL dependencies
- Expanded native MCP stdio server to **14 live tools**
- Promoted **Git & GitHub** and **Docs & Brain** into the live desktop workbench

## v0.2.0 — Phase 2

- Added \`bael-ast\`, \`bael-graph\`, and \`bael-audit\` crates
- Shipped Graph & AST Explorer and Quality Audit views in \`bael-desktop\`
`,
  },
  {
    summary: {
      path: "AGENTS.md",
      title: "Agent Operating Guidelines",
      lines: 20,
      headings: ["Agent Operating Guidelines", "Token-Saving Workflow", "Shared Memory Protocol"],
    },
    content: `# Agent Operating Guidelines

Use Bael MCP tools before scanning raw files to keep context windows sharp and deterministic.

## Token-Saving Workflow

1. Call \`bael_overview\` once to orient on languages, roles, and hotspots.
2. Call \`bael_outline\` and \`bael_slice\` instead of reading entire source files.
3. Call \`bael_ci_failures\` on failed PR checks instead of dumping raw 2,000-line CI logs.

## Shared Memory Protocol

- Query \`bael_memory_query\` with touched \`paths\` before modifying architecture-critical modules.
- Record non-obvious pitfalls and invariants with \`bael_memory_add\`.
`,
  },
  {
    summary: {
      path: "docs/ARCHITECTURE.md",
      title: "Architecture & Crate Boundaries",
      lines: 21,
      headings: ["Architecture & Crate Boundaries", "Strict Unidirectional DAG", "Desktop Shell"],
    },
    content: `# Architecture & Crate Boundaries

Bael enforces a strict unidirectional crate graph with \`unsafe_code = "forbid"\` across every crate and the Tauri shell.

## Strict Unidirectional DAG

- \`bael-model\` holds zero-IO domain types, validated newtypes, and serde/schemars DTOs.
- \`bael-scan\`, \`bael-ast\`, \`bael-graph\`, \`bael-audit\`, \`bael-git\`, \`bael-memory\`, and \`bael-pack\` each compile and test in isolation.
- \`bael-mcp\` and \`bael-cli\` compose the domain crates into a single binary.

## Desktop Shell

> Thin Tauri v2 IPC commands delegate directly to workspace crates with zero duplicated business logic.
`,
  },
];
