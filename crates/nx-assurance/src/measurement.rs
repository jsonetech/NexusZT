#![forbid(unsafe_code)]

use alloc::{collections::BTreeMap, string::String, vec::Vec};

use crate::spi::Measurement;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub fn measure_bytes(bytes: &[u8]) -> Measurement {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let out = hasher.finalize();
    let mut digest = [0u8; 32];
    digest.copy_from_slice(&out);
    Measurement { digest }
}

pub fn verify_measurement(actual: &Measurement, expected: &[u8; 32]) -> bool {
    &actual.digest == expected
}

/// Domain separation prefix for canonical manifest bytes.
pub const MANIFEST_DOMAIN: &[u8] = b"nexus-assurance/manifest/v1\0";

/// A declared logical name and its expected SHA-256 digest.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManifestEntry {
    pub name: String,
    pub digest: [u8; 32],
}

/// Fail-closed measurement manifest: every declared name must be measured with
/// the exact expected digest, and no undeclared or duplicate measurement is
/// accepted.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifest {
    pub entries: Vec<ManifestEntry>,
}

impl Manifest {
    /// Canonical, deterministic encoding: domain || entry count (u32 LE), then
    /// for each entry sorted by name: name length (u32 LE) || name bytes ||
    /// 32-byte digest. No unordered container or float is involved.
    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut ordered: Vec<&ManifestEntry> = self.entries.iter().collect();
        ordered.sort_by(|left, right| left.name.cmp(&right.name));

        let mut bytes = Vec::new();
        bytes.extend_from_slice(MANIFEST_DOMAIN);
        bytes.extend_from_slice(&(ordered.len() as u32).to_le_bytes());
        for entry in ordered {
            bytes.extend_from_slice(&(entry.name.len() as u32).to_le_bytes());
            bytes.extend_from_slice(entry.name.as_bytes());
            bytes.extend_from_slice(&entry.digest);
        }
        bytes
    }
}

/// Verify actual measurements against a manifest, failing closed on any
/// mismatch, missing name, extra name, or duplicate name on either side.
pub fn verify_manifest(manifest: &Manifest, actual_measurements: &[(String, Measurement)]) -> bool {
    let mut expected: BTreeMap<&str, &[u8; 32]> = BTreeMap::new();
    for entry in &manifest.entries {
        if entry.name.is_empty() || expected.insert(&entry.name, &entry.digest).is_some() {
            return false;
        }
    }

    let mut actual: BTreeMap<&str, &[u8; 32]> = BTreeMap::new();
    for (name, measurement) in actual_measurements {
        if name.is_empty() || actual.insert(name, &measurement.digest).is_some() {
            return false;
        }
    }

    if actual.len() != expected.len() {
        return false;
    }
    expected.iter().all(|(name, expected_digest)| {
        actual
            .get(*name)
            .is_some_and(|actual_digest| actual_digest == expected_digest)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    fn entry(name: &str, measurement: Measurement) -> ManifestEntry {
        ManifestEntry {
            name: String::from(name),
            digest: measurement.digest,
        }
    }

    fn manifest(entries: Vec<ManifestEntry>) -> Manifest {
        Manifest { entries }
    }

    #[test]
    fn matching_manifest_passes_regardless_of_entry_order() {
        let declared = manifest(vec![
            entry("kernel", measure_bytes(b"kernel image")),
            entry("rootfs", measure_bytes(b"rootfs image")),
        ]);
        let actual = vec![
            (String::from("rootfs"), measure_bytes(b"rootfs image")),
            (String::from("kernel"), measure_bytes(b"kernel image")),
        ];
        assert!(verify_manifest(&declared, &actual));
    }

    #[test]
    fn tampered_digest_is_rejected() {
        let declared = manifest(vec![entry("kernel", measure_bytes(b"kernel image"))]);
        let actual = vec![(String::from("kernel"), measure_bytes(b"other image"))];
        assert!(!verify_manifest(&declared, &actual));
    }

    #[test]
    fn missing_entry_is_rejected() {
        let declared = manifest(vec![
            entry("kernel", measure_bytes(b"kernel image")),
            entry("rootfs", measure_bytes(b"rootfs image")),
        ]);
        let actual = vec![(String::from("kernel"), measure_bytes(b"kernel image"))];
        assert!(!verify_manifest(&declared, &actual));
    }

    #[test]
    fn extra_entry_is_rejected() {
        let declared = manifest(vec![entry("kernel", measure_bytes(b"kernel image"))]);
        let actual = vec![
            (String::from("kernel"), measure_bytes(b"kernel image")),
            (String::from("surprise"), measure_bytes(b"unexpected")),
        ];
        assert!(!verify_manifest(&declared, &actual));
    }

    #[test]
    fn duplicate_entries_are_rejected() {
        let declared = manifest(vec![
            entry("kernel", measure_bytes(b"kernel image")),
            entry("kernel", measure_bytes(b"kernel image")),
        ]);
        let actual = vec![(String::from("kernel"), measure_bytes(b"kernel image"))];
        assert!(!verify_manifest(&declared, &actual));

        let declared = manifest(vec![entry("kernel", measure_bytes(b"kernel image"))]);
        let actual = vec![
            (String::from("kernel"), measure_bytes(b"kernel image")),
            (String::from("kernel"), measure_bytes(b"kernel image")),
        ];
        assert!(!verify_manifest(&declared, &actual));
    }

    #[test]
    fn canonical_bytes_are_deterministic_and_order_independent() {
        let first = manifest(vec![
            entry("b", Measurement { digest: [2u8; 32] }),
            entry("a", Measurement { digest: [1u8; 32] }),
        ]);
        let second = manifest(vec![
            entry("a", Measurement { digest: [1u8; 32] }),
            entry("b", Measurement { digest: [2u8; 32] }),
        ]);
        assert_eq!(first.canonical_bytes(), second.canonical_bytes());
        assert!(first
            .canonical_bytes()
            .starts_with(b"nexus-assurance/manifest/v1\0"));
    }

    #[test]
    fn empty_manifest_matches_no_measurements() {
        let declared = manifest(Vec::new());
        assert!(verify_manifest(&declared, &[]));
        assert!(!verify_manifest(
            &declared,
            &[(String::from("x"), measure_bytes(b"x"))]
        ));
    }
}
