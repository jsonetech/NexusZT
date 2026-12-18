//! `ART-03 baseline-registry.json` (`upa/baseline-registry/v1`, §P00.2.7).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::date::{CivilDate, RegistryState, TemporalAnchor};
use crate::violation::{UpaViolation, ViolationCode};

/// Schema marker of the baseline registry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BaselineSchema {
    #[serde(rename = "upa/baseline-registry/v1")]
    V1,
}

/// A browser engine of the reference snapshot.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum EngineId {
    A,
    B,
    C,
    D,
}

/// Stable version and release date of one engine.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EngineEntry {
    pub stable: String,
    pub released: CivilDate,
}

/// Availability status of a feature.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FeatureStatus {
    Widely,
    Newly,
    Limited,
    Experimental,
    Proposal,
}

/// Maturity color of a feature (🟢 🟡 🟠 🔴).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Maturity {
    Green,
    Yellow,
    Orange,
    Red,
}

impl FeatureStatus {
    pub fn maturity(self) -> Maturity {
        match self {
            Self::Widely | Self::Newly => Maturity::Green,
            Self::Limited => Maturity::Yellow,
            Self::Experimental => Maturity::Orange,
            Self::Proposal => Maturity::Red,
        }
    }

    pub fn is_green(self) -> bool {
        self.maturity() == Maturity::Green
    }
}

/// Confidence in a registry entry. Accepts the JSON `high|medium|low` and the
/// playbook's `ALTA|MEDIA|BAJA`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Confidence {
    #[serde(alias = "ALTA")]
    High,
    #[serde(alias = "MEDIA")]
    Medium,
    #[serde(alias = "BAJA")]
    Low,
}

/// Declared vendor position for a feature.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum VendorPosition {
    Support,
    Positive,
    Neutral,
    Oppose,
    Unknown,
}

/// One feature of the temporal registry.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FeatureEntry {
    pub key: String,
    pub status: FeatureStatus,
    #[serde(default)]
    pub since: Option<CivilDate>,
    #[serde(default)]
    pub widely_projected: Option<CivilDate>,
    #[serde(default)]
    pub engines: BTreeMap<EngineId, Option<String>>,
    #[serde(default)]
    pub vendor_positions: BTreeMap<EngineId, VendorPosition>,
    #[serde(default)]
    pub interop: Option<bool>,
    #[serde(default)]
    pub fallback_required: bool,
    #[serde(default)]
    pub fallback_strategy: Option<String>,
    #[serde(default)]
    pub fallback_tested: bool,
    #[serde(default)]
    pub fallback_evidence_ref: Option<String>,
    /// Whether content or navigation stops working without the feature.
    #[serde(default)]
    pub load_bearing: bool,
    #[serde(default)]
    pub verified_by: Option<String>,
    #[serde(default)]
    pub confidence: Option<Confidence>,
}

impl FeatureEntry {
    pub fn maturity(&self) -> Maturity {
        self.status.maturity()
    }

    fn fallback_reason(&self) -> Option<&str> {
        self.fallback_strategy
            .as_deref()
            .map(str::trim)
            .filter(|reason| !reason.is_empty())
    }

    /// Validates the fallback contract of one feature.
    pub fn validate(&self) -> Result<(), Vec<UpaViolation>> {
        let mut violations = Vec::new();
        if self.key.trim().is_empty() {
            violations.push(UpaViolation::new(
                ViolationCode::RequiredFieldMissing,
                "features[].key",
                "a feature entry needs a key",
            ));
        }

        if !self.status.is_green() {
            if !self.fallback_required {
                violations.push(UpaViolation::new(
                    ViolationCode::FallbackRequiredMissing,
                    format!("features.{}.fallbackRequired", self.key),
                    "a non-green feature must declare a fallback",
                ));
            }
            if self.fallback_reason().is_none() {
                violations.push(UpaViolation::new(
                    ViolationCode::FallbackRequiredMissing,
                    format!("features.{}.fallbackStrategy", self.key),
                    "a non-green feature must describe its fallback strategy",
                ));
            }
            if !self.fallback_tested {
                let code = if self.load_bearing {
                    ViolationCode::LoadBearingWithoutFallback
                } else {
                    ViolationCode::FallbackNotTested
                };
                violations.push(UpaViolation::new(
                    code,
                    format!("features.{}.fallbackTested", self.key),
                    "the fallback branch is not tested; the project is not viable",
                ));
            }
        } else if self.fallback_required && self.fallback_reason().is_none() {
            violations.push(UpaViolation::new(
                ViolationCode::FallbackRequiredMissing,
                format!("features.{}.fallbackStrategy", self.key),
                "a fallback was declared without a strategy",
            ));
        }

        if let (Some(since), Some(projected)) = (self.since, self.widely_projected) {
            if projected < since {
                violations.push(UpaViolation::new(
                    ViolationCode::RegistryStateMismatch,
                    format!("features.{}.widelyProjected", self.key),
                    "the widely projection cannot precede the availability date",
                ));
            }
        }

        if violations.is_empty() {
            Ok(())
        } else {
            Err(violations)
        }
    }
}

