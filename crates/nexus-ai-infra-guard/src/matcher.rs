// SPDX-License-Identifier: Apache-2.0
//! Pure-Rust matcher and version-extraction engine for AI-Infra-Guard rules.
//!
//! Operates directly on [`HttpResponseSnapshot`] values so callers can enforce
//! `nx-perm` SSRF/egress policies before issuing any network request, and unit
//! tests run deterministically without live sockets.

use std::collections::BTreeMap;

use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::schema::{FingerprintRule, RuleRegistry, VersionProbe};

/// Captured HTTP response used by fingerprint matchers and version extractors.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HttpResponseSnapshot {
    pub path: String,
    pub status: u16,
    #[serde(default)]
    pub headers: BTreeMap<String, String>,
    #[serde(default)]
    pub body: String,
}

impl HttpResponseSnapshot {
    /// Extract `<title>...</title>` content from the HTML body, if present.
    #[must_use]
    pub fn title(&self) -> Option<&str> {
        let lower = self.body.to_ascii_lowercase();
        let start = lower.find("<title>")?;
        let rest_start = start + "<title>".len();
        let end = lower[rest_start..].find("</title>")?;
        Some(self.body[rest_start..rest_start + end].trim())
    }

    /// Flatten response headers into `Key: Value` lines for header matching.
    #[must_use]
    pub fn headers_text(&self) -> String {
        let mut out = String::new();
        for (k, v) in &self.headers {
            out.push_str(k);
            out.push_str(": ");
            out.push_str(v);
            out.push('\n');
        }
        out
    }
}

/// Detected AI infrastructure service from a fingerprint rule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DetectedService {
    pub name: String,
    pub product_key: String,
    pub version: Option<String>,
    pub matched_path: String,
    pub rule_sha256: String,
}

/// Candidate vulnerability finding emitted from correlating a detected service
/// against the indexed vulnerability rule set.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FindingCandidate {
    pub vuln_id: String,
    pub product: String,
    pub severity: String,
    pub cvss: Option<String>,
    pub summary: Option<String>,
    pub detected_version: Option<String>,
    pub references: Vec<String>,
    pub rule_sha256: String,
}

/// Complete offline/live scan report for a set of HTTP snapshots.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ScanReport {
    pub services: Vec<DetectedService>,
    pub findings: Vec<FindingCandidate>,
}

/// Evaluate a single AI-Infra-Guard matcher expression against a snapshot.
///
/// Supports `body="..."`, `header="..."`, `title="..."`, `status="..."`,
/// optional case-insensitive matching for `title`/`header`, and boolean
/// conjunctions (`&&`) / disjunctions (`||`).
#[must_use]
pub fn match_expression(expr: &str, snap: &HttpResponseSnapshot) -> bool {
    let trimmed = expr.trim();
    if trimmed.is_empty() {
        return false;
    }
    if trimmed.contains("||") {
        return trimmed
            .split("||")
            .any(|part| match_expression(part, snap));
    }
    if trimmed.contains("&&") {
        return trimmed
            .split("&&")
            .all(|part| match_expression(part, snap));
    }

    let Some((lhs, rhs)) = trimmed.split_once('=') else {
        return false;
    };
    let field = lhs.trim().to_ascii_lowercase();
    let needle = unquote(rhs.trim());
    if needle.is_empty() {
        return false;
    }

    match field.as_str() {
        "body" => snap.body.contains(&needle),
        "header" | "headers" => snap
            .headers_text()
            .to_ascii_lowercase()
            .contains(&needle.to_ascii_lowercase()),
        "title" => snap
            .title()
            .is_some_and(|t| t.to_ascii_lowercase().contains(&needle.to_ascii_lowercase())),
        "status" => snap.status.to_string() == needle,
        _ => false,
    }
}

fn unquote(raw: &str) -> String {
    let s = raw.trim();
    let inner = if (s.starts_with('"') && s.ends_with('"') && s.len() >= 2)
        || (s.starts_with('\'') && s.ends_with('\'') && s.len() >= 2)
    {
        &s[1..s.len() - 1]
    } else {
        s
    };
    inner.replace("\\\"", "\"")
}

