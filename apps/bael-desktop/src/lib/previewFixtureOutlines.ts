// Authentic Phase 2 AST outlines captured from `bael outline` on `tests/fixtures/sample_polyglot`.
import type { FileOutline } from "./types";

export const FIXTURE_OUTLINES: Record<string, FileOutline> = {
  ".bael/config.toml": {
    "path": ".bael/config.toml",
    "language": "toml",
    "total_lines": 17,
    "symbols": []
  },
  ".bael/rules.toml": {
    "path": ".bael/rules.toml",
    "language": "toml",
    "total_lines": 8,
    "symbols": []
  },
  ".gitignore": {
    "path": ".gitignore",
    "language": "other",
    "total_lines": 4,
    "symbols": []
  },
  "Cargo.toml": {
    "path": "Cargo.toml",
    "language": "toml",
    "total_lines": 4,
    "symbols": []
  },
  "README.md": {
    "path": "README.md",
    "language": "markdown",
    "total_lines": 11,
    "symbols": [
      {
        "name": "Sample Polyglot Fixture",
        "qualified_name": "Sample Polyglot Fixture",
        "kind": "heading",
        "signature": "# Sample Polyglot Fixture",
        "range": {
          "start": 1,
          "end": 11
        },
        "visibility": "public"
      },
      {
        "name": "Layout",
        "qualified_name": "Sample Polyglot Fixture > Layout",
        "kind": "heading",
        "signature": "## Layout",
        "range": {
          "start": 5,
          "end": 11
        },
        "visibility": "public"
      }
    ]
  },
  "packages/core/physics.mojo": {
    "path": "packages/core/physics.mojo",
    "language": "mojo",
    "total_lines": 6,
    "symbols": [
      {
        "name": "step_world",
        "qualified_name": "step_world",
        "kind": "function",
        "signature": "fn step_world(dt: Float32) -> Float32",
        "range": {
          "start": 4,
          "end": 6
        },
        "visibility": "public"
      }
    ]
  },
  "runtime/host.mojo": {
    "path": "runtime/host.mojo",
    "language": "mojo",
    "total_lines": 4,
    "symbols": [
      {
        "name": "host_clock",
        "qualified_name": "host_clock",
        "kind": "function",
        "signature": "fn host_clock() -> Float32",
        "range": {
          "start": 3,
          "end": 4
        },
        "visibility": "public"
      }
    ]
  },
  "scripts/gen_assets.py": {
    "path": "scripts/gen_assets.py",
    "language": "python",
    "total_lines": 5,
    "symbols": [
      {
        "name": "build_manifest",
        "qualified_name": "build_manifest",
        "kind": "function",
        "signature": "def build_manifest(items: list[str]) -> dict[str, int]",
        "range": {
          "start": 4,
          "end": 5
        },
        "visibility": "public"
      }
    ]
  },
  "shaders/common.slang": {
    "path": "shaders/common.slang",
    "language": "slang",
    "total_lines": 9,
    "symbols": [
      {
        "name": "SurfaceInput",
        "qualified_name": "SurfaceInput",
        "kind": "struct",
        "signature": "struct SurfaceInput",
        "range": {
          "start": 1,
          "end": 4
        },
        "visibility": "public"
      },
      {
        "name": "safeNormalize",
        "qualified_name": "safeNormalize",
        "kind": "function",
        "signature": "float3 safeNormalize(float3 v)",
        "range": {
          "start": 6,
          "end": 9
        },
        "visibility": "public"
      }
    ]
  },
  "shaders/pbr.slang": {
    "path": "shaders/pbr.slang",
    "language": "slang",
    "total_lines": 8,
    "symbols": [
      {
        "name": "pbrMain",
        "qualified_name": "pbrMain",
        "kind": "shader_entry",
        "signature": "[shader(\"fragment\")] float4 pbrMain(SurfaceInput input) : SV_Target",
        "range": {
          "start": 3,
          "end": 8
        },
        "visibility": "public"
      }
    ]
  },
  "shaders/post.glsl": {
    "path": "shaders/post.glsl",
    "language": "glsl",
    "total_lines": 8,
    "symbols": [
      {
        "name": "main",
        "qualified_name": "main",
        "kind": "shader_entry",
        "signature": "void main()",
        "range": {
          "start": 6,
          "end": 8
        },
        "visibility": "public"
      }
    ]
  },
  "src/kernel.mojo": {
    "path": "src/kernel.mojo",
    "language": "mojo",
    "total_lines": 15,
    "symbols": [
      {
        "name": "KernelState",
        "qualified_name": "KernelState",
        "kind": "struct",
        "signature": "struct KernelState",
        "range": {
          "start": 4,
          "end": 9
        },
        "visibility": "public"
      },
      {
        "name": "apply_damping",
        "qualified_name": "KernelState.apply_damping",
        "kind": "method",
        "signature": "fn apply_damping(self, v: Vec3) -> Vec3",
        "range": {
          "start": 7,
          "end": 9
        },
        "visibility": "public"
      },
      {
        "name": "dot_product",
        "qualified_name": "dot_product",
        "kind": "function",
        "signature": "fn dot_product(a: Vec3, b: Vec3) -> Float32",
        "range": {
          "start": 11,
          "end": 15
        },
        "visibility": "public"
      }
    ]
  },
  "src/main.rs": {
    "path": "src/main.rs",
    "language": "rust",
    "total_lines": 13,
    "symbols": [
      {
        "name": "sim",
        "qualified_name": "sim",
        "kind": "module",
        "signature": "mod sim",
        "range": {
          "start": 1,
          "end": 1
        },
        "visibility": "private"
      },
      {
        "name": "integrate_step",
        "qualified_name": "integrate_step",
        "kind": "function",
        "signature": "pub fn integrate_step(pos: f32, vel: f32, dt: f32) -> f32",
        "range": {
          "start": 5,
          "end": 8
        },
        "visibility": "public"
      },
      {
        "name": "main",
        "qualified_name": "main",
        "kind": "function",
        "signature": "fn main()",
        "range": {
          "start": 10,
          "end": 13
        },
        "visibility": "private"
      }
    ]
  },
  "src/math.c": {
    "path": "src/math.c",
    "language": "c",
    "total_lines": 11,
    "symbols": [
      {
        "name": "clamp_f32",
        "qualified_name": "clamp_f32",
        "kind": "function",
        "signature": "float clamp_f32(float v, float lo, float hi)",
        "range": {
          "start": 3,
          "end": 11
        },
        "visibility": "public"
      }
    ]
  },
  "src/math.h": {
    "path": "src/math.h",
    "language": "c",
    "total_lines": 6,
    "symbols": [
      {
        "name": "clamp_f32",
        "qualified_name": "clamp_f32",
        "kind": "function",
        "signature": "float clamp_f32(float v, float lo, float hi)",
        "range": {
          "start": 4,
          "end": 4
        },
        "visibility": "public"
      }
    ]
  },
  "src/sim.rs": {
    "path": "src/sim.rs",
    "language": "rust",
    "total_lines": 11,
    "symbols": [
      {
        "name": "Integrator",
        "qualified_name": "Integrator",
        "kind": "struct",
        "signature": "pub struct Integrator",
        "range": {
          "start": 1,
          "end": 3
        },
        "visibility": "public"
      },
      {
        "name": "advance",
        "qualified_name": "Integrator::advance",
        "kind": "method",
        "signature": "pub fn advance(&self, pos: f32, vel: f32, dt: f32) -> f32",
        "range": {
          "start": 6,
          "end": 10
        },
        "visibility": "public"
      }
    ]
  },
  "src/vec.mojo": {
    "path": "src/vec.mojo",
    "language": "mojo",
    "total_lines": 12,
    "symbols": [
      {
        "name": "EPSILON",
        "qualified_name": "EPSILON",
        "kind": "constant",
        "signature": "comptime EPSILON: Float32 = 1e-6",
        "range": {
          "start": 3,
          "end": 3
        },
        "visibility": "public"
      },
      {
        "name": "Vec3",
        "qualified_name": "Vec3",
        "kind": "struct",
        "signature": "struct Vec3(Copyable, Movable)",
        "range": {
          "start": 5,
          "end": 12
        },
        "visibility": "public"
      },
      {
        "name": "length_sq",
        "qualified_name": "Vec3.length_sq",
        "kind": "method",
        "signature": "fn length_sq(self) -> Float32",
        "range": {
          "start": 11,
          "end": 12
        },
        "visibility": "public"
      }
    ]
  },
  "tests/math_test.rs": {
    "path": "tests/math_test.rs",
    "language": "rust",
    "total_lines": 4,
    "symbols": [
      {
        "name": "clamp_bounds_hold",
        "qualified_name": "clamp_bounds_hold",
        "kind": "function",
        "signature": "fn clamp_bounds_hold()",
        "range": {
          "start": 2,
          "end": 4
        },
        "visibility": "private"
      }
    ]
  },
  "tests/test_kernel.py": {
    "path": "tests/test_kernel.py",
    "language": "python",
    "total_lines": 6,
    "symbols": [
      {
        "name": "test_manifest_ordering",
        "qualified_name": "test_manifest_ordering",
        "kind": "function",
        "signature": "def test_manifest_ordering() -> None",
        "range": {
          "start": 4,
          "end": 6
        },
        "visibility": "public"
      }
    ]
  },
  "web/client.ts": {
    "path": "web/client.ts",
    "language": "typescript",
    "total_lines": 9,
    "symbols": [
      {
        "name": "FrameSample",
        "qualified_name": "FrameSample",
        "kind": "interface",
        "signature": "interface FrameSample",
        "range": {
          "start": 1,
          "end": 4
        },
        "visibility": "public"
      },
      {
        "name": "averageGpuMs",
        "qualified_name": "averageGpuMs",
        "kind": "function",
        "signature": "function averageGpuMs(samples: readonly FrameSample[]): number",
        "range": {
          "start": 6,
          "end": 9
        },
        "visibility": "public"
      }
    ]
  }
};
