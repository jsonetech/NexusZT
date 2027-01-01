// SPDX-License-Identifier: Apache-2.0
//! Clean-room AI infrastructure fingerprinter and vulnerability matcher.
//!
//! Parses MIT-licensed `AI-Infra-Guard` YAML fingerprint (`data/fingerprints/`)
//! and vulnerability (`data/vuln/`) definitions with hardened `serde-saphyr`
//! options, evaluates HTTP response snapshots with Aho-Corasick/substring
//! matchers and regex version extractors, and emits structured finding
//! candidates ready for Merkle receipt anchoring.

#![forbid(unsafe_code)]

pub mod matcher;
pub mod schema;

use thiserror::Error;

pub use matcher::{
    evaluate_fingerprint, extract_version, match_expression, scan_snapshot, DetectedService,
    FindingCandidate, HttpResponseSnapshot, ScanReport,
};
pub use schema::{
    load_default_rules, load_fingerprints_dir, load_vulns_dir, FingerprintInfo, FingerprintRule,
    HttpProbe, RuleRegistry, VersionExtractor, VersionProbe, VulnInfo, VulnRule,
};

/// Errors returned while loading or evaluating AI-Infra-Guard rules.
#[derive(Debug, Error)]
pub enum GuardError {
    #[error("I/O error reading rule file {path}: {source}")]
    Io {
        path: String,
        source: std::io::Error,
    },
    #[error("YAML parse error in {path}: {message}")]
    Yaml { path: String, message: String },
    #[error("invalid regex in rule {rule}: {message}")]
    Regex { rule: String, message: String },
}
