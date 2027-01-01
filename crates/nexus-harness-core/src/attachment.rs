// SPDX-License-Identifier: Apache-2.0
//! Clean-room pure-Rust attachment registry inspired by
//! `deepseek-ai/deepseek-harness` (`packages/attachment`, MIT).

use std::collections::BTreeMap;
use std::fmt::Write as _;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;

/// Fail-closed validation policy for uploaded attachments.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AttachmentPolicy {
    pub max_bytes: usize,
    pub allowed_mime_prefixes: Vec<String>,
}

impl Default for AttachmentPolicy {
    fn default() -> Self {
        Self {
            max_bytes: 4 * 1024 * 1024,
            allowed_mime_prefixes: vec![
                "text/".into(),
                "application/json".into(),
                "image/png".into(),
                "image/jpeg".into(),
                "image/webp".into(),
            ],
        }
    }
}

/// Content-addressed metadata record for one validated attachment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AttachmentMeta {
    pub sha256: String,
    pub name: String,
    pub mime_type: String,
    pub byte_len: usize,
}

/// Errors returned when registering an attachment fails policy checks.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum AttachmentError {
    #[error("attachment name must not be empty")]
    EmptyName,
    #[error("attachment exceeds max_bytes ({size} > {max})")]
    TooLarge { size: usize, max: usize },
    #[error("attachment mime type '{0}' is not allowlisted")]
    DisallowedMime(String),
}

/// Content-addressed metadata registry enforcing size and MIME allowlists.
#[derive(Debug, Clone, Default)]
pub struct AttachmentRegistry {
    policy: AttachmentPolicy,
    items: BTreeMap<String, AttachmentMeta>,
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for b in digest {
        let _ = write!(out, "{b:02x}");
    }
    out
}

impl AttachmentRegistry {
    pub fn new(policy: AttachmentPolicy) -> Self {
        Self {
            policy,
            items: BTreeMap::new(),
        }
    }

    pub fn register(
        &mut self,
        name: impl Into<String>,
        mime_type: impl Into<String>,
        bytes: &[u8],
    ) -> Result<AttachmentMeta, AttachmentError> {
        let name = name.into();
        let mime_type = mime_type.into();
        if name.trim().is_empty() {
            return Err(AttachmentError::EmptyName);
        }
        if bytes.len() > self.policy.max_bytes {
            return Err(AttachmentError::TooLarge {
                size: bytes.len(),
                max: self.policy.max_bytes,
            });
        }
        let allowed = self
            .policy
            .allowed_mime_prefixes
            .iter()
            .any(|p| mime_type.starts_with(p));
        if !allowed {
            return Err(AttachmentError::DisallowedMime(mime_type));
        }
        let sha256 = sha256_hex(bytes);
        let meta = AttachmentMeta {
            sha256: sha256.clone(),
            name,
            mime_type,
            byte_len: bytes.len(),
        };
        self.items.entry(sha256).or_insert_with(|| meta.clone());
        Ok(meta)
    }

    pub fn get(&self, sha256: &str) -> Option<&AttachmentMeta> {
        self.items.get(sha256)
    }

    pub fn list(&self) -> Vec<&AttachmentMeta> {
        self.items.values().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attachment_registry_enforces_mime_and_size_fail_closed() {
        let mut reg = AttachmentRegistry::new(AttachmentPolicy {
            max_bytes: 16,
            allowed_mime_prefixes: vec!["text/".into()],
        });
        assert_eq!(
            reg.register("bad.exe", "application/octet-stream", b"hi"),
            Err(AttachmentError::DisallowedMime("application/octet-stream".into()))
        );
        assert_eq!(
            reg.register("big.txt", "text/plain", b"012345678901234567"),
            Err(AttachmentError::TooLarge { size: 18, max: 16 })
        );
        let ok = reg.register("note.txt", "text/plain", b"hello").unwrap();
        assert_eq!(ok.byte_len, 5);
        assert_eq!(reg.list().len(), 1);
    }
}
