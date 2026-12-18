//! `ART-01 activation.yaml` (`upa/activation/v1`, §P00.16).

use serde::{Deserialize, Serialize};

use crate::date::{CivilDate, TemporalAnchor};
use crate::phase::{validate_mode, GateSatisfactionWaiver, OperatingMode, Phase};
use crate::violation::{UpaViolation, ViolationCode};

/// Schema marker of the activation document.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ActivationSchema {
    #[serde(rename = "upa/activation/v1")]
    V1,
}

/// Text direction of the product surface.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Direction {
    Ltr,
    Rtl,
}

/// How files are delivered in a run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DeliveryMode {
    Batched,
    SingleShot,
}

/// Declared web stack shape.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum StackKind {
    Static,
    Islands,
    AppSsr,
    AppSpa,
    HostedVisual,
    CmsBlock,
    /// The `REQUERIDO` placeholder of the spec document.
    #[serde(rename = "REQUERIDO")]
    Unresolved,
}

/// Browser target level (§P00.3.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum TargetLevel {
    Evergreen,
    Floor,
    Legacy,
}

/// Runtime that produced a gate artifact.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RuntimeKind {
    Web,
    Native,
    Hosted,
}

/// Policy for generated visual assets.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum GenerativeAssetsPolicy {
    Allowed,
    AllowedWithDisclosure,
    Forbidden,
}

/// A value that is either a resolved boolean or a declared status string.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DeclaredFlag {
    Bool(bool),
    Status(String),
}

impl DeclaredFlag {
    pub fn is_unresolved(&self) -> bool {
        match self {
            Self::Bool(_) => false,
            Self::Status(status) => is_unresolved_placeholder(status),
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(value) => Some(*value),
            Self::Status(_) => None,
        }
    }
}

/// True for `REQUERIDO` and bracketed template values such as `[proyecto]`.
pub fn is_required_placeholder(value: &str) -> bool {
    let trimmed = value.trim();
    trimmed == "REQUERIDO" || (trimmed.starts_with('[') && trimmed.ends_with(']'))
}

/// True for values the playbook marks as pending verification.
pub fn is_verification_placeholder(value: &str) -> bool {
    let trimmed = value.trim();
    trimmed == "REQUIERE-VERIFICACIÓN" || trimmed == "REQUIERE-VERIFICACION"
}

/// True for any declared-but-unresolved placeholder.
pub fn is_unresolved_placeholder(value: &str) -> bool {
    is_required_placeholder(value) || is_verification_placeholder(value)
}

fn require_required_text(field: &str, value: &str, violations: &mut Vec<UpaViolation>) {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        violations.push(UpaViolation::new(
            ViolationCode::RequiredFieldMissing,
            field,
            "required value is missing",
        ));
    } else if is_required_placeholder(trimmed) {
        violations.push(UpaViolation::new(
            ViolationCode::PlaceholderUnresolved,
            field,
            format!("value {trimmed} must be resolved before QG-00"),
        ));
    }
}

fn is_kebab_case(value: &str) -> bool {
    !value.is_empty()
        && value.split('-').all(|segment| {
            !segment.is_empty()
                && segment
                    .chars()
                    .all(|character| character.is_ascii_lowercase() || character.is_ascii_digit())
        })
}

/// Project identity and locales.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectIdentity {
    pub code: String,
    pub public_name: String,
    pub locale_default: String,
    pub locales_supported: Vec<String>,
    pub direction: Direction,
}

/// Execution parameters.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExecutionSettings {
    pub mode: OperatingMode,
    pub delivery: DeliveryMode,
    pub state_file: String,
    pub stop_on_gate_fail: bool,
    pub max_clarifying_questions: u32,
    /// Explicit waivers for entry gates skipped by the mode's phase subset.
    #[serde(default)]
    pub gate_satisfaction_waivers: Vec<GateSatisfactionWaiver>,
}

/// Active runtimes (§P00.3.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuntimeFlags {
    /// Primary runtime; always active.
    pub web: bool,
    pub native: bool,
    pub hosted: bool,
}

/// Declared target level, engines and temporal anchor.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TargetSettings {
    pub level: TargetLevel,
    pub engines: Vec<String>,
    pub verified_at: CivilDate,
    pub staleness_limit_days: u32,
}

/// Declared stack.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StackSettings {
    pub web: StackKind,
    pub bundler: String,
    pub package_manager: String,
    pub versions_pinned: bool,
}

