//! C2SP checkpoint publisher with a 2-of-3 distinct-operator witness quorum
//! (D2, BLUEPRINT v3.0 sections 2 and 8).
//!
//! The format, key ids, opaque log origin, log checkpoint key and every
//! verifier live in the single pure module
//! [`nexus_verify::checkpoint_note`]. This crate only supplies the signing port
//! ([`WitnessCosigner`]) and the quorum-enforcing publisher
//! ([`QuorumCheckpointPublisher`]) on top of it, so the gateway cannot drift
//! from the pure verifier.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use nexus_acp::encode_hex;
use nexus_acp::spi::{AnchorReceipt, Checkpoint};
use nexus_crypto::Ed25519ReceiptSigner;
use nexus_verify::checkpoint_note::{
    CosignatureEvidence, LogSignature, LogVkey, NoteBody, SignatureType,
};

use crate::bundle::CheckpointPublisher;

pub use nexus_verify::checkpoint_note::{b64_decode, b64_encode};

/// F2/D2 required quorum: 2 of 3 distinct operators.
pub const DEFAULT_QUORUM: usize = 2;

/// Why a checkpoint note could not be published or parsed.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum QuorumError {
    #[error("witness configuration is invalid: {0}")]
    Config(String),
    #[error("invalid log id in checkpoint note: {0}")]
    InvalidLogId(String),
    #[error("witness quorum not met: {0} distinct operators, need {need}", got)]
    InsufficientQuorum { got: usize, need: usize },
    #[error("split view detected for {log_id} at tree_size {tree_size}: {detail}")]
    SplitView {
        log_id: String,
        tree_size: u64,
        detail: String,
    },
    #[error("witness {witness_id} produced an invalid cosignature")]
    InvalidSignature { witness_id: String },
    #[error("the log checkpoint signature is invalid")]
    InvalidLogSignature,
}

/// A witness cosigner: signs a D2 cosignature for a body with its own key.
pub trait WitnessCosigner: Send + Sync {
    fn witness_id(&self) -> &str;
    fn operator_id(&self) -> &str;
    fn public_key(&self) -> [u8; 32];
    fn endpoint(&self) -> &str;
    fn cosign(&self, body: &NoteBody, timestamp: u64) -> Result<([u8; 4], [u8; 64]), String>;
}

/// Per-log checkpoint signing keys, distinct from the receipt keys.
#[derive(Debug, Default)]
pub struct LogKeyRegistry {
    keys: BTreeMap<String, Ed25519ReceiptSigner>,
}

impl LogKeyRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn key_for(&mut self, log_id: &str) -> Result<&Ed25519ReceiptSigner, String> {
        if !self.keys.contains_key(log_id) {
            let signer = Ed25519ReceiptSigner::generate()
                .map_err(|e| format!("log checkpoint key generation failed: {e}"))?;
            self.keys.insert(log_id.to_owned(), signer);
        }
        Ok(self.keys.get(log_id).expect("just inserted"))
    }

    pub fn vkey_for(&mut self, log_id: &str) -> Result<LogVkey, String> {
        let signer = self.key_for(log_id)?;
        let origin = format!(
            "{}{}",
            nexus_verify::checkpoint_note::LOG_ORIGIN_PREFIX,
            nexus_verify::checkpoint_note::opaque_log_id(log_id)
        );
        Ok(LogVkey::new(origin, signer.public_key_bytes()))
    }

    pub fn vkey_of(&self, log_id: &str) -> Option<LogVkey> {
        self.keys.get(log_id).map(|signer| {
            let origin = format!(
                "{}{}",
                nexus_verify::checkpoint_note::LOG_ORIGIN_PREFIX,
                nexus_verify::checkpoint_note::opaque_log_id(log_id)
            );
            LogVkey::new(origin, signer.public_key_bytes())
        })
    }
}

pub struct LocalWitnessCosigner {
    witness_id: String,
    operator_id: String,
    endpoint: String,
    signer: Ed25519ReceiptSigner,
}

