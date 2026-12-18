//! Phases, quality gates, operating modes and mode-subset validation
//! (§P00.4, §P00.13).
//!
//! Dependency model: phase `Pn` (n > 0) has entry gate `QG-(n-1)`, produced by
//! phase `P(n-1)`. A mode's phase subset is dependency-closed when every
//! selected phase's immediate predecessor is also selected, or when the
//! activation records a [`GateSatisfactionWaiver`] for that entry gate.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::violation::{UpaViolation, ViolationCode};

/// One of the sixteen phases `P00`..`P15`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Phase {
    P00,
    P01,
    P02,
    P03,
    P04,
    P05,
    P06,
    P07,
    P08,
    P09,
    P10,
    P11,
    P12,
    P13,
    P14,
    P15,
}

impl Phase {
    pub const ALL: [Self; 16] = [
        Self::P00,
        Self::P01,
        Self::P02,
        Self::P03,
        Self::P04,
        Self::P05,
        Self::P06,
        Self::P07,
        Self::P08,
        Self::P09,
        Self::P10,
        Self::P11,
        Self::P12,
        Self::P13,
        Self::P14,
        Self::P15,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn from_index(index: usize) -> Option<Self> {
        Self::ALL.get(index).copied()
    }

    /// The phase immediately before this one, if any.
    pub fn previous(self) -> Option<Self> {
        self.index().checked_sub(1).and_then(Self::from_index)
    }

    /// The gate that must be PASS before entering this phase.
    pub fn entry_gate(self) -> Option<GateId> {
        self.previous().map(GateId::for_phase)
    }
}

impl fmt::Display for Phase {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "P{:02}", self.index())
    }
}

/// One of the sixteen quality gates `QG-00`..`QG-15`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum GateId {
    #[serde(rename = "QG-00")]
    Qg00,
    #[serde(rename = "QG-01")]
    Qg01,
    #[serde(rename = "QG-02")]
    Qg02,
    #[serde(rename = "QG-03")]
    Qg03,
    #[serde(rename = "QG-04")]
    Qg04,
    #[serde(rename = "QG-05")]
    Qg05,
    #[serde(rename = "QG-06")]
    Qg06,
    #[serde(rename = "QG-07")]
    Qg07,
    #[serde(rename = "QG-08")]
    Qg08,
    #[serde(rename = "QG-09")]
    Qg09,
    #[serde(rename = "QG-10")]
    Qg10,
    #[serde(rename = "QG-11")]
    Qg11,
    #[serde(rename = "QG-12")]
    Qg12,
    #[serde(rename = "QG-13")]
    Qg13,
    #[serde(rename = "QG-14")]
    Qg14,
    #[serde(rename = "QG-15")]
    Qg15,
}

impl GateId {
    pub const ALL: [Self; 16] = [
        Self::Qg00,
        Self::Qg01,
        Self::Qg02,
        Self::Qg03,
        Self::Qg04,
        Self::Qg05,
        Self::Qg06,
        Self::Qg07,
        Self::Qg08,
        Self::Qg09,
        Self::Qg10,
        Self::Qg11,
        Self::Qg12,
        Self::Qg13,
        Self::Qg14,
        Self::Qg15,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    /// The gate that closes a phase.
    pub fn for_phase(phase: Phase) -> Self {
        Self::ALL[phase.index()]
    }

    /// The phase this gate closes.
    pub fn phase(self) -> Phase {
        Phase::ALL[self.index()]
    }
}

impl fmt::Display for GateId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "QG-{:02}", self.index())
    }
}

/// Operating modes of §P00.4.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING-KEBAB-CASE")]
pub enum OperatingMode {
    Express,
    Studio,
    Marketplace,
    Audit,
    Rebrand,
    ThemeAdd,
    Incremental,
}

const EXPRESS_PHASES: &[Phase] = &[
    Phase::P00,
    Phase::P01,
    Phase::P03,
    Phase::P05,
    Phase::P08,
    Phase::P11,
    Phase::P14,
];

const STUDIO_PHASES: &[Phase] = &[
    Phase::P00,
    Phase::P01,
    Phase::P02,
    Phase::P03,
    Phase::P04,
    Phase::P05,
    Phase::P06,
    Phase::P07,
    Phase::P08,
    Phase::P09,
    Phase::P10,
    Phase::P11,
    Phase::P12,
    Phase::P13,
    Phase::P14,
];

const MARKETPLACE_PHASES: &[Phase] = &[
    Phase::P00,
    Phase::P01,
    Phase::P02,
    Phase::P03,
    Phase::P04,
    Phase::P05,
    Phase::P06,
    Phase::P07,
    Phase::P08,
    Phase::P09,
    Phase::P10,
    Phase::P11,
    Phase::P12,
    Phase::P13,
    Phase::P14,
    Phase::P15,
];

const AUDIT_PHASES: &[Phase] = &[Phase::P00, Phase::P02, Phase::P11, Phase::P14];

