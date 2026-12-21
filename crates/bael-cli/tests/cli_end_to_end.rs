use std::path::PathBuf;
use std::process::Command;

use serde_json::{Value, json};
use tempfile::TempDir;

fn bael_bin() -> &'static str {
    env!("CARGO_BIN_EXE_bael")
}

fn fixture_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("tests/fixtures/sample_polyglot")
}

#[test]
fn cli_phase2_analysis_subcommands_work_end_to_end() -> Result<(), Box<dyn std::error::Error>> {
    let fixture = fixture_root();

    let outline = Command::new(bael_bin())
        .arg("outline")
        .arg(&fixture)
        .args(["src/kernel.mojo", "--json"])
        .output()?;
    assert!(outline.status.success());
    let outline_json: Value = serde_json::from_slice(&outline.stdout)?;
    assert!(
        outline_json["symbols"]
            .as_array()
            .is_some_and(|s| s.iter().any(|x| x["name"] == "KernelState"))
    );

    let slice = Command::new(bael_bin())
        .arg("slice")
        .arg(&fixture)
        .args(["src/sim.rs", "Integrator::advance"])
        .output()?;
    assert!(slice.status.success());
    let slice_txt = String::from_utf8(slice.stdout)?;
    assert!(slice_txt.contains("pub fn advance"));

    let graph = Command::new(bael_bin())
        .arg("graph")
        .arg(&fixture)
        .arg("--json")
        .output()?;
    assert!(graph.status.success());
    let graph_json: Value = serde_json::from_slice(&graph.stdout)?;
    assert!(graph_json["edges"].as_array().is_some_and(|e| e.len() >= 4));

    let impact = Command::new(bael_bin())
        .arg("impact")
        .arg(&fixture)
        .args(["shaders/common.slang", "--json"])
        .output()?;
    assert!(impact.status.success());
    let impact_json: Value = serde_json::from_slice(&impact.stdout)?;
    assert_eq!(
        impact_json["direct_dependents"],
        json!(["shaders/pbr.slang"])
    );

    let audit = Command::new(bael_bin())
        .arg("audit")
        .arg(&fixture)
        .arg("--json")
        .output()?;
    assert!(audit.status.success());
    let audit_json: Value = serde_json::from_slice(&audit.stdout)?;
    assert!(
        audit_json["findings"]
            .as_array()
            .is_some_and(|f| f.iter().any(|x| x["rule"] == "layer-violation"))
    );

    let skel = Command::new(bael_bin())
        .arg("pack")
        .arg(&fixture)
        .args(["--paths", "src/kernel.mojo", "--mode", "skeleton"])
        .output()?;
    assert!(skel.status.success());
    let skel_txt = String::from_utf8(skel.stdout)?;
    assert!(skel_txt.contains("Mode: `skeleton`"));
    assert!(skel_txt.contains("..."));
    Ok(())
}

#[test]
fn cli_phase3_git_memory_and_docs_work_end_to_end() -> Result<(), Box<dyn std::error::Error>> {
    let fixture = fixture_root();
    let temp = TempDir::new()?;
    let root = temp.path();

    assert!(
        Command::new("git")
            .args(["init", "-b", "main"])
            .current_dir(root)
            .output()?
            .status
            .success()
    );
    assert!(
        Command::new("git")
            .args(["config", "user.name", "Bael CLI Test"])
            .current_dir(root)
            .output()?
            .status
            .success()
    );
    assert!(
        Command::new("git")
            .args(["config", "user.email", "cli@bael.dev"])
            .current_dir(root)
            .output()?
            .status
            .success()
    );
    assert!(
        Command::new("git")
            .args(["config", "commit.gpgsign", "false"])
            .current_dir(root)
            .output()?
            .status
            .success()
    );
    std::fs::write(root.join("README.md"), "# Temp Project\n")?;
    assert!(
        Command::new("git")
            .args(["add", "README.md"])
            .current_dir(root)
            .output()?
            .status
            .success()
    );
    assert!(
        Command::new("git")
            .args(["commit", "-m", "chore: initial commit"])
            .current_dir(root)
            .output()?
            .status
            .success()
    );

    let status = Command::new(bael_bin())
        .args(["git", "status"])
        .arg(root)
        .arg("--json")
        .output()?;
    assert!(status.status.success());
    let status_json: Value = serde_json::from_slice(&status.stdout)?;
    assert_eq!(status_json["branch"], "main");
    assert_eq!(status_json["dirty_count"], 0);

    let timeline = Command::new(bael_bin())
        .args(["git", "timeline"])
        .arg(root)
        .args(["--limit", "5", "--json"])
        .output()?;
    assert!(timeline.status.success());
    let commits: Value = serde_json::from_slice(&timeline.stdout)?;
    assert_eq!(commits[0]["subject"], "chore: initial commit");

    let mem_add = Command::new(bael_bin())
        .args(["memory", "add"])
        .arg(root)
        .args([
            "--title",
            "Use deterministic TOML frontmatter",
            "--kind",
            "decision",
            "--tags",
            "memory,storage",
            "--paths",
            "crates/bael-memory",
            "--body",
            "Store shared notes as Markdown with +++ TOML frontmatter.",
            "--json",
        ])
        .output()?;
    assert!(mem_add.status.success());
    let added: Value = serde_json::from_slice(&mem_add.stdout)?;
    let id = added["id"].as_str().ok_or("missing memory id")?;

    let mem_search = Command::new(bael_bin())
        .args(["memory", "search"])
        .arg(root)
        .args(["--query", "toml frontmatter", "--json"])
        .output()?;
    assert!(mem_search.status.success());
    let hits: Value = serde_json::from_slice(&mem_search.stdout)?;
    assert_eq!(hits[0]["entry"]["id"], id);

    let mem_del = Command::new(bael_bin())
        .args(["memory", "delete"])
        .arg(root)
        .args(["--id", id, "--json"])
        .output()?;
    assert!(mem_del.status.success());

    let docs = Command::new(bael_bin())
        .arg("docs")
        .arg(&fixture)
        .arg("--json")
        .output()?;
    assert!(docs.status.success());
    let docs_json: Value = serde_json::from_slice(&docs.stdout)?;
    assert_eq!(docs_json[0]["path"], "README.md");
    Ok(())
}

