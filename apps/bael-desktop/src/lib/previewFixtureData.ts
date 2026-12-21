// Authentic fixture data captured from `bael` CLI on `tests/fixtures/sample_polyglot`.
// Used ONLY in browser dev preview when `window.__TAURI_INTERNALS__` is absent.

import type { AgentIntegrationInfo, BaelConfig, FileEntry } from "./types";

export const FIXTURE_ROOT =
  "/home/calin/Proyectos/GitHub/bael/tests/fixtures/sample_polyglot";

export interface FixtureFile extends FileEntry {
  content: string;
  fence: string;
}

export const FIXTURE_FILES: FixtureFile[] = [
  {
    path: ".bael/config.toml",
    language: "toml",
    role: "config",
    lines: 17,
    bytes: 299,
    tokens: 114,
    fence: "toml",
    content: `line_threshold = 20\n\n[[presets]]\nname = "shaders"\ndescription = "All GPU shader sources"\nroles = ["shader"]\nmode = "full"\ninclude_toc = true\n\n[[presets]]\nname = "core-code"\ndescription = "Native engine sources in src/"\npaths = ["src"]\nroles = ["code"]\nmode = "full"\nbudget = 4000\ninclude_toc = true`,
  },
  {
    path: ".gitignore",
    language: "other",
    role: "config",
    lines: 4,
    bytes: 48,
    tokens: 20,
    fence: "text",
    content: `# Ignored build outputs\nbuild/\n*.tmp\ngenerated/`,
  },
  {
    path: "Cargo.toml",
    language: "toml",
    role: "config",
    lines: 4,
    bytes: 70,
    tokens: 34,
    fence: "toml",
    content: `[package]\nname = "sample-polyglot"\nversion = "0.1.0"\nedition = "2024"`,
  },
  {
    path: "README.md",
    language: "markdown",
    role: "doc",
    lines: 11,
    bytes: 323,
    tokens: 114,
    fence: "markdown",
    content: `# Sample Polyglot Fixture\n\nRepresentative multi-language fixture repository used by Bael's automated test suite.\n\n## Layout\n\n- \`src/\`: Rust, Mojo, and C sources\n- \`shaders/\`: Slang and GLSL GPU kernels\n- \`scripts/\`: Python build helper\n- \`web/\`: TypeScript telemetry client\n- \`tests/\`: Automated unit and integration tests`,
  },
  {
    path: "scripts/gen_assets.py",
    language: "python",
    role: "script",
    lines: 5,
    bytes: 197,
    tokens: 73,
    fence: "python",
    content: `#!/usr/bin/env python3\n"""Generate deterministic test manifest entries."""\n\ndef build_manifest(items: list[str]) -> dict[str, int]:\n    return {name: idx for idx, name in enumerate(sorted(items))}`,
  },
  {
    path: "shaders/pbr.slang",
    language: "slang",
    role: "shader",
    lines: 10,
    bytes: 264,
    tokens: 116,
    fence: "slang",
    content: `struct SurfaceInput {\n    float3 normal;\n    float roughness;\n};\n\n[shader("fragment")]\nfloat4 pbrMain(SurfaceInput input) : SV_Target {\n    float ndotl = max(dot(normalize(input.normal), float3(0.0, 1.0, 0.0)), 0.0);\n    return float4(ndotl, ndotl, ndotl, 1.0);\n}`,
  },
  {
    path: "shaders/post.glsl",
    language: "glsl",
    role: "shader",
    lines: 8,
    bytes: 146,
    tokens: 63,
    fence: "glsl",
    content: `#version 460 core\n\nlayout(location = 0) in vec2 v_uv;\nlayout(location = 0) out vec4 o_color;\n\nvoid main() {\n    o_color = vec4(v_uv, 0.5, 1.0);\n}`,
  },
  {
    path: "src/kernel.mojo",
    language: "mojo",
    role: "code",
    lines: 7,
    bytes: 147,
    tokens: 72,
    fence: "mojo",
    content: `struct Vec3:\n    var x: Float32\n    var y: Float32\n    var z: Float32\n\nfn dot_product(a: Vec3, b: Vec3) -> Float32:\n    return a.x * b.x + a.y * b.y + a.z * b.z`,
  },
  {
    path: "src/main.rs",
    language: "rust",
    role: "code",
    lines: 8,
    bytes: 190,
    tokens: 77,
    fence: "rust",
    content: `pub fn integrate_step(pos: f32, vel: f32, dt: f32) -> f32 {\n    pos + vel * dt\n}\n\nfn main() {\n    let next = integrate_step(1.0, 2.5, 0.016);\n    println!("next={next:.4}");\n}`,
  },
  {
    path: "src/math.c",
    language: "c",
    role: "code",
    lines: 11,
    bytes: 185,
    tokens: 76,
    fence: "c",
    content: `#include "math.h"\n\nfloat clamp_f32(float v, float lo, float hi) {\n    if (v < lo) {\n        return lo;\n    }\n    if (v > hi) {\n        return hi;\n    }\n    return v;\n}`,
  },
  {
    path: "src/math.h",
    language: "c",
    role: "code",
    lines: 6,
    bytes: 82,
    tokens: 43,
    fence: "c",
    content: `#ifndef SAMPLE_MATH_H\n#define SAMPLE_MATH_H\n\nfloat clamp_f32(float v, float lo, float hi);\n\n#endif`,
  },
  {
    path: "tests/math_test.rs",
    language: "rust",
    role: "test",
    lines: 4,
    bytes: 67,
    tokens: 42,
    fence: "rust",
    content: `#[test]\nfn clamp_bounds_hold() {\n    assert_eq!(1.5_f32.clamp(0.0, 1.0), 1.0);\n}`,
  },
  {
    path: "tests/test_kernel.py",
    language: "python",
    role: "test",
    lines: 3,
    bytes: 132,
    tokens: 51,
    fence: "python",
    content: `def test_manifest_ordering() -> None:\n    items = sorted(["pbr.slang", "post.glsl"])\n    assert items == ["pbr.slang", "post.glsl"]`,
  },
  {
    path: "web/client.ts",
    language: "typescript",
    role: "code",
    lines: 9,
    bytes: 275,
    tokens: 110,
    fence: "typescript",
    content: `export interface FrameSample {\n  readonly frameIndex: number;\n  readonly gpuMs: number;\n}\n\nexport function averageGpuMs(samples: readonly FrameSample[]): number {\n  if (samples.length === 0) return 0;\n  return samples.reduce((acc, s) => acc + s.gpuMs, 0) / samples.length;\n}`,
  },
];

