// SPDX-License-Identifier: Apache-2.0
//! Clean-room NOA (context materialization, dead-range pruning, tier-aware
//! tool-output compression, and overflow recovery) inspired by Norma's `noa/`
//! and `noaadapter/` packages (`Apache-2.0`).
//!
//! Guarantees:
//! - `#![forbid(unsafe_code)]` (inherited from crate root).
//! - Pinned blocks and `thought_signature` records are never dropped or mutated.
//! - Truncated tool outputs retain a head, tail, and full SHA-256 digest of the
//!   omitted body so audit trails stay verifiable.
//! - Overflow recovery fails closed with [`NoaError::UnrecoverableOverflow`]
//!   when pinned blocks alone exceed `token_budget`.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;
use uuid::Uuid;

/// Retention tier for a materialized context block.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tier {
    Hot,
    Warm,
    Cold,
    Archived,
}

/// Kind of context block inside a [`MaterializedContext`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlockKind {
    System,
    User,
    Assistant,
    ToolCall,
    ToolOutput,
    ThoughtSignature,
}

/// One materialized block in the agent's context window.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContextBlock {
    pub id: Uuid,
    pub kind: BlockKind,
    pub tier: Tier,
    pub content: String,
    pub pinned: bool,
    pub superseded_by: Option<Uuid>,
    pub compressed_sha256: Option<String>,
}

impl ContextBlock {
    /// Conservative token estimate (~4 UTF-8 bytes per token, minimum 1).
    #[must_use]
    pub fn estimated_tokens(&self) -> usize {
        if self.content.is_empty() {
            0
        } else {
            self.content.len().div_ceil(4)
        }
    }
}

/// Errors emitted by NOA overflow recovery.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum NoaError {
    #[error("unrecoverable context overflow: {estimated} tokens remain > budget {budget}")]
    UnrecoverableOverflow { estimated: usize, budget: usize },
}

/// Outcome summary returned by [`recover_from_overflow`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecoveryReport {
    pub pruned_blocks: usize,
    pub compressed_outputs: usize,
    pub dropped_cold_blocks: usize,
    pub dropped_warm_blocks: usize,
    pub final_tokens: usize,
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hasher.finalize();
    let mut out = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write as _;
        let _ = write!(out, "{b:02x}");
    }
    out
}

/// Estimate total tokens across all blocks.
#[must_use]
pub fn estimate_total_tokens(blocks: &[ContextBlock]) -> usize {
    blocks.iter().map(ContextBlock::estimated_tokens).sum()
}

/// Remove blocks marked `superseded_by` while preserving pinned blocks and
/// `ThoughtSignature` entries unconditionally.
pub fn prune_dead_ranges(blocks: &mut Vec<ContextBlock>) -> usize {
    let before = blocks.len();
    blocks.retain(|b| b.pinned || b.kind == BlockKind::ThoughtSignature || b.superseded_by.is_none());
    before - blocks.len()
}

/// Deterministically compress a tool output preserving `head_bytes`,
/// `tail_bytes`, and the SHA-256 digest of the omitted middle slice.
#[must_use]
pub fn compress_tool_output(content: &str, head_bytes: usize, tail_bytes: usize) -> (String, String) {
    let full_sha = sha256_hex(content.as_bytes());
    if content.len() <= head_bytes.saturating_add(tail_bytes) {
        return (content.to_owned(), full_sha);
    }
    let mut head_end = head_bytes.min(content.len());
    while head_end > 0 && !content.is_char_boundary(head_end) {
        head_end -= 1;
    }
    let mut tail_start = content.len().saturating_sub(tail_bytes);
    while tail_start < content.len() && !content.is_char_boundary(tail_start) {
        tail_start += 1;
    }
    if tail_start <= head_end {
        return (content.to_owned(), full_sha);
    }
    let omitted = &content[head_end..tail_start];
    let omitted_sha = sha256_hex(omitted.as_bytes());
    let summary = format!(
        "{}\n...[omitted {} bytes sha256={} ]...\n{}",
        &content[..head_end],
        omitted.len(),
        omitted_sha,
        &content[tail_start..]
    );
    (summary, full_sha)
}

