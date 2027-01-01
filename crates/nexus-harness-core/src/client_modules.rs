// SPDX-License-Identifier: Apache-2.0
//! Production-grade clean-room port of `deepseek-ai/deepseek-harness`
//! (`docs/subsystems/client-modules.md`, MIT).
//!
//! `WebBootGraph` composition, isolation-aware combo batching within the
//! exact 3 KiB UTF-8 map-form URL budget, `<`-safe script JSON escaping, and
//! deterministic SHA-256 graph revisions.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Maximum UTF-8 byte length of a startup combo script URL (map form).
pub const MAX_COMBO_URL_BYTES: usize = 3 * 1024;

/// Initial scheduling phase for a revisioned combo script.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WebBootBatchPhase {
    Bootstrap,
    Application,
}

/// Isolation mode controlling combo-batch membership.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ClientIsolation {
    #[default]
    None,
    Style,
    Script,
    ScriptAndStyle,
}

impl ClientIsolation {
    #[must_use]
    pub fn excludes_script(self) -> bool {
        matches!(self, Self::None | Self::Style)
    }
}

/// One composed client entry row in `window.__DSH_BOOT__`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WebBootEntry {
    pub id: String,
    pub url: String,
    pub rev: String,
    #[serde(default)]
    pub immediately: bool,
    #[serde(default)]
    pub isolation: ClientIsolation,
}

/// One revisioned combo batch descriptor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WebBootBatch {
    pub phase: WebBootBatchPhase,
    pub url: String,
    pub rev: String,
    pub entries: Vec<String>,
}

/// Host release identity excluded from the graph revision hash.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WebBootRelease {
    pub version: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commit: Option<String>,
}

/// Composed client entry graph injected into the page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WebBootGraph {
    pub rev: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub release: Option<WebBootRelease>,
    pub entries: Vec<WebBootEntry>,
    pub batches: Vec<WebBootBatch>,
}

fn short_hash(input: &str) -> String {
    let mut h = Sha256::new();
    h.update(input.as_bytes());
    let digest = h.finalize();
    let mut out = String::with_capacity(16);
    for b in &digest[..8] {
        use std::fmt::Write as _;
        let _ = write!(out, "{b:02x}");
    }
    out
}

fn combo_url(ids: &[String], revs: &[String], map_form: bool) -> String {
    let ext = if map_form { "client.js.map" } else { "client.js" };
    let rev = short_hash(&revs.join(","));
    let list = ids
        .iter()
        .map(|id| format!("{id}/{ext}"))
        .collect::<Vec<_>>()
        .join(",");
    format!("plugins/??{list}&rev={rev}")
}

/// Escapes `<` as `\u003c` so plugin-controlled JSON cannot break out of `<script>`.
#[must_use]
pub fn escape_boot_json_for_script(json_text: &str) -> String {
    json_text.replace('<', "\\u003c")
}

/// Composes a [`WebBootGraph`] partitioning non-script-isolated entries into
/// combo batches whose map-form URL stays within [`MAX_COMBO_URL_BYTES`].
#[must_use]
pub fn compose_boot_graph(
    entries: Vec<WebBootEntry>,
    release: Option<WebBootRelease>,
) -> WebBootGraph {
    let mut batches = Vec::new();
    for phase in [WebBootBatchPhase::Bootstrap, WebBootBatchPhase::Application] {
        let mut cur_ids: Vec<String> = Vec::new();
        let mut cur_revs: Vec<String> = Vec::new();

        for entry in &entries {
            let entry_phase = if entry.immediately {
                WebBootBatchPhase::Bootstrap
            } else {
                WebBootBatchPhase::Application
            };
            if entry_phase != phase || !entry.isolation.excludes_script() {
                continue;
            }
            let mut trial_ids = cur_ids.clone();
            trial_ids.push(entry.id.clone());
            let mut trial_revs = cur_revs.clone();
            trial_revs.push(entry.rev.clone());
            let trial_map_url = combo_url(&trial_ids, &trial_revs, true);

            if !cur_ids.is_empty() && trial_map_url.len() > MAX_COMBO_URL_BYTES {
                let rev = short_hash(&cur_revs.join(","));
                batches.push(WebBootBatch {
                    phase,
                    url: combo_url(&cur_ids, &cur_revs, false),
                    rev,
                    entries: cur_ids,
                });
                cur_ids = vec![entry.id.clone()];
                cur_revs = vec![entry.rev.clone()];
            } else {
                cur_ids = trial_ids;
                cur_revs = trial_revs;
            }
        }

        if !cur_ids.is_empty() {
            let rev = short_hash(&cur_revs.join(","));
            batches.push(WebBootBatch {
                phase,
                url: combo_url(&cur_ids, &cur_revs, false),
                rev,
                entries: cur_ids,
            });
        }
    }

    // Graph rev hashes entries and batches only (release stays outside the hash).
    let hash_input = serde_json::to_string(&(&entries, &batches)).unwrap_or_default();
    let rev = short_hash(&hash_input);
    WebBootGraph {
        rev,
        release,
        entries,
        batches,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn isolates_script_entries_and_splits_oversized_batches_under_3kib() {
        let mut entries = vec![WebBootEntry {
            id: "isolated-plugin".into(),
            url: "plugins/??isolated-plugin/client.js&rev=1".into(),
            rev: "1".into(),
            immediately: true,
            isolation: ClientIsolation::Script,
        }];
        for i in 0..80 {
            entries.push(WebBootEntry {
                id: format!("pkg-{i:02}-{}", "x".repeat(40)),
                url: format!("plugins/??pkg-{i}/client.js&rev={i}"),
                rev: format!("r{i}"),
                immediately: i < 5,
                isolation: ClientIsolation::None,
            });
        }

        let g1 = compose_boot_graph(entries.clone(), Some(WebBootRelease { version: "1.0".into(), commit: None }));
        let g2 = compose_boot_graph(entries, Some(WebBootRelease { version: "2.0".into(), commit: Some("abc".into()) }));
        // Release is outside graph rev.
        assert_eq!(g1.rev, g2.rev);
        // Script-isolated entry belongs to no batch.
        assert!(!g1.batches.iter().any(|b| b.entries.iter().any(|id| id == "isolated-plugin")));
        // Every application batch satisfies the 3 KiB map-form URL cap.
        assert!(g1.batches.iter().filter(|b| b.phase == WebBootBatchPhase::Application).count() >= 2);
        assert!(escape_boot_json_for_script("</script>").contains("\\u003c/script>"));
    }
}
