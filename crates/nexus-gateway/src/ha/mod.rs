//! Multi-node Active-Passive PostgreSQL HA support (`--features postgres`).
//!
//! Design invariant: every tenant's RFC 9162 Merkle log is a **strictly linear
//! hash chain** (`seq`, `prev_hash`). Active-Active dual writers would fork the
//! chain; this module enforces a single elected writer via a PostgreSQL
//! session-scoped advisory lock paired with a monotonic `fencing_epoch`.
//!
//! Single-node SQLite / local JSONL remains the default when `[ha]` is omitted
//! or `mode = "single_node"`.

pub mod leader;
#[cfg(feature = "postgres")]
pub mod migrate;
#[cfg(feature = "postgres")]
pub mod pg_auth_store;
#[cfg(feature = "postgres")]
pub mod pg_ops_store;
#[cfg(feature = "postgres")]
pub mod pg_payload_store;
#[cfg(feature = "postgres")]
pub mod pg_sync;
#[cfg(feature = "postgres")]
pub mod postgres_store;

use nexus_core::config::{HaConfig, HaMode};
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Canonical PostgreSQL advisory-lock key (`"NXZTHA\x00\x01"`).
pub const LOCK_KEY_NEXUS_WRITER: i64 = 0x4E58_5A54_4841_0001;

/// Logical lock row name in `leader_lease`.
pub const LEADER_LOCK_NAME: &str = "nexus-writer";

/// Embedded, idempotent, forward-only PostgreSQL migrations.
pub const MIGRATIONS: &[(&str, &str)] = &[
    (
        "0001_auth_and_ops",
        include_str!("migrations/0001_auth_and_ops.sql"),
    ),
    (
        "0002_evidence_plane",
        include_str!("migrations/0002_evidence_plane.sql"),
    ),
    (
        "0003_receipt_log_and_payloads",
        include_str!("migrations/0003_receipt_log_and_payloads.sql"),
    ),
    (
        "0004_a2a_tasks",
        include_str!("migrations/0004_a2a_tasks.sql"),
    ),
    (
        "0005_store_parity",
        include_str!("migrations/0005_store_parity.sql"),
    ),
    (
        "0006_auth_api_keys_parity",
        include_str!("migrations/0006_auth_api_keys_parity.sql"),
    ),
    (
        "0007_login_and_layouts_parity",
        include_str!("migrations/0007_login_and_layouts_parity.sql"),
    ),
];

/// Errors produced by HA leader election or fenced PostgreSQL writes.
#[derive(Debug, Error)]
pub enum HaError {
    /// A write was attempted with a stale `fencing_epoch` (split-brain prevented).
    #[error("stale fencing epoch {attempted} rejected; node is fenced")]
    Fenced { attempted: i64 },
    /// The node is currently standby and must not accept write traffic.
    #[error("node is in standby role and cannot accept writes")]
    Standby,
    /// Configuration or connection error.
    #[error("HA backend error: {0}")]
    Backend(String),
}

/// Runtime HA leadership role reported by `/readyz`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HaRole {
    /// Active writer holding the advisory lock (or single-node mode).
    Active,
    /// Warm standby polling the advisory lock; `/readyz` returns HTTP `503`.
    Standby,
}

impl HaRole {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Standby => "standby",
        }
    }
}

/// Lock-free readable snapshot exposed by `GET /readyz`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HaStatus {
    pub mode: HaMode,
    pub role: HaRole,
    pub holder_id: String,
    pub fencing_epoch: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_error: Option<String>,
}

impl HaStatus {
    /// Builds the initial status from gateway configuration.
    ///
    /// In `SingleNode` mode the node is immediately `Active` with epoch `0`.
    /// In `ActivePassivePostgres` mode it starts `Standby` until it actually
    /// acquires the PostgreSQL advisory lock and bumps `fencing_epoch`.
    #[must_use]
    pub fn initial(config: Option<&HaConfig>) -> Self {
        match config {
            Some(cfg) if cfg.mode == HaMode::ActivePassivePostgres => Self {
                mode: HaMode::ActivePassivePostgres,
                role: HaRole::Standby,
                holder_id: cfg.holder_id.clone(),
                fencing_epoch: 0,
                last_error: None,
            },
            Some(cfg) => Self {
                mode: HaMode::SingleNode,
                role: HaRole::Active,
                holder_id: cfg.holder_id.clone(),
                fencing_epoch: 0,
                last_error: None,
            },
            None => Self {
                mode: HaMode::SingleNode,
                role: HaRole::Active,
                holder_id: "single-node".to_owned(),
                fencing_epoch: 0,
                last_error: None,
            },
        }
    }

    /// Returns `true` when this node is allowed to receive write traffic.
    #[must_use]
    pub const fn is_writer_ready(&self) -> bool {
        matches!(self.role, HaRole::Active)
    }
}

/// Fenced INSERT SQL verifying `leader_lease.fencing_epoch` inside the same
/// statement so a demoted writer commits zero rows.
pub const FENCED_RECEIPT_INSERT_SQL: &str = r#"
INSERT INTO receipt_log (tenant_id, seq, prev_hash, payload_sha256, signed_json, fencing_epoch)
SELECT $1, $2, $3, $4, $5::text::jsonb, $6
WHERE (SELECT fencing_epoch FROM leader_lease WHERE lock_name = 'nexus-writer') = $6
"#;
