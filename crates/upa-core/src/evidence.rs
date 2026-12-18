//! `upa/evidence/v1`: machine-readable evidence attached to every gate
//! (§P00.9.3).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::activation::{RuntimeKind, TargetLevel};
use crate::phase::GateId;
use crate::violation::{UpaViolation, ViolationCode};

/// Schema marker of a gate evidence document.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EvidenceSchema {
    #[serde(rename = "upa/evidence/v1")]
    V1,
}

/// Result recorded by a gate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum GateResult {
    Pass,
    Fail,
    #[serde(alias = "CONDITIONAL PASS")]
    ConditionalPass,
}

/// One executed check with its measured values.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GateCheck {
    pub id: String,
    pub command: String,
    pub output_ref: String,
    pub passed: bool,
    #[serde(default)]
    pub measured: BTreeMap<String, serde_json::Value>,
}

/// A gate's evidence document.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GateEvidence {
    #[serde(rename = "$schema")]
    pub schema: EvidenceSchema,
    pub gate: GateId,
    pub result: GateResult,
    pub timestamp: String,
    pub target: TargetLevel,
    pub runtime: RuntimeKind,
    pub checks: Vec<GateCheck>,
    #[serde(default)]
    pub files: Vec<String>,
    #[serde(default)]
    pub commit: Option<String>,
    #[serde(default)]
    pub signature: Option<String>,
}

impl GateEvidence {
    /// Validates the evidence document, collecting every violation.
    pub fn validate(&self) -> Result<(), Vec<UpaViolation>> {
        let mut violations = Vec::new();

        if self.timestamp.trim().is_empty() {
            violations.push(UpaViolation::new(
                ViolationCode::RequiredFieldMissing,
                "timestamp",
                "evidence must carry a timestamp",
            ));
        }
        if self.checks.is_empty() {
            violations.push(UpaViolation::new(
                ViolationCode::EvidenceInconsistent,
                "checks",
                "RA-14 forbids a gate result without executed checks",
            ));
        }
        for check in &self.checks {
            if check.id.trim().is_empty() {
                violations.push(UpaViolation::new(
                    ViolationCode::RequiredFieldMissing,
                    "checks[].id",
                    "a check needs an identifier",
                ));
            }
            if check.command.trim().is_empty() {
                violations.push(UpaViolation::new(
                    ViolationCode::RequiredFieldMissing,
                    "checks[].command",
                    "a check needs the command that produced it",
                ));
            }
            if check.output_ref.trim().is_empty() {
                violations.push(UpaViolation::new(
                    ViolationCode::RequiredFieldMissing,
                    "checks[].outputRef",
                    "a check needs an output reference",
                ));
            }
        }

        let any_failed = self.checks.iter().any(|check| !check.passed);
        if self.result == GateResult::Pass && any_failed {
            violations.push(UpaViolation::new(
                ViolationCode::EvidenceInconsistent,
                "result",
                "a PASS gate cannot contain a failed check",
            ));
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

    fn evidence_json() -> serde_json::Value {
        serde_json::json!({
            "$schema": "upa/evidence/v1",
            "gate": "QG-05",
            "result": "PASS",
            "timestamp": "2026-12-15T10:00:00Z",
            "target": "FLOOR",
            "runtime": "web",
            "checks": [
                {
                    "id": "contrast-pairs",
                    "command": "node scripts/audit-contrast.mjs",
                    "outputRef": "docs/evidence/qg05-contrast.json",
                    "passed": true,
                    "measured": { "pairs": 150, "minRatio": 4.61 }
                }
            ],
            "files": ["src/styles/tokens.css"],
            "commit": "feat(tokens): semantic layer",
            "signature": null
        })
    }

    fn parse(value: serde_json::Value) -> GateEvidence {
        serde_json::from_value(value).expect("evidence fixture is valid")
    }

    #[test]
    fn evidence_deserializes_and_validates() {
        let evidence = parse(evidence_json());
        assert_eq!(evidence.gate, GateId::Qg05);
        assert_eq!(evidence.result, GateResult::Pass);
        assert_eq!(evidence.validate(), Ok(()));
        assert_eq!(
            evidence.checks[0].measured["minRatio"],
            serde_json::json!(4.61)
        );
    }

    #[test]
    fn unknown_schema_version_is_rejected() {
        let mut value = evidence_json();
        value["$schema"] = serde_json::json!("upa/evidence/v2");
        assert!(serde_json::from_value::<GateEvidence>(value).is_err());
    }

    #[test]
    fn missing_gate_is_rejected() {
        let mut value = evidence_json();
        value.as_object_mut().unwrap().remove("gate");
        assert!(serde_json::from_value::<GateEvidence>(value).is_err());
    }

    #[test]
    fn pass_with_a_failed_check_is_inconsistent() {
        let mut value = evidence_json();
        value["checks"][0]["passed"] = serde_json::json!(false);
        let codes: Vec<ViolationCode> = parse(value)
            .validate()
            .unwrap_err()
            .into_iter()
            .map(|violation| violation.code)
            .collect();
        assert_eq!(codes, vec![ViolationCode::EvidenceInconsistent]);
    }

    #[test]
    fn conditional_pass_is_accepted_with_and_without_space() {
        let mut value = evidence_json();
        value["result"] = serde_json::json!("CONDITIONAL_PASS");
        assert_eq!(parse(value).result, GateResult::ConditionalPass);

        let mut value = evidence_json();
        value["result"] = serde_json::json!("CONDITIONAL PASS");
        assert_eq!(parse(value).result, GateResult::ConditionalPass);
    }
}