const REBRAND_PHASES: &[Phase] = &[Phase::P04, Phase::P05, Phase::P06, Phase::P14];

const THEME_ADD_PHASES: &[Phase] = &[Phase::P04, Phase::P05, Phase::P06, Phase::P14];

const INCREMENTAL_PHASES: &[Phase] = &[
    Phase::P00,
    Phase::P01,
    Phase::P02,
    Phase::P03,
    Phase::P04,
    Phase::P05,
    Phase::P06,
    Phase::P07,
    Phase::P08,
    Phase::P09,
    Phase::P10,
    Phase::P11,
    Phase::P12,
    Phase::P13,
    Phase::P14,
    Phase::P15,
];

impl OperatingMode {
    /// The normative phase subset of this mode in §P00.4.
    pub fn phases(self) -> &'static [Phase] {
        match self {
            Self::Express => EXPRESS_PHASES,
            Self::Studio => STUDIO_PHASES,
            Self::Marketplace => MARKETPLACE_PHASES,
            Self::Audit => AUDIT_PHASES,
            Self::Rebrand => REBRAND_PHASES,
            Self::ThemeAdd => THEME_ADD_PHASES,
            Self::Incremental => INCREMENTAL_PHASES,
        }
    }

    pub fn allows(self, phase: Phase) -> bool {
        self.phases().contains(&phase)
    }

    pub fn first_phase(self) -> Phase {
        *self
            .phases()
            .first()
            .expect("mode phase tables are never empty")
    }
}

impl fmt::Display for OperatingMode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            Self::Express => "EXPRESS",
            Self::Studio => "STUDIO",
            Self::Marketplace => "MARKETPLACE",
            Self::Audit => "AUDIT",
            Self::Rebrand => "REBRAND",
            Self::ThemeAdd => "THEME-ADD",
            Self::Incremental => "INCREMENTAL",
        };
        formatter.write_str(label)
    }
}

/// Explicit record that a mode intentionally skips a phase whose entry gate is
/// a declared dependency.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GateSatisfactionWaiver {
    pub gate: GateId,
    pub reason: String,
}

impl GateSatisfactionWaiver {
    pub fn new(gate: GateId, reason: impl Into<String>) -> Self {
        Self {
            gate,
            reason: reason.into(),
        }
    }
}

/// Validates an arbitrary phase subset for a mode.
///
/// Strict reading (documented ambiguity): only the *immediate* entry gate is
/// treated as a declared dependency. A skipped phase further back is not
/// reported directly; it is reported through the nearest selected successor.
pub fn validate_mode_phases(
    mode: OperatingMode,
    phases: &[Phase],
    waivers: &[GateSatisfactionWaiver],
) -> Result<(), Vec<UpaViolation>> {
    let mut violations = Vec::new();

    let mut seen: Vec<Phase> = Vec::new();
    for &phase in phases {
        if !mode.allows(phase) {
            violations.push(UpaViolation::new(
                ViolationCode::ModePhaseNotAllowed,
                "execution.mode",
                format!("phase {phase} is not part of mode {mode}"),
            ));
        }
        if seen.contains(&phase) {
            violations.push(UpaViolation::new(
                ViolationCode::ModePhaseNotAllowed,
                "execution.mode",
                format!("phase {phase} is listed more than once for mode {mode}"),
            ));
        }
        seen.push(phase);
    }

    for &phase in phases {
        let Some(dependency) = phase.previous() else {
            continue;
        };
        if phases.contains(&dependency) {
            continue;
        }
        let gate = GateId::for_phase(dependency);
        if waivers.iter().any(|waiver| waiver.gate == gate) {
            continue;
        }
        violations.push(UpaViolation::new(
            ViolationCode::ModeDependencySkipped,
            format!("execution.gate_satisfaction_waivers.{gate}"),
            format!(
                "mode {mode} runs {phase} but skips its entry dependency {dependency} \
                 (gate {gate}); record an explicit gate-satisfaction waiver"
            ),
        ));
    }

    for waiver in waivers {
        if waiver.reason.trim().is_empty() {
            violations.push(UpaViolation::new(
                ViolationCode::InvalidWaiver,
                format!("execution.gate_satisfaction_waivers.{}", waiver.gate),
                "a gate-satisfaction waiver needs a non-empty reason",
            ));
        }
    }

    if violations.is_empty() {
        Ok(())
    } else {
        Err(violations)
    }
}

