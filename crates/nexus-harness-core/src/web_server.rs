// SPDX-License-Identifier: Apache-2.0
//! Production-grade clean-room port of `deepseek-ai/deepseek-harness`
//! (`docs/subsystems/web-server.md`, MIT).
//!
//! Bind-host classification (rejecting wildcard/unspecified addresses),
//! `exact` -> longest `prefix` -> fallback route matching, and route auth rules.

use std::net::IpAddr;

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Route match kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WebRouteKind {
    Exact,
    Prefix,
}

/// Route authentication requirement.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WebAuthRule {
    Anonymous,
    #[default]
    Required,
    Deny,
}

/// One registered HTTP route descriptor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WebRouteEntry {
    pub kind: WebRouteKind,
    pub path: String,
    pub auth: WebAuthRule,
}

/// Errors produced by [`WebRouteTable`] or bind validation.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum WebServerError {
    #[error("wildcard/unspecified bind address '{0}' is forbidden")]
    WildcardHost(String),
    #[error("invalid bind host '{0}'")]
    InvalidHost(String),
    #[error("duplicate route ({kind:?}, '{path}')")]
    DuplicateRoute { kind: WebRouteKind, path: String },
}

/// Strips IPv6 `%zone` suffix for classification while keeping literal parsing exact.
fn strip_zone(host: &str) -> &str {
    host.split('%').next().unwrap_or(host)
}

#[must_use]
pub fn is_wildcard_host(host: &str) -> bool {
    let Ok(ip) = strip_zone(host.trim()).parse::<IpAddr>() else {
        return false;
    };
    match ip {
        IpAddr::V4(v4) => v4.is_unspecified(),
        IpAddr::V6(v6) => {
            v6.is_unspecified() || v6.to_ipv4_mapped().is_some_and(|v4| v4.is_unspecified())
        }
    }
}

#[must_use]
pub fn is_loopback_host(host: &str) -> bool {
    let Ok(ip) = strip_zone(host.trim()).parse::<IpAddr>() else {
        return false;
    };
    match ip {
        IpAddr::V4(v4) => v4.is_loopback(),
        IpAddr::V6(v6) => {
            v6.is_loopback() || v6.to_ipv4_mapped().is_some_and(|v4| v4.is_loopback())
        }
    }
}

/// Validates a concrete local bind address, rejecting wildcard IPv4/IPv6/mapped forms.
pub fn validate_bind_host(host: &str) -> Result<IpAddr, WebServerError> {
    let raw = strip_zone(host.trim());
    let ip = raw
        .parse::<IpAddr>()
        .map_err(|_| WebServerError::InvalidHost(host.to_owned()))?;
    if is_wildcard_host(raw) {
        return Err(WebServerError::WildcardHost(host.to_owned()));
    }
    Ok(ip)
}

/// Route table implementing `exact` > longest `prefix` matching.
#[derive(Debug, Default)]
pub struct WebRouteTable {
    routes: Vec<WebRouteEntry>,
}

impl WebRouteTable {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, entry: WebRouteEntry) -> Result<(), WebServerError> {
        if self
            .routes
            .iter()
            .any(|r| r.kind == entry.kind && r.path == entry.path)
        {
            return Err(WebServerError::DuplicateRoute {
                kind: entry.kind,
                path: entry.path,
            });
        }
        self.routes.push(entry);
        Ok(())
    }

    #[must_use]
    pub fn match_path(&self, pathname: &str) -> Option<&WebRouteEntry> {
        if let Some(exact) = self
            .routes
            .iter()
            .find(|r| r.kind == WebRouteKind::Exact && r.path == pathname)
        {
            return Some(exact);
        }
        self.routes
            .iter()
            .filter(|r| {
                r.kind == WebRouteKind::Prefix
                    && (pathname == r.path || pathname.starts_with(&format!("{}/", r.path)))
            })
            .max_by_key(|r| r.path.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_wildcard_binds_and_matches_exact_before_longest_prefix() {
        assert!(validate_bind_host("0.0.0.0").is_err());
        assert!(validate_bind_host("::").is_err());
        assert!(validate_bind_host("::ffff:0.0.0.0").is_err());
        assert!(is_loopback_host("127.0.0.1"));
        assert!(is_loopback_host("::1"));
        assert!(validate_bind_host("127.0.0.1").is_ok());

        let mut table = WebRouteTable::new();
        table
            .register(WebRouteEntry {
                kind: WebRouteKind::Prefix,
                path: "/api".into(),
                auth: WebAuthRule::Required,
            })
            .unwrap();
        table
            .register(WebRouteEntry {
                kind: WebRouteKind::Prefix,
                path: "/api/public".into(),
                auth: WebAuthRule::Anonymous,
            })
            .unwrap();
        table
            .register(WebRouteEntry {
                kind: WebRouteKind::Exact,
                path: "/api/public/deny".into(),
                auth: WebAuthRule::Deny,
            })
            .unwrap();
        assert_eq!(table.match_path("/api/public/deny").unwrap().auth, WebAuthRule::Deny);
        assert_eq!(table.match_path("/api/public/x").unwrap().auth, WebAuthRule::Anonymous);
        assert_eq!(table.match_path("/api/other").unwrap().auth, WebAuthRule::Required);
    }
}
