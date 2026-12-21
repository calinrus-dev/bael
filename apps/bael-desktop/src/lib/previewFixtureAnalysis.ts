// Authentic Phase 2 graph and audit payloads captured from `bael` CLI on `tests/fixtures/sample_polyglot`.
import type { AuditReport, DependencyGraph } from "./types";

export const FIXTURE_GRAPH: DependencyGraph = {
  "root": "tests/fixtures/sample_polyglot",
  "nodes": [
    {
      "path": ".bael/config.toml",
      "language": "toml",
      "role": "config",
      "in_degree": 0,
      "out_degree": 0
    },
    {
      "path": ".bael/rules.toml",
      "language": "toml",
      "role": "config",
      "in_degree": 0,
      "out_degree": 0
    },
    {
      "path": ".gitignore",
      "language": "other",
      "role": "config",
      "in_degree": 0,
      "out_degree": 0
    },
    {
      "path": "Cargo.toml",
      "language": "toml",
      "role": "config",
      "in_degree": 0,
      "out_degree": 0
    },
    {
      "path": "README.md",
      "language": "markdown",
      "role": "doc",
      "in_degree": 0,
      "out_degree": 0
    },
    {
      "path": "packages/core/physics.mojo",
      "language": "mojo",
      "role": "code",
      "in_degree": 0,
      "out_degree": 1
    },
    {
      "path": "runtime/host.mojo",
      "language": "mojo",
      "role": "code",
      "in_degree": 1,
      "out_degree": 0
    },
    {
      "path": "scripts/gen_assets.py",
      "language": "python",
      "role": "script",
      "in_degree": 1,
      "out_degree": 0
    },
    {
      "path": "shaders/common.slang",
      "language": "slang",
      "role": "shader",
      "in_degree": 1,
      "out_degree": 0
    },
    {
      "path": "shaders/pbr.slang",
      "language": "slang",
      "role": "shader",
      "in_degree": 0,
      "out_degree": 1
    },
    {
      "path": "shaders/post.glsl",
      "language": "glsl",
      "role": "shader",
      "in_degree": 0,
      "out_degree": 0
    },
    {
      "path": "src/kernel.mojo",
      "language": "mojo",
      "role": "code",
      "in_degree": 0,
      "out_degree": 1
    },
    {
      "path": "src/main.rs",
      "language": "rust",
      "role": "code",
      "in_degree": 0,
      "out_degree": 1
    },
    {
      "path": "src/math.c",
      "language": "c",
      "role": "code",
      "in_degree": 0,
      "out_degree": 1
    },
    {
      "path": "src/math.h",
      "language": "c",
      "role": "code",
      "in_degree": 1,
      "out_degree": 0
    },
    {
      "path": "src/sim.rs",
      "language": "rust",
      "role": "code",
      "in_degree": 1,
      "out_degree": 0
    },
    {
      "path": "src/vec.mojo",
      "language": "mojo",
      "role": "code",
      "in_degree": 1,
      "out_degree": 0
    },
    {
      "path": "tests/math_test.rs",
      "language": "rust",
      "role": "test",
      "in_degree": 0,
      "out_degree": 0
    },
    {
      "path": "tests/test_kernel.py",
      "language": "python",
      "role": "test",
      "in_degree": 0,
      "out_degree": 1
    },
    {
      "path": "web/client.ts",
      "language": "typescript",
      "role": "code",
      "in_degree": 0,
      "out_degree": 0
    }
  ],
  "edges": [
    {
      "from": "packages/core/physics.mojo",
      "to": "runtime/host.mojo",
      "line": 2,
      "specifier": "runtime.host"
    },
    {
      "from": "shaders/pbr.slang",
      "to": "shaders/common.slang",
      "line": 1,
      "specifier": "common.slang"
    },
    {
      "from": "src/kernel.mojo",
      "to": "src/vec.mojo",
      "line": 2,
      "specifier": ".vec"
    },
    {
      "from": "src/main.rs",
      "to": "src/sim.rs",
      "line": 3,
      "specifier": "crate::sim::Integrator"
    },
    {
      "from": "src/math.c",
      "to": "src/math.h",
      "line": 1,
      "specifier": "math.h"
    },
    {
      "from": "tests/test_kernel.py",
      "to": "scripts/gen_assets.py",
      "line": 1,
      "specifier": "scripts.gen_assets"
    }
  ],
  "cycles": [],
  "orphans": [
    "packages/core/physics.mojo",
    "shaders/pbr.slang",
    "shaders/post.glsl",
    "src/kernel.mojo",
    "src/math.c",
    "web/client.ts"
  ]
};

export const FIXTURE_AUDIT: AuditReport = {
  "root": "tests/fixtures/sample_polyglot",
  "rules_source": ".bael/rules.toml",
  "summary": {
    "total": 2,
    "errors": 1,
    "warnings": 0,
    "info": 1,
    "files_scanned": 20,
    "cycles_found": 0
  },
  "findings": [
    {
      "severity": "error",
      "rule": "layer-violation",
      "path": "packages/core/physics.mojo",
      "line": 2,
      "symbol": null,
      "message": "forbidden import `runtime/host.mojo` (packages/** -> runtime/**): packages must remain freestanding and never import runtime"
    },
    {
      "severity": "info",
      "rule": "todo-marker",
      "path": "src/sim.rs",
      "line": 7,
      "symbol": null,
      "message": "TODO: TODO: add adaptive sub-stepping for high-velocity bodies"
    }
  ]
};
