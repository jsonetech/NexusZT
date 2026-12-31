// SPDX-License-Identifier: Apache-2.0
//! Single-pass Aho-Corasick DFA canary / secret scanner (`Phase P`, pattern
//! adapted from `honeytokens`).
//!
//! Scans raw bytes in `O(n)` time independent of pattern count and returns only
//! the opaque `reference_id` (e.g. `canary-0`), never echoing the matched secret.

use aho_corasick::{AhoCorasick, AhoCorasickBuilder, MatchKind};

/// A compiled single-pass canary scanner over raw bytes.
pub struct CanaryScanner {
    matcher: AhoCorasick,
    reference_ids: Vec<String>,
}

impl CanaryScanner {
    /// Compile a scanner from `(reference_id, secret_bytes)` pairs.
    ///
    /// Empty secrets are rejected to prevent matching every byte offset.
    pub fn new(entries: &[(String, Vec<u8>)]) -> Result<Self, String> {
        let mut patterns = Vec::with_capacity(entries.len());
        let mut reference_ids = Vec::with_capacity(entries.len());
        for (id, bytes) in entries {
            if id.is_empty() {
                return Err("canary reference_id must not be empty".to_string());
            }
            if bytes.is_empty() {
                return Err(format!("canary `{id}` secret bytes must not be empty"));
            }
            reference_ids.push(id.clone());
            patterns.push(bytes.as_slice());
        }
        let matcher = AhoCorasickBuilder::new()
            .match_kind(MatchKind::LeftmostFirst)
            .build(patterns)
            .map_err(|e| format!("failed to build Aho-Corasick automaton: {e}"))?;
        Ok(Self {
            matcher,
            reference_ids,
        })
    }

    /// Return the first matching opaque `reference_id`, if any.
    #[must_use]
    pub fn scan_first(&self, haystack: &[u8]) -> Option<&str> {
        self.matcher
            .find(haystack)
            .map(|m| self.reference_ids[m.pattern().as_usize()].as_str())
    }

    /// Return all unique matching opaque `reference_id`s in match order.
    #[must_use]
    pub fn scan_all_unique<'a>(&'a self, haystack: &[u8]) -> Vec<&'a str> {
        let mut seen = vec![false; self.reference_ids.len()];
        let mut out = Vec::new();
        for m in self.matcher.find_iter(haystack) {
            let idx = m.pattern().as_usize();
            if !seen[idx] {
                seen[idx] = true;
                out.push(self.reference_ids[idx].as_str());
            }
        }
        out
    }

    /// Number of compiled canary patterns.
    #[must_use]
    pub fn len(&self) -> usize {
        self.reference_ids.len()
    }

    /// Returns true if no canary patterns were compiled.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.reference_ids.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canary_scanner_returns_opaque_id_only() {
        let entries = vec![
            ("canary-0".to_string(), b"sk-live-secret-alpha".to_vec()),
            ("canary-1".to_string(), b"AKIAIOSFODNN7EXAMPLE".to_vec()),
        ];
        let scanner = CanaryScanner::new(&entries).unwrap();
        assert_eq!(scanner.len(), 2);
        assert_eq!(
            scanner.scan_first(b"body contains AKIAIOSFODNN7EXAMPLE here"),
            Some("canary-1")
        );
        assert_eq!(scanner.scan_first(b"clean payload"), None);
    }

    #[test]
    fn canary_scanner_rejects_empty_secret_or_id() {
        assert!(CanaryScanner::new(&[("".into(), b"abc".to_vec())]).is_err());
        assert!(CanaryScanner::new(&[("c-1".into(), b"".to_vec())]).is_err());
    }
}
