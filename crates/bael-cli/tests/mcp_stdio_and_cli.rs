use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};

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
fn spawned_bael_mcp_binary_handles_full_jsonrpc_session() -> Result<(), Box<dyn std::error::Error>>
{
    let mut child = Command::new(bael_bin())
        .arg("mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;

    let mut stdin = child.stdin.take().ok_or("missing child stdin")?;
    let stdout = child.stdout.take().ok_or("missing child stdout")?;
    let mut reader = BufReader::new(stdout);

    let fixture = fixture_root().display().to_string();

    let send_and_read = |stdin: &mut std::process::ChildStdin,
                         reader: &mut BufReader<std::process::ChildStdout>,
                         msg: &Value|
     -> Result<Value, Box<dyn std::error::Error>> {
        writeln!(stdin, "{}", serde_json::to_string(msg)?)?;
        stdin.flush()?;
        let mut line = String::new();
        reader.read_line(&mut line)?;
        Ok(serde_json::from_str(&line)?)
    };

    // 1. initialize
    let init_resp = send_and_read(
        &mut stdin,
        &mut reader,
        &json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {
                "protocolVersion": "2024-11-05",
                "capabilities": {},
                "clientInfo": {"name": "bael-test", "version": "0.1.0"}
            }
        }),
    )?;
    assert_eq!(init_resp["result"]["serverInfo"]["name"], "bael");

    // 2. notifications/initialized (no reply expected)
    writeln!(
        stdin,
        "{}",
        serde_json::to_string(&json!({"jsonrpc": "2.0", "method": "notifications/initialized"}))?
    )?;
    stdin.flush()?;

    // 3. tools/list
    let list_resp = send_and_read(
        &mut stdin,
        &mut reader,
        &json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}),
    )?;
    let tools = list_resp["result"]["tools"]
        .as_array()
        .ok_or("expected tools array")?;
    assert_eq!(tools.len(), 9);

    // 4. bael_overview
    let overview_resp = send_and_read(
        &mut stdin,
        &mut reader,
        &json!({
            "jsonrpc": "2.0",
            "id": 3,
            "method": "tools/call",
            "params": {"name": "bael_overview", "arguments": {"path": fixture}}
        }),
    )?;
    let overview_txt = overview_resp["result"]["content"][0]["text"]
        .as_str()
        .ok_or("missing overview content")?;
    assert!(overview_txt.contains("sample_polyglot"));

    // 5. bael_tree
    let tree_resp = send_and_read(
        &mut stdin,
        &mut reader,
        &json!({
            "jsonrpc": "2.0",
            "id": 4,
            "method": "tools/call",
            "params": {"name": "bael_tree", "arguments": {"path": fixture, "roles": ["shader"]}}
        }),
    )?;
    let tree_txt = tree_resp["result"]["content"][0]["text"]
        .as_str()
        .ok_or("missing tree content")?;
    assert!(tree_txt.contains("pbr.slang"));
    assert!(!tree_txt.contains("main.rs"));

    // 6. bael_stats
    let stats_resp = send_and_read(
        &mut stdin,
        &mut reader,
        &json!({
            "jsonrpc": "2.0",
            "id": 5,
            "method": "tools/call",
            "params": {"name": "bael_stats", "arguments": {"path": fixture, "top": 3}}
        }),
    )?;
    let stats_txt = stats_resp["result"]["content"][0]["text"]
        .as_str()
        .ok_or("missing stats content")?;
    let stats_val: Value = serde_json::from_str(stats_txt)?;
    assert_eq!(stats_val["hotspots"].as_array().map(Vec::len), Some(3));

    // 7. bael_pack
    let pack_resp = send_and_read(
        &mut stdin,
        &mut reader,
        &json!({
            "jsonrpc": "2.0",
            "id": 6,
            "method": "tools/call",
            "params": {
                "name": "bael_pack",
                "arguments": {
                    "path": fixture,
                    "paths": ["src/kernel.mojo"],
                    "mode": "full",
                    "toc": true
                }
            }
        }),
    )?;
    let pack_txt = pack_resp["result"]["content"][0]["text"]
        .as_str()
        .ok_or("missing pack content")?;
    assert!(pack_txt.contains("## src/kernel.mojo"));
    assert!(pack_txt.contains("```mojo"));

    // 8. bael_outline + bael_audit over stdio subprocess
    let outline_resp = send_and_read(
        &mut stdin,
        &mut reader,
        &json!({
            "jsonrpc": "2.0",
            "id": 7,
            "method": "tools/call",
            "params": {
                "name": "bael_outline",
                "arguments": {"path": fixture, "file": "shaders/pbr.slang"}
            }
        }),
    )?;
    let outline_txt = outline_resp["result"]["content"][0]["text"]
        .as_str()
        .ok_or("missing outline content")?;
    assert!(outline_txt.contains("pbrMain"));

    let audit_resp = send_and_read(
        &mut stdin,
        &mut reader,
        &json!({
            "jsonrpc": "2.0",
            "id": 8,
            "method": "tools/call",
            "params": {
                "name": "bael_audit",
                "arguments": {"path": fixture}
            }
        }),
    )?;
    let audit_txt = audit_resp["result"]["content"][0]["text"]
        .as_str()
        .ok_or("missing audit content")?;
    assert!(audit_txt.contains("layer-violation"));

    drop(stdin);
    let status = child.wait()?;
    assert!(status.success());
    Ok(())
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
