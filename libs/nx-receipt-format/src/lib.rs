#![forbid(unsafe_code)]

pub mod canonical;

use serde::{Deserialize, Serialize};

/// Supported receipt schema versions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReceiptVersion {
    #[serde(rename = "1.1")]
    V1_1,
    #[serde(rename = "1.2")]
    V1_2,
}

/// Receipt kind. Additive variants do not alter canonical bytes of existing kinds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReceiptKind {
    Decision,
    Observation,
    AuditGap,
    Posture,
    SessionEnd,
}

/// Optional reference to a posture receipt, omitted when None.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PostureRef {
    pub seq: u64,
    pub hash: String,
}

/// Optional reference to a predecessor chain after respawn/rollback, omitted when None.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PredecessorRef {
    #[serde(rename = "sessionId")]
    pub session_id: String,
    #[serde(rename = "lastSeq")]
    pub last_seq: u64,
    #[serde(rename = "terminalHash")]
    pub terminal_hash: String,
}

/// Payload for `ReceiptKind::Posture`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PosturePayload {
    pub e_tier: u8,
    pub i_tier: u8,
    pub a_tier: u8,
    pub k_tier: u8,
    pub platform: String,
    pub degraded: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host_is_nested: Option<bool>,
}

/// Payload for `ReceiptKind::SessionEnd` (close record).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionEndPayload {
    pub record_count: u64,
    pub session_hash: String,
    pub duration_ms: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anchor: Option<String>,
}