#[test]
fn cli_projects_and_agent_install_work_in_isolated_dirs() -> Result<(), Box<dyn std::error::Error>>
{
    let config_dir = TempDir::new()?;
    let agent_home = TempDir::new()?;
    let out_dir = TempDir::new()?;
    let fixture = fixture_root();

    // Register, list, and remove a project.
    let add_out = Command::new(bael_bin())
        .args(["projects", "add"])
        .arg(&fixture)
        .args(["--name", "polyglot-demo"])
        .env("BAEL_CONFIG_DIR", config_dir.path())
        .output()?;
    assert!(add_out.status.success());

    let list_out = Command::new(bael_bin())
        .args(["projects", "list", "--json"])
        .env("BAEL_CONFIG_DIR", config_dir.path())
        .output()?;
    assert!(list_out.status.success());
    let listed: Value = serde_json::from_slice(&list_out.stdout)?;
    assert_eq!(listed.as_array().map(Vec::len), Some(1));
    assert_eq!(listed[0]["name"], "polyglot-demo");

    let remove_out = Command::new(bael_bin())
        .args(["projects", "remove", "polyglot-demo"])
        .env("BAEL_CONFIG_DIR", config_dir.path())
        .output()?;
    assert!(remove_out.status.success());

    // Agent dry-run should not write files; real install writes all 3 adapters.
    let dry_out = Command::new(bael_bin())
        .args(["agent", "install", "--target", "all", "--dry-run"])
        .env("BAEL_AGENT_HOME", agent_home.path())
        .output()?;
    assert!(dry_out.status.success());
    assert!(
        !agent_home
            .path()
            .join(".gemini/config/skills/bael/SKILL.md")
            .exists()
    );

    let install_out = Command::new(bael_bin())
        .args(["agent", "install", "--target", "all"])
        .env("BAEL_AGENT_HOME", agent_home.path())
        .output()?;
    assert!(install_out.status.success());
    assert!(
        agent_home
            .path()
            .join(".gemini/config/skills/bael/SKILL.md")
            .is_file()
    );
    assert!(
        agent_home
            .path()
            .join(".codex/bael/AGENTS_SNIPPET.md")
            .is_file()
    );
    assert!(
        agent_home
            .path()
            .join(".claude/skills/bael/SKILL.md")
            .is_file()
    );

    let doctor_out = Command::new(bael_bin())
        .args(["agent", "doctor"])
        .env("BAEL_AGENT_HOME", agent_home.path())
        .output()?;
    assert!(doctor_out.status.success());
    let doctor_txt = String::from_utf8(doctor_out.stdout)?;
    assert!(doctor_txt.contains("installed"));

    // Pack to file via CLI `-o`.
    let packed_file = out_dir.path().join("packed.md");
    let pack_out = Command::new(bael_bin())
        .arg("pack")
        .arg(&fixture)
        .args(["--paths", "src/main.rs", "--toc", "-o"])
        .arg(&packed_file)
        .output()?;
    assert!(pack_out.status.success());
    let written = std::fs::read_to_string(&packed_file)?;
    assert!(written.contains("## src/main.rs"));
    assert!(written.contains("## Table of Contents"));
    Ok(())
}