export const FIXTURE_CONFIG: BaelConfig = {
  line_threshold: 20,
  presets: [
    {
      name: "shaders",
      description: "All GPU shader sources",
      paths: [],
      globs: [],
      roles: ["shader"],
      mode: "full",
      budget: null,
      include_toc: true,
    },
    {
      name: "core-code",
      description: "Native engine sources in src/",
      paths: ["src"],
      globs: [],
      roles: ["code"],
      mode: "full",
      budget: 4000,
      include_toc: true,
    },
  ],
};

export function buildPreviewAgentInfo(): AgentIntegrationInfo {
  const jsonSnippet = `{\n  "mcpServers": {\n    "bael": {\n      "command": "bael",\n      "args": ["mcp"]\n    }\n  }\n}`;
  const tomlSnippet = `[mcp_servers.bael]\ncommand = "bael"\nargs = ["mcp"]`;
  return {
    binary_hint: "bael",
    registry_path: "~/.config/bael/projects.toml",
    adapters: [
      {
        id: "antigravity",
        label: "Antigravity",
        installed: false,
        adapter_path: "~/.gemini/config/skills/bael/SKILL.md",
        install_command: "bael agent install --target antigravity",
        config_path_hint: "~/.gemini/antigravity/mcp_config.json",
        config_format: "json",
        mcp_snippet: jsonSnippet,
      },
      {
        id: "codex",
        label: "Codex",
        installed: false,
        adapter_path: "~/.codex/bael/AGENTS_SNIPPET.md",
        install_command: "bael agent install --target codex",
        config_path_hint: "~/.codex/config.toml",
        config_format: "toml",
        mcp_snippet: tomlSnippet,
      },
      {
        id: "claude",
        label: "Claude Code",
        installed: false,
        adapter_path: "~/.claude/skills/bael/SKILL.md",
        install_command: "bael agent install --target claude",
        config_path_hint: ".mcp.json",
        config_format: "json",
        mcp_snippet: jsonSnippet,
      },
    ],
    tools: [
      {
        name: "bael_overview",
        description:
          "Compact repository overview (~400 tokens): git branch/dirty state, file/line/token totals, language and role breakdown, top directories, presets, and largest files.",
        inputSchema: { type: "object", required: ["path"] },
      },
      {
        name: "bael_tree",
        description:
          "Deterministic Unicode directory tree filtered by optional depth and file roles, annotated with line counts and role tags.",
        inputSchema: { type: "object", required: ["path"] },
      },
      {
        name: "bael_stats",
        description:
          "Detailed repository x-ray: breakdown by language, engineering role, directory rollup tree, and hotspot files exceeding a line threshold.",
        inputSchema: { type: "object", required: ["path"] },
      },
      {
        name: "bael_pack",
        description:
          "Export deterministic Markdown context (full files, tree, or git diff) with path/glob/role/preset filtering and strict token budget enforcement.",
        inputSchema: { type: "object", required: ["path"] },
      },
    ],
  };
}