impl LocalWitnessCosigner {
    /// Creates a cosigner from a 32-byte Ed25519 seed.
    #[must_use]
    pub fn new(
        witness_id: impl Into<String>,
        operator_id: impl Into<String>,
        endpoint: impl Into<String>,
        seed: &[u8; 32],
    ) -> Self {
        Self {
            witness_id: witness_id.into(),
            operator_id: operator_id.into(),
            endpoint: endpoint.into(),
            signer: Ed25519ReceiptSigner::from_bytes(seed),
        }
    }
}

impl WitnessCosigner for LocalWitnessCosigner {
    fn witness_id(&self) -> &str {
        &self.witness_id
    }

    fn operator_id(&self) -> &str {
        &self.operator_id
    }

    fn public_key(&self) -> [u8; 32] {
        self.signer.public_key_bytes()
    }

    fn endpoint(&self) -> &str {
        &self.endpoint
    }

    fn cosign(&self, body: &NoteBody, timestamp: u64) -> Result<([u8; 4], [u8; 64]), String> {
        let message = nexus_verify::checkpoint_note::cosignature_message(timestamp, body);
        let signature = self.signer.sign(message.as_bytes());
        let key_id = nexus_verify::checkpoint_note::key_id(
            self.witness_id(),
            SignatureType::Ed25519Cosignature,
            &self.signer.public_key_bytes(),
        );
        Ok((key_id, signature))
    }
}

/// Remote HTTP witness cosigner that posts checkpoint note bodies to an
/// external operator endpoint and cryptographically verifies both `key_id` and
/// Ed25519 signature over `cosignature/v1\ntime <timestamp>\n` before trusting
/// the response.
pub struct HttpWitnessCosigner {
    witness_id: String,
    operator_id: String,
    endpoint: String,
    public_key: [u8; 32],
    client: reqwest::blocking::Client,
}

impl HttpWitnessCosigner {
    /// Creates a remote witness cosigner pinned to `public_key`.
    pub fn new(
        witness_id: impl Into<String>,
        operator_id: impl Into<String>,
        endpoint: impl Into<String>,
        public_key: [u8; 32],
        timeout: std::time::Duration,
    ) -> Result<Self, String> {
        let client = reqwest::blocking::Client::builder()
            .timeout(timeout)
            .build()
            .map_err(|err| err.to_string())?;
        Ok(Self {
            witness_id: witness_id.into(),
            operator_id: operator_id.into(),
            endpoint: endpoint.into(),
            public_key,
            client,
        })
    }
}

#[derive(serde::Deserialize)]
struct WitnessCosignResponse {
    key_id_hex: String,
    signature_hex: String,
}

impl WitnessCosigner for HttpWitnessCosigner {
    fn witness_id(&self) -> &str {
        &self.witness_id
    }

    fn operator_id(&self) -> &str {
        &self.operator_id
    }

    fn public_key(&self) -> [u8; 32] {
        self.public_key
    }

    fn endpoint(&self) -> &str {
        &self.endpoint
    }

