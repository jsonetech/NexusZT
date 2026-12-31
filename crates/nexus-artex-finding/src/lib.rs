// SPDX-License-Identifier: Apache-2.0

//! NexusZT ARTEX finding layer.
//!
//! FindingRecorder → nx-receipt-format receipts, host-owned atomic write,
//! finding↔traffic binding, Merkle anchoring.
//!
//! # Design constraints (mirroring `nexus-acp` discipline)
//!
//! - `forbid(unsafe_code)` — no FFI, no unsafe blocks.
//! - Fail-closed: any finding/store/anchor failure yields an error, never
//!   silent degradation.
//! - Agents never synthesize evidence: the host owns the atomic write
//!   (finding + finding→traffic bindings).
//! - Findings are anchored as receipts in the Merkle log for tamper-evident
//!   audit.
//! - Clean-room concept-level design: no ARTEX Go source copied.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use nexus_artex_store::{ArtexFinding, ArtexFindingTraffic};
use nexus_artex_traffic::TrafficStore;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;
use tracing::{debug, instrument};
use uuid::Uuid;

// ===========================================================================
// Finding record
// ===========================================================================

/// Severity of a finding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FindingSeverity {
    Info,
    Low,
    Medium,
    High,
    Critical,
}

impl fmt::Display for FindingSeverity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FindingSeverity::Info => write!(f, "info"),
            FindingSeverity::Low => write!(f, "low"),
            FindingSeverity::Medium => write!(f, "medium"),
            FindingSeverity::High => write!(f, "high"),
            FindingSeverity::Critical => write!(f, "critical"),
        }
    }
}

/// A finding: a confirmed vulnerability (report_finding), distinct from a fact.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FindingRecord {
    pub id: Uuid,
    pub task_id: Uuid,
    pub title: String,
    pub description: String,
    pub severity: FindingSeverity,
    pub status: FindingStatus,
    pub receipt_id: Option<Uuid>, // linked receipt (anchored in Merkle log)
    pub created_at: u64,
    pub updated_at: u64,
}

impl FindingRecord {
    pub fn new(
        id: Uuid,
        task_id: Uuid,
        title: String,
        description: String,
        severity: FindingSeverity,
    ) -> Self {
        let now = now_seconds();
        Self {
            id,
            task_id,
            title,
            description,
            severity,
            status: FindingStatus::Open,
            receipt_id: None,
            created_at: now,
            updated_at: now,
        }
    }
}

/// Status of a finding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FindingStatus {
    Open,
    Fixed,
    Rejected,
    Duplicate,
}

impl fmt::Display for FindingStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FindingStatus::Open => write!(f, "open"),
            FindingStatus::Fixed => write!(f, "fixed"),
            FindingStatus::Rejected => write!(f, "rejected"),
            FindingStatus::Duplicate => write!(f, "duplicate"),
        }
    }
}

// ===========================================================================
// Finding errors
// ===========================================================================

#[derive(Debug, Error)]
pub enum FindingError {
    #[error("not found: {0}")]
    NotFound(String),
    #[error("already exists: {0}")]
    AlreadyExists(String),
    #[error("store failure: {0}")]
    StoreFailure(String),
    #[error("anchor failure: {0}")]
    AnchorFailure(String),
    #[error("invalid finding: {0}")]
    InvalidFinding(String),
    #[error("binding failure: {0}")]
    BindingFailure(String),
    #[error("traffic error: {0}")]
    TrafficError(String),
}

impl From<nexus_artex_traffic::TrafficError> for FindingError {
    fn from(e: nexus_artex_traffic::TrafficError) -> Self {
        FindingError::TrafficError(e.to_string())
    }
}

pub type FindingResult<T> = Result<T, FindingError>;

// ===========================================================================
// Finding store port (dyn-compatible)
// ===========================================================================

