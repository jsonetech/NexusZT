// SPDX-License-Identifier: Apache-2.0
//! Clean-room pure-Rust anonymous harness-home identity inspired by
//! `deepseek-ai/deepseek-harness` (`packages/identity`, MIT).
//!
//! Generates one stable, non-PII correlation ID per harness home so telemetry
//! and feedback records from the same installation can be correlated without
//! identifying the operator.

use std::fmt::Write as _;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;

/// Opaque anonymous correlation identifier scoped to one harness home.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct AnonymousUserId(String);

impl AnonymousUserId {
    /// Generates a fresh random anonymous installation ID (`anon-<uuid-v4>`).
    #[must_use]
    pub fn generate() -> Self {
        Self(format!("anon-{}", Uuid::new_v4()))
    }

    /// Deterministically derives an anonymous ID from a local seed without
    /// storing or exposing the seed itself (useful for reproducible tests).
    #[must_use]
    pub fn derive_from_seed(seed: &str) -> Self {
        let digest = Sha256::digest(seed.as_bytes());
        let mut hex = String::with_capacity(32);
        for b in &digest[..16] {
            let _ = write!(hex, "{b:02x}");
        }
        Self(format!("anon-{hex}"))
    }

    /// Validates and wraps a previously persisted anonymous ID.
    pub fn parse(raw: &str) -> Option<Self> {
        let trimmed = raw.trim();
        let suffix = trimmed.strip_prefix("anon-")?;
        if suffix.len() < 16 || !suffix.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-') {
            return None;
        }
        Some(Self(trimmed.to_owned()))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Correlation envelope attached to telemetry, feedback, or provider records.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IdentityContext {
    pub anonymous_user_id: AnonymousUserId,
    pub installation_label: String,
}

impl IdentityContext {
    #[must_use]
    pub fn new(anonymous_user_id: AnonymousUserId, installation_label: impl Into<String>) -> Self {
        Self {
            anonymous_user_id,
            installation_label: installation_label.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn anonymous_id_generates_derives_and_validates_without_leaking_seed() {
        let gen = AnonymousUserId::generate();
        assert!(AnonymousUserId::parse(gen.as_str()).is_some());

        let seed = "operator@example.com";
        let d1 = AnonymousUserId::derive_from_seed(seed);
        let d2 = AnonymousUserId::derive_from_seed(seed);
        assert_eq!(d1, d2);
        assert!(!d1.as_str().contains("operator"));
        assert!(AnonymousUserId::parse("raw-email@example.com").is_none());
        assert!(AnonymousUserId::parse("anon-short").is_none());
    }
}
