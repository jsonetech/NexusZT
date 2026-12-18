//! `ART-28 PROJECT_STATE.json` (`upa/project-state/v1`, §P10.5.4).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::activation::{RuntimeFlags, TargetLevel};
use crate::date::{CivilDate, RegistryState};
use crate::evidence::GateResult;
use crate::phase::{GateId, OperatingMode, Phase};
use crate::violation::{UpaViolation, ViolationCode};

/// Schema marker of the project state.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProjectStateSchema {
    #[serde(rename = "upa/project-state/v1")]
    V1,
}

/// Execution status of one phase.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PhaseStatus {
    Pass,
    InProgress,
    Pending,
    Fail,
    Blocked,
    Skipped,
}

/// Recorded result of one gate.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GateRecord {
    pub result: GateResult,
    /// Reference to the evidence document (path or hash).
    pub evidence: String,
    pub at: String,
}

/// Lifecycle of one delivery batch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum BatchStatus {
    Open,
    InProgress,
    Closed,
}

/// One file delivered inside a batch.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BatchFile {
    pub path: String,
    pub sha256: String,
    pub lines: u64,
}

/// A delivery batch with its manifest.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Batch {
    pub id: String,
    pub status: BatchStatus,
    pub files: Vec<BatchFile>,
    pub tests_added: u32,
    pub gates_touched: Vec<GateId>,
    pub commit: String,
}

/// Where the next run resumes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NextStep {
    pub batch: String,
    pub task: String,
    #[serde(default)]
    pub files_pending: Vec<String>,
}

/// `ART-28 PROJECT_STATE.json`: the resumable execution state.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectState {
    #[serde(rename = "$schema")]
    pub schema: ProjectStateSchema,
    pub system: String,
    pub system_version: String,
    pub project: String,
    pub execution_mode: OperatingMode,
    pub operational_date: CivilDate,
    pub baseline_verified_at: CivilDate,
    pub registry_state: RegistryState,
    pub target: TargetLevel,
    pub runtimes: RuntimeFlags,
    pub current_batch: String,
    pub phases: BTreeMap<Phase, PhaseStatus>,
    pub gates: BTreeMap<GateId, GateRecord>,
    #[serde(default)]
    pub batches: Vec<Batch>,
    #[serde(default)]
    pub next: Option<NextStep>,
    #[serde(default)]
    pub risks_open: Vec<String>,
    #[serde(default)]
    pub inferred_decisions: Vec<String>,
    #[serde(default)]
    pub signature: Option<String>,
}

fn is_batch_id(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 3 && bytes[0] == b'B' && bytes[1].is_ascii_digit() && bytes[2].is_ascii_digit()
}

impl ProjectState {
    /// Phases recorded as PASS.
    pub fn completed_phases(&self) -> Vec<Phase> {
        self.phases
            .iter()
            .filter_map(|(&phase, &status)| (status == PhaseStatus::Pass).then_some(phase))
            .collect()
    }

    /// The phase currently in progress, if any.
    pub fn current_phase(&self) -> Option<Phase> {
        self.phases
            .iter()
            .find_map(|(&phase, &status)| (status == PhaseStatus::InProgress).then_some(phase))
    }

    pub fn gate(&self, gate: GateId) -> Option<&GateRecord> {
        self.gates.get(&gate)
    }