/// Validates the normative phase subset of a mode.
pub fn validate_mode(
    mode: OperatingMode,
    waivers: &[GateSatisfactionWaiver],
) -> Result<(), Vec<UpaViolation>> {
    validate_mode_phases(mode, mode.phases(), waivers)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn waivers(gates: &[GateId]) -> Vec<GateSatisfactionWaiver> {
        gates
            .iter()
            .map(|&gate| GateSatisfactionWaiver::new(gate, "satisfied by a certified prior run"))
            .collect()
    }

    fn codes(result: Result<(), Vec<UpaViolation>>) -> Vec<ViolationCode> {
        result
            .unwrap_err()
            .into_iter()
            .map(|violation| violation.code)
            .collect()
    }

    #[test]
    fn phase_and_gate_identity_round_trip() {
        for phase in Phase::ALL {
            assert_eq!(GateId::for_phase(phase).phase(), phase);
            assert_eq!(phase.to_string(), format!("P{:02}", phase.index()));
        }
        assert_eq!(Phase::P00.entry_gate(), None);
        assert_eq!(Phase::P01.entry_gate(), Some(GateId::Qg00));
        assert_eq!(Phase::P15.entry_gate(), Some(GateId::Qg14));
        assert_eq!(GateId::Qg10.to_string(), "QG-10");
    }

    #[test]
    fn mode_subsets_match_the_playbook() {
        assert_eq!(OperatingMode::Express.phases().len(), 7);
        assert_eq!(OperatingMode::Studio.phases().len(), 15);
        assert_eq!(OperatingMode::Marketplace.phases().len(), 16);
        assert_eq!(OperatingMode::Audit.phases().len(), 4);
        assert_eq!(OperatingMode::Rebrand.phases().len(), 4);
        assert_eq!(OperatingMode::ThemeAdd.phases().len(), 4);
        assert_eq!(OperatingMode::Incremental.phases().len(), 16);
        assert_eq!(OperatingMode::Express.first_phase(), Phase::P00);
        assert_eq!(OperatingMode::Rebrand.first_phase(), Phase::P04);
        assert_eq!(
            OperatingMode::Audit.phases(),
            &[Phase::P00, Phase::P02, Phase::P11, Phase::P14]
        );
    }

    #[test]
    fn contiguous_modes_pass_without_waivers() {
        for mode in [
            OperatingMode::Studio,
            OperatingMode::Marketplace,
            OperatingMode::Incremental,
        ] {
            assert_eq!(
                validate_mode(mode, &[]),
                Ok(()),
                "{mode} must be dependency-closed"
            );
        }
    }

    #[test]
    fn non_contiguous_modes_require_entry_waivers_under_the_strict_reading() {
        assert_eq!(
            codes(validate_mode(OperatingMode::Express, &[])),
            vec![
                ViolationCode::ModeDependencySkipped,
                ViolationCode::ModeDependencySkipped,
                ViolationCode::ModeDependencySkipped,
                ViolationCode::ModeDependencySkipped,
                ViolationCode::ModeDependencySkipped,
            ]
        );
        assert_eq!(
            codes(validate_mode(OperatingMode::Audit, &[])),
            vec![
                ViolationCode::ModeDependencySkipped,
                ViolationCode::ModeDependencySkipped,
                ViolationCode::ModeDependencySkipped,
            ]
        );
        assert_eq!(
            codes(validate_mode(OperatingMode::Rebrand, &[])),
            vec![
                ViolationCode::ModeDependencySkipped,
                ViolationCode::ModeDependencySkipped,
            ]
        );

        let express = waivers(&[
            GateId::Qg02,
            GateId::Qg04,
            GateId::Qg07,
            GateId::Qg10,
            GateId::Qg13,
        ]);
        assert_eq!(validate_mode(OperatingMode::Express, &express), Ok(()));
        let audit = waivers(&[GateId::Qg01, GateId::Qg10, GateId::Qg13]);
        assert_eq!(validate_mode(OperatingMode::Audit, &audit), Ok(()));
        let rebrand = waivers(&[GateId::Qg03, GateId::Qg13]);
        assert_eq!(validate_mode(OperatingMode::Rebrand, &rebrand), Ok(()));
    }

    #[test]
    fn phase_outside_mode_is_rejected() {
        let result = validate_mode_phases(
            OperatingMode::Express,
            &[Phase::P00, Phase::P02],
            &waivers(&[GateId::Qg01]),
        );
        assert_eq!(codes(result), vec![ViolationCode::ModePhaseNotAllowed]);
    }

    #[test]
    fn waiver_without_reason_is_rejected() {
        let result = validate_mode(
            OperatingMode::Marketplace,
            &[GateSatisfactionWaiver::new(GateId::Qg02, "  ")],
        );
        assert_eq!(codes(result), vec![ViolationCode::InvalidWaiver]);
    }

    #[test]
    fn mode_names_match_the_spec() {
        assert_eq!(
            serde_json::to_string(&OperatingMode::ThemeAdd).unwrap(),
            "\"THEME-ADD\""
        );
        assert_eq!(
            serde_json::to_string(&OperatingMode::Express).unwrap(),
            "\"EXPRESS\""
        );
        let parsed: OperatingMode = serde_json::from_str("\"AUDIT\"").unwrap();
        assert_eq!(parsed, OperatingMode::Audit);
    }
}