/// Persistence port for findings.
pub trait FindingStorePort: Send + Sync {
    fn create_finding<'a>(
        &'a self,
        finding: &'a ArtexFinding,
    ) -> Pin<Box<dyn Future<Output = FindingResult<Uuid>> + Send + 'a>>;

    fn get_finding<'a>(
        &'a self,
        id: Uuid,
    ) -> Pin<Box<dyn Future<Output = FindingResult<Option<ArtexFinding>>> + Send + 'a>>;

    fn list_findings_for_task<'a>(
        &'a self,
        task_id: Uuid,
    ) -> Pin<Box<dyn Future<Output = FindingResult<Vec<ArtexFinding>>> + Send + 'a>>;

    fn update_finding<'a>(
        &'a self,
        finding: &'a ArtexFinding,
    ) -> Pin<Box<dyn Future<Output = FindingResult<()>> + Send + 'a>>;

    fn bind_traffic<'a>(
        &'a self,
        binding: &'a ArtexFindingTraffic,
    ) -> Pin<Box<dyn Future<Output = FindingResult<Uuid>> + Send + 'a>>;

    fn list_traffic_for_finding<'a>(
        &'a self,
        finding_id: Uuid,
    ) -> Pin<Box<dyn Future<Output = FindingResult<Vec<ArtexFindingTraffic>>> + Send + 'a>>;
}

// ===========================================================================
// Anchor port (Merkle log)
// ===========================================================================

/// Anchor port: anchors a finding receipt into the Merkle log.
pub trait FindingAnchor: Send + Sync {
    fn anchor_receipt<'a>(
        &'a self,
        boundary_id: &'a str,
        hash: &'a [u8],
    ) -> Pin<Box<dyn Future<Output = FindingResult<String>> + Send + 'a>>;

    fn verify_anchor<'a>(
        &'a self,
        anchor_ref: &'a str,
    ) -> Pin<Box<dyn Future<Output = FindingResult<bool>> + Send + 'a>>;
}

/// No-op anchor for tests.
pub struct NoopFindingAnchor;

impl FindingAnchor for NoopFindingAnchor {
    fn anchor_receipt<'a>(
        &'a self,
        _boundary_id: &'a str,
        _hash: &'a [u8],
    ) -> Pin<Box<dyn Future<Output = FindingResult<String>> + Send + 'a>> {
        Box::pin(async move { Ok("noop-finding-anchor".into()) })
    }

    fn verify_anchor<'a>(
        &'a self,
        _anchor_ref: &'a str,
    ) -> Pin<Box<dyn Future<Output = FindingResult<bool>> + Send + 'a>> {
        Box::pin(async move { Ok(true) })
    }
}

/// Real [`FindingAnchor`] backed by [`nexus_acp::spi::Anchor`] and validated
/// with `nx-receipt-format` control-char rejection plus RFC 9162 Merkle roots.
///
/// Fail-closed:
/// - Rejects control characters in `boundary_id` (mitigates ACGS-class evasion).
/// - Rejects mismatched checkpoints returned by the underlying anchor provider.
/// - Rejects unknown, empty, tampered, or `noop-finding-anchor` refs in
///   [`Self::verify_anchor`].
pub struct SpiFindingAnchor {
    anchor: Arc<dyn nexus_acp::spi::Anchor>,
    state: Mutex<SpiAnchorState>,
}

#[derive(Default)]
struct SpiAnchorState {
    leaves: Vec<[u8; 32]>,
    receipts: BTreeMap<String, nexus_acp::spi::AnchorReceipt>,
}

impl SpiFindingAnchor {
    pub fn new(anchor: Arc<dyn nexus_acp::spi::Anchor>) -> Self {
        Self {
            anchor,
            state: Mutex::new(SpiAnchorState::default()),
        }
    }

    /// Number of anchored leaves recorded by this adapter.
    pub fn tree_size(&self) -> u64 {
        self.state.lock().unwrap().leaves.len() as u64
    }

