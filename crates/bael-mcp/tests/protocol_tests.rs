use std::io::Cursor;
use std::path::PathBuf;

use bael_mcp::{JsonRpcResponse, MCP_PROTOCOL_VERSION, McpServer, run_stdio_with_io};
use serde_json::{Value, json};

fn fixture_root() -> String {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("tests/fixtures/sample_polyglot")
        .display()
        .to_string()
}

#[test]
fn mcp_initialize_list_and_all_four_tools() -> Result<(), Box<dyn std::error::Error>> {
    let fixture = fixture_root();
    let input_frames = [
        json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": MCP_PROTOCOL_VERSION}}),
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
        json!({"jsonrpc": "2.0", "id": 2, "method": "ping"}),
        json!({"jsonrpc": "2.0", "id": 3, "method": "tools/list"}),
        json!({"jsonrpc": "2.0", "id": 4, "method": "tools/call", "params": {"name": "bael_overview", "arguments": {"path": fixture}}}),
        json!({"jsonrpc": "2.0", "id": 5, "method": "tools/call", "params": {"name": "bael_tree", "arguments": {"path": fixture, "depth": 2}}}),
        json!({"jsonrpc": "2.0", "id": 6, "method": "tools/call", "params": {"name": "bael_stats", "arguments": {"path": fixture, "top": 5}}}),
        json!({"jsonrpc": "2.0", "id": 7, "method": "tools/call", "params": {"name": "bael_pack", "arguments": {"path": fixture, "preset": "shaders", "budget": 5000}}}),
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

    // 8 input frames minus 1 notification = 7 responses.
    assert_eq!(responses.len(), 7);

    // 1. initialize
    let init = responses[0].result.as_ref().ok_or("missing init result")?;
    assert_eq!(init["protocolVersion"], MCP_PROTOCOL_VERSION);
    assert_eq!(init["serverInfo"]["name"], "bael");

    // 2. ping
    assert!(responses[1].error.is_none());

    // 3. tools/list — verify all 4 tools and schemars properties exist.
    let tools = responses[2]
        .result
        .as_ref()
        .and_then(|r| r["tools"].as_array())
        .ok_or("missing tools list")?;
    let names: Vec<&str> = tools.iter().filter_map(|t| t["name"].as_str()).collect();
    assert_eq!(
        names,
        vec!["bael_overview", "bael_tree", "bael_stats", "bael_pack"]
    );
    for tool in tools {
        assert!(tool["inputSchema"]["properties"]["path"].is_object());
    }

    // 4. bael_overview
    let overview_text = responses[3]
        .result
        .as_ref()
        .and_then(|r| r["content"][0]["text"].as_str())
        .ok_or("missing overview text")?;
    let overview_json: Value = serde_json::from_str(overview_text)?;
    assert_eq!(overview_json["name"], "sample_polyglot");
    assert!(overview_json["total_files"].as_u64().unwrap_or(0) >= 12);

    // 5. bael_tree
    let tree_text = responses[4]
        .result
        .as_ref()
        .and_then(|r| r["content"][0]["text"].as_str())
        .ok_or("missing tree text")?;
    assert!(tree_text.contains("shaders/"));
    assert!(tree_text.contains("src/"));

    // 6. bael_stats
    let stats_text = responses[5]
        .result
        .as_ref()
        .and_then(|r| r["content"][0]["text"].as_str())
        .ok_or("missing stats text")?;
    let stats_json: Value = serde_json::from_str(stats_text)?;
    assert!(
        stats_json["by_language"]
            .as_array()
            .is_some_and(|a| a.len() >= 6)
    );

    // 7. bael_pack
    let pack_text = responses[6]
        .result
        .as_ref()
        .and_then(|r| r["content"][0]["text"].as_str())
        .ok_or("missing pack text")?;
    assert!(pack_text.contains("## shaders/pbr.slang"));
    assert!(pack_text.contains("```slang"));
    Ok(())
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
