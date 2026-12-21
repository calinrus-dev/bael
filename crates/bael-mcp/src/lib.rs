//! Native JSON-RPC 2.0 stdio MCP server for Bael.
//!
//! Exposes four token-efficient repository tools whose input schemas are derived
//! directly from Rust types via `schemars`:
//! - `bael_overview`
//! - `bael_tree`
//! - `bael_stats`
//! - `bael_pack`

mod protocol;
mod server;
mod tools;

pub use protocol::{
    CallToolResult, ContentBlock, JsonRpcError, JsonRpcRequest, JsonRpcResponse,
    MCP_PROTOCOL_VERSION, ToolDefinition,
};
pub use server::{McpServer, run_stdio, run_stdio_with_io};
pub use tools::{OverviewArgs, PackArgs, StatsArgs, TreeArgs, tool_definitions};
