//! Quality-gate evaluation over a [`Constitution`].

use crate::constitution::Constitution;
use crate::phase::GateId;
use crate::violation::UpaViolation;

/// Result of evaluating one gate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GateOutcome {
    Pass {
        gate: GateId,
    },
    Fail {
        gate: GateId,
        violations: Vec<UpaViolation>,
    },
}

impl GateOutcome {
    pub fn gate(&self) -> GateId {
        match self {
            Self::Pass { gate } | Self::Fail { gate, .. } => *gate,
        }
    }

    pub fn is_pass(&self) -> bool {
        matches!(self, Self::Pass { .. })
    }

    pub fn violations(&self) -> &[UpaViolation] {
        match self {
            Self::Pass { .. } => &[],
            Self::Fail { violations, .. } => violations,
        }
    }
}

/// A pure gate evaluator: data in, decision out, no I/O.
pub trait Gate {
    fn id(&self) -> GateId;

    fn evaluate(&self, constitution: &Constitution) -> GateOutcome;
}

/// `QG-00` constitution gate (§P00.17). Fail-closed: any violation fails.
#[derive(Clone, Copy, Debug, Default)]
pub struct Qg00;

impl Gate for Qg00 {
    fn id(&self) -> GateId {
        GateId::Qg00
    }

    fn evaluate(&self, constitution: &Constitution) -> GateOutcome {
        let violations = constitution.rules().violations.clone();
        if violations.is_empty() {
            GateOutcome::Pass { gate: GateId::Qg00 }
        } else {
            GateOutcome::Fail {
                gate: GateId::Qg00,
                violations,
            }
        }
    }
}