/// RC-01..RC-05 acceptance flags exposed by the activation document.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContractSettings {
    pub zero_third_party_deps: bool,
    pub vanilla_css_source: bool,
    pub utilities_framework_as_consumer: bool,
    pub strict_types: bool,
    pub signals_first: bool,
    pub progressive_enhancement: bool,
    pub native_first_animation: bool,
}

/// Web performance budgets (§P11.1 web row).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WebBudgets {
    pub initial_transfer_kb: f64,
    pub initial_with_video_kb: f64,
    pub css_gzip_kb: f64,
    pub critical_inline_raw_kb: f64,
    pub js_route_gzip_kb: f64,
    pub fonts_kb: f64,
    pub lcp_ms_p75: f64,
    pub inp_ms_p75: f64,
    pub cls_p75: f64,
    pub ttfb_ms_p75: f64,
    pub theme_switch_ms_p95: f64,
    pub fouc_ms: f64,
}

/// Native performance budgets, only cited when `runtime.native` is true.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NativeBudgets {
    pub frame_ms_p99: f64,
    pub jank_pct_max: f64,
    pub cold_start_ms: f64,
    pub binary_ios_mb: f64,
    pub binary_android_mb: f64,
}

/// Hosted platform budgets, only cited when `runtime.hosted` is true.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HostedBudgets {
    pub initial_transfer_kb: f64,
}

/// Budgets per runtime. A runtime that is active must declare its budget.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Budgets {
    pub web: Option<WebBudgets>,
    pub native: Option<NativeBudgets>,
    pub hosted: Option<HostedBudgets>,
}

/// Accessibility parameters.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccessibilitySettings {
    pub level: String,
    #[serde(default)]
    pub aaa_where_declared: bool,
    #[serde(default)]
    pub keyboard_flows: u32,
    #[serde(default)]
    pub screen_readers: Vec<String>,
    #[serde(default)]
    pub forced_colors: bool,
    #[serde(default)]
    pub reduced_motion: bool,
    #[serde(default)]
    pub reduced_transparency: bool,
    #[serde(default)]
    pub increased_contrast: bool,
    #[serde(default)]
    pub dynamic_type_max: Option<String>,
    #[serde(default)]
    pub target_size_min_px: Option<u32>,
    #[serde(default)]
    pub target_size_recommended_px: Option<u32>,
}

impl Default for AccessibilitySettings {
    fn default() -> Self {
        Self {
            level: "WCAG_2_2_AA".to_owned(),
            aaa_where_declared: false,
            keyboard_flows: 0,
            screen_readers: Vec::new(),
            forced_colors: false,
            reduced_motion: false,
            reduced_transparency: false,
            increased_contrast: false,
            dynamic_type_max: None,
            target_size_min_px: None,
            target_size_recommended_px: None,
        }
    }
}

/// Jurisdiction and compliance declarations.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Jurisdiction {
    pub primary: String,
    pub accessibility_act_applies: DeclaredFlag,
    pub consumer_digital_sales: bool,
    pub ai_disclosure_required: DeclaredFlag,
}

/// AI usage policy.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AiPolicy {
    pub generative_assets: GenerativeAssetsPolicy,
    pub generative_body_text: String,
    pub provenance_credentials: bool,
    pub network_after_download: bool,
}

/// Commerce parameters.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommerceSettings {
    pub model: String,
    pub price_source: String,
    pub licenses: Vec<String>,
    pub refund_policy_days: u32,
}

/// Theme discovery parameters.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemeSettings {
    pub discovery: String,
    pub count: u32,
    pub modes: Vec<String>,
    pub min_differentiation_pairs: u8,
    pub min_cross_difference: u8,
}

impl Default for ThemeSettings {
    fn default() -> Self {
        Self {
            discovery: "AUTONOMOUS".to_owned(),
            count: 3,
            modes: vec!["light".to_owned(), "dark".to_owned()],
            min_differentiation_pairs: 22,
            min_cross_difference: 5,
        }
    }
}

/// A transversal skill to integrate.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkillEntry {
    pub id: String,
    pub domain: String,
    #[serde(default)]
    pub principles: Vec<String>,
    #[serde(default)]
    pub techniques: Vec<String>,
    #[serde(default)]
    pub transformation_hypothesis: Option<String>,
    #[serde(default)]
    pub constraints: Vec<String>,
}

