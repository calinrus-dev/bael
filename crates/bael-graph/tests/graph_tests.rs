use std::fs;

use bael_graph::{build_graph, impact};
use bael_model::RepoPath;
use bael_scan::scan_repo;
use tempfile::TempDir;

#[test]
fn resolves_polyglot_imports_detects_cycles_orphans_and_blast_radius()
-> Result<(), Box<dyn std::error::Error>> {
    let temp = TempDir::new()?;
    let root = temp.path();

    fs::create_dir_all(root.join("packages/math"))?;
    fs::create_dir_all(root.join("packages/physics"))?;
    fs::create_dir_all(root.join("pal"))?;
    fs::create_dir_all(root.join("src"))?;
    fs::create_dir_all(root.join("tests"))?;

    // Mojo package imports + relative import
    fs::write(
        root.join("packages/math/vec.mojo"),
        "struct Vec3:\n    var x: Float32\n",
    )?;
    fs::write(
        root.join("packages/physics/types.mojo"),
        "struct Body:\n    var id: Int\n",
    )?;
    fs::write(
        root.join("packages/physics/world.mojo"),
        "from math.vec import Vec3\nfrom .types import Body\n",
    )?;
    fs::write(
        root.join("tests/test_world.mojo"),
        "from physics.world import Body\n",
    )?;

    // C header -> reload header -> source chain
    fs::write(root.join("pal/watcher.h"), "void watch_init(void);\n")?;
    fs::write(
        root.join("pal/reload.h"),
        "#include \"watcher.h\"\nvoid reload_tick(void);\n",
    )?;
    fs::write(
        root.join("pal/reload.c"),
        "#include \"reload.h\"\nvoid reload_tick(void) {}\n",
    )?;

    // Rust cycle: a.rs <-> b.rs + orphan unused.rs + entrypoint main.rs
    fs::write(root.join("src/main.rs"), "mod a;\nmod b;\nfn main() {}\n")?;
    fs::write(
        root.join("src/a.rs"),
        "use crate::b::bar;\npub fn foo() { bar(); }\n",
    )?;
    fs::write(
        root.join("src/b.rs"),
        "use crate::a::foo;\npub fn bar() { foo(); }\n",
    )?;
    fs::write(root.join("src/unused.rs"), "pub fn lonely() {}\n")?;

    let scan = scan_repo(root)?;
    let graph = build_graph(root, &scan)?;

    // Verify Mojo and C edges
    assert!(graph.edges.iter().any(|e| {
        e.from.as_str() == "packages/physics/world.mojo"
            && e.to.as_str() == "packages/math/vec.mojo"
    }));
    assert!(graph.edges.iter().any(|e| {
        e.from.as_str() == "packages/physics/world.mojo"
            && e.to.as_str() == "packages/physics/types.mojo"
    }));
    assert!(
        graph
            .edges
            .iter()
            .any(|e| { e.from.as_str() == "pal/reload.h" && e.to.as_str() == "pal/watcher.h" })
    );
    assert!(
        graph
            .edges
            .iter()
            .any(|e| { e.from.as_str() == "pal/reload.c" && e.to.as_str() == "pal/reload.h" })
    );

    // Tarjan cycle detection
    assert_eq!(graph.cycles.len(), 1);
    let cycle_paths: Vec<&str> = graph.cycles[0].iter().map(RepoPath::as_str).collect();
    assert_eq!(cycle_paths, vec!["src/a.rs", "src/b.rs"]);

    // Orphan detection includes unused.rs but excludes main.rs and tests
    let orphan_strs: Vec<&str> = graph.orphans.iter().map(RepoPath::as_str).collect();
    assert!(orphan_strs.contains(&"src/unused.rs"));
    assert!(!orphan_strs.contains(&"src/main.rs"));
    assert!(!orphan_strs.contains(&"tests/test_world.mojo"));

    // Blast radius for pal/watcher.h: direct = reload.h, transitive = reload.c
    let report = impact(&graph, &RepoPath::parse("pal/watcher.h")?, None)?;
    assert_eq!(
        report.direct_dependents,
        vec![RepoPath::parse("pal/reload.h")?]
    );
    assert_eq!(
        report.transitive_dependents,
        vec![RepoPath::parse("pal/reload.c")?]
    );
    assert_eq!(report.total_affected, 2);

    // Blast radius for packages/math/vec.mojo includes affected_tests cleanly
    let mojo_impact = impact(&graph, &RepoPath::parse("packages/math/vec.mojo")?, None)?;
    assert_eq!(
        mojo_impact.direct_dependents,
        vec![RepoPath::parse("packages/physics/world.mojo")?]
    );
    assert_eq!(
        mojo_impact.affected_tests,
        vec![RepoPath::parse("tests/test_world.mojo")?]
    );

    // Max depth 1 stops before transitive reload.c
    let shallow = impact(&graph, &RepoPath::parse("pal/watcher.h")?, Some(1))?;
    assert_eq!(shallow.total_affected, 1);
    assert!(shallow.transitive_dependents.is_empty());
    Ok(())
}
