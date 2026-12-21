use std::io::Cursor;
use std::path::PathBuf;
use std::process::Command;

use bael_mcp::{JsonRpcResponse, MCP_PROTOCOL_VERSION, McpServer, run_stdio_with_io};
use serde_json::{Value, json};
use tempfile::TempDir;

fn fixture_root() -> String {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("tests/fixtures/sample_polyglot")
        .display()
        .to_string()
}

#[test]
fn mcp_initialize_list_and_all_fourteen_tools() -> Result<(), Box<dyn std::error::Error>> {
    let fixture = fixture_root();
    let temp = TempDir::new()?;
    let temp_root = temp.path().display().to_string();
    let git_init = Command::new("git")
        .args(["init", "-b", "main"])
        .current_dir(temp.path())
        .output()?;
    assert!(git_init.status.success());

    let input_frames = [
        json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": MCP_PROTOCOL_VERSION}}),
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
        json!({"jsonrpc": "2.0", "id": 2, "method": "ping"}),
        json!({"jsonrpc": "2.0", "id": 3, "method": "tools/list"}),
        json!({"jsonrpc": "2.0", "id": 4, "method": "tools/call", "params": {"name": "bael_overview", "arguments": {"path": fixture}}}),
        json!({"jsonrpc": "2.0", "id": 5, "method": "tools/call", "params": {"name": "bael_tree", "arguments": {"path": fixture, "depth": 2}}}),
        json!({"jsonrpc": "2.0", "id": 6, "method": "tools/call", "params": {"name": "bael_stats", "arguments": {"path": fixture, "top": 5}}}),
        json!({"jsonrpc": "2.0", "id": 7, "method": "tools/call", "params": {"name": "bael_pack", "arguments": {"path": fixture, "paths": ["src/kernel.mojo"], "mode": "skeleton", "budget": 5000}}}),
        json!({"jsonrpc": "2.0", "id": 8, "method": "tools/call", "params": {"name": "bael_outline", "arguments": {"path": fixture, "file": "src/kernel.mojo"}}}),
        json!({"jsonrpc": "2.0", "id": 9, "method": "tools/call", "params": {"name": "bael_slice", "arguments": {"path": fixture, "file": "src/sim.rs", "symbol": "Integrator::advance"}}}),
        json!({"jsonrpc": "2.0", "id": 10, "method": "tools/call", "params": {"name": "bael_graph", "arguments": {"path": fixture, "limit": 50}}}),
        json!({"jsonrpc": "2.0", "id": 11, "method": "tools/call", "params": {"name": "bael_impact", "arguments": {"path": fixture, "target": "src/vec.mojo"}}}),
        json!({"jsonrpc": "2.0", "id": 12, "method": "tools/call", "params": {"name": "bael_audit", "arguments": {"path": fixture, "limit": 50}}}),
        json!({"jsonrpc": "2.0", "id": 13, "method": "tools/call", "params": {"name": "bael_git_status", "arguments": {"path": temp_root}}}),
        json!({"jsonrpc": "2.0", "id": 14, "method": "tools/call", "params": {"name": "bael_memory_add", "arguments": {"path": temp_root, "title": "Bindless Vulkan rule", "kind": "invariant", "tags": ["vulkan"], "paths": ["shaders/pbr.slang"], "body": "Keep PBR samplers in descriptor set 0.", "author": "agent"}}}),
        json!({"jsonrpc": "2.0", "id": 15, "method": "tools/call", "params": {"name": "bael_memory_query", "arguments": {"path": temp_root, "query": "vulkan descriptor", "paths": ["shaders/pbr.slang"], "limit": 5}}}),
    ];

    let mut wire_in = String::new();
    for frame in &input_frames {
        wire_in.push_str(&serde_json::to_string(frame)?);
        wire_in.push('\n');
    }

    let mut wire_out = Vec::new();
    run_stdio_with_io(Cursor::new(wire_in.as_bytes()), &mut wire_out)?;

    let out_str = String::from_utf8(wire_out)?;
    let responses: Vec<JsonRpcResponse> = out_str
        .lines()
        .map(serde_json::from_str)
        .collect::<Result<Vec<_>, _>>()?;

    // 16 input frames minus 1 notification = 15 responses.
    assert_eq!(responses.len(), 15);

    // 1. initialize
    let init = responses[0].result.as_ref().ok_or("missing init result")?;
    assert_eq!(init["protocolVersion"], MCP_PROTOCOL_VERSION);
    assert_eq!(init["serverInfo"]["name"], "bael");

    // 2. ping
    assert!(responses[1].error.is_none());

    // 3. tools/list — verify all 14 tools and schemars properties exist.
    let tools = responses[2]
        .result
        .as_ref()
        .and_then(|r| r["tools"].as_array())
        .ok_or("missing tools list")?;
    let names: Vec<&str> = tools.iter().filter_map(|t| t["name"].as_str()).collect();
    assert_eq!(
        names,
        vec![
            "bael_overview",
            "bael_tree",
            "bael_stats",
            "bael_pack",
            "bael_outline",
            "bael_slice",
            "bael_graph",
            "bael_impact",
            "bael_audit",
            "bael_git_status",
            "bael_gh_status",
            "bael_ci_failures",
            "bael_memory_query",
            "bael_memory_add",
        ]
    );
    for tool in tools {
        assert!(tool["inputSchema"]["properties"]["path"].is_object());
    }

    // 4. bael_overview
    let overview_text = extract_text(&responses[3])?;
    let overview_json: Value = serde_json::from_str(overview_text)?;
    assert_eq!(overview_json["name"], "sample_polyglot");
    assert!(overview_json["total_files"].as_u64().unwrap_or(0) >= 15);

    // 5. bael_tree
    let tree_text = extract_text(&responses[4])?;
    assert!(tree_text.contains("shaders/"));
    assert!(tree_text.contains("src/"));

    // 6. bael_stats
    let stats_json: Value = serde_json::from_str(extract_text(&responses[5])?)?;
    assert!(
        stats_json["by_language"]
            .as_array()
            .is_some_and(|a| a.len() >= 6)
    );

    // 7. bael_pack (skeleton mode)
    let pack_text = extract_text(&responses[6])?;
    assert!(pack_text.contains("Mode: `skeleton`"));
    assert!(pack_text.contains("## src/kernel.mojo"));
    assert!(pack_text.contains("..."));

    // 8. bael_outline
    let outline_json: Value = serde_json::from_str(extract_text(&responses[7])?)?;
    assert_eq!(outline_json["path"], "src/kernel.mojo");
    assert!(
        outline_json["symbols"]
            .as_array()
            .is_some_and(|s| s.iter().any(|sym| sym["name"] == "dot_product"))
    );

    // 9. bael_slice
    let slice_json: Value = serde_json::from_str(extract_text(&responses[8])?)?;
    let slice_arr = slice_json.as_array().ok_or("expected slice array")?;
    assert_eq!(slice_arr.len(), 1);
    assert!(
        slice_arr[0]["code"]
            .as_str()
            .is_some_and(|c| c.contains("pub fn advance"))
    );

    // 10. bael_graph
    let graph_json: Value = serde_json::from_str(extract_text(&responses[9])?)?;
    assert!(graph_json["total_edges"].as_u64().unwrap_or(0) >= 4);

    // 11. bael_impact
    let impact_json: Value = serde_json::from_str(extract_text(&responses[10])?)?;
    assert_eq!(impact_json["target"], "src/vec.mojo");
    assert_eq!(impact_json["direct_dependents"], json!(["src/kernel.mojo"]));

    // 12. bael_audit
    let audit_json: Value = serde_json::from_str(extract_text(&responses[11])?)?;
    let findings = audit_json["findings"]
        .as_array()
        .ok_or("expected findings array")?;
    assert!(findings.iter().any(|f| f["rule"] == "layer-violation"));
    assert!(findings.iter().any(|f| f["rule"] == "todo-marker"));

    // 13. bael_git_status
    let git_json: Value = serde_json::from_str(extract_text(&responses[12])?)?;
    assert_eq!(git_json["branch"], "main");
    assert_eq!(git_json["dirty_count"], 0);

    // 14. bael_memory_add
    let mem_add_json: Value = serde_json::from_str(extract_text(&responses[13])?)?;
    assert_eq!(mem_add_json["id"], "bindless-vulkan-rule");
    assert_eq!(mem_add_json["kind"], "invariant");

    // 15. bael_memory_query
    let mem_query_json: Value = serde_json::from_str(extract_text(&responses[14])?)?;
    assert_eq!(mem_query_json["total_hits"], 1);
    assert_eq!(
        mem_query_json["hits"][0]["entry"]["id"],
        "bindless-vulkan-rule"
    );
    assert_eq!(mem_query_json["hits"][0]["path_boosted"], true);
    Ok(())
}

