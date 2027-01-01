// SPDX-License-Identifier: Apache-2.0
//! Hardened YAML schemas and loaders for AI-Infra-Guard fingerprint and
//! vulnerability rules (`serde-saphyr` with strict duplicate-key rejection and
//! explicit parsing budgets).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::GuardError;

/// Fingerprint rule loaded from `data/fingerprints/**/*.yaml`.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct FingerprintRule {
    pub info: FingerprintInfo,
    #[serde(default, deserialize_with = "null_as_empty")]
    pub http: Vec<HttpProbe>,
    #[serde(default, deserialize_with = "null_as_empty")]
    pub version: Vec<VersionProbe>,
    #[serde(skip)]
    pub source_path: String,
    #[serde(skip)]
    pub sha256: String,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct FingerprintInfo {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub author: Option<String>,
    #[serde(default)]
    pub severity: Option<String>,
    #[serde(default)]
    pub metadata: BTreeMap<String, serde_json::Value>,
}

impl FingerprintInfo {
    /// Returns the normalized product identifier used to correlate vulnerability rules.
    #[must_use]
    pub fn product_key(&self) -> String {
        self.metadata
            .get("product")
            .and_then(|v| v.as_str())
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(&self.name)
            .trim()
            .to_ascii_lowercase()
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct HttpProbe {
    #[serde(default = "default_method")]
    pub method: String,
    #[serde(default = "default_path")]
    pub path: String,
    #[serde(default, deserialize_with = "null_as_empty")]
    pub matchers: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct VersionProbe {
    #[serde(default = "default_method")]
    pub method: String,
    #[serde(default = "default_path")]
    pub path: String,
    pub extractor: VersionExtractor,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct VersionExtractor {
    #[serde(default = "default_part")]
    pub part: String,
    #[serde(default = "default_group")]
    pub group: usize,
    pub regex: String,
}

/// Vulnerability rule loaded from `data/vuln/**/*.yaml`.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct VulnRule {
    pub info: VulnInfo,
    #[serde(default)]
    pub rule: Option<String>,
    #[serde(default, deserialize_with = "null_as_empty")]
    pub references: Vec<String>,
    #[serde(skip)]
    pub source_path: String,
    #[serde(skip)]
    pub sha256: String,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct VulnInfo {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub cve: Option<String>,
    #[serde(default)]
    pub summary: Option<String>,
    #[serde(default)]
    pub details: Option<String>,
    #[serde(default)]
    pub cvss: Option<String>,
    #[serde(default)]
    pub severity: Option<String>,
    #[serde(default)]
    pub security_advise: Option<String>,
}

impl VulnInfo {
    /// Returns the normalized product key for matching against detected fingerprints.
    #[must_use]
    pub fn product_key(&self) -> String {
        self.name.trim().to_ascii_lowercase()
    }

    /// Returns a stable identifier (CVE if present, otherwise normalized name).
    #[must_use]
    pub fn vuln_id(&self) -> &str {
        self.cve
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(&self.name)
    }
}

/// In-memory indexed collection of fingerprint and vulnerability rules.
#[derive(Debug, Clone, Default)]
pub struct RuleRegistry {
    pub fingerprints: Vec<FingerprintRule>,
    pub vulns: Vec<VulnRule>,
    vulns_by_product: BTreeMap<String, Vec<usize>>,
}

impl RuleRegistry {
    /// Build an indexed registry from parsed fingerprints and vulnerability rules.
    #[must_use]
    pub fn new(fingerprints: Vec<FingerprintRule>, vulns: Vec<VulnRule>) -> Self {
        let mut vulns_by_product: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        for (idx, v) in vulns.iter().enumerate() {
            let key = v.info.product_key();
            if !key.is_empty() {
                vulns_by_product.entry(key).or_default().push(idx);
            }
        }
        Self {
            fingerprints,
            vulns,
            vulns_by_product,
        }
    }

    /// Look up all vulnerability rules matching a normalized product key.
    #[must_use]
    pub fn vulns_for_product(&self, product_key: &str) -> Vec<&VulnRule> {
        let normalized = product_key.trim().to_ascii_lowercase();
        let Some(indices) = self.vulns_by_product.get(&normalized) else {
            return Vec::new();
        };
        indices.iter().filter_map(|&i| self.vulns.get(i)).collect()
    }
}

fn default_method() -> String {
    "GET".to_owned()
}

fn default_path() -> String {
    "/".to_owned()
}

fn default_part() -> String {
    "body".to_owned()
}

fn default_group() -> usize {
    1
}

fn null_as_empty<'de, D, T>(deserializer: D) -> Result<Vec<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    Ok(Option::<Vec<T>>::deserialize(deserializer)?.unwrap_or_default())
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hasher.finalize();
    let mut out = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write as _;
        let _ = write!(out, "{b:02x}");
    }
    out
}

fn yaml_options() -> serde_saphyr::Options {
    serde_saphyr::options! {
        duplicate_keys: serde_saphyr::DuplicateKeyPolicy::Error,
        budget: serde_saphyr::budget! {
            max_depth: 16,
            max_nodes: 2_048,
            max_aliases: 32,
        },
    }
}

fn collect_yaml_files(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), GuardError> {
    let entries = fs::read_dir(dir).map_err(|source| GuardError::Io {
        path: dir.display().to_string(),
        source,
    })?;
    for entry in entries {
        let entry = entry.map_err(|source| GuardError::Io {
            path: dir.display().to_string(),
            source,
        })?;
        let path = entry.path();
        if path.is_dir() {
            collect_yaml_files(&path, out)?;
        } else if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            if ext.eq_ignore_ascii_case("yaml") || ext.eq_ignore_ascii_case("yml") {
                out.push(path);
            }
        }
    }
    Ok(())
}

/// Load and parse all YAML fingerprint rules under `dir` (recursively, sorted).
pub fn load_fingerprints_dir(dir: &Path) -> Result<Vec<FingerprintRule>, GuardError> {
    let mut paths = Vec::new();
    collect_yaml_files(dir, &mut paths)?;
    paths.sort();

    let mut rules = Vec::with_capacity(paths.len());
    for path in paths {
        let raw = fs::read_to_string(&path).map_err(|source| GuardError::Io {
            path: path.display().to_string(),
            source,
        })?;
        let mut rule: FingerprintRule =
            serde_saphyr::from_str_with_options(&raw, yaml_options()).map_err(|e| {
                GuardError::Yaml {
                    path: path.display().to_string(),
                    message: e.to_string(),
                }
            })?;
        rule.source_path = path.display().to_string();
        rule.sha256 = sha256_hex(raw.as_bytes());
        rules.push(rule);
    }
    Ok(rules)
}

/// Load and parse all YAML vulnerability rules under `dir` (recursively, sorted).
pub fn load_vulns_dir(dir: &Path) -> Result<Vec<VulnRule>, GuardError> {
    let mut paths = Vec::new();
    collect_yaml_files(dir, &mut paths)?;
    paths.sort();

    let mut rules = Vec::with_capacity(paths.len());
    for path in paths {
        let raw = fs::read_to_string(&path).map_err(|source| GuardError::Io {
            path: path.display().to_string(),
            source,
        })?;
        let mut rule: VulnRule = serde_saphyr::from_str_with_options(&raw, yaml_options())
            .map_err(|e| GuardError::Yaml {
                path: path.display().to_string(),
                message: e.to_string(),
            })?;
        rule.source_path = path.display().to_string();
        rule.sha256 = sha256_hex(raw.as_bytes());
        rules.push(rule);
    }
    Ok(rules)
}

/// Load the vendored MIT rules shipped inside `crates/nexus-ai-infra-guard/data/`.
pub fn load_default_rules() -> Result<RuleRegistry, GuardError> {
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
    let fingerprints = load_fingerprints_dir(&base.join("fingerprints"))?;
    let vulns = load_vulns_dir(&base.join("vuln"))?;
    Ok(RuleRegistry::new(fingerprints, vulns))
}