    /// Build a canonical, control-character-validated receipt payload for a finding
    /// using `nx_receipt_format` schema metadata and `nexus_acp::receipt::canonical_strict`.
    pub fn build_receipt_payload(
        finding: &FindingRecord,
        boundary_id: &str,
    ) -> FindingResult<Vec<u8>> {
        nx_receipt_format::canonical::reject_control_chars("boundary_id", boundary_id)
            .map_err(|e| FindingError::InvalidFinding(e.to_string()))?;
        nx_receipt_format::canonical::reject_control_chars("title", &finding.title)
            .map_err(|e| FindingError::InvalidFinding(e.to_string()))?;

        let value = serde_json::json!({
            "v": nx_receipt_format::ReceiptVersion::V1_2,
            "kind": nx_receipt_format::ReceiptKind::Observation,
            "boundaryId": boundary_id,
            "findingId": finding.id.to_string(),
            "taskId": finding.task_id.to_string(),
            "severity": finding.severity.to_string(),
            "status": finding.status.to_string(),
            "title": finding.title,
        });
        nexus_acp::receipt::canonical_strict(&value)
            .map_err(|e| FindingError::InvalidFinding(e.to_string()))
    }
}

impl FindingAnchor for SpiFindingAnchor {
    fn anchor_receipt<'a>(
        &'a self,
        boundary_id: &'a str,
        hash: &'a [u8],
    ) -> Pin<Box<dyn Future<Output = FindingResult<String>> + Send + 'a>> {
        let boundary_id = boundary_id.to_owned();
        let hash = hash.to_vec();
        Box::pin(async move {
            nx_receipt_format::canonical::reject_control_chars("boundary_id", &boundary_id)
                .map_err(|e| FindingError::InvalidFinding(e.to_string()))?;

            let mut leaf_input = Vec::with_capacity(boundary_id.len() + 1 + hash.len());
            leaf_input.extend_from_slice(boundary_id.as_bytes());
            leaf_input.push(0x00);
            leaf_input.extend_from_slice(&hash);
            let leaf = nexus_acp::merkle::leaf_hash_bytes(&leaf_input);

            let (checkpoint, next_leaves) = {
                let state = self.state.lock().unwrap();
                let mut leaves = state.leaves.clone();
                leaves.push(leaf);
                let root = nexus_acp::merkle::merkle_root(&leaves);
                (
                    nexus_acp::spi::Checkpoint {
                        tree_size: leaves.len() as u64,
                        root,
                    },
                    leaves,
                )
            };

            let receipt = self
                .anchor
                .publish(&checkpoint)
                .map_err(|e| FindingError::AnchorFailure(e.to_string()))?;

            if receipt.checkpoint != checkpoint {
                return Err(FindingError::AnchorFailure(
                    "anchor returned mismatched checkpoint".to_string(),
                ));
            }

            let root_hex = nexus_acp::receipt::sha256_hex(&receipt.checkpoint.root);
            let token_hex = nexus_acp::receipt::sha256_hex(&receipt.token);
            let anchor_ref = format!(
                "acp-anchor:{}:{}:{}",
                receipt.checkpoint.tree_size,
                &root_hex[..16],
                &token_hex[..16]
            );

            let mut state = self.state.lock().unwrap();
            state.leaves = next_leaves;
            state.receipts.insert(anchor_ref.clone(), receipt);
            Ok(anchor_ref)
        })
    }

    fn verify_anchor<'a>(
        &'a self,
        anchor_ref: &'a str,
    ) -> Pin<Box<dyn Future<Output = FindingResult<bool>> + Send + 'a>> {
        let anchor_ref = anchor_ref.to_owned();
        Box::pin(async move {
            let state = self.state.lock().unwrap();
            let Some(receipt) = state.receipts.get(&anchor_ref) else {
                return Ok(false);
            };
            let root_hex = nexus_acp::receipt::sha256_hex(&receipt.checkpoint.root);
            let token_hex = nexus_acp::receipt::sha256_hex(&receipt.token);
            let expected = format!(
                "acp-anchor:{}:{}:{}",
                receipt.checkpoint.tree_size,
                &root_hex[..16],
                &token_hex[..16]
            );
            Ok(anchor_ref == expected)
        })
    }
}

// ===========================================================================
// Finding receipt (links finding → Merkle log)
// ===========================================================================

/// A receipt linking a finding to its Merkle log anchor.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FindingReceipt {
    pub id: Uuid,
    pub finding_id: Uuid,
    pub receipt_hash: String,
    pub anchor_ref: Option<String>,
    pub created_at: u64,
}