fn extract_text(resp: &JsonRpcResponse) -> Result<&str, Box<dyn std::error::Error>> {
    resp.result
        .as_ref()
        .and_then(|r| r["content"][0]["text"].as_str())
        .ok_or_else(|| "missing text content in tool response".into())
}

#[test]
fn mcp_reports_protocol_and_domain_errors_cleanly() -> Result<(), Box<dyn std::error::Error>> {
    let server = McpServer::new();

    let parse_err = server
        .handle_line("{not valid json")
        .ok_or("expected parse error response")?;
    assert_eq!(parse_err.error.as_ref().map(|e| e.code), Some(-32700));

    let method_err = server
        .handle_line(r#"{"jsonrpc":"2.0","id":9,"method":"nonexistent/method"}"#)
        .ok_or("expected method not found response")?;
    assert_eq!(method_err.error.as_ref().map(|e| e.code), Some(-32601));

    let domain_err = server
        .handle_line(
            r#"{"jsonrpc":"2.0","id":10,"method":"tools/call","params":{"name":"bael_overview","arguments":{"path":"/definitely/does/not/exist/bael"}}}"#,
        )
        .ok_or("expected tool error result")?;
    let res = domain_err.result.as_ref().ok_or("expected tool result")?;
    assert_eq!(res["isError"], true);
    Ok(())
}