    #[tracing::instrument(
        name = "d2.witness_cosign",
        skip_all,
        fields(
            witness_id = %self.witness_id,
            operator_id = %self.operator_id,
            tree_size = body.tree_size,
            origin = %body.origin,
            outcome = tracing::field::Empty,
        )
    )]
    fn cosign(&self, body: &NoteBody, timestamp: u64) -> Result<([u8; 4], [u8; 64]), String> {
        let payload = serde_json::json!({
            "origin": body.origin,
            "tree_size": body.tree_size,
            "root_b64": b64_encode(&body.root),
            "timestamp": timestamp,
        });
        let resp = self
            .client
            .post(&self.endpoint)
            .json(&payload)
            .send()
            .map_err(|err| {
                tracing::Span::current().record("outcome", "transport_error");
                format!("witness {} HTTP request failed: {err}", self.witness_id)
            })?;
        if !resp.status().is_success() {
            tracing::Span::current().record("outcome", "http_error");
            return Err(format!(
                "witness {} returned HTTP {}",
                self.witness_id,
                resp.status()
            ));
        }
        let parsed: WitnessCosignResponse = resp
            .json()
            .map_err(|err| format!("witness {} invalid JSON: {err}", self.witness_id))?;
        let kid_vec = nexus_acp::decode_hex(&parsed.key_id_hex)
            .map_err(|_| format!("witness {} returned invalid key_id_hex", self.witness_id))?;
        let key_id: [u8; 4] = kid_vec
            .try_into()
            .map_err(|_| format!("witness {} key_id must be 4 bytes", self.witness_id))?;
        let sig_vec = nexus_acp::decode_hex(&parsed.signature_hex)
            .map_err(|_| format!("witness {} returned invalid signature_hex", self.witness_id))?;
        let signature: [u8; 64] = sig_vec
            .try_into()
            .map_err(|_| format!("witness {} signature must be 64 bytes", self.witness_id))?;
        let expected_kid = nexus_verify::checkpoint_note::key_id(
            &self.witness_id,
            SignatureType::Ed25519Cosignature,
            &self.public_key,
        );
        if key_id != expected_kid {
            return Err(format!("witness {} key_id mismatch", self.witness_id));
        }
        let message = nexus_verify::checkpoint_note::cosignature_message(timestamp, body);
        nexus_crypto::verify_ed25519_receipt(&self.public_key, message.as_bytes(), &signature)
            .map_err(|_| {
                tracing::Span::current().record("outcome", "invalid_signature");
                format!("witness {} returned invalid signature", self.witness_id)
            })?;
        tracing::Span::current().record("outcome", "ok");
        Ok((key_id, signature))
    }
}

/// Publisher requiring a distinct-operator cosignature quorum before accepting
/// a checkpoint note, with split-view detection and a per-log checkpoint key
/// that signs the note (type `0x01`).
pub struct QuorumCheckpointPublisher {
    witnesses: Vec<Arc<dyn WitnessCosigner>>,
    min_quorum: usize,
    log_keys: LogKeyRegistry,
    seen: BTreeMap<(String, u64), [u8; 32]>,
    published: BTreeMap<(String, u64, [u8; 32]), nexus_verify::checkpoint_note::CheckpointNote>,
    last_note: Option<String>,
    ops_store_path: Option<std::path::PathBuf>,
    #[cfg(feature = "postgres")]
    pg_ops_pool: Option<deadpool_postgres::Pool>,
}
impl QuorumCheckpointPublisher {
    pub fn new(
        witnesses: Vec<Arc<dyn WitnessCosigner>>,
        min_quorum: usize,
    ) -> Result<Self, QuorumError> {
        if min_quorum < 2 {
            return Err(QuorumError::Config(
                "a distinct-operator quorum needs at least 2 witnesses".to_owned(),
            ));
        }
        if witnesses.len() < min_quorum {
            return Err(QuorumError::Config(format!(
                "{} witnesses configured, quorum requires {min_quorum}",
                witnesses.len()
            )));
        }
        let mut ids = BTreeSet::new();
        let mut operators = BTreeSet::new();
        let mut keys = BTreeSet::new();
        for witness in &witnesses {
            if witness.witness_id().is_empty()
                || witness.operator_id().is_empty()
                || witness.endpoint().is_empty()
            {
                return Err(QuorumError::Config(
                    "witness id, operator id and endpoint must be non-empty".to_owned(),
                ));
            }
            if !ids.insert(witness.witness_id().to_owned()) {
                return Err(QuorumError::Config(format!(
                    "duplicate witness_id {}",
                    witness.witness_id()
                )));
            }
            if !operators.insert(witness.operator_id().to_owned()) {
                return Err(QuorumError::Config(format!(
                    "duplicate operator_id {}",
                    witness.operator_id()
                )));
            }
            if !keys.insert(witness.public_key()) {
                return Err(QuorumError::Config(
                    "two witnesses share an Ed25519 key".to_owned(),
                ));
            }
        }
        Ok(Self {
            witnesses,
            min_quorum,
            log_keys: LogKeyRegistry::new(),
            seen: BTreeMap::new(),
            published: BTreeMap::new(),
            last_note: None,
            ops_store_path: None,
            #[cfg(feature = "postgres")]
            pg_ops_pool: None,
        })
    }