impl FindingReceipt {
    pub fn new(id: Uuid, finding_id: Uuid, receipt_hash: String) -> Self {
        Self {
            id,
            finding_id,
            receipt_hash,
            anchor_ref: None,
            created_at: now_seconds(),
        }
    }
}

// ===========================================================================
// FindingRecorder trait (the core interface)
// ===========================================================================

/// The core interface for recording findings.
///
/// Agents never synthesize evidence: the host owns the atomic write
/// (finding + finding→traffic bindings).
pub trait FindingRecorder: Send + Sync {
    fn record_finding<'a>(
        &'a self,
        task_id: Uuid,
        title: String,
        description: String,
        severity: FindingSeverity,
    ) -> Pin<Box<dyn Future<Output = FindingResult<Uuid>> + Send + 'a>>;

    fn bind_for_task<'a>(
        &'a self,
        finding_id: Uuid,
        exchange_id: Uuid,
    ) -> Pin<Box<dyn Future<Output = FindingResult<Uuid>> + Send + 'a>>;

    fn bind_better_for_task<'a>(
        &'a self,
        finding_id: Uuid,
        exchange_id: Uuid,
    ) -> Pin<Box<dyn Future<Output = FindingResult<Uuid>> + Send + 'a>>;

    fn traffic_exists_for_task<'a>(
        &'a self,
        task_id: Uuid,
        exchange_id: Uuid,
    ) -> Pin<Box<dyn Future<Output = FindingResult<bool>> + Send + 'a>>;

    fn traffic_exists<'a>(
        &'a self,
        exchange_id: Uuid,
    ) -> Pin<Box<dyn Future<Output = FindingResult<bool>> + Send + 'a>>;

    fn anchor_finding<'a>(
        &'a self,
        finding_id: Uuid,
        boundary_id: &'a str,
    ) -> Pin<Box<dyn Future<Output = FindingResult<String>> + Send + 'a>>;

    fn get_finding<'a>(
        &'a self,
        id: Uuid,
    ) -> Pin<Box<dyn Future<Output = FindingResult<Option<FindingRecord>>> + Send + 'a>>;

    fn list_findings_for_task<'a>(
        &'a self,
        task_id: Uuid,
    ) -> Pin<Box<dyn Future<Output = FindingResult<Vec<FindingRecord>>> + Send + 'a>>;

    fn verify_finding_anchor<'a>(
        &'a self,
        finding_id: Uuid,
    ) -> Pin<Box<dyn Future<Output = FindingResult<bool>> + Send + 'a>>;
}

// ===========================================================================
// Finding manager
// ===========================================================================

/// Manages findings: record, bind traffic, anchor as receipts.
///
/// This is the core of the ARTEX finding layer: findings are recorded
/// atomically, bound to traffic evidence, and anchored as receipts in the
/// Merkle log for tamper-evident audit.
pub struct FindingManager {
    finding_store: Arc<dyn FindingStorePort>,
    traffic_store: Arc<dyn TrafficStore>,
    anchor: Arc<dyn FindingAnchor>,
    findings: Mutex<BTreeMap<Uuid, FindingRecord>>,
    receipts: Mutex<BTreeMap<Uuid, FindingReceipt>>,
}

impl FindingManager {
    pub fn new(
        finding_store: Arc<dyn FindingStorePort>,
        traffic_store: Arc<dyn TrafficStore>,
        anchor: Arc<dyn FindingAnchor>,
    ) -> Self {
        Self {
            finding_store,
            traffic_store,
            anchor,
            findings: Mutex::new(BTreeMap::new()),
            receipts: Mutex::new(BTreeMap::new()),
        }
    }

    /// Record a new finding atomically.
    #[instrument(skip(self, title, description), fields(task_id, severity))]
    pub async fn record_finding(
        &self,
        task_id: Uuid,
        title: String,
        description: String,
        severity: FindingSeverity,
    ) -> FindingResult<Uuid> {
        let id = Uuid::new_v4();
        let now = now_seconds();

        let finding = FindingRecord {
            id,
            task_id,
            title: title.clone(),
            description: description.clone(),
            severity,
            status: FindingStatus::Open,
            receipt_id: None,
            created_at: now,
            updated_at: now,
        };

        // Persist to store.
        let artex_finding = ArtexFinding {
            id,
            task_id,
            title: finding.title.clone(),
            severity: finding.severity.to_string(),
            status: "open".into(),
            receipt_id: None,
        };
        self.finding_store.create_finding(&artex_finding).await?;

        // Store locally.
        self.findings
            .lock()
            .unwrap()
            .insert(finding.id, finding.clone());

        debug!(
            task_id = ?task_id,
            finding_id = ?id,
            severity = ?severity,
            "finding recorded"
        );

        Ok(id)
    }

