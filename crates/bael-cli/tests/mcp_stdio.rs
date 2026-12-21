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
    assert_eq!(tools.len(), 14);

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

    // 9. Phase 3 tools over stdio subprocess: bael_git_status, bael_memory_add, bael_memory_query.
    let temp_repo = TempDir::new()?;
    let temp_root = temp_repo.path().display().to_string();
    assert!(
        Command::new("git")
            .args(["init", "-b", "main"])
            .current_dir(temp_repo.path())
            .output()?
            .status
            .success()
    );

    let git_resp = send_and_read(
        &mut stdin,
        &mut reader,
        &json!({
            "jsonrpc": "2.0",
            "id": 9,
            "method": "tools/call",
            "params": {
                "name": "bael_git_status",
                "arguments": {"path": temp_root}
            }
        }),
    )?;
    let git_val: Value = serde_json::from_str(
        git_resp["result"]["content"][0]["text"]
            .as_str()
            .ok_or("missing git status content")?,
    )?;
    assert_eq!(git_val["branch"], "main");
    assert_eq!(git_val["dirty_count"], 0);

    let mem_add_resp = send_and_read(
        &mut stdin,
        &mut reader,
        &json!({
            "jsonrpc": "2.0",
            "id": 10,
            "method": "tools/call",
            "params": {
                "name": "bael_memory_add",
                "arguments": {
                    "path": temp_root,
                    "title": "Zero unsafe Rust policy",
                    "kind": "invariant",
                    "tags": ["rust", "safety"],
                    "paths": ["crates/bael-git"],
                    "body": "All workspace crates forbid unsafe_code.",
                    "author": "calin"
                }
            }
        }),
    )?;
    let mem_add_val: Value = serde_json::from_str(
        mem_add_resp["result"]["content"][0]["text"]
            .as_str()
            .ok_or("missing memory add content")?,
    )?;
    assert_eq!(mem_add_val["id"], "zero-unsafe-rust-policy");

    let mem_query_resp = send_and_read(
        &mut stdin,
        &mut reader,
        &json!({
            "jsonrpc": "2.0",
            "id": 11,
            "method": "tools/call",
            "params": {
                "name": "bael_memory_query",
                "arguments": {
                    "path": temp_root,
                    "query": "unsafe rust",
                    "paths": ["crates/bael-git/src/lib.rs"],
                    "limit": 5
                }
            }
        }),
    )?;
    let mem_query_val: Value = serde_json::from_str(
        mem_query_resp["result"]["content"][0]["text"]
            .as_str()
            .ok_or("missing memory query content")?,
    )?;
    assert_eq!(mem_query_val["total_hits"], 1);
    assert_eq!(mem_query_val["hits"][0]["path_boosted"], true);

    drop(stdin);
    let status = child.wait()?;
    assert!(status.success());
    Ok(())
}
