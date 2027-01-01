// SPDX-License-Identifier: Apache-2.0
//! Production-grade clean-room port of `deepseek-ai/deepseek-harness`
//! (`packages/interaction/permission-presets`, MIT).
//!
//! Bundles [`SandboxMode`] and [`ApprovalPolicy`] into named presets with
//! every documented invariant:
//! - Default table ships `workspace-write` (`WorkspaceWrite` + `Ask`) and
//!   `danger-full-access` (`DangerFullAccess` + `Never`).
//! - `custom` is derived-only and `auto` is reserved for `register_auto()`.
//! - `set()` appends `permission_preset` only when changed, and updates each
//!   knob only when its effective value changes. Re-selecting the effective
//!   preset appends nothing.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::json;
use thiserror::Error;

use crate::approval::{project_approval_state, set_approval_policy, ApprovalPolicy};
use crate::sandbox_policy::SandboxMode;
use crate::session::{SessionEventKind, SessionLog};

/// Derived-only preset identifier when no available preset matches both knobs.
pub const CUSTOM_PRESET: &str = "custom";
/// Reserved dynamic preset identifier registered exclusively by [`PermissionPresetService::register_auto`].
pub const AUTO_PRESET: &str = "auto";

/// One preset's sandbox/approval bundle and optional client presentation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PermissionPresetSpec {
    pub sandbox: SandboxMode,
    pub approval: ApprovalPolicy,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
}

/// Presentation record for an available preset or the derived `custom` value.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PermissionPresetOption {
    pub value: String,
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub requires_confirmation: bool,
}

/// Errors produced by [`PermissionPresetService`] configuration or switches.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum PermissionPresetError {
    #[error("preset name '{0}' is reserved and cannot be configured")]
    ReservedName(String),
    #[error("unknown permission preset '{0}'")]
    UnknownPreset(String),
    #[error("preset '{0}' is derived-only and cannot be selected")]
    DerivedOnly(String),
}

/// Folded knob and recorded-preset state from a [`SessionLog`].
#[derive(Debug, Clone, PartialEq, Eq)]
struct FoldedPermissions {
    selected: Option<String>,
    sandbox: Option<SandboxMode>,
    approval: Option<ApprovalPolicy>,
}

fn parse_sandbox(raw: &str) -> Option<SandboxMode> {
    match raw {
        "read-only" => Some(SandboxMode::ReadOnly),
        "workspace-write" => Some(SandboxMode::WorkspaceWrite),
        "danger-full-access" => Some(SandboxMode::DangerFullAccess),
        _ => None,
    }
}

fn sandbox_str(mode: SandboxMode) -> &'static str {
    match mode {
        SandboxMode::ReadOnly => "read-only",
        SandboxMode::WorkspaceWrite => "workspace-write",
        SandboxMode::DangerFullAccess => "danger-full-access",
    }
}

fn fold_permissions(log: &SessionLog) -> FoldedPermissions {
    let mut selected = None;
    let mut sandbox = None;
    for ev in log.events() {
        if let Some(p) = ev.payload.get("permission_preset").and_then(|v| v.as_str()) {
            selected = Some(p.to_owned());
        }
        if let Some(m) = ev.payload.get("sandbox_mode").and_then(|v| v.as_str()) {
            sandbox = parse_sandbox(m);
        }
    }
    let approval = project_approval_state(log).policy;
    FoldedPermissions {
        selected,
        sandbox,
        approval,
    }
}

/// Service owning configured permission presets, optional Auto registration, and switches.
#[derive(Debug, Clone)]
pub struct PermissionPresetService {
    presets: BTreeMap<String, PermissionPresetSpec>,
    order: Vec<String>,
    default_sandbox: SandboxMode,
    default_approval: ApprovalPolicy,
    auto_registered: bool,
}

