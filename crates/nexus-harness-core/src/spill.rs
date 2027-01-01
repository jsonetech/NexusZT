// SPDX-License-Identifier: Apache-2.0
//! Clean-room pure-Rust oversized output spill store inspired by
//! `deepseek-ai/deepseek-harness` (`spill`, MIT).

use std::collections::HashMap;
use std::fmt::Write as _;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Thresholds controlling when an output is externalized into a [`SpillStore`].
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct SpillPolicy {
    pub max_inline_bytes: usize,
    pub preview_bytes: usize,
}

impl Default for SpillPolicy {
    fn default() -> Self {
        Self {
            max_inline_bytes: 16 * 1024,
            preview_bytes: 256,
        }
    }
}

/// Content-addressed reference to a spilled payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpillRef {
    pub sha256: String,
    pub byte_len: usize,
    pub preview: String,
    pub truncated: bool,
}

/// Deterministic in-memory SHA-256 content-addressed spill store.
#[derive(Debug, Clone, Default)]
pub struct SpillStore {
    policy: SpillPolicy,
    blobs: HashMap<String, String>,
}

fn hash_str(text: &str) -> String {
    let digest = Sha256::digest(text.as_bytes());
    let mut out = String::with_capacity(64);
    for b in digest {
        let _ = write!(out, "{b:02x}");
    }
    out
}

fn utf8_prefix(text: &str, max_bytes: usize) -> String {
    if text.len() <= max_bytes {
        return text.to_owned();
    }
    let end = text
        .char_indices()
        .map(|(i, _)| i)
        .take_while(|&i| i <= max_bytes)
        .last()
        .unwrap_or(0);
    text[..end].to_owned()
}

impl SpillStore {
    pub fn new(policy: SpillPolicy) -> Self {
        Self {
            policy,
            blobs: HashMap::new(),
        }
    }

    /// Returns `Ok(text)` if within `max_inline_bytes`, otherwise stores the
    /// full text by SHA-256 and returns a compact [`SpillRef`].
    pub fn put_if_oversized(&mut self, text: &str) -> Result<String, SpillRef> {
        if text.len() <= self.policy.max_inline_bytes {
            return Ok(text.to_owned());
        }
        let sha256 = hash_str(text);
        let preview = utf8_prefix(text, self.policy.preview_bytes);
        self.blobs.entry(sha256.clone()).or_insert_with(|| text.to_owned());
        Err(SpillRef {
            sha256,
            byte_len: text.len(),
            preview,
            truncated: true,
        })
    }

    pub fn get(&self, sha256: &str) -> Option<&str> {
        self.blobs.get(sha256).map(String::as_str)
    }

    pub fn len(&self) -> usize {
        self.blobs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.blobs.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spill_keeps_small_and_externalizes_oversized_utf8_safely() {
        let mut store = SpillStore::new(SpillPolicy {
            max_inline_bytes: 16,
            preview_bytes: 5,
        });
        assert_eq!(store.put_if_oversized("small").unwrap(), "small");
        let err = store.put_if_oversized("éééééééééééé").unwrap_err();
        assert!(err.truncated);
        assert!(err.preview.len() <= 5);
        assert_eq!(store.get(&err.sha256), Some("éééééééééééé"));
        assert_eq!(store.len(), 1);
    }
}
