// SPDX-License-Identifier: Apache-2.0
//! Production-grade clean-room port of `deepseek-ai/deepseek-harness`
//! (`docs/subsystems/web.md`, MIT).
//!
//! Order-independent search/fetch provider selection, `max_results` truncation
//! enforcement, closed `WebFetchBody` (`html` | `text`), and `WebError` codes.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// One citeable search source.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WebSearchSource {
    pub url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub snippet: Option<String>,
}

/// Normalized search outcome capped to `max_results`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WebSearchResult {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    pub sources: Vec<WebSearchSource>,
    pub truncated: bool,
}

/// Closed discriminated union for fetched web bodies.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum WebFetchBody {
    Html { content: String },
    Text { content: String },
}

/// Normalized fetch result (non-2xx HTTP status is a result, not an error).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WebFetchResult {
    pub url: String,
    pub status_code: u16,
    pub body: WebFetchBody,
    pub truncated: bool,
}

/// Provider metadata registered on `WebProviderRegistry`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WebProviderInfo {
    pub id: String,
    pub available: bool,
}

/// Errors carrying the exact upstream `WEB_*` codes.
#[derive(Debug, Error, PartialEq, Eq)]
#[error("{code}: {message}")]
pub struct WebError {
    pub code: &'static str,
    pub message: String,
}

/// Truncates search sources in place to `max_results` and returns whether truncation occurred.
pub fn enforce_max_results(result: &mut WebSearchResult, max_results: usize) {
    if result.sources.len() > max_results {
        result.sources.truncate(max_results);
        result.truncated = true;
    }
}

/// Order-independent provider selection matching `docs/subsystems/web.md`.
pub fn select_web_provider<'a>(
    providers: &'a BTreeMap<String, bool>,
    configured_id: Option<&str>,
    preferred_id: Option<&str>,
) -> Result<&'a str, WebError> {
    if let Some(cfg) = configured_id.filter(|s| !s.trim().is_empty()) {
        let Some((key, &avail)) = providers.get_key_value(cfg.trim()) else {
            return Err(WebError {
                code: "WEB_PROVIDER_CONFIGURED_MISSING",
                message: format!("configured provider '{cfg}' is not registered"),
            });
        };
        if !avail {
            return Err(WebError {
                code: "WEB_PROVIDER_CONFIGURED_UNAVAILABLE",
                message: format!("configured provider '{cfg}' is unavailable"),
            });
        }
        return Ok(key.as_str());
    }
    if let Some(pref) = preferred_id.filter(|s| !s.trim().is_empty()) {
        if let Some((key, &true)) = providers.get_key_value(pref.trim()) {
            return Ok(key.as_str());
        }
    }
    let usable: Vec<&str> = providers
        .iter()
        .filter_map(|(k, &avail)| avail.then_some(k.as_str()))
        .collect();
    match usable.as_slice() {
        [] => Err(WebError {
            code: "WEB_PROVIDER_UNAVAILABLE",
            message: "no usable web provider is registered".into(),
        }),
        [only] => Ok(only),
        _ => Err(WebError {
            code: "WEB_PROVIDER_AMBIGUOUS",
            message: format!("multiple usable providers without configuration: {}", usable.join(", ")),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_providers_deterministically_and_caps_search_sources() {
        let mut map = BTreeMap::new();
        map.insert("alpha".into(), true);
        map.insert("beta".into(), true);
        assert_eq!(
            select_web_provider(&map, None, None).unwrap_err().code,
            "WEB_PROVIDER_AMBIGUOUS"
        );
        assert_eq!(select_web_provider(&map, None, Some("beta")).unwrap(), "beta");
        assert_eq!(
            select_web_provider(&map, Some("missing"), None).unwrap_err().code,
            "WEB_PROVIDER_CONFIGURED_MISSING"
        );

        let mut res = WebSearchResult {
            content: None,
            sources: vec![
                WebSearchSource { url: "https://1".into(), title: None, snippet: None },
                WebSearchSource { url: "https://2".into(), title: None, snippet: None },
            ],
            truncated: false,
        };
        enforce_max_results(&mut res, 1);
        assert_eq!(res.sources.len(), 1);
        assert!(res.truncated);
    }
}
