// SPDX-License-Identifier: Apache-2.0
//! Production-grade clean-room port of `deepseek-ai/deepseek-harness`
//! (`docs/subsystems/translation.md`, MIT).
//!
//! Translation routing (`bing` / `google` / `llm`), UTF-16 `max_text_chars`
//! validation, session requirement for `llm` mode, and exact error codes.

use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

/// Supported translation backends.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TranslationProvider {
    #[default]
    Bing,
    Google,
    Llm,
}

/// Translation request before resolution.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TranslationRequest {
    pub text: String,
    pub target_language: String,
    #[serde(default)]
    pub source_language: Option<String>,
    #[serde(default)]
    pub provider: Option<TranslationProvider>,
    #[serde(default)]
    pub session_id: Option<Uuid>,
}

/// Resolved translation specification.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TranslationSpec {
    pub text: String,
    pub target_language: String,
    pub source_language: String,
    pub provider: TranslationProvider,
    pub session_id: Option<Uuid>,
}

/// Exact upstream translation error codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TranslationErrorCode {
    #[serde(rename = "TRANSLATION_TEXT_LIMIT")]
    TextLimit,
    #[serde(rename = "TRANSLATION_SESSION_REQUIRED")]
    SessionRequired,
    #[serde(rename = "TRANSLATION_SESSION_INACTIVE")]
    SessionInactive,
    #[serde(rename = "TRANSLATION_STORAGE_ERROR")]
    StorageError,
    #[serde(rename = "TRANSLATION_UNAVAILABLE")]
    Unavailable,
    #[serde(rename = "TRANSLATION_REQUEST_FAILED")]
    RequestFailed,
    #[serde(rename = "TRANSLATION_INVALID_RESPONSE")]
    InvalidResponse,
}

/// Structured translation error (never embeds submitted text or provider body).
#[derive(Debug, Error, PartialEq, Eq)]
#[error("{code:?}: {message}")]
pub struct TranslationError {
    pub code: TranslationErrorCode,
    pub message: String,
}

/// Resolves a translation request using UTF-16 code-unit length bounds.
pub fn resolve_translation(
    req: &TranslationRequest,
    default_provider: TranslationProvider,
    max_text_chars: usize,
) -> Result<TranslationSpec, TranslationError> {
    let utf16_len = req.text.encode_utf16().count();
    if utf16_len > max_text_chars {
        return Err(TranslationError {
            code: TranslationErrorCode::TextLimit,
            message: format!("text length {utf16_len} exceeds UTF-16 limit {max_text_chars}"),
        });
    }
    let provider = req.provider.unwrap_or(default_provider);
    if provider == TranslationProvider::Llm && req.session_id.is_none() {
        return Err(TranslationError {
            code: TranslationErrorCode::SessionRequired,
            message: "llm translation requires a session_id".into(),
        });
    }
    let source_language = req
        .source_language
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("auto")
        .to_owned();
    Ok(TranslationSpec {
        text: req.text.clone(),
        target_language: req.target_language.trim().to_owned(),
        source_language,
        provider,
        session_id: req.session_id,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enforces_utf16_limit_and_llm_session_requirement() {
        let too_long = TranslationRequest {
            text: "😀😀😀".into(), // 6 UTF-16 code units
            target_language: "es".into(),
            source_language: None,
            provider: Some(TranslationProvider::Bing),
            session_id: None,
        };
        assert_eq!(
            resolve_translation(&too_long, TranslationProvider::Bing, 5)
                .unwrap_err()
                .code,
            TranslationErrorCode::TextLimit
        );

        let llm_no_session = TranslationRequest {
            text: "hello".into(),
            target_language: "es".into(),
            source_language: None,
            provider: Some(TranslationProvider::Llm),
            session_id: None,
        };
        assert_eq!(
            resolve_translation(&llm_no_session, TranslationProvider::Bing, 100)
                .unwrap_err()
                .code,
            TranslationErrorCode::SessionRequired
        );

        let ok = resolve_translation(&llm_no_session, TranslationProvider::Bing, 100)
            .unwrap_err();
        assert_eq!(ok.code, TranslationErrorCode::SessionRequired);
        let spec = resolve_translation(
            &TranslationRequest {
                session_id: Some(Uuid::nil()),
                ..llm_no_session
            },
            TranslationProvider::Bing,
            100,
        )
        .unwrap();
        assert_eq!(spec.source_language, "auto");
    }
}
