use std::fs;
use std::path::PathBuf;

use bael_memory::{
    add_entry, delete_entry, list_entries, list_project_docs, query_memory, read_project_doc,
};
use bael_model::{BaelError, MemoryId, MemoryKind, NewMemoryEntry, RepoPath};
use tempfile::TempDir;

fn fixture_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("tests/fixtures/sample_polyglot")
}

#[test]
fn memory_roundtrip_ranking_path_boost_and_delete() -> Result<(), Box<dyn std::error::Error>> {
    let dir = TempDir::new()?;
    let root = dir.path();

    // Empty repo starts with zero entries.
    assert!(list_entries(root, None, None)?.is_empty());

    // Entry 1: mentions vulkan only in body, scoped to docs.
    let e_body = add_entry(
        root,
        NewMemoryEntry {
            id: Some(MemoryId::parse("general-rendering-notes")?),
            title: "Rendering pipeline overview".to_owned(),
            kind: MemoryKind::Note,
            tags: vec!["rendering".to_owned()],
            paths: vec![RepoPath::parse("docs/rendering.md")?],
            author: Some("calin".to_owned()),
            body: "Mentions vulkan descriptor pools briefly in passing.".to_owned(),
        },
    )?;

    // Entry 2: mentions vulkan in title & tags, scoped to shaders.
    let e_title = add_entry(
        root,
        NewMemoryEntry {
            id: None, // auto-slugified
            title: "Vulkan bindless descriptor invariant".to_owned(),
            kind: MemoryKind::Invariant,
            tags: vec!["vulkan".to_owned(), "shaders".to_owned()],
            paths: vec![RepoPath::parse("shaders/pbr.slang")?],
            author: Some("agent".to_owned()),
            body: "All PBR material samplers must stay inside descriptor set 0.".to_owned(),
        },
    )?;
    assert_eq!(e_title.id.as_str(), "vulkan-bindless-descriptor-invariant");

    // Entry 3: pitfall scoped to src/physics.
    let e_pitfall = add_entry(
        root,
        NewMemoryEntry {
            id: Some(MemoryId::parse("physics-nan-guard")?),
            title: "Guard zero-mass inertia tensors".to_owned(),
            kind: MemoryKind::Pitfall,
            tags: vec!["physics".to_owned(), "mojo".to_owned()],
            paths: vec![RepoPath::parse("src/physics")?],
            author: None,
            body: "Vulkan debug overlay hides NaN transforms when inverse mass is zero.".to_owned(),
        },
    )?;

    // Verify TOML frontmatter file exists and list filters work.
    let stored_raw =
        fs::read_to_string(root.join(".bael/memory/vulkan-bindless-descriptor-invariant.md"))?;
    assert!(stored_raw.starts_with("+++\n"));
    assert!(stored_raw.contains("kind = \"invariant\""));

    assert_eq!(list_entries(root, None, None)?.len(), 3);
    assert_eq!(
        list_entries(root, Some(MemoryKind::Pitfall), None)?.len(),
        1
    );
    assert_eq!(list_entries(root, None, Some("SHADERS"))?.len(), 1);

    // Query without path boost: title (3x) + tag (2.5x) beats body-only (1x).
    let hits = query_memory(root, "vulkan descriptor", None, &[], 5)?;
    assert!(hits.len() >= 2);
    assert_eq!(hits[0].entry.id, e_title.id);
    assert!(!hits[0].path_boosted);

    // Query with path boost targeting `src/physics/solver.mojo` boosts `src/physics` entry to #1!
    let boosted_hits = query_memory(
        root,
        "vulkan",
        None,
        &[RepoPath::parse("src/physics/solver.mojo")?],
        5,
    )?;
    assert_eq!(boosted_hits[0].entry.id, e_pitfall.id);
    assert!(boosted_hits[0].path_boosted);

    // Delete entry and confirm removal + typed MemoryNotFound on second delete.
    delete_entry(root, &e_body.id)?;
    assert_eq!(list_entries(root, None, None)?.len(), 2);
    assert!(matches!(
        delete_entry(root, &e_body.id),
        Err(BaelError::MemoryNotFound { .. })
    ));

    Ok(())
}

#[test]
fn project_docs_discovers_fixture_and_docs_directory() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Sample polyglot fixture has README.md.
    let fixture = fixture_root();
    let fixture_docs = list_project_docs(&fixture)?;
    assert!(!fixture_docs.is_empty());
    assert_eq!(fixture_docs[0].path.as_str(), "README.md");
    assert!(fixture_docs[0].lines > 0);

    let readme = read_project_doc(&fixture, &RepoPath::parse("README.md")?)?;
    assert_eq!(readme.summary.path.as_str(), "README.md");
    assert!(!readme.content.is_empty());

    // 2. Temp workspace with root docs and docs/*.md verifies canonical ordering & headings.
    let dir = TempDir::new()?;
    let root = dir.path();
    fs::write(
        root.join("README.md"),
        "# Demo App\n\n## Overview\n\nHello\n",
    )?;
    fs::write(root.join("AGENTS.md"), "# Agent Rules\n\n## Lints\n")?;
    fs::create_dir_all(root.join("docs"))?;
    fs::write(
        root.join("docs/ARCHITECTURE.md"),
        "# Architecture\n\n```md\n# Fake Heading Inside Fence\n```\n\n## DAG\n",
    )?;
    fs::write(root.join("docs/TESTING.md"), "# Testing\n")?;

    let docs = list_project_docs(root)?;
    let paths: Vec<&str> = docs.iter().map(|d| d.path.as_str()).collect();
    assert_eq!(
        paths,
        vec![
            "README.md",
            "AGENTS.md",
            "docs/ARCHITECTURE.md",
            "docs/TESTING.md"
        ]
    );
    assert_eq!(docs[0].title, "Demo App");
    assert_eq!(docs[2].headings, vec!["Architecture", "DAG"]);

    Ok(())
}