    /// Enables durable split-view detection backed by `OpsStore`.
    #[must_use]
    pub fn with_ops_store(mut self, path: std::path::PathBuf) -> Self {
        self.ops_store_path = Some(path);
        self
    }

    /// Enables durable split-view detection backed by PostgreSQL `PostgresOpsStore`.
    #[cfg(feature = "postgres")]
    #[must_use]
    pub fn with_pg_ops_store(mut self, pool: deadpool_postgres::Pool) -> Self {
        self.pg_ops_pool = Some(pool);
        self
    }

    pub fn three_witnesses(witnesses: [Arc<dyn WitnessCosigner>; 3]) -> Result<Self, QuorumError> {
        Self::new(witnesses.to_vec(), DEFAULT_QUORUM)
    }

    pub fn witness_endpoints(&self) -> Vec<(String, String, String)> {
        self.witnesses
            .iter()
            .map(|w| {
                (
                    w.witness_id().to_owned(),
                    w.operator_id().to_owned(),
                    w.endpoint().to_owned(),
                )
            })
            .collect()
    }
    pub fn publish(
        &mut self,
        log_id: &str,
        checkpoint: &Checkpoint,
    ) -> Result<nexus_verify::checkpoint_note::CheckpointNote, QuorumError> {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        self.publish_at(log_id, checkpoint, timestamp)
    }

