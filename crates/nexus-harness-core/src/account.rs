// SPDX-License-Identifier: Apache-2.0
//! Production-grade clean-room port of `deepseek-ai/deepseek-harness`
//! (`docs/subsystems/account.md`, MIT).
//!
//! Client-safe `AccountView` (zero credentials), business-API origin
//! containment, `{ code, data: { biz_code, biz_data } }` response envelope
//! parsing (`401` / `40003` → `Rejected`), and running-task tracking.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;

/// Business API domain authorized by the account sign-in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AccountBizApiDomain {
    Harness,
}

/// Non-secret client metadata sent with account operations.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountClientMetadata {
    pub version: String,
    pub locale: String,
    /// Local time minus UTC in seconds (e.g. UTC+8 is `28800`).
    pub timezone_offset_seconds: i32,
}

/// Client-safe account state snapshot (never carries tokens or PKCE secrets).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountView {
    pub signed_in: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active_attempt_id: Option<String>,
    pub has_running_tasks: bool,
}

/// Parsed outcome of the `{ code, data: { biz_code, biz_data } }` envelope.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum AccountApiResponse {
    Ok { biz_code: i64, biz_data: Value },
    Rejected { reason: String },
}

/// Errors produced by account authorization and response parsing.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum AccountError {
    #[error("protocol: path '{0}' leaves the domain origin")]
    OriginEscape(String),
    #[error("network: unexpected HTTP status {0}")]
    HttpStatus(u16),
    #[error("protocol: malformed business API envelope: {0}")]
    MalformedEnvelope(String),
    #[error("protocol: response body exceeds 64 KiB limit")]
    BodyTooLarge,
}

/// Maximum response body accepted by [`parse_api_response`] (64 KiB).
pub const MAX_API_RESPONSE_BYTES: usize = 64 * 1024;

/// Validates that `path` stays strictly under `origin` (must start with single `/`).
pub fn authorize_biz_path(origin: &str, path: &str) -> Result<String, AccountError> {
    let clean_origin = origin.trim_end_matches('/');
    if !path.starts_with('/') || path.starts_with("//") || path.contains("://") || path.contains('\\')
    {
        return Err(AccountError::OriginEscape(path.to_owned()));
    }
    Ok(format!("{clean_origin}{path}"))
}

/// Parses a business API response with exact `401` and `40003` rejection semantics.
pub fn parse_api_response(status: u16, body: &[u8]) -> Result<AccountApiResponse, AccountError> {
    if body.len() > MAX_API_RESPONSE_BYTES {
        return Err(AccountError::BodyTooLarge);
    }
    if status == 401 {
        return Ok(AccountApiResponse::Rejected {
            reason: "http_401".into(),
        });
    }
    if !(200..300).contains(&status) {
        return Err(AccountError::HttpStatus(status));
    }
    let val: Value = serde_json::from_slice(body)
        .map_err(|e| AccountError::MalformedEnvelope(e.to_string()))?;
    let code = val
        .get("code")
        .and_then(Value::as_i64)
        .ok_or_else(|| AccountError::MalformedEnvelope("missing numeric code".into()))?;
    if code == 40003 {
        return Ok(AccountApiResponse::Rejected {
            reason: "biz_code_40003".into(),
        });
    }
    let data = val
        .get("data")
        .ok_or_else(|| AccountError::MalformedEnvelope("missing data object".into()))?;
    let biz_code = data
        .get("biz_code")
        .and_then(Value::as_i64)
        .ok_or_else(|| AccountError::MalformedEnvelope("missing data.biz_code".into()))?;
    let biz_data = data.get("biz_data").cloned().unwrap_or(Value::Null);
    Ok(AccountApiResponse::Ok { biz_code, biz_data })
}

/// Tracks active tasks billed to the account so sign-out can warn before interrupting.
#[derive(Debug, Default)]
pub struct RunningTaskTracker {
    reports: BTreeMap<String, bool>,
}

impl RunningTaskTracker {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_running(&mut self, id: impl Into<String>, running: bool) {
        self.reports.insert(id.into(), running);
    }

    pub fn remove(&mut self, id: &str) {
        self.reports.remove(id);
    }

    #[must_use]
    pub fn has_running_tasks(&self) -> bool {
        self.reports.values().any(|&v| v)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn authorize_blocks_origin_escape_and_parser_flags_401_and_40003() {
        assert_eq!(
            authorize_biz_path("https://api.example.com/", "/v1/me").unwrap(),
            "https://api.example.com/v1/me"
        );
        assert!(authorize_biz_path("https://api.example.com", "//evil.com/x").is_err());
        assert!(authorize_biz_path("https://api.example.com", "https://evil.com/x").is_err());

        assert!(matches!(
            parse_api_response(401, b"{}").unwrap(),
            AccountApiResponse::Rejected { .. }
        ));
        assert!(matches!(
            parse_api_response(200, br#"{"code":40003,"data":{}}"#).unwrap(),
            AccountApiResponse::Rejected { .. }
        ));
        let ok = parse_api_response(
            200,
            br#"{"code":0,"data":{"biz_code":0,"biz_data":{"tier":"pro"}}}"#,
        )
        .unwrap();
        assert_eq!(
            ok,
            AccountApiResponse::Ok {
                biz_code: 0,
                biz_data: json!({"tier": "pro"})
            }
        );

        let mut tasks = RunningTaskTracker::new();
        assert!(!tasks.has_running_tasks());
        tasks.set_running("route-a", true);
        assert!(tasks.has_running_tasks());
        tasks.remove("route-a");
        assert!(!tasks.has_running_tasks());
    }
}