/// Publication quality thresholds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QualitySettings {
    pub publication_score_min: u16,
    pub category_score_min: u8,
    pub evidence_required: bool,
    pub third_party_doc_test: bool,
}

impl Default for QualitySettings {
    fn default() -> Self {
        Self {
            publication_score_min: 90,
            category_score_min: 7,
            evidence_required: true,
            third_party_doc_test: true,
        }
    }
}

/// `ART-01 activation.yaml`: the single source of operational parameters.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Activation {
    pub schema: ActivationSchema,
    pub project: ProjectIdentity,
    pub execution: ExecutionSettings,
    pub runtime: RuntimeFlags,
    pub targets: TargetSettings,
    pub stack: StackSettings,
    pub contracts: ContractSettings,
    pub budgets: Budgets,
    #[serde(default)]
    pub accessibility: AccessibilitySettings,
    pub jurisdiction: Jurisdiction,
    pub ai_policy: AiPolicy,
    pub commerce: CommerceSettings,
    #[serde(default)]
    pub themes: ThemeSettings,
    #[serde(default)]
    pub skills: Vec<SkillEntry>,
    #[serde(default)]
    pub quality: QualitySettings,
}

impl Activation {
    /// Phases the selected mode executes.
    pub fn phases(&self) -> &'static [Phase] {
        self.execution.mode.phases()
    }

    /// Temporal anchor of the activation's target declaration.
    pub fn temporal_anchor(&self) -> TemporalAnchor {
        TemporalAnchor {
            verified_at: self.targets.verified_at,
            staleness_limit_days: self.targets.staleness_limit_days,
        }
    }

    /// Validates the activation document, collecting every violation.
    pub fn validate(&self) -> Result<(), Vec<UpaViolation>> {
        let mut violations = Vec::new();

        require_required_text("project.code", &self.project.code, &mut violations);
        if !self.project.code.trim().is_empty()
            && !is_required_placeholder(&self.project.code)
            && !is_kebab_case(&self.project.code)
        {
            violations.push(UpaViolation::new(
                ViolationCode::InvalidProjectCode,
                "project.code",
                format!(
                    "project code {:?} must be lowercase kebab-case without a public brand",
                    self.project.code
                ),
            ));
        }
        require_required_text(
            "project.public_name",
            &self.project.public_name,
            &mut violations,
        );
        require_required_text(
            "project.locale_default",
            &self.project.locale_default,
            &mut violations,
        );
        if self.project.locales_supported.is_empty() {
            violations.push(UpaViolation::new(
                ViolationCode::RequiredFieldMissing,
                "project.locales_supported",
                "at least one supported locale is required",
            ));
        } else if !self
            .project
            .locales_supported
            .contains(&self.project.locale_default)
        {
            violations.push(UpaViolation::new(
                ViolationCode::LocaleDefaultUnsupported,
                "project.locale_default",
                format!(
                    "default locale {:?} is not part of the supported locales",
                    self.project.locale_default
                ),
            ));
        }

        if self.execution.state_file.trim().is_empty() {
            violations.push(UpaViolation::new(
                ViolationCode::RequiredFieldMissing,
                "execution.state_file",
                "the resumable state file must be named",
            ));
        }
        if self.execution.max_clarifying_questions == 0
            || self.execution.max_clarifying_questions > 3
        {
            violations.push(UpaViolation::new(
                ViolationCode::MaxClarifyingQuestionsExceeded,
                "execution.max_clarifying_questions",
                "the playbook allows at most 3 clarifying questions",
            ));
        }
        if let Err(mode_violations) = validate_mode(
            self.execution.mode,
            &self.execution.gate_satisfaction_waivers,
        ) {
            violations.extend(mode_violations);
        }

        if !self.runtime.web {
            violations.push(UpaViolation::new(
                ViolationCode::RuntimeWebDisabled,
                "runtime.web",
                "the web runtime is primary and is always active",
            ));
        }
        if self.runtime.web && self.budgets.web.is_none() {
            violations.push(UpaViolation::new(
                ViolationCode::BudgetMissing,
                "budgets.web",
                "the active web runtime needs a web budget",
            ));
        }
        if self.runtime.native && self.budgets.native.is_none() {
            violations.push(UpaViolation::new(
                ViolationCode::BudgetMissing,
                "budgets.native",
                "the active native runtime needs a native budget",
            ));
        }
        if self.runtime.hosted && self.budgets.hosted.is_none() {
            violations.push(UpaViolation::new(
                ViolationCode::BudgetMissing,
                "budgets.hosted",
                "the active hosted runtime needs a hosted budget",
            ));
        }

        if self.targets.engines.is_empty()
            || self
                .targets
                .engines
                .iter()
                .any(|engine| engine.trim().is_empty())
        {
            violations.push(UpaViolation::new(
                ViolationCode::TargetEnginesEmpty,
                "targets.engines",
                "the target engine list must name at least one engine",
            ));
        }
        if self.targets.staleness_limit_days == 0 {
            violations.push(UpaViolation::new(
                ViolationCode::TemporalLimitInvalid,
                "targets.staleness_limit_days",
                "the staleness limit must be positive",
            ));
        }

        if self.stack.web == StackKind::Unresolved {
            violations.push(UpaViolation::new(
                ViolationCode::PlaceholderUnresolved,
                "stack.web",
                "the stack shape must be resolved before QG-00",
            ));
        }
        require_required_text("stack.bundler", &self.stack.bundler, &mut violations);
        require_required_text(
            "stack.package_manager",
            &self.stack.package_manager,
            &mut violations,
        );
        if !self.stack.versions_pinned {
            violations.push(UpaViolation::new(
                ViolationCode::ContractNotAccepted,
                "stack.versions_pinned",
                "CV-2 requires exact pinned versions",
            ));
        }

        let accepted_contracts = [
            (
                "contracts.zero_third_party_deps",
                self.contracts.zero_third_party_deps,
            ),
            (
                "contracts.vanilla_css_source",
                self.contracts.vanilla_css_source,
            ),
            ("contracts.strict_types", self.contracts.strict_types),
            ("contracts.signals_first", self.contracts.signals_first),
            (
                "contracts.progressive_enhancement",
                self.contracts.progressive_enhancement,
            ),
            (
                "contracts.native_first_animation",
                self.contracts.native_first_animation,
            ),
        ];
        for (field, accepted) in accepted_contracts {
            if !accepted {
                violations.push(UpaViolation::new(
                    ViolationCode::ContractNotAccepted,
                    field,
                    "this technical contract must be accepted explicitly",
                ));
            }
        }

        if let Some(web) = &self.budgets.web {
            let values = [
                ("budgets.web.initial_transfer_kb", web.initial_transfer_kb),
                (
                    "budgets.web.initial_with_video_kb",
                    web.initial_with_video_kb,
                ),
                ("budgets.web.css_gzip_kb", web.css_gzip_kb),
                (
                    "budgets.web.critical_inline_raw_kb",
                    web.critical_inline_raw_kb,
                ),
                ("budgets.web.js_route_gzip_kb", web.js_route_gzip_kb),
                ("budgets.web.fonts_kb", web.fonts_kb),
                ("budgets.web.lcp_ms_p75", web.lcp_ms_p75),
                ("budgets.web.inp_ms_p75", web.inp_ms_p75),
                ("budgets.web.cls_p75", web.cls_p75),
                ("budgets.web.ttfb_ms_p75", web.ttfb_ms_p75),
                ("budgets.web.theme_switch_ms_p95", web.theme_switch_ms_p95),
                ("budgets.web.fouc_ms", web.fouc_ms),
            ];
            validate_budget_values(&values, &mut violations);
        }
        if let Some(native) = &self.budgets.native {
            let values = [
                ("budgets.native.frame_ms_p99", native.frame_ms_p99),
                ("budgets.native.jank_pct_max", native.jank_pct_max),
                ("budgets.native.cold_start_ms", native.cold_start_ms),
                ("budgets.native.binary_ios_mb", native.binary_ios_mb),
                ("budgets.native.binary_android_mb", native.binary_android_mb),
            ];
            validate_budget_values(&values, &mut violations);
        }
        if let Some(hosted) = &self.budgets.hosted {
            validate_budget_values(
                &[(
                    "budgets.hosted.initial_transfer_kb",
                    hosted.initial_transfer_kb,
                )],
                &mut violations,
            );
        }

        require_required_text(
            "jurisdiction.primary",
            &self.jurisdiction.primary,
            &mut violations,
        );

        if self.ai_policy.generative_body_text != "forbidden" {
            violations.push(UpaViolation::new(
                ViolationCode::PolicyViolation,
                "ai_policy.generative_body_text",
                "X-14 forbids generative body text in deliverables",
            ));
        }

        require_required_text("commerce.model", &self.commerce.model, &mut violations);
        if self.commerce.price_source != "catalogo-unico" {
            violations.push(UpaViolation::new(
                ViolationCode::PolicyViolation,
                "commerce.price_source",
                "X-15/RA-23 require the single catalog as the only price source",
            ));
        }
        if self.commerce.licenses.is_empty() {
            violations.push(UpaViolation::new(
                ViolationCode::RequiredFieldMissing,
                "commerce.licenses",
                "at least one license tier must be declared",
            ));
        }

        if self.themes.discovery != "AUTONOMOUS" {
            violations.push(UpaViolation::new(
                ViolationCode::PolicyViolation,
                "themes.discovery",
                "P04 decides the identity; it must not be predefined",
            ));
        }
        if self.themes.count == 0 {
            violations.push(UpaViolation::new(
                ViolationCode::RequiredFieldMissing,
                "themes.count",
                "at least one theme is required",
            ));
        }
        if self.themes.modes.is_empty() {
            violations.push(UpaViolation::new(
                ViolationCode::RequiredFieldMissing,
                "themes.modes",
                "at least one theme mode is required",
            ));
        }

        for (index, skill) in self.skills.iter().enumerate() {
            require_required_text(&format!("skills[{index}].id"), &skill.id, &mut violations);
            require_required_text(
                &format!("skills[{index}].domain"),
                &skill.domain,
                &mut violations,
            );
            if let Some(hypothesis) = &skill.transformation_hypothesis {
                require_required_text(
                    &format!("skills[{index}].transformation_hypothesis"),
                    hypothesis,
                    &mut violations,
                );
            }
        }

        if self.quality.publication_score_min == 0 || self.quality.publication_score_min > 100 {
            violations.push(UpaViolation::new(
                ViolationCode::PolicyViolation,
                "quality.publication_score_min",
                "the publication score is a percentage between 1 and 100",
            ));
        }
        if self.quality.category_score_min == 0 || self.quality.category_score_min > 10 {
            violations.push(UpaViolation::new(
                ViolationCode::PolicyViolation,
                "quality.category_score_min",
                "the category score is between 1 and 10",
            ));
        }

        if violations.is_empty() {
            Ok(())
        } else {
            Err(violations)
        }
    }
}

