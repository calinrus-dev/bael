use bael_ast::{extract_imports, outline_file, skeleton_file, slice_symbol};
use bael_model::{ImportKind, Language, RepoPath, SymbolId, SymbolKind, Visibility};

#[test]
fn rust_outline_slice_imports_and_skeleton() -> Result<(), Box<dyn std::error::Error>> {
    let path = RepoPath::parse("src/engine.rs")?;
    let src = r#"mod physics;
use crate::math::{Vec3, dot};
use super::config::Settings;

pub struct Engine {
    pub tick_rate: f32,
}

impl Engine {
    pub fn step(&mut self, dt: f32) -> f32 {
        let scaled = dt * self.tick_rate;
        scaled + 1.0
    }
}

pub trait SimObject {
    fn update(&mut self, dt: f32);
}
"#;

    let outline = outline_file(&path, Language::Rust, src);
    let names: Vec<(&str, SymbolKind)> = outline
        .symbols
        .iter()
        .map(|s| (s.qualified_name.as_str(), s.kind))
        .collect();
    assert!(names.contains(&("Engine", SymbolKind::Struct)));
    assert!(names.contains(&("Engine::step", SymbolKind::Method)));
    assert!(names.contains(&("SimObject", SymbolKind::Trait)));
    assert!(names.contains(&("SimObject::update", SymbolKind::Method)));

    let slices = slice_symbol(
        &path,
        Language::Rust,
        src,
        &SymbolId::parse("Engine::step")?,
    )?;
    assert_eq!(slices.len(), 1);
    assert!(slices[0].code.contains("pub fn step"));
    assert!(slices[0].code.contains("scaled + 1.0"));

    let imports = extract_imports(&path, Language::Rust, src);
    assert!(
        imports
            .iter()
            .any(|i| i.specifier == "physics" && i.kind == ImportKind::RustMod)
    );
    assert!(imports.iter().any(|i| i.specifier == "crate::math::Vec3"));
    assert!(
        imports
            .iter()
            .any(|i| i.specifier == "super::config::Settings")
    );

    let skel = skeleton_file(&path, Language::Rust, src);
    assert!(skel.contains("pub struct Engine"));
    assert!(skel.contains("pub fn step(&mut self, dt: f32) -> f32 { /* ... */ }"));
    assert!(!skel.contains("scaled + 1.0"));
    Ok(())
}

#[test]
fn c_and_cpp_headers_and_sources() -> Result<(), Box<dyn std::error::Error>> {
    let h_path = RepoPath::parse("pal/watcher.h")?;
    let h_src = r#"#include <stdint.h>
#include "types.h"

typedef struct WatchEvent {
    uint32_t mask;
} WatchEvent;

int32_t watcher_poll(WatchEvent* out, uint32_t cap);
"#;
    let outline = outline_file(&h_path, Language::C, h_src);
    assert!(
        outline
            .symbols
            .iter()
            .any(|s| s.name == "WatchEvent" && s.kind == SymbolKind::Struct)
    );
    assert!(
        outline
            .symbols
            .iter()
            .any(|s| s.name == "watcher_poll" && s.kind == SymbolKind::Function)
    );

    let imports = extract_imports(&h_path, Language::C, h_src);
    assert!(
        imports
            .iter()
            .any(|i| i.specifier == "types.h" && i.kind == ImportKind::IncludeLocal)
    );
    assert!(
        imports
            .iter()
            .any(|i| i.specifier == "stdint.h" && i.kind == ImportKind::IncludeSystem)
    );

    let cpp_path = RepoPath::parse("src/render.cpp")?;
    let cpp_src = r#"#include "render.hpp"
namespace gfx {
class Pipeline {
public:
    void draw(int count) {
        int total = count * 3;
        (void)total;
    }
};
}
"#;
    let cpp_outline = outline_file(&cpp_path, Language::Cpp, cpp_src);
    assert!(
        cpp_outline
            .symbols
            .iter()
            .any(|s| s.qualified_name == "gfx::Pipeline")
    );
    assert!(
        cpp_outline
            .symbols
            .iter()
            .any(|s| s.qualified_name == "gfx::Pipeline::draw")
    );
    let skel = skeleton_file(&cpp_path, Language::Cpp, cpp_src);
    assert!(skel.contains("void draw(int count) { /* ... */ }"));
    assert!(!skel.contains("count * 3"));
    Ok(())
}

