use std::io::{self, BufRead, Write};

use bael_model::{BaelError, Result};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::protocol::{
    CallToolResult, ERR_INVALID_PARAMS, ERR_INVALID_REQUEST, ERR_METHOD_NOT_FOUND, ERR_PARSE,
    JsonRpcRequest, JsonRpcResponse, MCP_PROTOCOL_VERSION,
};
use crate::tools::{dispatch_tool, tool_definitions};

/// Stateless JSON-RPC 2.0 MCP server handling Bael tool calls.
#[derive(Debug, Default)]
pub struct McpServer;

#[derive(Debug, Deserialize)]
struct ToolCallParams {
    name: String,
    #[serde(default)]
    arguments: Value,
}

impl McpServer {
    pub fn new() -> Self {
        Self
    }

    /// Handle a single newline-delimited JSON-RPC 2.0 frame.
    ///
    /// Returns `None` for valid notifications (messages without an `id`).
    pub fn handle_line(&self, line: &str) -> Option<JsonRpcResponse> {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            return None;
        }

        let request: JsonRpcRequest = match serde_json::from_str(trimmed) {
            Ok(req) => req,
            Err(err) => {
                return Some(JsonRpcResponse::err(
                    Value::Null,
                    ERR_PARSE,
                    format!("malformed JSON-RPC request: {err}"),
                ));
            }
        };

        if request.jsonrpc != "2.0" {
            return Some(JsonRpcResponse::err(
                request.id.unwrap_or(Value::Null),
                ERR_INVALID_REQUEST,
                "jsonrpc field must be \"2.0\"",
            ));
        }

        // Notifications omit `id` and expect no reply.
        let id = request.id?;

        Some(self.dispatch_request(id, &request.method, request.params))
    }

    fn dispatch_request(&self, id: Value, method: &str, params: Option<Value>) -> JsonRpcResponse {
        match method {
            "initialize" => JsonRpcResponse::ok(
                id,
                json!({
                    "protocolVersion": MCP_PROTOCOL_VERSION,
                    "capabilities": {
                        "tools": {}
                    },
                    "serverInfo": {
                        "name": "bael",
                        "version": env!("CARGO_PKG_VERSION")
                    }
                }),
            ),
            "ping" => JsonRpcResponse::ok(id, json!({})),
            "tools/list" => JsonRpcResponse::ok(
                id,
                json!({
                    "tools": tool_definitions()
                }),
            ),
            "tools/call" => self.handle_tool_call(id, params),
            other => JsonRpcResponse::err(
                id,
                ERR_METHOD_NOT_FOUND,
                format!("unsupported MCP method `{other}`"),
            ),
        }
    }

    fn handle_tool_call(&self, id: Value, params: Option<Value>) -> JsonRpcResponse {
        let Some(raw_params) = params else {
            return JsonRpcResponse::err(id, ERR_INVALID_PARAMS, "missing params for tools/call");
        };

        let call: ToolCallParams = match serde_json::from_value(raw_params) {
            Ok(parsed) => parsed,
            Err(err) => {
                return JsonRpcResponse::err(
                    id,
                    ERR_INVALID_PARAMS,
                    format!("invalid tools/call params: {err}"),
                );
            }
        };

        let arguments = if call.arguments.is_null() {
            json!({})
        } else {
            call.arguments
        };

        match dispatch_tool(&call.name, arguments) {
            Ok(tool_result) => match serde_json::to_value(tool_result) {
                Ok(val) => JsonRpcResponse::ok(id, val),
                Err(err) => JsonRpcResponse::err(id, -32603, err.to_string()),
            },
            Err(BaelError::Protocol { code, message }) => JsonRpcResponse::err(id, code, message),
            Err(domain_err) => {
                let result = CallToolResult::error(domain_err.to_string());
                match serde_json::to_value(result) {
                    Ok(val) => JsonRpcResponse::ok(id, val),
                    Err(err) => JsonRpcResponse::err(id, -32603, err.to_string()),
                }
            }
        }
    }
}

/// Run the Bael MCP server over process stdin/stdout until EOF.
pub fn run_stdio() -> Result<()> {
    let stdin = io::stdin();
    let stdout = io::stdout();
    run_stdio_with_io(stdin.lock(), stdout.lock())
}

/// Run the Bael MCP server over arbitrary reader/writer streams.
pub fn run_stdio_with_io<R: BufRead, W: Write>(mut reader: R, mut writer: W) -> Result<()> {
    let server = McpServer::new();
    let mut line = String::new();

    loop {
        line.clear();
        let bytes = reader
            .read_line(&mut line)
            .map_err(|source| BaelError::Io {
                path: std::path::PathBuf::from("<stdin>"),
                source,
            })?;
        if bytes == 0 {
            break;
        }

        if let Some(response) = server.handle_line(&line) {
            let encoded = serde_json::to_string(&response).map_err(|err| BaelError::Protocol {
                code: -32603,
                message: err.to_string(),
            })?;
            writeln!(writer, "{encoded}").map_err(|source| BaelError::Io {
                path: std::path::PathBuf::from("<stdout>"),
                source,
            })?;
            writer.flush().map_err(|source| BaelError::Io {
                path: std::path::PathBuf::from("<stdout>"),
                source,
            })?;
        }
    }

    Ok(())
}