fn validate_budget_values(values: &[(&str, f64)], violations: &mut Vec<UpaViolation>) {
    for &(field, value) in values {
        if !value.is_finite() || value < 0.0 {
            violations.push(UpaViolation::new(
                ViolationCode::BudgetInvalid,
                field,
                format!("budget value {value} must be a finite non-negative number"),
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn minimal_activation() -> serde_json::Value {
        serde_json::json!({
            "schema": "upa/activation/v1",
            "project": {
                "code": "acme-landing",
                "public_name": "Acme Landing",
                "locale_default": "en",
                "locales_supported": ["en", "es"],
                "direction": "ltr"
            },
            "execution": {
                "mode": "MARKETPLACE",
                "delivery": "BATCHED",
                "state_file": "PROJECT_STATE.json",
                "stop_on_gate_fail": true,
                "max_clarifying_questions": 3
            },
            "runtime": { "web": true, "native": false, "hosted": false },
            "targets": {
                "level": "FLOOR",
                "engines": ["A-current", "C-current"],
                "verified_at": "2026-11-24",
                "staleness_limit_days": 45
            },
            "stack": {
                "web": "static",
                "bundler": "vite",
                "package_manager": "pnpm",
                "versions_pinned": true
            },
            "contracts": {
                "zero_third_party_deps": true,
                "vanilla_css_source": true,
                "utilities_framework_as_consumer": false,
                "strict_types": true,
                "signals_first": true,
                "progressive_enhancement": true,
                "native_first_animation": true
            },
            "budgets": {
                "web": {
                    "initial_transfer_kb": 1200.0,
                    "initial_with_video_kb": 3500.0,
                    "css_gzip_kb": 60.0,
                    "critical_inline_raw_kb": 8.0,
                    "js_route_gzip_kb": 170.0,
                    "fonts_kb": 120.0,
                    "lcp_ms_p75": 2000.0,
                    "inp_ms_p75": 150.0,
                    "cls_p75": 0.05,
                    "ttfb_ms_p75": 600.0,
                    "theme_switch_ms_p95": 16.0,
                    "fouc_ms": 0.0
                }
            },
            "jurisdiction": {
                "primary": "EU",
                "accessibility_act_applies": true,
                "consumer_digital_sales": false,
                "ai_disclosure_required": "REQUIERE-VERIFICACIÓN"
            },
            "ai_policy": {
                "generative_assets": "allowed-with-disclosure",
                "generative_body_text": "forbidden",
                "provenance_credentials": true,
                "network_after_download": false
            },
            "commerce": {
                "model": "MoR",
                "price_source": "catalogo-unico",
                "licenses": ["personal", "commercial"],
                "refund_policy_days": 14
            },
            "skills": [
                { "id": "s1", "domain": "typography" },
                { "id": "s2", "domain": "conversion" }
            ]
        })
    }

    fn parse(value: serde_json::Value) -> Activation {
        serde_json::from_value(value).expect("activation fixture is valid")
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
    fn minimal_activation_deserializes_and_validates() {
        let activation = parse(minimal_activation());
        assert_eq!(activation.schema, ActivationSchema::V1);
        assert_eq!(activation.phases().len(), 16);
        assert_eq!(activation.validate(), Ok(()));
    }

    #[test]
    fn unknown_schema_version_is_rejected() {
        let mut value = minimal_activation();
        value["schema"] = serde_json::json!("upa/activation/v2");
        assert!(serde_json::from_value::<Activation>(value).is_err());
    }

    #[test]
    fn missing_required_field_is_rejected() {
        let mut value = minimal_activation();
        value.as_object_mut().unwrap().remove("project");
        assert!(serde_json::from_value::<Activation>(value).is_err());
    }

    #[test]
    fn unresolved_required_values_fail_validation() {
        let mut value = minimal_activation();
        value["project"]["public_name"] = serde_json::json!("REQUERIDO");
        assert!(codes(value).contains(&ViolationCode::PlaceholderUnresolved));

        let mut value = minimal_activation();
        value["stack"]["web"] = serde_json::json!("REQUERIDO");
        assert!(codes(value).contains(&ViolationCode::PlaceholderUnresolved));
    }

    #[test]
    fn project_code_must_be_kebab_case() {
        let mut value = minimal_activation();
        value["project"]["code"] = serde_json::json!("Acme_Landing");
        assert_eq!(codes(value), vec![ViolationCode::InvalidProjectCode]);
    }

    #[test]
    fn default_locale_must_be_supported() {
        let mut value = minimal_activation();
        value["project"]["locale_default"] = serde_json::json!("fr");
        assert_eq!(codes(value), vec![ViolationCode::LocaleDefaultUnsupported]);
    }

    #[test]
    fn web_runtime_is_mandatory() {
        let mut value = minimal_activation();
        value["runtime"]["web"] = serde_json::json!(false);
        assert!(codes(value).contains(&ViolationCode::RuntimeWebDisabled));
    }

    #[test]
    fn active_native_runtime_requires_its_budget() {
        let mut value = minimal_activation();
        value["runtime"]["native"] = serde_json::json!(true);
        assert_eq!(codes(value), vec![ViolationCode::BudgetMissing]);
    }

    #[test]
    fn contracts_must_be_accepted() {
        let mut value = minimal_activation();
        value["contracts"]["strict_types"] = serde_json::json!(false);
        assert_eq!(codes(value), vec![ViolationCode::ContractNotAccepted]);
    }

    #[test]
    fn generative_body_text_is_forbidden() {
        let mut value = minimal_activation();
        value["ai_policy"]["generative_body_text"] = serde_json::json!("allowed");
        assert_eq!(codes(value), vec![ViolationCode::PolicyViolation]);
    }

    #[test]
    fn price_source_must_be_the_single_catalog() {
        let mut value = minimal_activation();
        value["commerce"]["price_source"] = serde_json::json!("recalculated");
        assert_eq!(codes(value), vec![ViolationCode::PolicyViolation]);
    }

    #[test]
    fn clarifying_questions_are_capped_at_three() {
        let mut value = minimal_activation();
        value["execution"]["max_clarifying_questions"] = serde_json::json!(4);
        assert_eq!(
            codes(value),
            vec![ViolationCode::MaxClarifyingQuestionsExceeded]
        );
    }
}
