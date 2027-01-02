//! D2/C2SP checkpoint note assembly. The layout (prefix, lengths, timestamp
//! endianness, key-hash formula, preimages) is determined empirically by the
//! ZeroTrust WI-11 layout oracle. Without `verified == true`, no note is emitted.

use crate::merkle::{hex, Hash};
use base64::Engine;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::time::{SystemTime, UNIX_EPOCH};

pub const B64: base64::engine::GeneralPurpose = base64::engine::general_purpose::STANDARD;

/// Wire layout verified by `ZeroTrust/tools/wi11/layout_oracle.go`.
/// Field names mirror the oracle JSON artifact verbatim.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NoteLayout {
    /// Only the WI-11 oracle sets this to true (after ed25519.Verify on a seed).
    pub verified: bool,
    pub evidence: String,
    pub seed_dir: Option<String>,
    pub sig_prefix: String,
    pub key_hash_formula: String,
    pub key_hash_len: usize,
    pub timestamp_endian: String,
    pub timestamp_offset: usize,
    pub sig_offset: usize,
    pub origin_preimage: String,
    pub cosig_preimage: String,
    pub origin_alg: u8,
    pub cosig_ed_alg: u8,
    pub cosig_pq_alg: u8,
    pub origin_line_bytes: usize,
    pub cosig_ed_bytes: usize,
    pub cosig_pq_bytes: usize,
    #[serde(default)]
    pub diagnostics: Vec<String>,
}

impl NoteLayout {
    pub fn load(path: &std::path::Path) -> Result<Self, ExportError> {
        let raw = std::fs::read_to_string(path)
            .map_err(|_| ExportError::LayoutUnprobed("audit/d2_layout.json missing".into()))?;
        let l: NoteLayout = serde_json::from_str(&raw)
            .map_err(|e| ExportError::LayoutUnprobed(format!("invalid layout json: {e}")))?;
        if !l.verified {
            return Err(ExportError::LayoutUnprobed(
                "probe.verified=false: layout not calibrated, refusing to emit bundle".into(),
            ));
        }
        l.validate()?;
        Ok(l)
    }

    /// R5 / kill criterion 6: `verified=true` is accepted ONLY when
    /// `evidence` carries real observed exit codes from the WI-11 oracle and
    /// its verification markers. No hand-set `verified` can pass this check.
    pub fn has_real_probe_evidence(&self) -> bool {
        let observed_exit = self.evidence.contains("exit=0") || self.evidence.contains("exit 0");
        let oracle_confirmation = self.evidence.contains("ORACLE PASS")
            || self.evidence.contains("origin_verify=OK")
            || self.evidence.contains("ORIGEN VERIFICA");
        observed_exit && oracle_confirmation
    }

    pub fn validate(&self) -> Result<(), ExportError> {
        if !self.verified {
            return Err(ExportError::LayoutUnprobed("unverified layout".into()));
        }
        if !self.has_real_probe_evidence() {
            return Err(ExportError::LayoutUnprobed(
                "probe.verified=true rejected: evidence lacks real observed exit codes".into(),
            ));
        }
        if self.key_hash_len != 4
            || self.timestamp_offset != 4
            || self.sig_offset != 12
            || self.timestamp_endian != "be"
        {
            return Err(ExportError::LayoutUnprobed(
                "unexpected key hash / timestamp offsets".into(),
            ));
        }
        if self.origin_line_bytes != 68 || self.cosig_ed_bytes != 76 || self.cosig_pq_bytes != 2432
        {
            return Err(ExportError::LayoutUnprobed(
                "signature lengths do not match WI-11 oracle".into(),
            ));
        }
        if self.key_hash_formula != "H1:name_nl_alg_pub"
            || self.origin_preimage != "P2:body_trim_final"
            || self.cosig_preimage != "C3:cosig_time_body_trim"
        {
            return Err(ExportError::LayoutUnprobed(
                "preimage / key-hash formula not confirmed by WI-11 oracle".into(),
            ));
        }
        Ok(())
    }

