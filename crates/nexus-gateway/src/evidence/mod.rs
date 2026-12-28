//! Evidence Plane domain models, hexagonal `EvidenceStore` port, and
//! per-tenant rebuildable SQLite index (`acp-evidence.sqlite3`).
//!
//! `acp-receipts.jsonl` remains the sole canonical source of truth; the SQLite
//! index mirrors sealed evidence records for fast correlation, inventory,
//! oversight queue, and Annex IV queries and can be rebuilt from the log.

pub mod agent_bridge;
#[cfg(feature = "postgres")]
pub mod postgres_store;
pub mod receipt_verify;
pub mod schema;
pub mod sqlite_store;

use std::path::Path;

#[cfg(feature = "postgres")]
pub use postgres_store::PostgresEvidenceStore;
pub use receipt_verify::verify_evidence_receipt;
pub use schema::*;
pub use sqlite_store::SqliteEvidenceStore;

/// Errors returned by [`EvidenceStore`] operations.
#[derive(Debug, thiserror::Error)]
pub enum EvidenceError {
    /// I/O failure accessing the evidence database or log.
    #[error("evidence store I/O: {0}")]
    Io(#[from] std::io::Error),
    /// SQLite failure.
    #[error("evidence store database: {0}")]
    Database(#[from] rusqlite::Error),
    /// Serialization or JSON decoding failure.
    #[error("evidence store JSON: {0}")]
    Json(#[from] serde_json::Error),
    /// Business invariant violation (e.g., retention shortening, invalid transition).
    #[error("evidence invariant violation: {0}")]
    Invariant(String),
    /// Referenced record was not found.
    #[error("evidence record not found: {0}")]
    NotFound(String),
    /// Remote storage backend failure (e.g., PostgreSQL HA).
    #[error("evidence backend error: {0}")]
    Backend(String),
}

/// Filter criteria for listing AI systems.
#[derive(Debug, Default, Clone)]
pub struct SystemFilter {
    /// Optional risk tier filter.
    pub risk_tier: Option<RiskTier>,
    /// Optional operator role filter.
    pub role: Option<OperatorRole>,
}

/// Summary returned by [`EvidenceStore::rebuild_from_log`].
#[derive(Debug, Clone, Default, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RebuildStats {
    /// Total receipts scanned from the canonical JSONL log.
    pub scanned_receipts: usize,
    /// Evidence Plane receipts (`8..=13`) discovered in the log.
    pub evidence_receipts: usize,
}

/// Hexagonal port for Evidence Plane indexing and Art. 14 workflow state.
///
/// Implemented by [`SqliteEvidenceStore`] for single-node deployments; a future
/// Active-Passive Postgres HA backend implements this same trait without
/// altering canonical receipt bytes.
pub trait EvidenceStore: Send + Sync {
    /// Inserts or updates a versioned AI system record.
    fn upsert_system(&self, record: &AiSystemRecord) -> Result<(), EvidenceError>;
    /// Returns the latest version of `system_id`, if present.
    fn get_system(&self, system_id: &str) -> Result<Option<AiSystemRecord>, EvidenceError>;
    /// Returns all versions of `system_id`, newest first.
    fn list_system_versions(&self, system_id: &str) -> Result<Vec<AiSystemRecord>, EvidenceError>;
    /// Lists systems matching `filter` (latest version per `system_id`).
    fn list_systems(&self, filter: &SystemFilter) -> Result<Vec<AiSystemRecord>, EvidenceError>;
    /// Indexes a sealed `ProtocolEvent` receipt.
    fn index_protocol_event(&self, row: &IndexedProtocolEvent) -> Result<(), EvidenceError>;
    /// Queries indexed protocol events by `correlation_id`, ordered chronologically.
    fn query_by_correlation(
        &self,
        correlation_id: &str,
    ) -> Result<Vec<IndexedProtocolEvent>, EvidenceError>;
    /// Enqueues a new Art. 14 / AG-UI oversight interrupt.
    fn enqueue_oversight(&self, item: &OversightItem) -> Result<(), EvidenceError>;
    /// Fetches an oversight item by `interrupt_id`.
    fn get_oversight(&self, interrupt_id: &str) -> Result<Option<OversightItem>, EvidenceError>;
    /// Updates an existing oversight item state/decision.
    fn update_oversight(&self, item: &OversightItem) -> Result<(), EvidenceError>;
    /// Lists oversight items, lazily marking past-due pending/ack items as `Expired`.
    fn list_oversight(
        &self,
        state: Option<OversightState>,
        now_unix: u64,
    ) -> Result<Vec<OversightItem>, EvidenceError>;
    /// Lists all oversight items belonging to `thread_id`.
    fn list_oversight_by_thread(
        &self,
        thread_id: &str,
        now_unix: u64,
    ) -> Result<Vec<OversightItem>, EvidenceError>;
    /// Counts pending/acknowledged interrupts for `thread_id`.
    fn count_open_oversight_in_thread(&self, thread_id: &str) -> Result<usize, EvidenceError>;
    /// Persists an Annex IV `2(f)` change envelope.
    fn record_change_envelope(&self, env: &ChangeEnvelopeRecord) -> Result<(), EvidenceError>;
    /// Fetches a change envelope by `envelope_id`.
    fn get_change_envelope(
        &self,
        envelope_id: &str,
    ) -> Result<Option<ChangeEnvelopeRecord>, EvidenceError>;
    /// Lists change envelopes, optionally filtered by `system_id`.
    fn list_change_envelopes(
        &self,
        system_id: Option<&str>,
    ) -> Result<Vec<ChangeEnvelopeRecord>, EvidenceError>;
    /// Persists an Annex IV `2(g)` test report.
    fn record_test_report(&self, report: &TestReportRecord) -> Result<(), EvidenceError>;
    /// Lists test reports, optionally filtered by `system_id`.
    fn list_test_reports(
        &self,
        system_id: Option<&str>,
    ) -> Result<Vec<TestReportRecord>, EvidenceError>;
    /// Sets or extends a system's retention policy (forward-only ratchet).
    fn record_retention_policy(
        &self,
        policy: &EvidenceRetentionPolicy,
    ) -> Result<(), EvidenceError>;
    /// Reads the current retention policy for `system_id`.
    fn get_retention_policy(
        &self,
        system_id: &str,
    ) -> Result<Option<EvidenceRetentionPolicy>, EvidenceError>;
    /// Lists all configured retention policies.
    fn list_retention_policies(&self) -> Result<Vec<EvidenceRetentionPolicy>, EvidenceError>;
    /// Computes Art. 14 / Art. 72 operational metrics snapshot for this tenant.
    fn metrics_snapshot(&self, now_unix: u64) -> Result<EvidenceMetrics, EvidenceError>;
    /// Scans the canonical `hash-only` JSONL log and reports verified evidence
    /// receipt counts (`kindCode` `8..=13`). Because `acp-receipts.jsonl` stores
    /// only `HMAC-SHA-256` commitments, full metadata recovery requires the
    /// encrypted sidecar rather than the JSONL log alone.
    fn rebuild_from_log(&self, log_path: &Path) -> Result<RebuildStats, EvidenceError>;
}