    /// Bind a traffic exchange to a finding as evidence.
    #[instrument(skip(self), fields(finding_id, exchange_id))]
    pub async fn bind_for_task(&self, finding_id: Uuid, exchange_id: Uuid) -> FindingResult<Uuid> {
        // Verify the exchange exists.
        let exchange = self
            .traffic_store
            .get_exchange(exchange_id)
            .await?
            .ok_or_else(|| FindingError::NotFound(format!("exchange {exchange_id}")))?;

        // Verify the finding exists and owns the same task as the exchange (I6).
        let finding = self
            .get_finding(finding_id)
            .await?
            .ok_or_else(|| FindingError::NotFound(format!("finding {finding_id}")))?;
        if exchange.task_id != finding.task_id {
            return Err(FindingError::InvalidFinding(format!(
                "cross-task traffic binding rejected: finding {finding_id} belongs to task {} but exchange {exchange_id} belongs to task {}",
                finding.task_id, exchange.task_id
            )));
        }

        // Create the binding.
        let binding = ArtexFindingTraffic {
            id: Uuid::new_v4(),
            finding_id,
            exchange_id,
        };
        let binding_id = self.finding_store.bind_traffic(&binding).await?;

        debug!(
            finding_id = ?finding_id,
            exchange_id = ?exchange_id,
            binding_id = ?binding_id,
            "finding→traffic bound"
        );

        Ok(binding_id)
    }

    /// Bind better proof to a finding (replace/augment existing binding).
    ///
    /// This creates a new binding without removing the old one, preserving
    /// the history of evidence bindings.
    pub async fn bind_better_for_task(
        &self,
        finding_id: Uuid,
        exchange_id: Uuid,
    ) -> FindingResult<Uuid> {
        // Same as bind_for_task but semantically indicates a better proof.
        self.bind_for_task(finding_id, exchange_id).await
    }

    /// Check if traffic exists for a task.
    pub async fn traffic_exists_for_task(
        &self,
        task_id: Uuid,
        exchange_id: Uuid,
    ) -> FindingResult<bool> {
        // Verify the exchange exists and belongs to the task.
        let exchange = self.traffic_store.get_exchange(exchange_id).await?;
        match exchange {
            Some(ex) if ex.task_id == task_id => Ok(true),
            _ => Ok(false),
        }
    }

    /// Check if traffic exists globally.
    pub async fn traffic_exists(&self, exchange_id: Uuid) -> FindingResult<bool> {
        Ok(self
            .traffic_store
            .get_exchange(exchange_id)
            .await?
            .is_some())
    }

    /// Anchor a finding as a receipt in the Merkle log.
    #[instrument(skip(self), fields(finding_id, boundary_id))]
    pub async fn anchor_finding(
        &self,
        finding_id: Uuid,
        boundary_id: &str,
    ) -> FindingResult<String> {
        let finding = self
            .get_finding(finding_id)
            .await?
            .ok_or_else(|| FindingError::NotFound(format!("finding {finding_id}")))?;

        // Check if already anchored.
        if finding.receipt_id.is_some() {
            return Err(FindingError::InvalidFinding(format!(
                "finding {finding_id} already anchored"
            )));
        }

        // Compute receipt hash from finding content.
        let receipt_hash = compute_finding_hash(&finding);

        let receipt = FindingReceipt::new(Uuid::new_v4(), finding_id, receipt_hash.clone());

        // Anchor the receipt hash in the Merkle log.
        let anchor_ref = self
            .anchor
            .anchor_receipt(boundary_id, receipt_hash.as_bytes())
            .await?;

        // Update the receipt.
        let mut receipt = receipt;
        receipt.anchor_ref = Some(anchor_ref.clone());
        self.receipts
            .lock()
            .unwrap()
            .insert(receipt.id, receipt.clone());

        // Update the finding to reference the receipt.
        let mut finding = finding;
        finding.receipt_id = Some(receipt.id);
        finding.status = FindingStatus::Open; // finding remains open, now anchored
        let finding_clone = finding.clone();
        self.finding_store
            .update_finding(&ArtexFinding {
                id: finding_clone.id,
                task_id: finding_clone.task_id,
                title: finding_clone.title.clone(),
                severity: finding_clone.severity.to_string(),
                status: finding_clone.status.to_string(),
                receipt_id: Some(receipt.id),
            })
            .await?;

        // Update local finding.
        self.findings
            .lock()
            .unwrap()
            .insert(finding_clone.id, finding_clone);

        debug!(
            finding_id = ?finding_id,
            receipt_id = ?receipt.id,
            anchor_ref,
            "finding anchored as receipt"
        );

        Ok(anchor_ref)
    }

