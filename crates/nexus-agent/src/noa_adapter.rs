// SPDX-License-Identifier: Apache-2.0
//! Adapter exposing `nx-compact::noa` deterministic context compaction and
//! overflow recovery to `nexus-agent` runtime paths.

pub use nx_compact::noa::{
    compress_tool_output, BlockKind, ContextBlock, NoaError, RecoveryReport, Tier,
};

/// Compact an oversized tool output string in place, returning the summary
/// string and the SHA-256 digest of the full original output.
#[must_use]
pub fn compact_tool_output(content: &str, head_bytes: usize, tail_bytes: usize) -> (String, String) {
    compress_tool_output(content, head_bytes, tail_bytes)
}