/// Progressively compact `blocks` until estimated tokens fit within `budget`.
///
/// Strategy order:
/// 1. Prune dead/superseded ranges (pinned & `ThoughtSignature` preserved).
/// 2. Compress unpinned `ToolOutput` blocks (head 128 B + tail 128 B + SHA-256).
/// 3. Drop unpinned `Archived` / `Cold` blocks.
/// 4. Drop unpinned `Warm` blocks.
/// 5. Fail closed with [`NoaError::UnrecoverableOverflow`] if still over budget.
pub fn recover_from_overflow(
    blocks: &mut Vec<ContextBlock>,
    budget: usize,
) -> Result<RecoveryReport, NoaError> {
    let mut report = RecoveryReport {
        pruned_blocks: 0,
        compressed_outputs: 0,
        dropped_cold_blocks: 0,
        dropped_warm_blocks: 0,
        final_tokens: estimate_total_tokens(blocks),
    };
    if report.final_tokens <= budget {
        return Ok(report);
    }

    report.pruned_blocks = prune_dead_ranges(blocks);
    report.final_tokens = estimate_total_tokens(blocks);
    if report.final_tokens <= budget {
        return Ok(report);
    }

    for b in blocks.iter_mut() {
        if !b.pinned && b.kind == BlockKind::ToolOutput && b.compressed_sha256.is_none() {
            let (compressed, sha) = compress_tool_output(&b.content, 128, 128);
            if compressed.len() < b.content.len() {
                b.content = compressed;
                b.compressed_sha256 = Some(sha);
                report.compressed_outputs += 1;
            }
        }
    }
    report.final_tokens = estimate_total_tokens(blocks);
    if report.final_tokens <= budget {
        return Ok(report);
    }

    let before_cold = blocks.len();
    blocks.retain(|b| {
        b.pinned
            || b.kind == BlockKind::ThoughtSignature
            || !matches!(b.tier, Tier::Archived | Tier::Cold)
    });
    report.dropped_cold_blocks = before_cold - blocks.len();
    report.final_tokens = estimate_total_tokens(blocks);
    if report.final_tokens <= budget {
        return Ok(report);
    }

    let before_warm = blocks.len();
    blocks.retain(|b| b.pinned || b.kind == BlockKind::ThoughtSignature || b.tier != Tier::Warm);
    report.dropped_warm_blocks = before_warm - blocks.len();
    report.final_tokens = estimate_total_tokens(blocks);
    if report.final_tokens <= budget {
        return Ok(report);
    }

    Err(NoaError::UnrecoverableOverflow {
        estimated: report.final_tokens,
        budget,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block(kind: BlockKind, tier: Tier, content: &str, pinned: bool) -> ContextBlock {
        ContextBlock {
            id: Uuid::new_v4(),
            kind,
            tier,
            content: content.to_owned(),
            pinned,
            superseded_by: None,
            compressed_sha256: None,
        }
    }

    #[test]
    fn prune_preserves_pinned_and_thought_signatures() {
        let mut dead_sig = block(BlockKind::ThoughtSignature, Tier::Cold, "sig", false);
        dead_sig.superseded_by = Some(Uuid::new_v4());
        let mut dead_pinned = block(BlockKind::System, Tier::Cold, "sys", true);
        dead_pinned.superseded_by = Some(Uuid::new_v4());
        let mut dead_user = block(BlockKind::User, Tier::Cold, "old", false);
        dead_user.superseded_by = Some(Uuid::new_v4());

        let mut blocks = vec![dead_sig, dead_pinned, dead_user];
        let removed = prune_dead_ranges(&mut blocks);
        assert_eq!(removed, 1);
        assert_eq!(blocks.len(), 2);
    }

    #[test]
    fn compress_tool_output_is_utf8_safe_and_digests_omitted() {
        let large = "α".repeat(500);
        let (summary, sha) = compress_tool_output(&large, 64, 64);
        assert_eq!(sha.len(), 64);
        assert!(summary.contains("omitted"));
        assert!(summary.contains("sha256="));
        assert!(summary.len() < large.len());
    }

    #[test]
    fn recover_from_overflow_compacts_progressively() {
        let mut blocks = vec![
            block(BlockKind::System, Tier::Hot, "core instructions", true),
            block(BlockKind::ToolOutput, Tier::Warm, &"x".repeat(4000), false),
            block(BlockKind::Assistant, Tier::Cold, &"c".repeat(2000), false),
        ];
        let report = recover_from_overflow(&mut blocks, 200).expect("should recover");
        assert_eq!(report.compressed_outputs, 1);
        assert_eq!(report.dropped_cold_blocks, 1);
        assert!(report.final_tokens <= 200);
    }

    #[test]
    fn recover_from_overflow_fails_closed_when_pinned_exceeds_budget() {
        let mut blocks = vec![block(BlockKind::System, Tier::Hot, &"p".repeat(1000), true)];
        let err = recover_from_overflow(&mut blocks, 10).unwrap_err();
        assert!(matches!(err, NoaError::UnrecoverableOverflow { .. }));
    }
}