#[test]
fn mojo_1_3_outline_imports_slice_and_skeleton() -> Result<(), Box<dyn std::error::Error>> {
    let path = RepoPath::parse("packages/physics/world.mojo")?;
    let src = r#""""Physics world storage."""
from std.memory import OpaquePointer
from math.vec import Vec3f
from .types import (
    BodyDesc,
    PhysicsStats,
)

comptime MAX_BODIES: Int = 1024
alias Scalar = Float32

trait Integrator:
    fn step(mut self, dt: Scalar)

@fieldwise_init
struct PhysicsWorld(Copyable, Movable):
    var count: Int

    @staticmethod
    def empty() -> Self:
        """Create an empty world."""
        var w = Self(0)
        return w

    fn _internal_reset(mut self):
        self.count = 0
"#;

    let outline = outline_file(&path, Language::Mojo, src);
    let syms: Vec<(&str, SymbolKind, Visibility)> = outline
        .symbols
        .iter()
        .map(|s| (s.qualified_name.as_str(), s.kind, s.visibility))
        .collect();
    assert!(syms.contains(&("MAX_BODIES", SymbolKind::Constant, Visibility::Public)));
    assert!(syms.contains(&("Scalar", SymbolKind::TypeAlias, Visibility::Public)));
    assert!(syms.contains(&("Integrator", SymbolKind::Trait, Visibility::Public)));
    assert!(syms.contains(&("PhysicsWorld", SymbolKind::Struct, Visibility::Public)));
    assert!(syms.contains(&("PhysicsWorld.empty", SymbolKind::Method, Visibility::Public)));
    assert!(syms.contains(&(
        "PhysicsWorld._internal_reset",
        SymbolKind::Method,
        Visibility::Private
    )));

    let imports = extract_imports(&path, Language::Mojo, src);
    assert!(
        imports
            .iter()
            .any(|i| i.specifier == "math.vec" && i.kind == ImportKind::Module)
    );
    assert!(
        imports
            .iter()
            .any(|i| i.specifier == ".types" && i.kind == ImportKind::RelativeModule)
    );

    let slices = slice_symbol(
        &path,
        Language::Mojo,
        src,
        &SymbolId::parse("PhysicsWorld.empty")?,
    )?;
    assert_eq!(slices.len(), 1);
    assert!(slices[0].code.contains("@staticmethod"));
    assert!(slices[0].code.contains("var w = Self(0)"));

    let skel = skeleton_file(&path, Language::Mojo, src);
    assert!(skel.contains("comptime MAX_BODIES: Int = 1024"));
    assert!(skel.contains("struct PhysicsWorld(Copyable, Movable):"));
    assert!(skel.contains("def empty() -> Self:"));
    assert!(skel.contains("\"\"\"Create an empty world.\"\"\""));
    assert!(skel.contains("..."));
    assert!(!skel.contains("var w = Self(0)"));
    Ok(())
}

#[test]
fn python_and_typescript_outlines_and_skeletons() -> Result<(), Box<dyn std::error::Error>> {
    let py_path = RepoPath::parse("scripts/pipeline.py")?;
    let py_src = r#"from .utils import load_cfg
import json

MAX_RETRIES = 3

class Runner:
    def run(self, items: list[str]) -> int:
        """Execute batch."""
        total = len(items)
        return total * MAX_RETRIES
"#;
    let py_outline = outline_file(&py_path, Language::Python, py_src);
    assert!(
        py_outline
            .symbols
            .iter()
            .any(|s| s.name == "MAX_RETRIES" && s.kind == SymbolKind::Constant)
    );
    assert!(
        py_outline
            .symbols
            .iter()
            .any(|s| s.qualified_name == "Runner.run")
    );
    let py_imports = extract_imports(&py_path, Language::Python, py_src);
    assert!(
        py_imports
            .iter()
            .any(|i| i.specifier == ".utils" && i.kind == ImportKind::RelativeModule)
    );
    let py_skel = skeleton_file(&py_path, Language::Python, py_src);
    assert!(py_skel.contains("\"\"\"Execute batch.\"\"\""));
    assert!(py_skel.contains("..."));
    assert!(!py_skel.contains("total * MAX_RETRIES"));

    let ts_path = RepoPath::parse("web/metrics.ts")?;
    let ts_src = r#"import { formatMs } from './format';

export interface Sample {
    ms: number;
}

export class Tracker {
    record(s: Sample): string {
        const clamped = Math.max(0, s.ms);
        return formatMs(clamped);
    }
}

export const sumSamples = (list: Sample[]): number => {
    return list.reduce((a, b) => a + b.ms, 0);
};
"#;
    let ts_outline = outline_file(&ts_path, Language::TypeScript, ts_src);
    assert!(
        ts_outline
            .symbols
            .iter()
            .any(|s| s.name == "Sample" && s.kind == SymbolKind::Interface)
    );
    assert!(
        ts_outline
            .symbols
            .iter()
            .any(|s| s.qualified_name == "Tracker.record")
    );
    assert!(
        ts_outline
            .symbols
            .iter()
            .any(|s| s.name == "sumSamples" && s.kind == SymbolKind::Function)
    );
    let ts_imports = extract_imports(&ts_path, Language::TypeScript, ts_src);
    assert!(
        ts_imports
            .iter()
            .any(|i| i.specifier == "./format" && i.kind == ImportKind::RelativeModule)
    );
    let ts_skel = skeleton_file(&ts_path, Language::TypeScript, ts_src);
    assert!(ts_skel.contains("record(s: Sample): string { /* ... */ }"));
    assert!(!ts_skel.contains("Math.max"));
    Ok(())
}

