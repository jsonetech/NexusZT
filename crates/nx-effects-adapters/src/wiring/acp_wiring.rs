//! WIRE-1..3 — implemented against the real `nexus-acp` APIs.
//!
//!  WIRE-1  `nexus-acp` is a pure, sync, dependency-free crate (no async pool,
//!          no `MerkleTree` struct). It exposes free RFC 9162 functions
//!          (`merkle_root`, `leaf_hash_bytes`), strict canonicalization
//!          (`canonical_strict`), and durable line appending
//!          (`append_line_durably` with sidecar lock + `sync_data`).
//!  WIRE-2  The pure `nexus-acp` core does not assign a server-side
//!          `receipt_id`; `AcpAppend::receipt_id` is left `None` so `AcpSealer`
//!          derives a stable deterministic identifier.
//!  WIRE-3  The executor JSON is the receipt PAYLOAD. It is re-canonicalized
//!          via `nexus_acp::canonical_strict` and hashed via
//!          `nexus_acp::merkle::leaf_hash_bytes` before durable append.
//!  Extra   Complete corrupt lines in the log map to `AcpError::Corrupt`
//!          (never `Other`), triggering `AcpSealer`'s permanent latch (I11).

use crate::acp::{AcpAppend, AcpError, AcpHead, AcpLog, AcpSealer};
use nexus_acp::anchor::{anchor_with_failover, AnchorStatus, TsaResponse};
use nexus_acp::merkle::{leaf_hash_bytes, merkle_root};
use nexus_acp::receipt::{append_line_durably, canonical_strict, encode_hex, ReceiptError};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

/// Sync, durable RFC 9162 append-only log backed by `nexus-acp` primitives.
#[derive(Debug)]
pub struct RealAcp {
    path: PathBuf,
    leaves: Vec<[u8; 32]>,
}

impl RealAcp {
    /// Opens or initializes a durable JSONL receipt log at `path`.
    ///
    /// Every existing non-empty line is strictly parsed and canonicalized with
    /// `nexus_acp::canonical_strict`. Any corrupt complete line fails closed
    /// with `AcpError::Corrupt`.
    pub fn open(path: impl Into<PathBuf>) -> Result<Self, AcpError> {
        let path = path.into();
        let mut leaves = Vec::new();
        if path.exists() {
            let content = fs::read_to_string(&path).map_err(|e| AcpError::Other(e.to_string()))?;
            for line in content.lines() {
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }
                let val: Value = serde_json::from_str(trimmed).map_err(|_| AcpError::Corrupt)?;
                let canon = canonical_strict(&val).map_err(map_receipt_err)?;
                leaves.push(leaf_hash_bytes(&canon));
            }
        }
        Ok(Self { path, leaves })
    }

    /// Returns the filesystem path of the backing durable log.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Attempts to anchor the current RFC 9162 Merkle root across ordered TSA
    /// providers using `nexus_acp::anchor::anchor_with_failover`.
    pub fn anchor_head<F>(&self, providers: &[F]) -> AnchorStatus
    where
        F: Fn(&[u8; 32]) -> Result<TsaResponse, &'static str>,
    {
        let root = merkle_root(&self.leaves);
        anchor_with_failover(root, providers)
    }
}

fn map_receipt_err(err: ReceiptError) -> AcpError {
    match err {
        ReceiptError::Io(e) => AcpError::Other(e.to_string()),
        ReceiptError::FloatForbidden
        | ReceiptError::DuplicateKey(_)
        | ReceiptError::InvalidHex(_)
        | ReceiptError::InvalidLength { .. }
        | ReceiptError::VerificationFailed(_)
        | ReceiptError::ChainFork(_)
        | ReceiptError::NestingTooDeep { .. }
        | ReceiptError::Json(_) => AcpError::Corrupt,
    }
}

impl AcpLog for RealAcp {
    fn append(&mut self, payload_canonical: &[u8]) -> Result<AcpAppend, AcpError> {
        let val: Value =
            serde_json::from_slice(payload_canonical).map_err(|_| AcpError::Corrupt)?;
        let canon = canonical_strict(&val).map_err(map_receipt_err)?;
        let leaf = leaf_hash_bytes(&canon);

        // Durable write (sidecar lock + fsync/sync_data) BEFORE updating state.
        append_line_durably(&self.path, &canon).map_err(|e| AcpError::Other(e.to_string()))?;

        self.leaves.push(leaf);
        Ok(AcpAppend {
            tree_size: self.leaves.len() as u64,
            leaf_hex: encode_hex(&leaf),
            receipt_id: None,
        })
    }

    fn head(&self) -> AcpHead {
        let root = merkle_root(&self.leaves);
        let last_leaf_hex = self.leaves.last().map(|l| encode_hex(l));
        AcpHead {
            tree_size: self.leaves.len() as u64,
            root_hex: encode_hex(&root),
            last_leaf_hex,
        }
    }
}

/// Environment-driven constructor used by real-contract tests.
///
/// Env vars:
/// - `NEXUS_ACP_LOG_PATH`: path to the durable JSONL receipt log (required;
///   fails closed if unset or corrupt).
/// - `NEXUS_ACP_TENANT`: optional tenant label (defaults to `"default"`).
pub fn sealer_from_env() -> nx_effects::ports::ReceiptSealerBox {
    let path = std::env::var("NEXUS_ACP_LOG_PATH")
        .unwrap_or_else(|_| panic!("NEXUS_ACP_LOG_PATH must be set for RealAcp"));
    let tenant = std::env::var("NEXUS_ACP_TENANT").unwrap_or_else(|_| "default".to_string());
    let acp = RealAcp::open(path).unwrap_or_else(|e| panic!("sealer_from_env: {e}"));
    Box::new(AcpSealer::new(Box::new(acp), tenant))
}