    #[tracing::instrument(
        name = "d2.quorum_publish",
        skip_all,
        fields(
            log_id = %log_id,
            tree_size = checkpoint.tree_size,
            origin = tracing::field::Empty,
            cosigs_verified = tracing::field::Empty,
            quorum_needed = self.min_quorum,
        )
    )]
    pub fn publish_at(
        &mut self,
        log_id: &str,
        checkpoint: &Checkpoint,
        timestamp: u64,
    ) -> Result<nexus_verify::checkpoint_note::CheckpointNote, QuorumError> {
        let body = NoteBody::new_opaque_from_log(log_id, checkpoint.tree_size, checkpoint.root)
            .map_err(|e| QuorumError::InvalidLogId(e.to_string()))?;
        let origin = body.origin.clone();
        tracing::Span::current().record("origin", tracing::field::display(&origin));
        let seen_key = (origin.clone(), body.tree_size);
        if let Some(&previous) = self.seen.get(&seen_key) {
            if previous != body.root {
                return Err(QuorumError::SplitView {
                    log_id: log_id.to_owned(),
                    tree_size: body.tree_size,
                    detail: format!(
                        "root {} already witnessed, now {}",
                        encode_hex(&previous),
                        encode_hex(&body.root)
                    ),
                });
            }
        }
        #[cfg(feature = "postgres")]
        if let Some(pool) = &self.pg_ops_pool {
            let store = crate::ha::pg_ops_store::PostgresOpsStore::new(pool.clone());
            store
                .record_seen_root(&origin, body.tree_size, &encode_hex(&body.root))
                .map_err(|detail| QuorumError::SplitView {
                    log_id: log_id.to_owned(),
                    tree_size: body.tree_size,
                    detail,
                })?;
        } else if let Some(store_path) = &self.ops_store_path {
            let store =
                crate::ops_store::OpsStore::open(store_path).map_err(QuorumError::Config)?;
            store
                .record_seen_root(&origin, body.tree_size, &encode_hex(&body.root))
                .map_err(|detail| QuorumError::SplitView {
                    log_id: log_id.to_owned(),
                    tree_size: body.tree_size,
                    detail,
                })?;
        }
        #[cfg(not(feature = "postgres"))]
        if let Some(store_path) = &self.ops_store_path {
            let store =
                crate::ops_store::OpsStore::open(store_path).map_err(QuorumError::Config)?;
            store
                .record_seen_root(&origin, body.tree_size, &encode_hex(&body.root))
                .map_err(|detail| QuorumError::SplitView {
                    log_id: log_id.to_owned(),
                    tree_size: body.tree_size,
                    detail,
                })?;
        }
        let note_key = (origin.clone(), body.tree_size, body.root);
        if let Some(note) = self.published.get(&note_key) {
            self.last_note = Some(note.to_note_text());
            return Ok(note.clone());
        }

        // Sign the log signature (type 0x01) with the per-log checkpoint key.
        let signer = self.log_keys.key_for(log_id).map_err(QuorumError::Config)?;
        let key_id = nexus_verify::checkpoint_note::key_id(
            &origin,
            SignatureType::Log,
            &signer.public_key_bytes(),
        );
        let signature = signer.sign(body.canonical_text().as_bytes());
        let log_signature = LogSignature::new(origin.clone(), key_id, signature);

        // Collect witness cosignatures (type 0x04).
        let mut cosignatures = Vec::new();
        let mut operators = BTreeSet::new();
        for witness in &self.witnesses {
            match witness.cosign(&body, timestamp) {
                Ok((witness_key_id, witness_sig)) => {
                    let evidence = CosignatureEvidence::ed25519(
                        witness.witness_id(),
                        body.clone(),
                        &witness.public_key(),
                        timestamp,
                        witness_sig,
                    );
                    if evidence.signature.key_id() != witness_key_id {
                        continue;
                    }
                    if operators.insert(witness.operator_id().to_owned()) {
                        cosignatures.push(evidence);
                    }
                }
                Err(_) => continue,
            }
        }
        tracing::Span::current().record("cosigs_verified", operators.len());
        if operators.len() < self.min_quorum {
            tracing::warn!(
                origin = %origin,
                tree_size = body.tree_size,
                got = operators.len(),
                need = self.min_quorum,
                "D2 witness quorum not reached"
            );
            return Err(QuorumError::InsufficientQuorum {
                got: operators.len(),
                need: self.min_quorum,
            });
        }
        let note = nexus_verify::checkpoint_note::CheckpointNote {
            version: nexus_verify::checkpoint_note::NOTE_VERSION,
            body,
            log_signature: Some(log_signature),
            cosignatures,
        };
        self.seen.insert(seen_key, checkpoint.root);
        self.published.insert(note_key, note.clone());
        self.last_note = Some(note.to_note_text());
        Ok(note)
    }

    pub fn check_split_view(cosignatures: &[(String, NoteBody)]) -> Result<(), QuorumError> {
        let mut by_size: BTreeMap<(String, u64), BTreeMap<[u8; 32], Vec<String>>> = BTreeMap::new();
        for (witness_id, body) in cosignatures {
            by_size
                .entry((body.origin.clone(), body.tree_size))
                .or_default()
                .entry(body.root)
                .or_default()
                .push(witness_id.clone());
        }
        for ((origin, size), roots) in by_size {
            if roots.len() > 1 {
                let detail = roots
                    .iter()
                    .map(|(root, witnesses)| {
                        format!("{}: {}", encode_hex(root), witnesses.join(", "))
                    })
                    .collect::<Vec<_>>()
                    .join(" | ");
                return Err(QuorumError::SplitView {
                    log_id: origin.trim_start_matches("nexus-zt.log/").to_owned(),
                    tree_size: size,
                    detail,
                });
            }
        }
        Ok(())
    }
}
impl CheckpointPublisher for QuorumCheckpointPublisher {
    fn anchor_checkpoint(
        &mut self,
        log_id: &str,
        checkpoint: &Checkpoint,
    ) -> Result<AnchorReceipt, String> {
        let note = self
            .publish(log_id, checkpoint)
            .map_err(|e| e.to_string())?;
        Ok(AnchorReceipt {
            checkpoint: *checkpoint,
            token: note.to_note_text().into_bytes(),
        })
    }

