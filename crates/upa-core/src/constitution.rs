//! The constitution aggregate: activation, baseline, project state and the
//! evaluated rules report.

use crate::activation::{is_required_placeholder, Activation};
use crate::baseline::BaselineRegistry;
use crate::date::{CivilDate, RegistryState};
use crate::project_state::ProjectState;
use crate::violation::{UpaViolation, ViolationCode};

/// Outcome of the constitutional rules over one [`Constitution`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RulesReport {
    /// Registry freshness computed at the injected operational date.
    pub registry_state: Option<RegistryState>,
    /// Blocking findings.
    pub violations: Vec<UpaViolation>,
    /// Non-blocking notes, such as the RA-17 registry precedence notice.
    pub notices: Vec<String>,
}

impl RulesReport {
    pub fn is_clear(&self) -> bool {
        self.violations.is_empty()
    }
}

/// Aggregate of `ART-01`, `ART-03`, `ART-28` and the rules they trigger.
#[derive(Clone, Debug, PartialEq)]
pub struct Constitution {
    activation: Activation,
    baseline: BaselineRegistry,
    project_state: Option<ProjectState>,
    operational_date: CivilDate,
    rules: RulesReport,
}

impl Constitution {
    /// Builds the aggregate and evaluates the rules once. The report cannot
    /// go stale because the aggregate exposes no mutable access.
    pub fn new(
        activation: Activation,
        baseline: BaselineRegistry,
        project_state: Option<ProjectState>,
        operational_date: CivilDate,
    ) -> Self {
        let rules = evaluate_rules(
            &activation,
            &baseline,
            project_state.as_ref(),
            operational_date,
        );
        Self {
            activation,
            baseline,
            project_state,
            operational_date,
            rules,
        }
    }

    pub fn activation(&self) -> &Activation {
        &self.activation
    }

    pub fn baseline(&self) -> &BaselineRegistry {
        &self.baseline
    }

    pub fn project_state(&self) -> Option<&ProjectState> {
        self.project_state.as_ref()
    }

    pub fn operational_date(&self) -> CivilDate {
        self.operational_date
    }

    pub fn rules(&self) -> &RulesReport {
        &self.rules
    }
}

fn evaluate_rules(
    activation: &Activation,
    baseline: &BaselineRegistry,
    project_state: Option<&ProjectState>,
    operational_date: CivilDate,
) -> RulesReport {
    let mut report = RulesReport {
        registry_state: None,
        violations: Vec::new(),
        notices: Vec::new(),
    };

    if let Err(violations) = activation.validate() {
        report.violations.extend(violations);
    }
    if let Err(violations) = baseline.validate() {
        report.violations.extend(violations);
    }
    if let Some(project_state) = project_state {
        if let Err(violations) = project_state.validate() {
            report.violations.extend(violations);
        }
    }

    match baseline.temporal_anchor().state_at(operational_date) {
        Ok(state) => {
            report.registry_state = Some(state);
            match state {
                RegistryState::Fresh => {}
                RegistryState::Stale => {
                    report.notices.push(
                        "baseline registry is STALE: the fallback protocol is enforced".to_owned(),
                    );
                    if let Err(violations) = baseline.validate_fallback_protocol() {
                        report.violations.extend(violations);
                    }
                }
                RegistryState::Expired => {
                    report.violations.push(UpaViolation::new(
                        ViolationCode::RegistryExpired,
                        "verifiedAt",
                        format!(
                            "the baseline registry expired on {} and blocks the constitution",
                            baseline.temporal_anchor().expires_at()
                        ),
                    ));
                }
            }
        }
        Err(violation) => report.violations.push(violation),
    }

    if let Some(declared) = baseline.operational_date {
        if declared != operational_date {
            report.notices.push(
                "baseline operationalDate differs from the injected operational date; \
                 freshness is computed at the injected date (§P00.2.1)"
                    .to_owned(),
            );
        }
    }

    if activation.targets.verified_at != baseline.verified_at
        || activation.targets.staleness_limit_days != baseline.staleness_limit
    {
        report.notices.push(
            "activation target anchor differs from the baseline registry; \
             the registry prevails (§P00.1, RA-17)"
                .to_owned(),
        );
    }

    if let Some(project_state) = project_state {
        if let Some(computed) = report.registry_state {
            if project_state.registry_state != computed {
                report.violations.push(UpaViolation::new(
                    ViolationCode::ProjectStateInconsistent,
                    "PROJECT_STATE.registryState",
                    format!(
                        "state says {:?} but the registry computes {computed:?}",
                        project_state.registry_state
                    ),
                ));
            }
        }
        if project_state.target != activation.targets.level {
            report.violations.push(UpaViolation::new(
                ViolationCode::ProjectStateInconsistent,
                "PROJECT_STATE.target",
                format!(
                    "state target {:?} differs from activation target {:?}",
                    project_state.target, activation.targets.level
                ),
            ));
        }
        if project_state.execution_mode != activation.execution.mode {
            report.violations.push(UpaViolation::new(
                ViolationCode::ProjectStateInconsistent,
                "PROJECT_STATE.executionMode",
                format!(
                    "state mode {:?} differs from activation mode {:?}",
                    project_state.execution_mode, activation.execution.mode
                ),
            ));
        }
        if project_state.runtimes != activation.runtime {
            report.violations.push(UpaViolation::new(
                ViolationCode::ProjectStateInconsistent,
                "PROJECT_STATE.runtimes",
                "state runtime flags differ from the activation",
            ));
        }
        if project_state.baseline_verified_at != baseline.verified_at {
            report.violations.push(UpaViolation::new(
                ViolationCode::ProjectStateInconsistent,
                "PROJECT_STATE.baselineVerifiedAt",
                format!(
                    "state baseline date {} differs from the registry {}",
                    project_state.baseline_verified_at, baseline.verified_at
                ),
            ));
        }
        if !is_required_placeholder(&project_state.project)
            && !is_required_placeholder(&activation.project.code)
            && project_state.project != activation.project.code
        {
            report.violations.push(UpaViolation::new(
                ViolationCode::ProjectStateInconsistent,
                "PROJECT_STATE.project",
                format!(
                    "state project {:?} differs from activation project {:?}",
                    project_state.project, activation.project.code
                ),
            ));
        }
    }

    report
}