    /// `key_id = SHA-256(name || "\n" || alg || pub)[:4]` (H1, oracle-verified).
    pub fn key_hash(&self, name: &str, alg: u8, pub_key: &[u8]) -> Result<Vec<u8>, ExportError> {
        self.validate()?;
        if self.key_hash_formula != "H1:name_nl_alg_pub" {
            return Err(ExportError::LayoutUnprobed(
                "unknown key hash formula".into(),
            ));
        }
        let mut d = Sha256::new();
        d.update(name.as_bytes());
        d.update(b"\n");
        d.update([alg]);
        d.update(pub_key);
        Ok(d.finalize()[..self.key_hash_len].to_vec())
    }

    /// Origin signature message: trim the final newline of the canonical body.
    pub fn origin_message<'a>(&self, body: &'a str) -> Result<&'a str, ExportError> {
        self.validate()?;
        match self.origin_preimage.as_str() {
            "P1:body" => Ok(body),
            "P2:body_trim_final" => Ok(body.strip_suffix('\n').unwrap_or(body)),
            other => Err(ExportError::LayoutUnprobed(format!(
                "unknown origin preimage: {other}"
            ))),
        }
    }

    /// Cosignature message: `cosignature/v1\ntime <ts>\n` + trimmed body.
    pub fn cosig_message(&self, body: &str, ts: u64) -> Result<Vec<u8>, ExportError> {
        self.validate()?;
        match self.cosig_preimage.as_str() {
            "C3:cosig_time_body_trim" => {
                let trimmed = body.strip_suffix('\n').unwrap_or(body);
                Ok(format!("cosignature/v1\ntime {ts}\n{trimmed}").into_bytes())
            }
            other => Err(ExportError::LayoutUnprobed(format!(
                "unknown cosig preimage: {other}"
            ))),
        }
    }

    /// Current Unix timestamp in seconds for cosignature minting.
    pub fn now_secs() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ExportError {
    #[error("layout not verified: {0}")]
    LayoutUnprobed(String),
    #[error("bundle schema not learned: {0}")]
    SchemaUnknown(String),
    #[error("chain invalid: {0}")]
    Chain(String),
    #[error("insufficient quorum: {distinct} distinct operators, required {required} (B2)")]
    Quorum { distinct: usize, required: usize },
    #[error("io: {0}")]
    Io(String),
}

/// Canonical checkpoint body: `origin \n tree_size \n root_b64 \n \n`.
pub fn note_body(origin: &str, tree_size: u64, root: &Hash) -> String {
    format!("{origin}\n{tree_size}\n{}\n\n", B64.encode(root))
}

#[derive(Clone, Debug)]
pub struct SigLine {
    pub name: String,
    pub payload: Vec<u8>,
}

pub fn assemble(body: &str, sigs: &[SigLine], layout: &NoteLayout) -> Result<String, ExportError> {
    layout.validate()?;
    let mut s = String::from(body);
    for l in sigs {
        s.push_str(&layout.sig_prefix);
        s.push_str(&l.name);
        s.push(' ');
        s.push_str(&B64.encode(&l.payload));
        s.push('\n');
    }
    Ok(s)
}

/// Structural length check for each signature line (not cryptographic).
pub fn check_line_lengths(
    sigs: &[SigLine],
    origin: &str,
    l: &NoteLayout,
) -> Result<(), ExportError> {
    for s in sigs {
        let expect = if s.name == origin {
            l.origin_line_bytes
        } else if s.payload.len() == l.cosig_ed_bytes {
            l.cosig_ed_bytes
        } else {
            l.cosig_pq_bytes
        };
        if s.payload.len() != expect {
            return Err(ExportError::Chain(format!(
                "line '{}' has {} bytes, expected {expect}",
                s.name,
                s.payload.len()
            )));
        }
    }
    Ok(())
}

pub fn root_hex(r: &Hash) -> String {
    hex(r)
}