/// A recorded source conflict for one feature.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BaselineConflict {
    pub key: String,
    pub issue: String,
    pub action: String,
}

/// `ART-03 baseline-registry.json`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BaselineRegistry {
    #[serde(rename = "$schema")]
    pub schema: BaselineSchema,
    pub verified_at: CivilDate,
    #[serde(default)]
    pub operational_date: Option<CivilDate>,
    #[serde(default)]
    pub staleness_days: Option<i64>,
    pub staleness_limit: u32,
    #[serde(default)]
    pub state: Option<RegistryState>,
    #[serde(default)]
    pub expires_at: Option<CivilDate>,
    pub engines: BTreeMap<EngineId, EngineEntry>,
    pub features: Vec<FeatureEntry>,
    #[serde(default)]
    pub conflicts: Vec<BaselineConflict>,
}

impl BaselineRegistry {
    pub fn temporal_anchor(&self) -> TemporalAnchor {
        TemporalAnchor {
            verified_at: self.verified_at,
            staleness_limit_days: self.staleness_limit,
        }
    }

    /// Validates the registry document, collecting every violation.
    pub fn validate(&self) -> Result<(), Vec<UpaViolation>> {
        let mut violations = Vec::new();

        if self.staleness_limit == 0 {
            violations.push(UpaViolation::new(
                ViolationCode::TemporalLimitInvalid,
                "stalenessLimit",
                "the staleness limit must be positive",
            ));
        }
        if self.engines.is_empty() {
            violations.push(UpaViolation::new(
                ViolationCode::RequiredFieldMissing,
                "engines",
                "the registry must name at least one engine",
            ));
        }
        if self.features.is_empty() {
            violations.push(UpaViolation::new(
                ViolationCode::RequiredFieldMissing,
                "features",
                "the registry must list at least one feature",
            ));
        }

        let mut seen_keys: Vec<&str> = Vec::new();
        for feature in &self.features {
            if seen_keys.contains(&feature.key.as_str()) {
                violations.push(UpaViolation::new(
                    ViolationCode::DuplicateFeature,
                    format!("features.{}", feature.key),
                    "the feature key appears more than once",
                ));
            }
            seen_keys.push(&feature.key);
            if let Err(feature_violations) = feature.validate() {
                violations.extend(feature_violations);
            }
        }

        for conflict in &self.conflicts {
            if conflict.key.trim().is_empty()
                || conflict.issue.trim().is_empty()
                || conflict.action.trim().is_empty()
            {
                violations.push(UpaViolation::new(
                    ViolationCode::RequiredFieldMissing,
                    "conflicts",
                    "a conflict needs a key, an issue and an action",
                ));
            }
        }

        if let Some(operational_date) = self.operational_date {
            let anchor = self.temporal_anchor();
            match anchor.state_at(operational_date) {
                Ok(computed) => {
                    if let Some(declared) = self.state {
                        if declared != computed {
                            violations.push(UpaViolation::new(
                                ViolationCode::RegistryStateMismatch,
                                "state",
                                format!("declared {declared:?} but the dates compute {computed:?}"),
                            ));
                        }
                    }
                    if let Some(staleness_days) = self.staleness_days {
                        if staleness_days != anchor.age_days(operational_date) {
                            violations.push(UpaViolation::new(
                                ViolationCode::RegistryStateMismatch,
                                "stalenessDays",
                                "stalenessDays disagrees with operationalDate - verifiedAt",
                            ));
                        }
                    }
                }
                Err(violation) => violations.push(violation),
            }
            if let Some(expires_at) = self.expires_at {
                if expires_at != anchor.expires_at() {
                    violations.push(UpaViolation::new(
                        ViolationCode::RegistryStateMismatch,
                        "expiresAt",
                        format!(
                            "expiresAt {} disagrees with verifiedAt + stalenessLimit ({})",
                            expires_at,
                            anchor.expires_at()
                        ),
                    ));
                }
            }
        }

        if violations.is_empty() {
            Ok(())
        } else {
            Err(violations)
        }
    }