impl Default for PermissionPresetService {
    fn default() -> Self {
        let mut presets = BTreeMap::new();
        presets.insert(
            "workspace-write".into(),
            PermissionPresetSpec {
                sandbox: SandboxMode::WorkspaceWrite,
                approval: ApprovalPolicy::Ask,
                name: Some("Workspace Write".into()),
                description: Some("Write inside workspace root; ask before escalated actions.".into()),
            },
        );
        presets.insert(
            "danger-full-access".into(),
            PermissionPresetSpec {
                sandbox: SandboxMode::DangerFullAccess,
                approval: ApprovalPolicy::Never,
                name: Some("Full Access".into()),
                description: Some("Bypass sandbox confinement and never prompt for approval.".into()),
            },
        );
        Self {
            presets,
            order: vec!["workspace-write".into(), "danger-full-access".into()],
            default_sandbox: SandboxMode::WorkspaceWrite,
            default_approval: ApprovalPolicy::Ask,
            auto_registered: false,
        }
    }
}

impl PermissionPresetService {
    /// Builds a service from an explicit preset table, rejecting reserved names.
    pub fn from_table(
        entries: Vec<(String, PermissionPresetSpec)>,
        default_sandbox: SandboxMode,
        default_approval: ApprovalPolicy,
    ) -> Result<Self, PermissionPresetError> {
        let mut presets = BTreeMap::new();
        let mut order = Vec::with_capacity(entries.len());
        for (key, spec) in entries {
            if key == CUSTOM_PRESET || key == AUTO_PRESET {
                return Err(PermissionPresetError::ReservedName(key));
            }
            if !presets.contains_key(&key) {
                order.push(key.clone());
            }
            presets.insert(key, spec);
        }
        Ok(Self {
            presets,
            order,
            default_sandbox,
            default_approval,
            auto_registered: false,
        })
    }

    /// Enables or removes the fixed `auto` preset (`DangerFullAccess` + `Ask`).
    pub fn set_auto_registered(&mut self, active: bool) {
        self.auto_registered = active;
    }

    /// Resolves a selectable preset bundle by name.
    pub fn resolve(&self, name: &str) -> Result<PermissionPresetSpec, PermissionPresetError> {
        if name == CUSTOM_PRESET {
            return Err(PermissionPresetError::DerivedOnly(name.to_owned()));
        }
        if name == AUTO_PRESET {
            if self.auto_registered {
                return Ok(PermissionPresetSpec {
                    sandbox: SandboxMode::DangerFullAccess,
                    approval: ApprovalPolicy::Ask,
                    name: Some("Auto".into()),
                    description: Some("Automated review with interactive approval fallback.".into()),
                });
            }
            return Err(PermissionPresetError::UnknownPreset(name.to_owned()));
        }
        self.presets
            .get(name)
            .cloned()
            .ok_or_else(|| PermissionPresetError::UnknownPreset(name.to_owned()))
    }

    /// Returns the selectable catalog in declaration order (followed by `auto` when active).
    #[must_use]
    pub fn catalog(&self) -> Vec<PermissionPresetOption> {
        let mut out: Vec<PermissionPresetOption> = self
            .order
            .iter()
            .filter_map(|key| self.option_of(key).ok())
            .collect();
        if self.auto_registered {
            if let Ok(auto) = self.option_of(AUTO_PRESET) {
                out.push(auto);
            }
        }
        out
    }

    /// Builds presentation metadata for an available preset or derived `custom`.
    pub fn option_of(&self, name: &str) -> Result<PermissionPresetOption, PermissionPresetError> {
        if name == CUSTOM_PRESET {
            return Ok(PermissionPresetOption {
                value: CUSTOM_PRESET.into(),
                name: "Custom".into(),
                description: Some("Combination of sandbox mode and approval policy.".into()),
                requires_confirmation: false,
            });
        }
        let spec = self.resolve(name)?;
        Ok(PermissionPresetOption {
            value: name.to_owned(),
            name: spec.name.unwrap_or_else(|| name.to_owned()),
            description: spec.description,
            requires_confirmation: name == AUTO_PRESET,
        })
    }