    /// Get a finding by id.
    pub async fn get_finding(&self, id: Uuid) -> FindingResult<Option<FindingRecord>> {
        Ok(self.findings.lock().unwrap().get(&id).cloned())
    }

    /// List findings for a task.
    pub async fn list_findings_for_task(&self, task_id: Uuid) -> FindingResult<Vec<FindingRecord>> {
        Ok(self
            .findings
            .lock()
            .unwrap()
            .values()
            .filter(|f| f.task_id == task_id)
            .cloned()
            .collect())
    }

    /// Verify a finding's anchor (chain integrity).
    pub async fn verify_finding_anchor(&self, finding_id: Uuid) -> FindingResult<bool> {
        let finding = self
            .get_finding(finding_id)
            .await?
            .ok_or_else(|| FindingError::NotFound(format!("finding {finding_id}")))?;

        let receipt_id = finding.receipt_id.ok_or_else(|| {
            FindingError::InvalidFinding(format!("finding {finding_id} has no receipt"))
        })?;

        let receipt = self
            .receipts
            .lock()
            .unwrap()
            .get(&receipt_id)
            .cloned()
            .ok_or_else(|| FindingError::NotFound(format!("receipt {receipt_id}")))?;

        let anchor_ref = receipt.anchor_ref.ok_or_else(|| {
            FindingError::InvalidFinding(format!("receipt {receipt_id} has no anchor"))
        })?;

        self.anchor.verify_anchor(&anchor_ref).await
    }

    /// Returns the number of findings for a task.
    pub async fn count_findings_for_task(&self, task_id: Uuid) -> FindingResult<usize> {
        Ok(self
            .findings
            .lock()
            .unwrap()
            .values()
            .filter(|f| f.task_id == task_id)
            .count())
    }

    /// Returns the receipt for a finding, if anchored.
    pub async fn get_finding_receipt(
        &self,
        finding_id: Uuid,
    ) -> FindingResult<Option<FindingReceipt>> {
        let finding = self
            .get_finding(finding_id)
            .await?
            .ok_or_else(|| FindingError::NotFound(format!("finding {finding_id}")))?;
        match finding.receipt_id {
            Some(receipt_id) => Ok(self.receipts.lock().unwrap().get(&receipt_id).cloned()),
            None => Ok(None),
        }
    }
}

/// Compute a hash for a finding receipt.
fn compute_finding_hash(finding: &FindingRecord) -> String {
    let mut hasher = Sha256::new();
    hasher.update(finding.id.as_bytes());
    hasher.update(finding.task_id.as_bytes());
    hasher.update(finding.title.as_bytes());
    hasher.update(finding.description.as_bytes());
    hasher.update(finding.severity.to_string().as_bytes());
    hasher.update(finding.status.to_string().as_bytes());
    hasher.update(finding.created_at.to_string().as_bytes());
    hasher.update(finding.updated_at.to_string().as_bytes());
    const CHARS: &[u8; 16] = b"0123456789abcdef";
    let result = hasher.finalize();
    let mut out = String::with_capacity(result.len() * 2);
    for &b in &result {
        out.push(CHARS[(b >> 4) as usize] as char);
        out.push(CHARS[(b & 0x0F) as usize] as char);
    }
    out
}