    /// Validates the state document, collecting every violation.
    pub fn validate(&self) -> Result<(), Vec<UpaViolation>> {
        let mut violations = Vec::new();

        if self.project.trim().is_empty() {
            violations.push(UpaViolation::new(
                ViolationCode::RequiredFieldMissing,
                "project",
                "the project code is required",
            ));
        }
        if self.system != "UPA-2027" {
            violations.push(UpaViolation::new(
                ViolationCode::ProjectStateInconsistent,
                "system",
                format!("unexpected system {:?}", self.system),
            ));
        }
        if self.system_version.trim().is_empty() {
            violations.push(UpaViolation::new(
                ViolationCode::RequiredFieldMissing,
                "systemVersion",
                "the system version is required",
            ));
        }
        if self.operational_date < self.baseline_verified_at {
            violations.push(UpaViolation::new(
                ViolationCode::TemporalAnchorInFuture,
                "baselineVerifiedAt",
                "the baseline cannot be verified after the operational date",
            ));
        }
        if !is_batch_id(&self.current_batch) {
            violations.push(UpaViolation::new(
                ViolationCode::ProjectStateInconsistent,
                "currentBatch",
                format!("{:?} is not a batch id (B00..B99)", self.current_batch),
            ));
        }

        let mut batch_ids: Vec<&str> = Vec::new();
        for batch in &self.batches {
            if !is_batch_id(&batch.id) {
                violations.push(UpaViolation::new(
                    ViolationCode::ProjectStateInconsistent,
                    "batches[].id",
                    format!("{:?} is not a batch id (B00..B99)", batch.id),
                ));
            }
            if batch_ids.contains(&batch.id.as_str()) {
                violations.push(UpaViolation::new(
                    ViolationCode::ProjectStateInconsistent,
                    "batches[].id",
                    format!("batch {} appears more than once", batch.id),
                ));
            }
            batch_ids.push(&batch.id);
            for file in &batch.files {
                if file.path.trim().is_empty() || file.sha256.trim().is_empty() {
                    violations.push(UpaViolation::new(
                        ViolationCode::RequiredFieldMissing,
                        "batches[].files",
                        "a batch file needs a path and a sha256",
                    ));
                }
            }
        }

        if let Some(next) = &self.next {
            if !is_batch_id(&next.batch) {
                violations.push(UpaViolation::new(
                    ViolationCode::ProjectStateInconsistent,
                    "next.batch",
                    format!("{:?} is not a batch id (B00..B99)", next.batch),
                ));
            }
        }

        for (&gate, record) in &self.gates {
            if record.evidence.trim().is_empty() {
                violations.push(UpaViolation::new(
                    ViolationCode::RequiredFieldMissing,
                    format!("gates.{gate}"),
                    "a recorded gate needs an evidence reference",
                ));
            }
            if record.at.trim().is_empty() {
                violations.push(UpaViolation::new(
                    ViolationCode::RequiredFieldMissing,
                    format!("gates.{gate}.at"),
                    "a recorded gate needs a timestamp",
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

    fn state_json() -> serde_json::Value {
        serde_json::json!({
            "$schema": "upa/project-state/v1",
            "system": "UPA-2027",
            "systemVersion": "1.0.0",
            "project": "acme-landing",
            "executionMode": "MARKETPLACE",
            "operationalDate": "2026-12-15",
            "baselineVerifiedAt": "2026-11-24",
            "registryState": "FRESH",
            "target": "FLOOR",
            "runtimes": { "web": true, "native": false, "hosted": false },
            "currentBatch": "B00",
            "phases": { "P00": "PASS", "P01": "IN_PROGRESS", "P02": "PENDING" },
            "gates": {
                "QG-00": {
                    "result": "PASS",
                    "evidence": "docs/evidence/qg00.json",
                    "at": "2026-12-15T10:00:00Z"
                }
            },
            "batches": [
                {
                    "id": "B00",
                    "status": "CLOSED",
                    "files": [
                        { "path": "activation.yaml", "sha256": "abc", "lines": 10 }
                    ],
                    "testsAdded": 0,
                    "gatesTouched": ["QG-00"],
                    "commit": "feat(upa): constitution"
                }
            ],
            "next": { "batch": "B01", "task": "P01.1", "filesPending": ["brief.json"] },
            "risksOpen": ["R-01"],
            "inferredDecisions": ["ADR-001"],
            "signature": null
        })
    }

    fn parse(value: serde_json::Value) -> ProjectState {
        serde_json::from_value(value).expect("state fixture is valid")
    }

    #[test]
    fn minimal_state_deserializes_and_validates() {
        let state = parse(state_json());
        assert_eq!(state.schema, ProjectStateSchema::V1);
        assert_eq!(state.validate(), Ok(()));
        assert_eq!(state.completed_phases(), vec![Phase::P00]);
        assert_eq!(state.current_phase(), Some(Phase::P01));
        assert_eq!(state.gate(GateId::Qg00).unwrap().result, GateResult::Pass);
    }

    #[test]
    fn unknown_schema_version_is_rejected() {
        let mut value = state_json();
        value["$schema"] = serde_json::json!("upa/project-state/v2");
        assert!(serde_json::from_value::<ProjectState>(value).is_err());
    }

    #[test]
    fn missing_required_field_is_rejected() {
        let mut value = state_json();
        value.as_object_mut().unwrap().remove("project");
        assert!(serde_json::from_value::<ProjectState>(value).is_err());
    }

    #[test]
    fn unknown_phase_gate_or_status_is_rejected() {
        let mut value = state_json();
        value["phases"]["P99"] = serde_json::json!("PASS");
        assert!(serde_json::from_value::<ProjectState>(value).is_err());

        let mut value = state_json();
        value["gates"]["QG-99"] =
            serde_json::json!({ "result": "PASS", "evidence": "e", "at": "t" });
        assert!(serde_json::from_value::<ProjectState>(value).is_err());

        let mut value = state_json();
        value["phases"]["P00"] = serde_json::json!("DONE");
        assert!(serde_json::from_value::<ProjectState>(value).is_err());
    }

    #[test]
    fn operational_date_cannot_precede_the_baseline() {
        let mut value = state_json();
        value["operationalDate"] = serde_json::json!("2026-11-23");
        let codes: Vec<ViolationCode> = parse(value)
            .validate()
            .unwrap_err()
            .into_iter()
            .map(|violation| violation.code)
            .collect();
        assert_eq!(codes, vec![ViolationCode::TemporalAnchorInFuture]);
    }

    #[test]
    fn invalid_batch_ids_are_rejected() {
        let mut value = state_json();
        value["currentBatch"] = serde_json::json!("batch-1");
        let codes: Vec<ViolationCode> = parse(value)
            .validate()
            .unwrap_err()
            .into_iter()
            .map(|violation| violation.code)
            .collect();
        assert_eq!(codes, vec![ViolationCode::ProjectStateInconsistent]);
    }
}