    /// Applies the STALE protocol: every green feature needs a tested branch.
    pub fn validate_fallback_protocol(&self) -> Result<(), Vec<UpaViolation>> {
        let mut violations = Vec::new();
        for feature in &self.features {
            if feature.status.is_green() && !feature.fallback_tested {
                violations.push(UpaViolation::new(
                    ViolationCode::RegistryStale,
                    format!("features.{}", feature.key),
                    "a stale registry turns every green feature into fallback-required",
                ));
            }
        }
        if violations.is_empty() {
            Ok(())
        } else {
            Err(violations)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn feature(key: &str, status: &str) -> serde_json::Value {
        serde_json::json!({
            "key": key,
            "status": status,
            "engines": { "A": "115" },
            "fallbackRequired": false,
            "fallbackStrategy": "static final state",
            "verifiedBy": "T0-registry",
            "confidence": "high"
        })
    }

    fn registry_json() -> serde_json::Value {
        serde_json::json!({
            "$schema": "upa/baseline-registry/v1",
            "verifiedAt": "2026-11-24",
            "operationalDate": "2026-12-15",
            "stalenessDays": 21,
            "stalenessLimit": 45,
            "state": "FRESH",
            "expiresAt": "2027-01-08",
            "engines": {
                "A": { "stable": "158", "released": "2026-11-17" },
                "B": { "stable": "158", "released": "2026-11-19" },
                "C": { "stable": "161", "released": "2026-11-24" },
                "D": { "stable": "27.2", "released": "2026-10-26" }
            },
            "features": [feature("scroll-driven-animations", "newly")],
            "conflicts": []
        })
    }

    fn parse(value: serde_json::Value) -> BaselineRegistry {
        serde_json::from_value(value).expect("registry fixture is valid")
    }

    fn codes(value: serde_json::Value) -> Vec<ViolationCode> {
        parse(value)
            .validate()
            .unwrap_err()
            .into_iter()
            .map(|violation| violation.code)
            .collect()
    }

    #[test]
    fn minimal_registry_deserializes_and_validates() {
        let registry = parse(registry_json());
        assert_eq!(registry.schema, BaselineSchema::V1);
        assert_eq!(registry.validate(), Ok(()));
        assert_eq!(
            registry.temporal_anchor().expires_at(),
            CivilDate::parse("2027-01-08").unwrap()
        );
    }

    #[test]
    fn unknown_schema_version_is_rejected() {
        let mut value = registry_json();
        value["$schema"] = serde_json::json!("upa/baseline-registry/v2");
        assert!(serde_json::from_value::<BaselineRegistry>(value).is_err());
    }

    #[test]
    fn missing_required_field_is_rejected() {
        let mut value = registry_json();
        value.as_object_mut().unwrap().remove("features");
        assert!(serde_json::from_value::<BaselineRegistry>(value).is_err());
    }

    #[test]
    fn unknown_engine_is_rejected() {
        let mut value = registry_json();
        value["engines"]["Z"] = serde_json::json!({ "stable": "1", "released": "2026-01-01" });
        assert!(serde_json::from_value::<BaselineRegistry>(value).is_err());
    }

    #[test]
    fn declared_state_must_match_the_dates() {
        let mut value = registry_json();
        value["operationalDate"] = serde_json::json!("2027-01-09");
        let codes = codes(value);
        assert!(codes.contains(&ViolationCode::RegistryStateMismatch));
    }

    #[test]
    fn declared_expiry_must_match_the_anchor() {
        let mut value = registry_json();
        value["expiresAt"] = serde_json::json!("2027-02-01");
        assert_eq!(codes(value), vec![ViolationCode::RegistryStateMismatch]);
    }

    #[test]
    fn yellow_load_bearing_feature_without_tested_fallback_fails() {
        let mut value = registry_json();
        let mut limited = feature("anchor-positioning", "limited");
        limited["fallbackRequired"] = serde_json::json!(true);
        limited["loadBearing"] = serde_json::json!(true);
        value["features"] = serde_json::json!([limited]);
        assert!(codes(value).contains(&ViolationCode::LoadBearingWithoutFallback));
    }

    #[test]
    fn yellow_load_bearing_feature_with_tested_fallback_passes() {
        let mut value = registry_json();
        let mut limited = feature("anchor-positioning", "limited");
        limited["fallbackRequired"] = serde_json::json!(true);
        limited["loadBearing"] = serde_json::json!(true);
        limited["fallbackTested"] = serde_json::json!(true);
        limited["fallbackEvidenceRef"] = serde_json::json!("docs/evidence/anchor-fallback.json");
        value["features"] = serde_json::json!([limited]);
        assert_eq!(parse(value).validate(), Ok(()));
    }

    #[test]
    fn yellow_feature_without_fallback_fails() {
        let mut value = registry_json();
        value["features"] = serde_json::json!([feature("anchor-positioning", "limited")]);
        let codes = codes(value);
        assert!(codes.contains(&ViolationCode::FallbackRequiredMissing));
        assert!(codes.contains(&ViolationCode::FallbackNotTested));
    }

    #[test]
    fn duplicate_feature_keys_are_rejected() {
        let mut value = registry_json();
        value["features"] =
            serde_json::json!([feature("same-key", "newly"), feature("same-key", "newly")]);
        assert!(codes(value).contains(&ViolationCode::DuplicateFeature));
    }

    #[test]
    fn confidence_accepts_playbook_uppercase() {
        let mut value = registry_json();
        value["features"][0]["confidence"] = serde_json::json!("ALTA");
        let registry = parse(value);
        assert_eq!(registry.features[0].confidence, Some(Confidence::High));
    }

    #[test]
    fn stale_protocol_requires_tested_fallbacks_for_green_features() {
        let registry = parse(registry_json());
        assert!(registry
            .validate_fallback_protocol()
            .unwrap_err()
            .iter()
            .any(|violation| violation.code == ViolationCode::RegistryStale));

        let mut value = registry_json();
        value["features"][0]["fallbackTested"] = serde_json::json!(true);
        assert_eq!(parse(value).validate_fallback_protocol(), Ok(()));
    }
}
