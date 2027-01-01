// SPDX-License-Identifier: Apache-2.0
//! Strict fail-closed target scope validation and scan stage definitions.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::ScopeScanError;

/// Canonical asset discovery / scanning stages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScanStage {
    SubdomainScan,
    PortScan,
    PortFingerprint,
    AssetMapping,
    DirScan,
    WebCrawler,
    UrlScan,
    PassiveScan,
    VulnerabilityScan,
}

/// Discovered asset normalized into a canonical record with SHA-256 identity.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssetRecord {
    pub host: String,
    pub port: Option<u16>,
    pub stage: ScanStage,
    pub service: Option<String>,
    pub digest_sha256: String,
}

impl AssetRecord {
    #[must_use]
    pub fn new(host: impl Into<String>, port: Option<u16>, stage: ScanStage, service: Option<String>) -> Self {
        let host = host.into().trim().to_ascii_lowercase();
        let mut hasher = Sha256::new();
        hasher.update(host.as_bytes());
        hasher.update(b":");
        if let Some(p) = port {
            hasher.update(p.to_le_bytes());
        }
        let d = hasher.finalize();
        let mut digest_sha256 = String::with_capacity(64);
        for b in d {
            use std::fmt::Write as _;
            let _ = write!(digest_sha256, "{b:02x}");
        }
        Self {
            host,
            port,
            stage,
            service,
            digest_sha256,
        }
    }
}

/// Explicit hostname allowlist enforced before scheduling or invoking adapters.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TargetScope {
    pub allowed_domains: Vec<String>,
}

impl TargetScope {
    /// Validate that `host` is syntactically safe and inside an allowed domain.
    pub fn validate(&self, host: &str) -> Result<String, ScopeScanError> {
        let normalized = host.trim().to_ascii_lowercase();
        if normalized.is_empty()
            || normalized.contains('*')
            || normalized.contains('/')
            || normalized.contains(' ')
            || normalized.contains(';')
            || normalized.contains('&')
            || normalized.contains('|')
            || normalized.chars().any(char::is_control)
        {
            return Err(ScopeScanError::InvalidTarget(host.to_owned()));
        }
        let in_scope = self.allowed_domains.iter().any(|domain| {
            let d = domain.trim().to_ascii_lowercase();
            !d.is_empty()
                && !d.contains('*')
                && (normalized == d || normalized.ends_with(&format!(".{d}")))
        });
        if in_scope {
            Ok(normalized)
        } else {
            Err(ScopeScanError::InvalidTarget(host.to_owned()))
        }
    }
}
