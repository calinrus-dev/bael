use std::fs;
use std::path::Path;
use std::process::Command;

use bael_git::{extract_failure_blocks, gh_status, git_status, git_timeline};
use bael_model::{BaelError, RepoPath};
use tempfile::TempDir;

fn run_git_ok(dir: &Path, args: &[&str]) -> Result<(), Box<dyn std::error::Error>> {
    let output = Command::new("git").args(args).current_dir(dir).output()?;
    if !output.status.success() {
        return Err(format!(
            "git {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    Ok(())
}

fn init_temp_repo() -> Result<TempDir, Box<dyn std::error::Error>> {
    let dir = TempDir::new()?;
    run_git_ok(dir.path(), &["init", "-b", "main"])?;
    run_git_ok(dir.path(), &["config", "user.name", "Bael Tester"])?;
    run_git_ok(dir.path(), &["config", "user.email", "tester@bael.dev"])?;
    run_git_ok(dir.path(), &["config", "commit.gpgsign", "false"])?;
    Ok(dir)
}

#[test]
fn git_status_and_timeline_work_on_real_temp_repo() -> Result<(), Box<dyn std::error::Error>> {
    let dir = init_temp_repo()?;
    let root = dir.path();

    // Commit 1 with a tag and tricky punctuation (pipes and quotes) in subject.
    fs::create_dir_all(root.join("src"))?;
    fs::write(root.join("src/lib.rs"), "pub fn alpha() -> i32 { 1 }\n")?;
    run_git_ok(root, &["add", "src/lib.rs"])?;
    run_git_ok(root, &["commit", "-m", r#"feat: init "core" | v1"#])?;
    run_git_ok(root, &["tag", "v0.1.0"])?;

    // Commit 2.
    fs::write(root.join("src/extra.rs"), "pub fn beta() -> i32 { 2 }\n")?;
    run_git_ok(root, &["add", "src/extra.rs"])?;
    run_git_ok(root, &["commit", "-m", "feat: add extra module"])?;

    // Create staged, modified, and untracked changes.
    fs::write(root.join("src/staged.rs"), "pub const X: usize = 42;\n")?;
    run_git_ok(root, &["add", "src/staged.rs"])?;
    fs::write(root.join("src/lib.rs"), "pub fn alpha() -> i32 { 99 }\n")?;
    fs::write(root.join("notes.txt"), "untracked scratch\n")?;

    let status = git_status(root)?;
    assert_eq!(status.branch, "main");
    assert!(status.head_sha.as_ref().is_some_and(|s| s.len() == 40));
    assert_eq!(status.ahead, 0);
    assert_eq!(status.behind, 0);
    assert_eq!(status.dirty_count, 3);
    assert_eq!(status.staged, vec![RepoPath::parse("src/staged.rs")?]);
    assert_eq!(status.modified, vec![RepoPath::parse("src/lib.rs")?]);
    assert_eq!(status.untracked, vec![RepoPath::parse("notes.txt")?]);
    assert!(status.remote_url.is_none());

    // Timeline preserves quotes/pipes and parses refs cleanly.
    let timeline = git_timeline(root, 10)?;
    assert_eq!(timeline.len(), 2);
    assert_eq!(timeline[0].subject, "feat: add extra module");
    assert_eq!(timeline[0].author, "Bael Tester");
    assert!(timeline[0].refs.iter().any(|r| r.contains("main")));
    assert_eq!(timeline[1].subject, r#"feat: init "core" | v1"#);
    assert!(timeline[1].refs.iter().any(|r| r == "tag: v0.1.0"));

    // Repo without GitHub remote produces a crisp typed BaelError::GitHub.
    let gh_err = gh_status(root, 5);
    assert!(matches!(gh_err, Err(BaelError::GitHub { .. })));

    Ok(())
}

#[test]
fn extract_failure_blocks_handles_polyglot_compilers_and_caps_lines() {
    let mut raw = String::new();
    // 150 lines of benign build noise first (to verify >90% noise reduction).
    for i in 1..=150 {
        raw.push_str(&format!(
            "build-linux\tCargo build\t2026-12-21T10:00:{:02}.1234567Z \x1b[32mCompiling\x1b[0m crate-{i} v0.1.0\n",
            i % 60
        ));
    }

    // Rust compiler error with ANSI color codes & GHA timestamp.
    raw.push_str(
        "build-linux\tCargo test\t2026-12-21T10:02:10.5551234Z   Checking bael-core v0.1.0\n\
         build-linux\tCargo test\t2026-12-21T10:02:11.0000000Z \x1b[1;31merror[E0308]\x1b[0m: mismatched types\n\
         build-linux\tCargo test\t2026-12-21T10:02:11.0000001Z   --> src/sim.rs:14:9\n\
         build-linux\tCargo test\t2026-12-21T10:02:11.0000002Z    |\n\
         build-linux\tCargo test\t2026-12-21T10:02:11.0000003Z 14 |     return \"bad\";\n\
         build-linux\tCargo test\t2026-12-21T10:02:11.0000004Z    |            ^^^^^ expected `usize`, found `&str`\n",
    );

    // Mojo compiler error.
    raw.push_str(
        "build-mojo\tMojo test\t2026-12-21T10:03:01.0000000Z running pixi run test\n\
         build-mojo\tMojo test\t2026-12-21T10:03:02.0000000Z packages/physics/world.mojo:88:12: error: cannot implicitly convert 'Float64' to 'SIMD[float32, 4]'\n\
         build-mojo\tMojo test\t2026-12-21T10:03:02.0000001Z     return body.mass\n",
    );

    // MSVC C++ error.
    raw.push_str(
        "build-win\tMSBuild\t2026-12-21T10:04:00.0000000Z ClCompile:\n\
         build-win\tMSBuild\t2026-12-21T10:04:01.0000000Z C:\\repo\\pal\\watcher.cpp(44): error C2065: 'HANDLE_INVALID': undeclared identifier\n",
    );

    // TypeScript error.
    raw.push_str(
        "ui-check\tTypecheck\t2026-12-21T10:05:00.0000000Z > tsc --noEmit\n\
         ui-check\tTypecheck\t2026-12-21T10:05:01.0000000Z src/views/GitView.tsx(21,7): error TS2322: Type 'number' is not assignable to type 'string'.\n",
    );

    // Pytest failure.
    raw.push_str(
        "py-test\tPytest\t2026-12-21T10:06:00.0000000Z ============================= FAILURES =============================\n\
         py-test\tPytest\t2026-12-21T10:06:01.0000000Z FAILED tests/test_kernel.py::test_dot_product - AssertionError: assert 4 == 5\n\
         py-test\tPytest\t2026-12-21T10:06:02.0000000Z 1 failed, 12 passed in 0.42s\n",
    );

    let blocks = extract_failure_blocks(&raw, 80);
    assert_eq!(blocks.len(), 5);

    // Verify ANSI & timestamps were stripped cleanly.
    assert_eq!(blocks[0].job, "build-linux");
    assert_eq!(blocks[0].step, "Cargo test");
    assert!(
        blocks[0]
            .headline
            .starts_with("error[E0308]: mismatched types")
    );
    assert!(blocks[0].lines.iter().all(|l| !l.contains('\x1b')));
    assert!(blocks[0].lines.iter().all(|l| !l.contains("2026-12-21T")));

    assert_eq!(blocks[1].job, "build-mojo");
    assert!(blocks[1].headline.contains("world.mojo:88:12: error:"));

    assert_eq!(blocks[2].job, "build-win");
    assert!(blocks[2].headline.contains("error C2065"));

    assert_eq!(blocks[3].job, "ui-check");
    assert!(blocks[3].headline.contains("error TS2322"));

    assert_eq!(blocks[4].job, "py-test");
    assert!(blocks[4].headline.contains("FAILED tests/test_kernel.py"));

    // Verify high noise reduction and strict max_lines cap.
    let extracted_total: usize = blocks.iter().map(|b| b.line_count).sum();
    let raw_total = raw.lines().count();
    assert!(extracted_total * 5 < raw_total);

    let tightly_capped = extract_failure_blocks(&raw, 7);
    let capped_total: usize = tightly_capped.iter().map(|b| b.line_count).sum();
    assert_eq!(capped_total, 7);
}
