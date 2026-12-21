use std::fs;
use std::path::PathBuf;
use std::process::Command;

use bael_model::{ExportMode, FileRole, PackRequest, PresetName, TokenBudget};
use bael_pack::pack;
use proptest::prelude::*;
use tempfile::TempDir;

fn fixture_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("tests/fixtures/sample_polyglot")
}

#[test]
fn golden_full_markdown_with_toc_and_language_fences() -> Result<(), Box<dyn std::error::Error>> {
    let mut req = PackRequest::new(fixture_root());
    req.paths = vec!["src".to_owned(), "shaders".to_owned()];
    req.include_toc = true;

    let out = pack(&req)?;
    assert!(!out.truncated);
    assert_eq!(out.total_files, 9);
    assert!(out.markdown.contains("## src/kernel.mojo\n\n```mojo"));
    assert!(out.markdown.contains("## src/main.rs\n\n```rust"));
    assert!(out.markdown.contains("## src/math.c\n\n```c"));
    assert!(out.markdown.contains("## shaders/common.slang\n\n```slang"));
    assert!(out.markdown.contains("## shaders/pbr.slang\n\n```slang"));
    assert!(out.markdown.contains("## shaders/post.glsl\n\n```glsl"));

    insta::assert_snapshot!("full_src_and_shaders_toc", out.markdown);
    Ok(())
}

#[cfg(feature = "ast-skeleton")]
#[test]
fn golden_skeleton_reduces_tokens_vs_full() -> Result<(), Box<dyn std::error::Error>> {
    let mut full_req = PackRequest::new(fixture_root());
    full_req.paths = vec!["src".to_owned(), "shaders".to_owned()];
    let full_out = pack(&full_req)?;

    let mut skel_req = PackRequest::new(fixture_root());
    skel_req.paths = vec!["src".to_owned(), "shaders".to_owned()];
    skel_req.mode = ExportMode::Skeleton;
    skel_req.include_toc = true;
    let skel_out = pack(&skel_req)?;

    assert_eq!(skel_out.mode, ExportMode::Skeleton);
    assert_eq!(skel_out.total_files, full_out.total_files);
    assert!(
        skel_out.total_tokens < full_out.total_tokens,
        "expected skeleton ({}) < full ({})",
        skel_out.total_tokens,
        full_out.total_tokens
    );
    assert!(skel_out.markdown.contains("{ /* ... */ }"));
    assert!(skel_out.markdown.contains("..."));

    insta::assert_snapshot!("skeleton_src_and_shaders_toc", skel_out.markdown);
    Ok(())
}

#[cfg(not(feature = "ast-skeleton"))]
#[test]
fn skeleton_mode_returns_typed_error_without_feature() -> Result<(), Box<dyn std::error::Error>> {
    let mut skel_req = PackRequest::new(fixture_root());
    skel_req.paths = vec!["src/main.rs".to_owned()];
    skel_req.mode = ExportMode::Skeleton;
    let err = pack(&skel_req)
        .err()
        .ok_or("expected FeatureDisabled error")?;
    assert!(matches!(err, bael_model::BaelError::FeatureDisabled { .. }));
    Ok(())
}

#[test]
fn golden_tree_mode_and_role_filter() -> Result<(), Box<dyn std::error::Error>> {
    let mut req = PackRequest::new(fixture_root());
    req.mode = ExportMode::Tree;
    req.roles = vec![FileRole::Code, FileRole::Shader, FileRole::Test];

    let out = pack(&req)?;
    assert_eq!(out.mode, ExportMode::Tree);
    insta::assert_snapshot!("tree_code_shader_test", out.markdown);
    Ok(())
}

#[test]
fn golden_preset_and_budget_truncation() -> Result<(), Box<dyn std::error::Error>> {
    let mut shader_req = PackRequest::new(fixture_root());
    shader_req.preset = Some(PresetName::parse("shaders")?);
    let shader_out = pack(&shader_req)?;
    assert_eq!(shader_out.total_files, 3);
    insta::assert_snapshot!("preset_shaders", shader_out.markdown);

    // Tight budget includes a deterministic prefix and omits the rest.
    let mut trunc_req = PackRequest::new(fixture_root());
    trunc_req.paths = vec!["src".to_owned(), "shaders".to_owned()];
    trunc_req.budget = Some(TokenBudget::new(260)?);
    let trunc_out = pack(&trunc_req)?;
    assert!(trunc_out.truncated);
    assert!(trunc_out.total_files >= 2);
    assert!(trunc_out.total_tokens <= 260);
    assert!(!trunc_out.omitted_files.is_empty());
    insta::assert_snapshot!("budget_truncated_260", trunc_out.markdown);
    Ok(())
}