    fn checkpoint_note(&self) -> Option<String> {
        self.last_note.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn log_key_registry_vkey_origin_matches_published_note_origin() {
        let mut keys = LogKeyRegistry::new();
        let vkey = keys.vkey_for("tenant-alpha").expect("vkey");
        assert!(
            vkey.origin
                .starts_with(nexus_verify::checkpoint_note::LOG_ORIGIN_PREFIX),
            "expected prefix {}, got {}",
            nexus_verify::checkpoint_note::LOG_ORIGIN_PREFIX,
            vkey.origin
        );
        let body = NoteBody::new_opaque_from_log("tenant-alpha", 1, [0xAB; 32]).expect("body");
        assert_eq!(vkey.origin, body.origin);
        assert_eq!(
            keys.vkey_of("tenant-alpha").expect("vkey_of").origin,
            body.origin
        );
    }

    #[test]
    fn publish_at_embeds_caller_timestamp_and_verifies_key_id() {
        let w1: Arc<dyn WitnessCosigner> = Arc::new(LocalWitnessCosigner::new(
            "w-a",
            "org-a",
            "https://w-a.example",
            &[1u8; 32],
        ));
        let w2: Arc<dyn WitnessCosigner> = Arc::new(LocalWitnessCosigner::new(
            "w-b",
            "org-b",
            "https://w-b.example",
            &[2u8; 32],
        ));
        let w3: Arc<dyn WitnessCosigner> = Arc::new(LocalWitnessCosigner::new(
            "w-c",
            "org-c",
            "https://w-c.example",
            &[3u8; 32],
        ));
        let mut publisher =
            QuorumCheckpointPublisher::three_witnesses([w1, w2, w3]).expect("publisher");
        let cp = Checkpoint {
            tree_size: 42,
            root: [0x11; 32],
        };
        let ts = 1_735_140_000u64;
        let note = publisher.publish_at("prod-log", &cp, ts).expect("publish");
        assert_eq!(note.cosignatures.len(), 3);
        for c in &note.cosignatures {
            assert_eq!(c.signature.timestamp(), ts);
        }
        assert!(publisher.last_note.is_some());
    }

    #[test]
    fn http_witness_cosigner_verifies_remote_signature_and_rejects_bad_sig() {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::thread;

        let seed = [0x55u8; 32];
        let signer = Ed25519ReceiptSigner::from_bytes(&seed);
        let pubkey = signer.public_key_bytes();
        let body = NoteBody::new_opaque_from_log("remote-log", 10, [0x77; 32]).expect("body");
        let ts = 1_735_140_555u64;
        let msg = nexus_verify::checkpoint_note::cosignature_message(ts, &body);
        let sig = signer.sign(msg.as_bytes());
        let kid = nexus_verify::checkpoint_note::key_id(
            "w-remote",
            SignatureType::Ed25519Cosignature,
            &pubkey,
        );
        let ok_json = serde_json::json!({
            "key_id_hex": encode_hex(&kid),
            "signature_hex": encode_hex(&sig),
        })
        .to_string();

        let spawn_witness = |resp_body: String| {
            let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
            let url = format!(
                "http://127.0.0.1:{}/cosign",
                listener.local_addr().unwrap().port()
            );
            let h = thread::spawn(move || {
                let (mut stream, _) = listener.accept().expect("accept");
                let mut buf = vec![0u8; 4096];
                let _ = stream.read(&mut buf);
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    resp_body.len(),
                    resp_body
                );
                let _ = stream.write_all(resp.as_bytes());
            });
            (url, h)
        };

        let (ok_url, h1) = spawn_witness(ok_json);
        let cosigner = HttpWitnessCosigner::new(
            "w-remote",
            "org-remote",
            ok_url,
            pubkey,
            std::time::Duration::from_secs(3),
        )
        .expect("cosigner");
        let (got_kid, got_sig) = cosigner.cosign(&body, ts).expect("remote cosign ok");
        assert_eq!(got_kid, kid);
        assert_eq!(got_sig, sig);
        let _ = h1.join();

        let mut bad_sig = sig;
        bad_sig[0] ^= 0xFF;
        let bad_json = serde_json::json!({
            "key_id_hex": encode_hex(&kid),
            "signature_hex": encode_hex(&bad_sig),
        })
        .to_string();
        let (bad_url, h2) = spawn_witness(bad_json);
        let bad_cosigner = HttpWitnessCosigner::new(
            "w-remote",
            "org-remote",
            bad_url,
            pubkey,
            std::time::Duration::from_secs(3),
        )
        .expect("bad cosigner");
        assert!(bad_cosigner.cosign(&body, ts).is_err());
        let _ = h2.join();
    }
}
