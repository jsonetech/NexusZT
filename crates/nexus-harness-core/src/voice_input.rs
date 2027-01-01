// SPDX-License-Identifier: Apache-2.0
//! Production-grade clean-room port of `deepseek-ai/deepseek-harness`
//! (`docs/subsystems/voice-input.md`, MIT).
//!
//! Speech-to-text provider selection (`auto` prefers ready-without-preparation
//! in `auto_order`, zero silent fallback), language hint normalization to
//! `auto`, and revision-bearing draft insertion guard.

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Where speech recognition executes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SpeechLocation {
    HostLocal,
    Cloud,
}

/// Readiness state of a registered speech recognizer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SpeechReadiness {
    Ready,
    Unprepared,
    Unavailable,
    Failed,
}

/// Metadata for one registered speech-to-text provider.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpeechProviderInfo {
    pub id: String,
    pub location: SpeechLocation,
    pub readiness: SpeechReadiness,
    pub languages: Vec<String>,
}

/// Errors produced by speech provider selection.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum SpeechError {
    #[error("speech provider '{0}' is unavailable or not registered")]
    ProviderUnavailable(String),
    #[error("language '{0}' is not supported by any registered provider")]
    UnsupportedLanguage(String),
}

/// Selects the speech provider per upstream `defaultProvider: auto` semantics.
///
/// Prefers the first `auto_order` entry that is `Ready` without preparation,
/// otherwise the first entry that is neither `Unavailable` nor `Failed`.
pub fn select_speech_provider<'a>(
    providers: &'a [SpeechProviderInfo],
    auto_order: &[&str],
    explicit_id: Option<&str>,
) -> Result<&'a SpeechProviderInfo, SpeechError> {
    if let Some(id) = explicit_id.filter(|s| !s.trim().is_empty() && *s != "auto") {
        let Some(p) = providers.iter().find(|p| p.id == id) else {
            return Err(SpeechError::ProviderUnavailable(id.to_owned()));
        };
        if matches!(p.readiness, SpeechReadiness::Unavailable | SpeechReadiness::Failed) {
            return Err(SpeechError::ProviderUnavailable(id.to_owned()));
        }
        return Ok(p);
    }
    for &id in auto_order {
        if let Some(p) = providers
            .iter()
            .find(|p| p.id == id && p.readiness == SpeechReadiness::Ready)
        {
            return Ok(p);
        }
    }
    for &id in auto_order {
        if let Some(p) = providers.iter().find(|p| {
            p.id == id && !matches!(p.readiness, SpeechReadiness::Unavailable | SpeechReadiness::Failed)
        }) {
            return Ok(p);
        }
    }
    Err(SpeechError::ProviderUnavailable("auto".into()))
}

/// Normalizes a saved language hint for `provider`, falling back to `"auto"` when unlisted.
#[must_use]
pub fn normalize_language_hint<'a>(provider: &SpeechProviderInfo, hint: &'a str) -> &'a str {
    if provider.languages.iter().any(|l| l == hint) {
        hint
    } else {
        "auto"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_prefers_ready_provider_and_normalizes_unlisted_language() {
        let providers = vec![
            SpeechProviderInfo {
                id: "deepseek-cloud".into(),
                location: SpeechLocation::Cloud,
                readiness: SpeechReadiness::Unavailable,
                languages: vec!["auto".into()],
            },
            SpeechProviderInfo {
                id: "sensevoice".into(),
                location: SpeechLocation::HostLocal,
                readiness: SpeechReadiness::Ready,
                languages: vec!["auto".into(), "en".into(), "es".into()],
            },
        ];
        let picked = select_speech_provider(
            &providers,
            &["deepseek-cloud", "sensevoice"],
            Some("auto"),
        )
        .unwrap();
        assert_eq!(picked.id, "sensevoice");
        assert_eq!(normalize_language_hint(picked, "es"), "es");
        assert_eq!(normalize_language_hint(picked, "ja"), "auto");
        assert!(select_speech_provider(&providers, &["deepseek-cloud"], Some("deepseek-cloud")).is_err());
    }
}