    /// Derives the effective preset for `log`, preserving a still-matching recorded
    /// selection (including `auto` under `never` for delegated children).
    #[must_use]
    pub fn current(&self, log: &SessionLog) -> String {
        let folded = fold_permissions(log);
        let eff_sandbox = folded.sandbox.unwrap_or(self.default_sandbox);
        let eff_approval = folded.approval.unwrap_or(self.default_approval);

        if let Some(ref sel) = folded.selected {
            if let Ok(spec) = self.resolve(sel) {
                let matches_auto_child = sel == AUTO_PRESET
                    && eff_sandbox == SandboxMode::DangerFullAccess
                    && eff_approval == ApprovalPolicy::Never;
                if (spec.sandbox == eff_sandbox && spec.approval == eff_approval)
                    || matches_auto_child
                {
                    return sel.clone();
                }
            }
        }

        for key in &self.order {
            if let Some(spec) = self.presets.get(key) {
                if spec.sandbox == eff_sandbox && spec.approval == eff_approval {
                    return key.clone();
                }
            }
        }
        CUSTOM_PRESET.to_owned()
    }

    /// Switches `log` to `name`, appending `permission_preset` and changed knob
    /// events only when effective values actually change.
    pub fn set(
        &self,
        log: &mut SessionLog,
        turn: u64,
        step: u64,
        name: &str,
        timestamp_ms: u64,
    ) -> Result<bool, PermissionPresetError> {
        let target = self.resolve(name)?;
        let current_name = self.current(log);
        if current_name == name {
            return Ok(false);
        }
        let folded = fold_permissions(log);
        let eff_sandbox = folded.sandbox.unwrap_or(self.default_sandbox);
        let eff_approval = folded.approval.unwrap_or(self.default_approval);

        log.append(
            turn,
            step,
            format!("perm-preset-{turn}-{step}"),
            SessionEventKind::SystemMessage,
            timestamp_ms,
            json!({ "permission_preset": name }),
        );
        let mut next_step = step.saturating_add(1);
        if eff_sandbox != target.sandbox {
            log.append(
                turn,
                next_step,
                format!("sandbox-mode-{turn}-{next_step}"),
                SessionEventKind::SystemMessage,
                timestamp_ms,
                json!({ "sandbox_mode": sandbox_str(target.sandbox) }),
            );
            next_step = next_step.saturating_add(1);
        }
        if eff_approval != target.approval {
            set_approval_policy(log, turn, next_step, target.approval, None, timestamp_ms);
        }
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    #[test]
    fn permission_presets_reject_reserved_names_and_derive_custom() {
        assert_eq!(
            PermissionPresetService::from_table(
                vec![(
                    "custom".into(),
                    PermissionPresetSpec {
                        sandbox: SandboxMode::ReadOnly,
                        approval: ApprovalPolicy::Never,
                        name: None,
                        description: None,
                    },
                )],
                SandboxMode::WorkspaceWrite,
                ApprovalPolicy::Ask,
            )
            .unwrap_err(),
            PermissionPresetError::ReservedName("custom".into())
        );

        let mut svc = PermissionPresetService::default();
        let mut log = SessionLog::new(Uuid::nil());
        assert_eq!(svc.current(&log), "workspace-write");
        // Re-selecting effective preset appends nothing.
        assert!(!svc.set(&mut log, 0, 0, "workspace-write", 10).unwrap());
        assert!(log.events().is_empty());

        // Switching writes preset + changed knobs.
        assert!(svc.set(&mut log, 0, 1, "danger-full-access", 20).unwrap());
        assert_eq!(svc.current(&log), "danger-full-access");
        assert_eq!(log.events().len(), 3);

        // ReadOnly + Ask matches no configured preset -> derived `custom`.
        log.append(
            0,
            4,
            "sb",
            SessionEventKind::SystemMessage,
            30,
            json!({ "sandbox_mode": "read-only" }),
        );
        assert_eq!(svc.current(&log), CUSTOM_PRESET);

        // Auto requires confirmation when active.
        svc.set_auto_registered(true);
        let auto_opt = svc.option_of(AUTO_PRESET).unwrap();
        assert!(auto_opt.requires_confirmation);
    }
}
