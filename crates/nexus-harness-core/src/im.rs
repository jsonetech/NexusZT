// SPDX-License-Identifier: Apache-2.0
//! Production-grade clean-room port of `deepseek-ai/deepseek-harness`
//! (`docs/subsystems/im.md`, MIT).
//!
//! Global IM chat/message keys, idempotent publication receipt ledger
//! (conflict on differing content digest, never auto-resending `uncertain`),
//! and inbound media SSRF/scheme guard.

use std::collections::BTreeMap;
use std::net::IpAddr;

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Delivery mode for hosted IM sessions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ImDeliveryMode {
    Steer,
    Followup,
    Inject,
}

/// Durable outcome of an outbound IM publication.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ImSendOutcome {
    Confirmed,
    Failed,
    Uncertain,
    Partial,
}

/// One idempotent publication receipt keyed by `operation_id`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImReceipt {
    pub operation_id: String,
    pub content_digest: String,
    pub outcome: ImSendOutcome,
}

/// Errors produced by IM receipt or media validation.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ImError {
    #[error("conflict: operation_id '{0}' already recorded with different content")]
    Conflict(String),
    #[error("media rejected: {0}")]
    MediaRejected(String),
}

/// Builds a global IM chat key `${bot}|${chat_id}`.
#[must_use]
pub fn im_chat_key(bot: &str, chat_id: &str) -> String {
    format!("{bot}|{chat_id}")
}

/// Builds a global IM message key `${bot}|${message_id}`.
#[must_use]
pub fn im_message_key(bot: &str, message_id: &str) -> String {
    format!("{bot}|{message_id}")
}

/// Idempotent outbound publication receipt ledger.
#[derive(Debug, Default)]
pub struct ImReceiptStore {
    receipts: BTreeMap<String, ImReceipt>,
}

impl ImReceiptStore {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Records a receipt or replays the existing one; rejects conflicting content digests.
    pub fn record_or_replay(
        &mut self,
        operation_id: &str,
        content_digest: &str,
        outcome: ImSendOutcome,
    ) -> Result<ImReceipt, ImError> {
        if let Some(existing) = self.receipts.get(operation_id) {
            if existing.content_digest != content_digest {
                return Err(ImError::Conflict(operation_id.to_owned()));
            }
            return Ok(existing.clone());
        }
        let rec = ImReceipt {
            operation_id: operation_id.to_owned(),
            content_digest: content_digest.to_owned(),
            outcome,
        };
        self.receipts.insert(operation_id.to_owned(), rec.clone());
        Ok(rec)
    }

    #[must_use]
    pub fn get(&self, operation_id: &str) -> Option<&ImReceipt> {
        self.receipts.get(operation_id)
    }
}

/// Validates inbound media URLs: allows `data:`/`base64:`, rejects `file:` and
/// loopback/private/link-local/multicast literal hosts.
pub fn validate_received_media_url(url: &str) -> Result<(), ImError> {
    let trimmed = url.trim();
    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("data:") || lower.starts_with("base64:") {
        return Ok(());
    }
    if lower.starts_with("file:") {
        return Err(ImError::MediaRejected("file: scheme is forbidden".into()));
    }
    let Some(rest) = lower
        .strip_prefix("http://")
        .or_else(|| lower.strip_prefix("https://"))
    else {
        return Err(ImError::MediaRejected("unsupported media scheme".into()));
    };
    let host_port = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host = if let Some(after) = host_port.strip_prefix('[') {
        after.split(']').next().unwrap_or("")
    } else {
        host_port.split(':').next().unwrap_or("")
    };
    if host.is_empty() || host == "localhost" {
        return Err(ImError::MediaRejected("loopback host is forbidden".into()));
    }
    if let Ok(ip) = host.parse::<IpAddr>() {
        let blocked = match ip {
            IpAddr::V4(v4) => {
                v4.is_loopback() || v4.is_private() || v4.is_link_local() || v4.is_multicast()
            }
            IpAddr::V6(v6) => v6.is_loopback() || v6.is_multicast(),
        };
        if blocked {
            return Err(ImError::MediaRejected(
                "private/loopback/link-local/multicast IP is forbidden".into(),
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn receipt_store_replays_matching_digest_and_rejects_conflict() {
        let mut store = ImReceiptStore::new();
        let r1 = store
            .record_or_replay("op-1", "sha-a", ImSendOutcome::Confirmed)
            .unwrap();
        let r2 = store
            .record_or_replay("op-1", "sha-a", ImSendOutcome::Failed)
            .unwrap();
        assert_eq!(r1.outcome, ImSendOutcome::Confirmed);
        assert_eq!(r2.outcome, ImSendOutcome::Confirmed);
        assert_eq!(
            store.record_or_replay("op-1", "sha-b", ImSendOutcome::Confirmed),
            Err(ImError::Conflict("op-1".into()))
        );
    }

    #[test]
    fn media_guard_blocks_file_and_internal_addresses() {
        assert!(validate_received_media_url("data:image/png;base64,AA==").is_ok());
        assert!(validate_received_media_url("https://example.com/a.png").is_ok());
        assert!(validate_received_media_url("file:///etc/passwd").is_err());
        assert!(validate_received_media_url("http://127.0.0.1/x").is_err());
        assert!(validate_received_media_url("http://10.0.0.5/x").is_err());
        assert!(validate_received_media_url("http://169.254.169.254/latest").is_err());
    }
}