#[test]
fn windows_and_unix_path_filters_produce_identical_pack() -> Result<(), Box<dyn std::error::Error>>
{
    let mut unix_req = PackRequest::new(fixture_root());
    unix_req.paths = vec!["src/kernel.mojo".to_owned(), "shaders/pbr.slang".to_owned()];

    let mut win_req = PackRequest::new(fixture_root());
    win_req.paths = vec![
        "src\\kernel.mojo".to_owned(),
        "shaders\\pbr.slang".to_owned(),
    ];

    let unix_out = pack(&unix_req)?;
    let win_out = pack(&win_req)?;
    assert_eq!(unix_out.markdown, win_out.markdown);
    assert_eq!(unix_out.included_files, win_out.included_files);
    Ok(())
}

#[test]
fn real_git_init_repo_diff_mode_packs_working_tree_and_ref_diff()
-> Result<(), Box<dyn std::error::Error>> {
    let temp = TempDir::new()?;
    let root = temp.path();

    let run_git = |args: &[&str]| -> Result<(), Box<dyn std::error::Error>> {
        let status = Command::new("git")
            .args(args)
            .current_dir(root)
            .env("GIT_AUTHOR_NAME", "Bael Test")
            .env("GIT_AUTHOR_EMAIL", "test@bael.local")
            .env("GIT_COMMITTER_NAME", "Bael Test")
            .env("GIT_COMMITTER_EMAIL", "test@bael.local")
            .output()?;
        if !status.status.success() {
            return Err(format!(
                "git {:?} failed: {}",
                args,
                String::from_utf8_lossy(&status.stderr)
            )
            .into());
        }
        Ok(())
    };

    run_git(&["init", "-b", "main"])?;
    fs::create_dir_all(root.join("src"))?;
    fs::write(
        root.join("src/engine.rs"),
        "pub fn tick() -> u32 {\n    1\n}\n",
    )?;
    fs::write(root.join("README.md"), "# Temp Repo\n")?;
    run_git(&["add", "."])?;
    run_git(&["commit", "-m", "initial commit"])?;

    // Modify tracked file in working tree.
    fs::write(
        root.join("src/engine.rs"),
        "pub fn tick() -> u32 {\n    42\n}\n",
    )?;

    let mut diff_req = PackRequest::new(root.to_path_buf());
    diff_req.mode = ExportMode::Diff;
    diff_req.include_toc = true;
    let diff_out = pack(&diff_req)?;

    assert_eq!(diff_out.mode, ExportMode::Diff);
    assert_eq!(diff_out.total_files, 1);
    assert_eq!(diff_out.included_files[0].path.as_str(), "src/engine.rs");
    assert!(diff_out.markdown.contains("## src/engine.rs"));
    assert!(diff_out.markdown.contains("```diff"));
    assert!(diff_out.markdown.contains("-    1"));
    assert!(diff_out.markdown.contains("+    42"));

    // Commit change and verify diff against HEAD~1.
    run_git(&["add", "."])?;
    run_git(&["commit", "-m", "update tick"])?;

    let mut base_req = PackRequest::new(root.to_path_buf());
    base_req.mode = ExportMode::Diff;
    base_req.diff_base = Some("HEAD~1".to_owned());
    let base_out = pack(&base_req)?;
    assert_eq!(base_out.total_files, 1);
    assert!(base_out.markdown.contains("+    42"));
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]

    #[test]
    fn token_budget_truncation_is_strictly_monotonic(
        a in 1usize..=600,
        b in 1usize..=600,
    ) {
        let (lo, hi) = if a <= b { (a, b) } else { (b, a) };

        let mut req_lo = PackRequest::new(fixture_root());
        req_lo.budget = TokenBudget::new(lo).ok();
        let mut req_hi = PackRequest::new(fixture_root());
        req_hi.budget = TokenBudget::new(hi).ok();

        let out_lo = pack(&req_lo);
        let out_hi = pack(&req_hi);
        prop_assert!(out_lo.is_ok());
        prop_assert!(out_hi.is_ok());

        if let (Ok(low), Ok(high)) = (out_lo, out_hi) {
            prop_assert!(low.total_tokens <= lo);
            prop_assert!(high.total_tokens <= hi);
            prop_assert!(low.included_files.len() <= high.included_files.len());
            prop_assert!(low.total_tokens <= high.total_tokens);
        }
    }
}
