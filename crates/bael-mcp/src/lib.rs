//! Native JSON-RPC 2.0 stdio MCP server for Bael.
//!
//! Exposes fourteen token-efficient repository tools whose input schemas are derived
//! directly from Rust types via `schemars`:
//! - `bael_overview`
//! - `bael_tree`
//! - `bael_stats`
//! - `bael_pack`
//! - `bael_outline`
//! - `bael_slice`
//! - `bael_graph`
//! - `bael_impact`
//! - `bael_audit`
//! - `bael_git_status`
//! - `bael_gh_status`
//! - `bael_ci_failures`
//! - `bael_memory_query`
//! - `bael_memory_add`

mod protocol;
mod server;
mod tools;
mod tools_analysis;
mod tools_git_memory;

pub use protocol::{
    CallToolResult, ContentBlock, JsonRpcError, JsonRpcRequest, JsonRpcResponse,
    MCP_PROTOCOL_VERSION, ToolDefinition,
};
pub use server::{McpServer, run_stdio, run_stdio_with_io};
pub use tools::{OverviewArgs, PackArgs, StatsArgs, TreeArgs, tool_definitions};
pub use tools_analysis::{AuditArgs, GraphArgs, ImpactArgs, OutlineArgs, SliceArgs};
pub use tools_git_memory::{
    CiFailuresArgs, GhStatusArgs, GitStatusArgs, MemoryAddArgs, MemoryQueryArgs,
};
