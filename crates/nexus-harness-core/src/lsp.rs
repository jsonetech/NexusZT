// SPDX-License-Identifier: Apache-2.0
//! Production-grade clean-room port of `deepseek-ai/deepseek-harness`
//! (`docs/subsystems/lsp.md`, MIT).
//!
//! Closed 4-operation LSP capability seam, zero-based UTF-16 coordinates,
//! exact `LspErrorCode` taxonomy, and atomic provider/extension reservation.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Closed union of the four semantic LSP operations exposed by the seam.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LspOperation {
    GoToDefinition,
    FindReferences,
    GoToImplementation,
    Hover,
}

/// Zero-based UTF-16 cursor coordinate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct LspPosition {
    pub line: u32,
    pub character: u32,
}

/// Zero-based UTF-16 half-open range `[start, end)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct LspRange {
    pub start: LspPosition,
    pub end: LspPosition,
}

/// One resolved document location.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LspLocation {
    pub uri: String,
    pub range: LspRange,
}

/// Normalized hover content.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LspHover {
    pub contents: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub range: Option<LspRange>,
}

/// Exact upstream LSP error codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LspErrorCode {
    #[serde(rename = "LSP_INVALID_PROVIDER")]
    InvalidProvider,
    #[serde(rename = "LSP_CONFLICT")]
    Conflict,
    #[serde(rename = "LSP_UNAVAILABLE")]
    Unavailable,
    #[serde(rename = "LSP_WORKSPACE_REQUIRED")]
    WorkspaceRequired,
    #[serde(rename = "LSP_DISPOSED")]
    Disposed,
    #[serde(rename = "LSP_UNSUPPORTED_OPERATION")]
    UnsupportedOperation,
    #[serde(rename = "LSP_MALFORMED_RESPONSE")]
    MalformedResponse,
    #[serde(rename = "LSP_FILE_OUTSIDE_WORKSPACE")]
    FileOutsideWorkspace,
    #[serde(rename = "LSP_UNSUPPORTED_ENCODING")]
    UnsupportedEncoding,
    #[serde(rename = "LSP_SPAWN_FAILED")]
    SpawnFailed,
    #[serde(rename = "LSP_SERVER_EXITED")]
    ServerExited,
    #[serde(rename = "LSP_PROTOCOL_ERROR")]
    ProtocolError,
    #[serde(rename = "LSP_MESSAGE_TOO_LARGE")]
    MessageTooLarge,
    #[serde(rename = "LSP_SERVER_ERROR")]
    ServerError,
}

/// Structured LSP error.
#[derive(Debug, Error, PartialEq, Eq)]
#[error("{code:?}: {message}")]
pub struct LspError {
    pub code: LspErrorCode,
    pub message: String,
}

impl LspError {
    fn new(code: LspErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

/// Registered provider metadata.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LspProviderInfo {
    pub id: String,
    pub extension_to_language: BTreeMap<String, String>,
}

/// Atomic LSP provider registry keyed by lowercase leading-dot extension.
#[derive(Debug, Default)]
pub struct LspRegistry {
    providers: BTreeMap<String, LspProviderInfo>,
    ext_owner: BTreeMap<String, String>,
}

impl LspRegistry {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Atomically reserves `id` and every lowercase leading-dot extension.
    pub fn register_provider(&mut self, info: LspProviderInfo) -> Result<(), LspError> {
        if info.id.trim().is_empty() || info.extension_to_language.is_empty() {
            return Err(LspError::new(
                LspErrorCode::InvalidProvider,
                "provider id and extension map must be non-empty",
            ));
        }
        if self.providers.contains_key(&info.id) {
            return Err(LspError::new(
                LspErrorCode::Conflict,
                format!("provider '{}' already registered", info.id),
            ));
        }
        for (ext, lang) in &info.extension_to_language {
            if !ext.starts_with('.') || ext.len() < 2 || *ext != ext.to_lowercase() || lang.trim().is_empty()
            {
                return Err(LspError::new(
                    LspErrorCode::InvalidProvider,
                    format!("invalid extension mapping '{ext}' -> '{lang}'"),
                ));
            }
            if self.ext_owner.contains_key(ext) {
                return Err(LspError::new(
                    LspErrorCode::Conflict,
                    format!("extension '{ext}' already registered"),
                ));
            }
        }
        let id = info.id.clone();
        for ext in info.extension_to_language.keys() {
            self.ext_owner.insert(ext.clone(), id.clone());
        }
        self.providers.insert(id, info);
        Ok(())
    }

    /// Releases a provider id and all its extension reservations atomically.
    pub fn unregister_provider(&mut self, id: &str) -> bool {
        let Some(info) = self.providers.remove(id) else {
            return false;
        };
        for ext in info.extension_to_language.keys() {
            self.ext_owner.remove(ext);
        }
        true
    }

    /// Selects the provider id and language id for `file_path`.
    pub fn select(&self, file_path: &str) -> Result<(&str, &str), LspError> {
        let ext = file_path
            .rsplit_once('.')
            .map(|(_, e)| format!(".{}", e.to_lowercase()))
            .unwrap_or_default();
        let Some(owner) = self.ext_owner.get(&ext) else {
            return Err(LspError::new(
                LspErrorCode::Unavailable,
                format!("no LSP provider registered for extension '{ext}'"),
            ));
        };
        let lang = self.providers[owner].extension_to_language[&ext].as_str();
        Ok((owner.as_str(), lang))
    }

    #[must_use]
    pub fn list(&self) -> Vec<LspProviderInfo> {
        self.providers.values().cloned().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reserves_extensions_atomically_and_selects_case_insensitively() {
        let mut reg = LspRegistry::new();
        let mut map = BTreeMap::new();
        map.insert(".rs".into(), "rust".into());
        reg.register_provider(LspProviderInfo {
            id: "rust-analyzer".into(),
            extension_to_language: map.clone(),
        })
        .unwrap();

        let mut dup = BTreeMap::new();
        dup.insert(".toml".into(), "toml".into());
        dup.insert(".rs".into(), "rust".into());
        assert_eq!(
            reg.register_provider(LspProviderInfo {
                id: "other".into(),
                extension_to_language: dup,
            })
            .unwrap_err()
            .code,
            LspErrorCode::Conflict
        );
        // Atomic rollback: .toml must not have been reserved.
        assert_eq!(
            reg.select("Cargo.toml").unwrap_err().code,
            LspErrorCode::Unavailable
        );
        assert_eq!(reg.select("src/MAIN.RS").unwrap(), ("rust-analyzer", "rust"));
        assert!(reg.unregister_provider("rust-analyzer"));
        assert_eq!(
            reg.select("src/main.rs").unwrap_err().code,
            LspErrorCode::Unavailable
        );
    }
}