/// Compile an upstream Go/RE2-style regex safely in Rust's `regex` crate,
/// escaping literal `{` / `}` characters that are not repetition quantifiers
/// (e.g. JSON fragments like `{"version":"..."}`).
fn compile_rule_regex(pattern: &str) -> Result<Regex, regex::Error> {
    if let Ok(re) = Regex::new(pattern) {
        return Ok(re);
    }
    let mut escaped = String::with_capacity(pattern.len() + 8);
    let chars: Vec<char> = pattern.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let ch = chars[i];
        if ch == '\\' && i + 1 < chars.len() {
            escaped.push(ch);
            escaped.push(chars[i + 1]);
            i += 2;
            continue;
        }
        if ch == '{' {
            let next_is_digit = chars.get(i + 1).is_some_and(|c| c.is_ascii_digit());
            if !next_is_digit {
                escaped.push('\\');
            }
        } else if ch == '}' {
            let prev_is_digit_or_comma = i > 0
                && matches!(chars[i - 1], '0'..='9' | ',');
            if !prev_is_digit_or_comma {
                escaped.push('\\');
            }
        }
        escaped.push(ch);
        i += 1;
    }
    Regex::new(&escaped)
}

/// Extract a service version string from a snapshot using a rule's regex extractor.
#[must_use]
pub fn extract_version(probes: &[VersionProbe], snapshots: &[HttpResponseSnapshot]) -> Option<String> {
    for probe in probes {
        let Ok(re) = compile_rule_regex(&probe.extractor.regex) else {
            continue;
        };
        let target_part = probe.extractor.part.to_ascii_lowercase();
        let group = probe.extractor.group;
        for snap in snapshots {
            if !probe.path.is_empty() && !snap.path.is_empty() && snap.path != probe.path {
                continue;
            }
            let haystack = if target_part == "header" || target_part == "headers" {
                snap.headers_text()
            } else {
                snap.body.clone()
            };
            if let Some(caps) = re.captures(&haystack) {
                if let Some(m) = caps.get(group) {
                    let v = m.as_str().trim();
                    if !v.is_empty() {
                        return Some(v.to_owned());
                    }
                }
            }
        }
    }
    None
}

/// Evaluate a single fingerprint rule against a slice of captured snapshots.
#[must_use]
pub fn evaluate_fingerprint(
    rule: &FingerprintRule,
    snapshots: &[HttpResponseSnapshot],
) -> Option<DetectedService> {
    for probe in &rule.http {
        for snap in snapshots {
            if !probe.path.is_empty() && !snap.path.is_empty() && snap.path != probe.path {
                continue;
            }
            if probe.matchers.iter().any(|m| match_expression(m, snap)) {
                let version = extract_version(&rule.version, snapshots);
                return Some(DetectedService {
                    name: rule.info.name.clone(),
                    product_key: rule.info.product_key(),
                    version,
                    matched_path: snap.path.clone(),
                    rule_sha256: rule.sha256.clone(),
                });
            }
        }
    }
    None
}

/// Scan a set of captured HTTP snapshots against the full [`RuleRegistry`].
#[must_use]
pub fn scan_snapshot(registry: &RuleRegistry, snapshots: &[HttpResponseSnapshot]) -> ScanReport {
    let mut services = Vec::new();
    let mut findings = Vec::new();

    for fp in &registry.fingerprints {
        if let Some(svc) = evaluate_fingerprint(fp, snapshots) {
            for vuln in registry.vulns_for_product(&svc.product_key) {
                findings.push(FindingCandidate {
                    vuln_id: vuln.info.vuln_id().to_owned(),
                    product: svc.name.clone(),
                    severity: vuln
                        .info
                        .severity
                        .clone()
                        .unwrap_or_else(|| "UNKNOWN".to_owned()),
                    cvss: vuln.info.cvss.clone(),
                    summary: vuln.info.summary.clone(),
                    detected_version: svc.version.clone(),
                    references: vuln.references.clone(),
                    rule_sha256: vuln.sha256.clone(),
                });
            }
            services.push(svc);
        }
    }

    ScanReport { services, findings }
}
