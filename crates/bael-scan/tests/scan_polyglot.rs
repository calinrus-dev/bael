use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use bael_model::{FileRole, Language};
use bael_scan::{build_stats, estimate_tokens, scan_repo};
use proptest::prelude::*;
use tempfile::TempDir;

fn fixture_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("tests/fixtures/sample_polyglot")
}

#[test]
fn scans_polyglot_fixture_and_classifies_languages_and_roles()
-> Result<(), Box<dyn std::error::Error>> {
    let scan = scan_repo(&fixture_root())?;

    // Entries must be strictly sorted by normalized RepoPath.
    for pair in scan.entries.windows(2) {
        assert!(
            pair[0].path < pair[1].path,
            "expected deterministic sort order: {} < {}",
            pair[0].path,
            pair[1].path
        );
    }

    let by_path: BTreeMap<&str, (Language, FileRole, usize)> = scan
        .entries
        .iter()
        .map(|e| (e.path.as_str(), (e.language, e.role, e.lines)))
        .collect();

    assert_eq!(
        by_path.get("src/kernel.mojo").map(|v| (v.0, v.1)),
        Some((Language::Mojo, FileRole::Code))
    );
    assert_eq!(
        by_path.get("src/main.rs").map(|v| (v.0, v.1)),
        Some((Language::Rust, FileRole::Code))
    );
    assert_eq!(
        by_path.get("src/math.c").map(|v| (v.0, v.1)),
        Some((Language::C, FileRole::Code))
    );
    assert_eq!(
        by_path.get("src/math.h").map(|v| (v.0, v.1)),
        Some((Language::C, FileRole::Code))
    );
    assert_eq!(
        by_path.get("shaders/pbr.slang").map(|v| (v.0, v.1)),
        Some((Language::Slang, FileRole::Shader))
    );
    assert_eq!(
        by_path.get("shaders/post.glsl").map(|v| (v.0, v.1)),
        Some((Language::Glsl, FileRole::Shader))
    );
    assert_eq!(
        by_path.get("scripts/gen_assets.py").map(|v| (v.0, v.1)),
        Some((Language::Python, FileRole::Script))
    );
    assert_eq!(
        by_path.get("web/client.ts").map(|v| (v.0, v.1)),
        Some((Language::TypeScript, FileRole::Code))
    );
    assert_eq!(
        by_path.get("tests/math_test.rs").map(|v| (v.0, v.1)),
        Some((Language::Rust, FileRole::Test))
    );
    assert_eq!(
        by_path.get("tests/test_kernel.py").map(|v| (v.0, v.1)),
        Some((Language::Python, FileRole::Test))
    );
    assert_eq!(
        by_path.get("README.md").map(|v| (v.0, v.1)),
        Some((Language::Markdown, FileRole::Doc))
    );
    assert_eq!(
        by_path.get("Cargo.toml").map(|v| (v.0, v.1)),
        Some((Language::Toml, FileRole::Config))
    );
    assert_eq!(
        by_path.get(".gitignore").map(|v| (v.0, v.1)),
        Some((Language::Other, FileRole::Config))
    );

    let stats = build_stats(&scan, 5, 10);
    assert_eq!(stats.total_files, scan.entries.len());
    assert!(stats.total_lines > 50);
    assert!(stats.total_tokens > 100);
    assert!(!stats.hotspots.is_empty());
    assert!(stats.hotspots.iter().any(|h| h.exceeds_threshold));
    assert!(stats.tree.children.iter().any(|d| d.path == "src"));
    assert!(stats.tree.children.iter().any(|d| d.path == "shaders"));
    Ok(())
}

#[test]
fn respects_gitignore_and_skips_binary_and_local_cache() -> Result<(), Box<dyn std::error::Error>> {
    let temp = TempDir::new()?;
    let root = temp.path();

    fs::write(root.join(".gitignore"), "build/\n*.tmp\n")?;
    fs::create_dir_all(root.join("src"))?;
    fs::create_dir_all(root.join("build"))?;
    fs::create_dir_all(root.join(".bael/local"))?;
    fs::write(root.join("src/lib.rs"), "pub fn ok() -> bool { true }\n")?;
    fs::write(root.join("build/artifact.c"), "int ignored = 1;\n")?;
    fs::write(root.join("scratch.tmp"), "ignored temp\n")?;
    fs::write(root.join(".bael/local/cache.bin"), [0u8, 1, 2, 3])?;
    fs::write(root.join("src/texture.bin"), [0u8, 0, 255, 128])?;

    let scan = scan_repo(root)?;
    let paths: Vec<&str> = scan.entries.iter().map(|e| e.path.as_str()).collect();

    assert!(paths.contains(&"src/lib.rs"));
    assert!(paths.contains(&".gitignore"));
    assert!(!paths.contains(&"build/artifact.c"));
    assert!(!paths.contains(&"scratch.tmp"));
    assert!(!paths.contains(&".bael/local/cache.bin"));

    let bin = scan
        .entries
        .iter()
        .find(|e| e.path.as_str() == "src/texture.bin")
        .ok_or("expected binary asset entry")?;
    assert_eq!(bin.role, FileRole::Asset);
    assert_eq!(bin.lines, 0);
    assert_eq!(bin.tokens, 0);
    Ok(())
}

proptest! {
    #[test]
    fn token_estimator_is_crlf_invariant_and_monotonic(
        a in "[a-zA-Z0-9_ (){};:,.\n]{1,120}",
        b in "[a-zA-Z0-9_ (){};:,.\n]{1,120}",
    ) {
        let lf = format!("{a}\n{b}");
        let crlf = lf.replace('\n', "\r\n");

        let t_lf = estimate_tokens(&lf, Language::Rust);
        let t_crlf = estimate_tokens(&crlf, Language::Rust);
        prop_assert_eq!(t_lf, t_crlf);

        let t_prefix = estimate_tokens(&a, Language::Rust);
        prop_assert!(t_lf >= t_prefix);
    }
}
