//! Typed constitutional violations.
//!
//! Rule functions return `Result<(), Vec<UpaViolation>>`-shaped values: every
//! violation found in one pass is collected instead of stopping at the first,
//! so a gate can report the complete blocking list.

use std::fmt;

use serde::{Deserialize, Serialize};

/// Machine-readable category of a constitutional violation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ViolationCode {
    /// A `$schema` marker named a version this crate does not implement.
    SchemaUnsupported,
    /// A required value is absent or blank.
    RequiredFieldMissing,
    /// A `REQUERIDO` (or bracketed template) value was left unresolved.
    PlaceholderUnresolved,
    /// The project code is not lowercase kebab-case.
    InvalidProjectCode,
    /// The default locale is not part of the supported locale list.
    LocaleDefaultUnsupported,
    /// More clarifying questions were configured than the playbook allows.
    MaxClarifyingQuestionsExceeded,
    /// A technical contract that must be accepted was declined.
    ContractNotAccepted,
    /// A policy fixed by the playbook was configured differently.
    PolicyViolation,
    /// The budget of an active runtime is missing.
    BudgetMissing,
    /// A budget value is negative or not finite.
    BudgetInvalid,
    /// `runtime.web` is false; the web runtime is the primary one.
    RuntimeWebDisabled,
    /// The target engine list is empty.
    TargetEnginesEmpty,
    /// The staleness limit is zero.
    TemporalLimitInvalid,
    /// A mode's phase subset skips the phase that produces an entry gate.
    ModeDependencySkipped,
    /// A phase is not part of the mode's allowed phase set.
    ModePhaseNotAllowed,
    /// A gate-satisfaction waiver has no reason or is otherwise unusable.
    InvalidWaiver,
    /// A load-bearing feature is not green and has no tested fallback.
    LoadBearingWithoutFallback,
    /// A non-green feature does not declare a fallback.
    FallbackRequiredMissing,
    /// A declared fallback has not been tested.
    FallbackNotTested,
    /// A declared registry value disagrees with the value computed from dates.
    RegistryStateMismatch,
    /// The registry is stale: green features must provide tested fallbacks.
    RegistryStale,
    /// The registry is past its staleness limit.
    RegistryExpired,
    /// The verification date is after the operational date.
    TemporalAnchorInFuture,
    /// Two registry entries use the same feature key.
    DuplicateFeature,
    /// `PROJECT_STATE` disagrees with the constitution.
    ProjectStateInconsistent,
    /// A gate evidence document contradicts itself.
    EvidenceInconsistent,
}

impl ViolationCode {
    /// Stable label used in reports.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::SchemaUnsupported => "SCHEMA_UNSUPPORTED",
            Self::RequiredFieldMissing => "REQUIRED_FIELD_MISSING",
            Self::PlaceholderUnresolved => "PLACEHOLDER_UNRESOLVED",
            Self::InvalidProjectCode => "INVALID_PROJECT_CODE",
            Self::LocaleDefaultUnsupported => "LOCALE_DEFAULT_UNSUPPORTED",
            Self::MaxClarifyingQuestionsExceeded => "MAX_CLARIFYING_QUESTIONS_EXCEEDED",
            Self::ContractNotAccepted => "CONTRACT_NOT_ACCEPTED",
            Self::PolicyViolation => "POLICY_VIOLATION",
            Self::BudgetMissing => "BUDGET_MISSING",
            Self::BudgetInvalid => "BUDGET_INVALID",
            Self::RuntimeWebDisabled => "RUNTIME_WEB_DISABLED",
            Self::TargetEnginesEmpty => "TARGET_ENGINES_EMPTY",
            Self::TemporalLimitInvalid => "TEMPORAL_LIMIT_INVALID",
            Self::ModeDependencySkipped => "MODE_DEPENDENCY_SKIPPED",
            Self::ModePhaseNotAllowed => "MODE_PHASE_NOT_ALLOWED",
            Self::InvalidWaiver => "INVALID_WAIVER",
            Self::LoadBearingWithoutFallback => "LOAD_BEARING_WITHOUT_FALLBACK",
            Self::FallbackRequiredMissing => "FALLBACK_REQUIRED_MISSING",
            Self::FallbackNotTested => "FALLBACK_NOT_TESTED",
            Self::RegistryStateMismatch => "REGISTRY_STATE_MISMATCH",
            Self::RegistryStale => "REGISTRY_STALE",
            Self::RegistryExpired => "REGISTRY_EXPIRED",
            Self::TemporalAnchorInFuture => "TEMPORAL_ANCHOR_IN_FUTURE",
            Self::DuplicateFeature => "DUPLICATE_FEATURE",
            Self::ProjectStateInconsistent => "PROJECT_STATE_INCONSISTENT",
            Self::EvidenceInconsistent => "EVIDENCE_INCONSISTENT",
        }
    }
}

impl fmt::Display for ViolationCode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// One blocking finding: a code, the field it belongs to, and a human message.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpaViolation {
    pub code: ViolationCode,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field: Option<String>,
    pub message: String,
}

impl UpaViolation {
    pub fn new(code: ViolationCode, field: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code,
            field: Some(field.into()),
            message: message.into(),
        }
    }

    pub fn without_field(code: ViolationCode, message: impl Into<String>) -> Self {
        Self {
            code,
            field: None,
            message: message.into(),
        }
    }
}

impl fmt::Display for UpaViolation {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.field {
            Some(field) => write!(formatter, "{} at {field}: {}", self.code, self.message),
            None => write!(formatter, "{}: {}", self.code, self.message),
        }
    }
}
