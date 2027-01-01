// SPDX-License-Identifier: Apache-2.0
//! Production-grade clean-room port of `deepseek-ai/deepseek-harness`
//! (`docs/subsystems/browser-use.md`, MIT).
//!
//! Sole-provider browser-use registry (rejecting any second registration even
//! with the same name) and exclusive external-attachment reservation per session.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

/// Errors produced by [`BrowserUseRegistry`].
#[derive(Debug, Error, PartialEq, Eq)]
pub enum BrowserUseError {
    #[error("browser-use provider slot already occupied by '{0}'")]
    SlotOccupied(String),
    #[error("external browser attachment '{0}' is already reserved by another session")]
    AttachmentBusy(String),
    #[error("browser-use session {0} does not own attachment '{1}'")]
    NotOwner(Uuid, String),
}

/// Shared sole-provider registry and attachment reservation table.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BrowserUseRegistry {
    provider: Option<String>,
    attachments: BTreeMap<String, Uuid>,
}

impl BrowserUseRegistry {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Reserves the sole provider slot; rejects any second registration including the same name.
    pub fn register(&mut self, name: &str) -> Result<(), BrowserUseError> {
        if let Some(existing) = &self.provider {
            return Err(BrowserUseError::SlotOccupied(existing.clone()));
        }
        self.provider = Some(name.trim().to_owned());
        Ok(())
    }

    pub fn unregister(&mut self) {
        self.provider = None;
        self.attachments.clear();
    }

    /// Reserves an external attached browser for one session exclusively.
    pub fn attach(&mut self, attachment_id: &str, session_id: Uuid) -> Result<(), BrowserUseError> {
        if let Some(&owner) = self.attachments.get(attachment_id) {
            if owner != session_id {
                return Err(BrowserUseError::AttachmentBusy(attachment_id.to_owned()));
            }
            return Ok(());
        }
        self.attachments.insert(attachment_id.to_owned(), session_id);
        Ok(())
    }

    /// Disconnects a session's reservation without stopping the external browser.
    pub fn detach(&mut self, attachment_id: &str, session_id: Uuid) -> Result<(), BrowserUseError> {
        let Some(&owner) = self.attachments.get(attachment_id) else {
            return Ok(());
        };
        if owner != session_id {
            return Err(BrowserUseError::NotOwner(session_id, attachment_id.to_owned()));
        }
        self.attachments.remove(attachment_id);
        Ok(())
    }

    #[must_use]
    pub fn provider(&self) -> Option<&str> {
        self.provider.as_deref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enforces_sole_provider_slot_and_exclusive_attachment_reservation() {
        let mut reg = BrowserUseRegistry::new();
        reg.register("playwright-mcp").unwrap();
        assert_eq!(
            reg.register("playwright-mcp"),
            Err(BrowserUseError::SlotOccupied("playwright-mcp".into()))
        );

        let s1 = Uuid::from_u128(1);
        let s2 = Uuid::from_u128(2);
        reg.attach("chrome-9222", s1).unwrap();
        assert_eq!(
            reg.attach("chrome-9222", s2),
            Err(BrowserUseError::AttachmentBusy("chrome-9222".into()))
        );
        reg.detach("chrome-9222", s1).unwrap();
        assert!(reg.attach("chrome-9222", s2).is_ok());
    }
}
