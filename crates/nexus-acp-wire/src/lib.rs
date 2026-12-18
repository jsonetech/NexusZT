// SPDX-License-Identifier: Apache-2.0
//! `nexus-acp-wire` — ACP v5 wire adapter and stdio-to-HTTP MCP shim.
//!
//! Isolates `agent-client-protocol` SDK types from the pure `nexus-acp` core.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod clock;
pub mod mcp_stdio_shim;
pub mod proxy;

pub use clock::{format_rfc3339_utc, SystemClock};
pub use mcp_stdio_shim::{translate_mcp_line, McpShimError};
pub use proxy::{
    forward_to_successor, run_stdio_agent, run_stdio_proxy, GateInitError, PolicyGate,
    PostureReceiptInput, StaticPolicySource,
};
