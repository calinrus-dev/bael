// Authentic fixture data captured from `bael` CLI on `tests/fixtures/sample_polyglot`.
// Used ONLY in browser dev preview when `window.__TAURI_INTERNALS__` is absent.

import type { AgentIntegrationInfo, BaelConfig, FileEntry } from "./types";

export const FIXTURE_ROOT = "tests/fixtures/sample_polyglot";

export interface FixtureFile extends FileEntry {
  content: string;
  skeleton: string;
  fence: string;
}

export const FIXTURE_FILES: FixtureFile[] = [
  {
    "path": ".bael/config.toml",
    "language": "toml",
    "role": "config",
    "lines": 17,
    "bytes": 299,
    "tokens": 114,
    "fence": "toml",
    "content": "line_threshold = 20\n\n[[presets]]\nname = \"shaders\"\ndescription = \"All GPU shader sources\"\nroles = [\"shader\"]\nmode = \"full\"\ninclude_toc = true\n\n[[presets]]\nname = \"core-code\"\ndescription = \"Native engine sources in src/\"\npaths = [\"src\"]\nroles = [\"code\"]\nmode = \"full\"\nbudget = 4000\ninclude_toc = true",
    "skeleton": "line_threshold = 20\n\n[[presets]]\nname = \"shaders\"\ndescription = \"All GPU shader sources\"\nroles = [\"shader\"]\nmode = \"full\"\ninclude_toc = true\n\n[[presets]]\nname = \"core-code\"\ndescription = \"Native engine sources in src/\"\npaths = [\"src\"]\nroles = [\"code\"]\nmode = \"full\"\nbudget = 4000\ninclude_toc = true"
  },
  {
    "path": ".bael/rules.toml",
    "language": "toml",
    "role": "config",
    "lines": 8,
    "bytes": 201,
    "tokens": 72,
    "fence": "toml",
    "content": "warn_file_lines = 500\nmax_file_lines = 800\nmax_function_lines = 120\n\n[[layer_rules]]\nfrom = \"packages/**\"\nforbid_to = \"runtime/**\"\nreason = \"packages must remain freestanding and never import runtime\"",
    "skeleton": "warn_file_lines = 500\nmax_file_lines = 800\nmax_function_lines = 120\n\n[[layer_rules]]\nfrom = \"packages/**\"\nforbid_to = \"runtime/**\"\nreason = \"packages must remain freestanding and never import runtime\""
  },
  {
    "path": ".gitignore",
    "language": "other",
    "role": "config",
    "lines": 4,
    "bytes": 48,
    "tokens": 20,
    "fence": "text",
    "content": "# Ignored build outputs\nbuild/\n*.tmp\ngenerated/",
    "skeleton": "# Ignored build outputs\nbuild/\n*.tmp\ngenerated/"
  },
  {
    "path": "Cargo.toml",
    "language": "toml",
    "role": "config",
    "lines": 4,
    "bytes": 70,
    "tokens": 34,
    "fence": "toml",
    "content": "[package]\nname = \"sample-polyglot\"\nversion = \"0.1.0\"\nedition = \"2024\"",
    "skeleton": "[package]\nname = \"sample-polyglot\"\nversion = \"0.1.0\"\nedition = \"2024\""
  },
  {
    "path": "README.md",
    "language": "markdown",
    "role": "doc",
    "lines": 11,
    "bytes": 323,
    "tokens": 114,
    "fence": "markdown",
    "content": "# Sample Polyglot Fixture\n\nRepresentative multi-language fixture repository used by Bael's automated test suite.\n\n## Layout\n\n- `src/`: Rust, Mojo, and C sources\n- `shaders/`: Slang and GLSL GPU kernels\n- `scripts/`: Python build helper\n- `web/`: TypeScript telemetry client\n- `tests/`: Automated unit and integration tests",
    "skeleton": "# Sample Polyglot Fixture\n## Layout"
  },
  {
    "path": "packages/core/physics.mojo",
    "language": "mojo",
    "role": "code",
    "lines": 6,
    "bytes": 201,
    "tokens": 67,
    "fence": "mojo",
    "content": "\"\"\"Freestanding package with deliberate layer violation for audit testing.\"\"\"\nfrom runtime.host import host_clock\n\nfn step_world(dt: Float32) -> Float32:\n    var now = host_clock()\n    return now + dt",
    "skeleton": "\"\"\"Freestanding package with deliberate layer violation for audit testing.\"\"\"\nfrom runtime.host import host_clock\n\nfn step_world(dt: Float32) -> Float32:\n    ..."
  },
  {
    "path": "runtime/host.mojo",
    "language": "mojo",
    "role": "code",
    "lines": 4,
    "bytes": 79,
    "tokens": 30,
    "fence": "mojo",
    "content": "\"\"\"Runtime host clock helper.\"\"\"\n\nfn host_clock() -> Float32:\n    return 0.016",
    "skeleton": "\"\"\"Runtime host clock helper.\"\"\"\n\nfn host_clock() -> Float32:\n    ..."
  },
  {
    "path": "scripts/gen_assets.py",
    "language": "python",
    "role": "script",
    "lines": 5,
    "bytes": 197,
    "tokens": 73,
    "fence": "python",
    "content": "#!/usr/bin/env python3\n\"\"\"Generate deterministic test manifest entries.\"\"\"\n\ndef build_manifest(items: list[str]) -> dict[str, int]:\n    return {name: idx for idx, name in enumerate(sorted(items))}",
    "skeleton": "#!/usr/bin/env python3\n\"\"\"Generate deterministic test manifest entries.\"\"\"\n\ndef build_manifest(items: list[str]) -> dict[str, int]:\n    ..."
  },
  {
    "path": "shaders/common.slang",
    "language": "slang",
    "role": "shader",
    "lines": 9,
    "bytes": 198,
    "tokens": 89,
    "fence": "slang",
    "content": "struct SurfaceInput {\n    float3 normal;\n    float roughness;\n};\n\nfloat3 safeNormalize(float3 v) {\n    float lenSq = dot(v, v);\n    return lenSq > 1e-6 ? v * rsqrt(lenSq) : float3(0.0, 1.0, 0.0);\n}",
    "skeleton": "struct SurfaceInput {\n    float3 normal;\n    float roughness;\n};\n\nfloat3 safeNormalize(float3 v) { /* ... */ }"
  },
  {
    "path": "shaders/pbr.slang",
    "language": "slang",
    "role": "shader",
    "lines": 8,
    "bytes": 245,
    "tokens": 111,
    "fence": "slang",
    "content": "#include \"common.slang\"\n\n[shader(\"fragment\")]\nfloat4 pbrMain(SurfaceInput input) : SV_Target {\n    float3 n = safeNormalize(input.normal);\n    float ndotl = max(dot(n, float3(0.0, 1.0, 0.0)), 0.0);\n    return float4(ndotl, ndotl, ndotl, 1.0);\n}",
    "skeleton": "#include \"common.slang\"\n\n[shader(\"fragment\")]\nfloat4 pbrMain(SurfaceInput input) : SV_Target { /* ... */ }"
  },
  {
    "path": "shaders/post.glsl",
    "language": "glsl",
    "role": "shader",
    "lines": 8,
    "bytes": 146,
    "tokens": 63,
    "fence": "glsl",
    "content": "#version 460 core\n\nlayout(location = 0) in vec2 v_uv;\nlayout(location = 0) out vec4 o_color;\n\nvoid main() {\n    o_color = vec4(v_uv, 0.5, 1.0);\n}",
    "skeleton": "#version 460 core\n\nlayout(location = 0) in vec2 v_uv;\nlayout(location = 0) out vec4 o_color;\n\nvoid main() { /* ... */ }"
  },
  {
    "path": "src/kernel.mojo",
    "language": "mojo",
    "role": "code",
    "lines": 15,
    "bytes": 396,
    "tokens": 164,
    "fence": "mojo",
    "content": "\"\"\"Kernel integration step importing sibling Vec3 module.\"\"\"\nfrom .vec import Vec3\n\nstruct KernelState:\n    var damping: Float32\n\n    fn apply_damping(self, v: Vec3) -> Vec3:\n        var s = 1.0 - self.damping\n        return Vec3(v.x * s, v.y * s, v.z * s)\n\nfn dot_product(a: Vec3, b: Vec3) -> Float32:\n    var px = a.x * b.x\n    var py = a.y * b.y\n    var pz = a.z * b.z\n    return px + py + pz",
    "skeleton": "\"\"\"Kernel integration step importing sibling Vec3 module.\"\"\"\nfrom .vec import Vec3\n\nstruct KernelState:\n    var damping: Float32\n\n    fn apply_damping(self, v: Vec3) -> Vec3:\n        ...\n\nfn dot_product(a: Vec3, b: Vec3) -> Float32:\n    ..."
  },
  {
    "path": "src/main.rs",
    "language": "rust",
    "role": "code",
    "lines": 13,
    "bytes": 281,
    "tokens": 119,
    "fence": "rust",
    "content": "mod sim;\n\nuse crate::sim::Integrator;\n\npub fn integrate_step(pos: f32, vel: f32, dt: f32) -> f32 {\n    let integrator = Integrator { drag: 0.01 };\n    integrator.advance(pos, vel, dt)\n}\n\nfn main() {\n    let next = integrate_step(1.0, 2.5, 0.016);\n    println!(\"next={next:.4}\");\n}",
    "skeleton": "mod sim;\n\nuse crate::sim::Integrator;\n\npub fn integrate_step(pos: f32, vel: f32, dt: f32) -> f32 { /* ... */ }\n\nfn main() { /* ... */ }"
  },
  {
    "path": "src/math.c",
    "language": "c",
    "role": "code",
    "lines": 11,
    "bytes": 168,
    "tokens": 76,
    "fence": "c",
    "content": "#include \"math.h\"\n\nfloat clamp_f32(float v, float lo, float hi) {\n    if (v < lo) {\n        return lo;\n    }\n    if (v > hi) {\n        return hi;\n    }\n    return v;\n}",
    "skeleton": "#include \"math.h\"\n\nfloat clamp_f32(float v, float lo, float hi) { /* ... */ }"
  },
  {
    "path": "src/math.h",
    "language": "c",
    "role": "code",
    "lines": 6,
    "bytes": 99,
    "tokens": 43,
    "fence": "c",
    "content": "#ifndef SAMPLE_MATH_H\n#define SAMPLE_MATH_H\n\nfloat clamp_f32(float v, float lo, float hi);\n\n#endif",
    "skeleton": "#ifndef SAMPLE_MATH_H\n#define SAMPLE_MATH_H\n\nfloat clamp_f32(float v, float lo, float hi);\n\n#endif"
  },
  {
    "path": "src/sim.rs",
    "language": "rust",
    "role": "code",
    "lines": 11,
    "bytes": 281,
    "tokens": 102,
    "fence": "rust",
    "content": "pub struct Integrator {\n    pub drag: f32,\n}\n\nimpl Integrator {\n    pub fn advance(&self, pos: f32, vel: f32, dt: f32) -> f32 {\n        // TODO: add adaptive sub-stepping for high-velocity bodies\n        let damped = vel * (1.0 - self.drag * dt);\n        pos + damped * dt\n    }\n}",
    "skeleton": "pub struct Integrator {\n    pub drag: f32,\n}\n\nimpl Integrator {\n    pub fn advance(&self, pos: f32, vel: f32, dt: f32) -> f32 { /* ... */ }\n}"
  },
  {
    "path": "src/vec.mojo",
    "language": "mojo",
    "role": "code",
    "lines": 12,
    "bytes": 285,
    "tokens": 111,
    "fence": "mojo",
    "content": "\"\"\"3D vector math helpers in Mojo 1.3.\"\"\"\n\ncomptime EPSILON: Float32 = 1e-6\n\n@fieldwise_init\nstruct Vec3(Copyable, Movable):\n    var x: Float32\n    var y: Float32\n    var z: Float32\n\n    fn length_sq(self) -> Float32:\n        return self.x * self.x + self.y * self.y + self.z * self.z",
    "skeleton": "\"\"\"3D vector math helpers in Mojo 1.3.\"\"\"\n\ncomptime EPSILON: Float32 = 1e-6\n\n@fieldwise_init\nstruct Vec3(Copyable, Movable):\n    var x: Float32\n    var y: Float32\n    var z: Float32\n\n    fn length_sq(self) -> Float32:\n        ..."
  },
  {
    "path": "tests/math_test.rs",
    "language": "rust",
    "role": "test",
    "lines": 4,
    "bytes": 81,
    "tokens": 42,
    "fence": "rust",
    "content": "#[test]\nfn clamp_bounds_hold() {\n    assert_eq!(1.5_f32.clamp(0.0, 1.0), 1.0);\n}",
    "skeleton": "#[test]\nfn clamp_bounds_hold() { /* ... */ }"
  },
  {
    "path": "tests/test_kernel.py",
    "language": "python",
    "role": "test",
    "lines": 6,
    "bytes": 207,
    "tokens": 77,
    "fence": "python",
    "content": "from scripts.gen_assets import build_manifest\n\n\ndef test_manifest_ordering() -> None:\n    manifest = build_manifest([\"pbr.slang\", \"post.glsl\"])\n    assert list(manifest.keys()) == [\"pbr.slang\", \"post.glsl\"]",
    "skeleton": "from scripts.gen_assets import build_manifest\n\n\ndef test_manifest_ordering() -> None:\n    ..."
  },
  {
    "path": "web/client.ts",
    "language": "typescript",
    "role": "code",
    "lines": 9,
    "bytes": 275,
    "tokens": 110,
    "fence": "typescript",
    "content": "export interface FrameSample {\n  readonly frameIndex: number;\n  readonly gpuMs: number;\n}\n\nexport function averageGpuMs(samples: readonly FrameSample[]): number {\n  if (samples.length === 0) return 0;\n  return samples.reduce((acc, s) => acc + s.gpuMs, 0) / samples.length;\n}",
    "skeleton": "export interface FrameSample {\n  readonly frameIndex: number;\n  readonly gpuMs: number;\n}\n\nexport function averageGpuMs(samples: readonly FrameSample[]): number { /* ... */ }"
  }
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
            "name": "bael_overview",
            "description": "Compact repository overview (~400 tokens): git branch/dirty state, file/line/token totals, language and role breakdown, top directories, presets, and largest files.",
            "inputSchema": {
                  "type": "object",
                  "required": [
                        "path"
                  ]
            }
      },
      {
            "name": "bael_tree",
            "description": "Deterministic Unicode directory tree filtered by optional depth and file roles, annotated with line counts and role tags.",
            "inputSchema": {
                  "type": "object",
                  "required": [
                        "path"
                  ]
            }
      },
      {
            "name": "bael_stats",
            "description": "Detailed repository x-ray: breakdown by language, engineering role, directory rollup tree, and hotspot files exceeding a line threshold.",
            "inputSchema": {
                  "type": "object",
                  "required": [
                        "path"
                  ]
            }
      },
      {
            "name": "bael_pack",
            "description": "Export deterministic Markdown context (`full`, `skeleton`, `tree`, or `diff`) with path/glob/role/preset filtering and strict token budget enforcement.",
            "inputSchema": {
                  "type": "object",
                  "required": [
                        "path"
                  ]
            }
      },
      {
            "name": "bael_outline",
            "description": "Extract a structural symbol outline (functions, methods, structs, traits, shaders, headings) with signatures, visibility, and 1-based line ranges.",
            "inputSchema": {
                  "type": "object",
                  "required": [
                        "path",
                        "file"
                  ]
            }
      },
      {
            "name": "bael_slice",
            "description": "Slice exact 1-based line-numbered source code for a named or qualified symbol from a file without reading the entire file.",
            "inputSchema": {
                  "type": "object",
                  "required": [
                        "path",
                        "file",
                        "symbol"
                  ]
            }
      },
      {
            "name": "bael_graph",
            "description": "Build the intra-repository dependency graph across Mojo, Rust, C/C++, Shaders, Python, and TS/JS with Tarjan cycle detection and orphan analysis.",
            "inputSchema": {
                  "type": "object",
                  "required": [
                        "path"
                  ]
            }
      },
      {
            "name": "bael_impact",
            "description": "Compute reverse-dependency blast radius for a target file: direct dependents, transitive dependents, affected tests, and hop depths.",
            "inputSchema": {
                  "type": "object",
                  "required": [
                        "path",
                        "target"
                  ]
            }
      },
      {
            "name": "bael_audit",
            "description": "Run engineering quality audit (file length hotspots, oversized functions, dependency cycles, architectural layer violations, and TODO/FIXME markers).",
            "inputSchema": {
                  "type": "object",
                  "required": [
                        "path"
                  ]
            }
      },
      {
            "name": "bael_git_status",
            "description": "Inspect Git branch, HEAD SHA, ahead/behind counts, staged/modified/untracked files, and origin remote URL.",
            "inputSchema": {
                  "type": "object",
                  "required": [
                        "path"
                  ]
            }
      },
      {
            "name": "bael_gh_status",
            "description": "Fetch open GitHub pull requests, open issues, and recent GitHub Actions workflow runs via `gh`.",
            "inputSchema": {
                  "type": "object",
                  "required": [
                        "path"
                  ]
            }
      },
      {
            "name": "bael_ci_failures",
            "description": "Surgically extract compiler, test, and lint failure blocks from a failed GitHub Actions CI run log (90-98% noise reduction).",
            "inputSchema": {
                  "type": "object",
                  "required": [
                        "path"
                  ]
            }
      },
      {
            "name": "bael_memory_query",
            "description": "Search shared repository agent memory (.bael/memory/) with BM25 field weighting and path-prefix boosting.",
            "inputSchema": {
                  "type": "object",
                  "required": [
                        "path",
                        "query"
                  ]
            }
      },
      {
            "name": "bael_memory_add",
            "description": "Persist a new shared repository memory entry (decision, invariant, pitfall, or note) in .bael/memory/<id>.md.",
            "inputSchema": {
                  "type": "object",
                  "required": [
                        "path",
                        "title",
                        "kind",
                        "body"
                  ]
            }
      }
],
  };
}