#[test]
fn shaders_and_markdown_extract_correctly() -> Result<(), Box<dyn std::error::Error>> {
    let slang_path = RepoPath::parse("shaders/pbr.slang")?;
    let slang_src = r#"#include "common.slang"
import lighting.brdf;

cbuffer FrameData {
    float4x4 viewProj;
};

ParameterBlock<MaterialParams> gMaterial;

interface ILight {
    float3 evaluate(float3 n);
};

struct Surface {
    float3 normal;
};

[shader("fragment")]
float4 pbrMain(Surface input) : SV_Target {
    // comment with { fake braces }
    float3 n = normalize(input.normal);
    return float4(n, 1.0);
}
"#;
    let slang_outline = outline_file(&slang_path, Language::Slang, slang_src);
    assert!(
        slang_outline
            .symbols
            .iter()
            .any(|s| s.name == "FrameData" && s.kind == SymbolKind::CBuffer)
    );
    assert!(
        slang_outline
            .symbols
            .iter()
            .any(|s| s.name == "gMaterial" && s.kind == SymbolKind::ParameterBlock)
    );
    assert!(
        slang_outline
            .symbols
            .iter()
            .any(|s| s.name == "ILight" && s.kind == SymbolKind::Interface)
    );
    assert!(
        slang_outline
            .symbols
            .iter()
            .any(|s| s.name == "Surface" && s.kind == SymbolKind::Struct)
    );
    assert!(
        slang_outline
            .symbols
            .iter()
            .any(|s| s.name == "pbrMain" && s.kind == SymbolKind::ShaderEntry)
    );

    let slang_imports = extract_imports(&slang_path, Language::Slang, slang_src);
    assert!(
        slang_imports
            .iter()
            .any(|i| i.specifier == "common.slang" && i.kind == ImportKind::IncludeLocal)
    );
    assert!(
        slang_imports
            .iter()
            .any(|i| i.specifier == "lighting.brdf" && i.kind == ImportKind::Module)
    );

    let slang_skel = skeleton_file(&slang_path, Language::Slang, slang_src);
    assert!(slang_skel.contains("struct Surface"));
    assert!(slang_skel.contains("float4 pbrMain(Surface input) : SV_Target { /* ... */ }"));
    assert!(!slang_skel.contains("normalize(input.normal)"));

    let md_path = RepoPath::parse("README.md")?;
    let md_src = "# Title\n\nIntro\n\n```bash\n# not a heading\n```\n\n## Details\n\nBody\n\n### Sub\n\nText\n";
    let md_outline = outline_file(&md_path, Language::Markdown, md_src);
    let titles: Vec<&str> = md_outline
        .symbols
        .iter()
        .map(|s| s.qualified_name.as_str())
        .collect();
    assert_eq!(
        titles,
        vec!["Title", "Title > Details", "Title > Details > Sub"]
    );
    assert_eq!(md_outline.symbols[1].range.start(), 9);
    assert_eq!(md_outline.symbols[1].range.end(), 15);
    Ok(())
}
