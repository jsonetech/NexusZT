// SPDX-License-Identifier: Apache-2.0
//! Production-grade clean-room port of `deepseek-ai/deepseek-harness`
//! (`docs/subsystems/shared-texture.md`, MIT).
//!
//! Exclusive single-claim concurrency controller for zero-copy GPU-backed
//! shared texture frames, invalidating in-flight frames when a claim ends.

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Errors produced by [`SharedTextureClaimManager`].
#[derive(Debug, Error, PartialEq, Eq)]
pub enum SharedTextureError {
    #[error("shared-texture claim is already held by '{0}'")]
    ClaimHeld(String),
    #[error("stale or released shared-texture claim generation {0}")]
    StaleClaim(u64),
}

/// Active claim token returned by [`SharedTextureClaimManager::claim`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SharedTextureClaim {
    pub holder: String,
    pub generation: u64,
}

/// Single-claim coordinator invalidating prior generations on release.
#[derive(Debug, Default)]
pub struct SharedTextureClaimManager {
    active: Option<SharedTextureClaim>,
    next_gen: u64,
}

impl SharedTextureClaimManager {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn claim(&mut self, holder: impl Into<String>) -> Result<SharedTextureClaim, SharedTextureError> {
        if let Some(cur) = &self.active {
            return Err(SharedTextureError::ClaimHeld(cur.holder.clone()));
        }
        self.next_gen += 1;
        let claim = SharedTextureClaim {
            holder: holder.into(),
            generation: self.next_gen,
        };
        self.active = Some(claim.clone());
        Ok(claim)
    }

    pub fn validate_frame(&self, generation: u64) -> Result<(), SharedTextureError> {
        if self.active.as_ref().is_some_and(|c| c.generation == generation) {
            Ok(())
        } else {
            Err(SharedTextureError::StaleClaim(generation))
        }
    }

    pub fn release(&mut self, generation: u64) -> Result<(), SharedTextureError> {
        self.validate_frame(generation)?;
        self.active = None;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enforces_exclusive_claim_and_invalidates_released_generation() {
        let mut mgr = SharedTextureClaimManager::new();
        let c1 = mgr.claim("scope-a").unwrap();
        assert_eq!(
            mgr.claim("scope-b"),
            Err(SharedTextureError::ClaimHeld("scope-a".into()))
        );
        assert!(mgr.validate_frame(c1.generation).is_ok());
        mgr.release(c1.generation).unwrap();
        assert_eq!(
            mgr.validate_frame(c1.generation),
            Err(SharedTextureError::StaleClaim(c1.generation))
        );
        let c2 = mgr.claim("scope-b").unwrap();
        assert!(c2.generation > c1.generation);
    }
}