/// Current time in seconds since Unix epoch.
fn now_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

// ===========================================================================
// Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use nexus_artex_traffic::Exchange;

    pub struct TestFindingStore {
        findings: Mutex<BTreeMap<Uuid, ArtexFinding>>,
        traffic_bindings: Mutex<BTreeMap<Uuid, ArtexFindingTraffic>>,
    }

    impl TestFindingStore {
        pub fn new() -> Self {
            Self {
                findings: Mutex::new(BTreeMap::new()),
                traffic_bindings: Mutex::new(BTreeMap::new()),
            }
        }
    }

    #[async_trait::async_trait]
    impl FindingStorePort for TestFindingStore {
        fn create_finding<'a>(
            &'a self,
            finding: &'a ArtexFinding,
        ) -> Pin<Box<dyn Future<Output = FindingResult<Uuid>> + Send + 'a>> {
            let finding_clone = finding.clone();
            let id = finding_clone.id;
            let mut findings = self.findings.lock().unwrap().clone();
            Box::pin(async move {
                findings.insert(id, finding_clone);
                Ok(id)
            })
        }

        fn get_finding<'a>(
            &'a self,
            id: Uuid,
        ) -> Pin<Box<dyn Future<Output = FindingResult<Option<ArtexFinding>>> + Send + 'a>>
        {
            let findings = self.findings.lock().unwrap().clone();
            Box::pin(async move { Ok(findings.get(&id).cloned()) })
        }

        fn list_findings_for_task<'a>(
            &'a self,
            task_id: Uuid,
        ) -> Pin<Box<dyn Future<Output = FindingResult<Vec<ArtexFinding>>> + Send + 'a>> {
            let findings = self.findings.lock().unwrap().clone();
            Box::pin(async move {
                Ok(findings
                    .values()
                    .filter(|f| f.task_id == task_id)
                    .cloned()
                    .collect())
            })
        }

        fn update_finding<'a>(
            &'a self,
            finding: &'a ArtexFinding,
        ) -> Pin<Box<dyn Future<Output = FindingResult<()>> + Send + 'a>> {
            let mut findings = self.findings.lock().unwrap().clone();
            Box::pin(async move {
                findings.insert(finding.id, finding.clone());
                Ok(())
            })
        }

        fn bind_traffic<'a>(
            &'a self,
            binding: &'a ArtexFindingTraffic,
        ) -> Pin<Box<dyn Future<Output = FindingResult<Uuid>> + Send + 'a>> {
            let id = binding.id;
            let mut traffic_bindings = self.traffic_bindings.lock().unwrap().clone();
            Box::pin(async move {
                traffic_bindings.insert(id, binding.clone());
                Ok(id)
            })
        }

        fn list_traffic_for_finding<'a>(
            &'a self,
            finding_id: Uuid,
        ) -> Pin<Box<dyn Future<Output = FindingResult<Vec<ArtexFindingTraffic>>> + Send + 'a>>
        {
            let traffic_bindings = self.traffic_bindings.lock().unwrap().clone();
            Box::pin(async move {
                Ok(traffic_bindings
                    .values()
                    .filter(|b| b.finding_id == finding_id)
                    .cloned()
                    .collect())
            })
        }
    }

    #[tokio::test]
    async fn record_and_get_finding() {
        let finding_store: Arc<dyn FindingStorePort> = Arc::new(TestFindingStore::new());
        let traffic_store: Arc<dyn TrafficStore> =
            Arc::new(nexus_artex_traffic::MemoryTrafficStore::new());
        let anchor: Arc<dyn FindingAnchor> = Arc::new(NoopFindingAnchor);
        let mgr = FindingManager::new(finding_store, traffic_store, anchor);

        let task_id = Uuid::new_v4();
        let id = mgr
            .record_finding(
                task_id,
                "SQL injection".into(),
                "User input not sanitized".into(),
                FindingSeverity::High,
            )
            .await
            .unwrap();

        let finding = mgr.get_finding(id).await.unwrap().unwrap();
        assert_eq!(finding.title, "SQL injection");
        assert_eq!(finding.severity, FindingSeverity::High);
        assert_eq!(finding.status, FindingStatus::Open);
    }

    #[tokio::test]
    async fn bind_traffic_to_finding() {
        let finding_store: Arc<dyn FindingStorePort> = Arc::new(TestFindingStore::new());
        let traffic_store: Arc<dyn TrafficStore> =
            Arc::new(nexus_artex_traffic::MemoryTrafficStore::new());
        let anchor: Arc<dyn FindingAnchor> = Arc::new(NoopFindingAnchor);
        let mgr = FindingManager::new(finding_store, traffic_store, anchor);

        let task_id = Uuid::new_v4();
        let finding_id = mgr
            .record_finding(task_id, "test".into(), "desc".into(), FindingSeverity::Low)
            .await
            .unwrap();

        // First create an exchange.
        let exchange_id = Uuid::new_v4();
        mgr.traffic_store
            .create_exchange(&Exchange {
                id: exchange_id,
                parent_id: None,
                task_id,
                timestamp: 1,
                request_hash: "req".into(),
                response_hash: "resp".into(),
                hash_prev: "".into(),
                hash_self: "hash1".into(),
            })
            .await
            .unwrap();

        let binding_id = mgr.bind_for_task(finding_id, exchange_id).await.unwrap();
        assert!(!binding_id.is_nil());

        // Verify traffic exists for task.
        assert!(mgr
            .traffic_exists_for_task(task_id, exchange_id)
            .await
            .unwrap());
    }

    #[tokio::test]
    async fn anchor_finding_creates_receipt() {
        let finding_store: Arc<dyn FindingStorePort> = Arc::new(TestFindingStore::new());
        let traffic_store: Arc<dyn TrafficStore> =
            Arc::new(nexus_artex_traffic::MemoryTrafficStore::new());
        let anchor: Arc<dyn FindingAnchor> = Arc::new(NoopFindingAnchor);
        let mgr = FindingManager::new(finding_store, traffic_store, anchor);

        let task_id = Uuid::new_v4();
        let finding_id = mgr
            .record_finding(
                task_id,
                "test".into(),
                "desc".into(),
                FindingSeverity::Medium,
            )
            .await
            .unwrap();

        let anchor_ref = mgr.anchor_finding(finding_id, "boundary-1").await.unwrap();
        assert!(!anchor_ref.is_empty());

        // Verify the finding is now anchored.
        assert!(mgr.verify_finding_anchor(finding_id).await.unwrap());

        // Get the receipt.
        let receipt = mgr.get_finding_receipt(finding_id).await.unwrap().unwrap();
        assert_eq!(receipt.finding_id, finding_id);
    }

    #[tokio::test]
    async fn finding_not_found() {
        let finding_store: Arc<dyn FindingStorePort> = Arc::new(TestFindingStore::new());
        let traffic_store: Arc<dyn TrafficStore> =
            Arc::new(nexus_artex_traffic::MemoryTrafficStore::new());
        let anchor: Arc<dyn FindingAnchor> = Arc::new(NoopFindingAnchor);
        let mgr = FindingManager::new(finding_store, traffic_store, anchor);

        let cap = mgr.get_finding(Uuid::new_v4()).await.unwrap();
        assert!(cap.is_none());
    }

    #[tokio::test]
    async fn count_findings_for_task() {
        let finding_store: Arc<dyn FindingStorePort> = Arc::new(TestFindingStore::new());
        let traffic_store: Arc<dyn TrafficStore> =
            Arc::new(nexus_artex_traffic::MemoryTrafficStore::new());
        let anchor: Arc<dyn FindingAnchor> = Arc::new(NoopFindingAnchor);
        let mgr = FindingManager::new(finding_store, traffic_store, anchor);

        let task_id = Uuid::new_v4();
        mgr.record_finding(task_id, "f1".into(), "d1".into(), FindingSeverity::Low)
            .await
            .unwrap();
        mgr.record_finding(task_id, "f2".into(), "d2".into(), FindingSeverity::High)
            .await
            .unwrap();

        let count = mgr.count_findings_for_task(task_id).await.unwrap();
        assert_eq!(count, 2);
    }
}
