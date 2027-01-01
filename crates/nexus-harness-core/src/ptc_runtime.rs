// SPDX-License-Identifier: Apache-2.0
//! Production-grade clean-room port of `deepseek-ai/deepseek-harness`
//! (`docs/subsystems/ptc-runtime.md`, MIT).
//!
//! Program-format vocabulary, binding global identifier validation (rejecting
//! reserved words and output globals), orthogonal 8-variant `PtcRunFailureKind`,
//! and request-to-spec resolution.

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Reserved runtime output globals refused as binding namespace names.
pub const RESERVED_BINDING_GLOBALS: &[&str] = &["console", "inspect", "Image"];
/// Reserved error-class member names.
pub const RESERVED_ERROR_MEMBERS: &[&str] = &["name", "message", "stack"];

/// Source evaluation form, independent of retained program state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PtcProgramFormat {
    FunctionBody,
    Repl,
    Script,
    ScopedRepl,
}

/// Orthogonal failure classes emitted by a PTC execution.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PtcRunFailureKind {
    Exception,
    Timeout,
    Abort,
    WorkerExit,
    InvalidOutput,
    OutputLimit,
    Protocol,
    SandboxUnavailable,
}

/// Structured PTC run failure.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PtcRunFailure {
    pub kind: PtcRunFailureKind,
    pub message: String,
}

/// Caller request resolved by [`resolve_ptc_spec`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PtcRunRequest {
    pub program: String,
    #[serde(default)]
    pub cwd: Option<String>,
    /// `Some(Some(ms))` caps elapsed budget; `Some(None)` means no deadline; `None` uses default.
    #[serde(default)]
    pub timeout_ms: Option<Option<u64>>,
    #[serde(default)]
    pub bindings: Vec<String>,
}

/// Fully resolved PTC execution spec.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PtcRunSpec {
    pub program: String,
    pub cwd: String,
    pub timeout_ms: Option<u64>,
    pub bindings: Vec<String>,
}

/// Validation errors returned before execution.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum PtcRuntimeError {
    #[error("PTC program must be non-empty")]
    EmptyProgram,
    #[error("invalid binding global identifier '{0}'")]
    InvalidBindingGlobal(String),
    #[error("invalid timeout_ms: must be positive")]
    InvalidTimeout,
}

/// Validates a binding namespace global identifier against `[A-Za-z_$][A-Za-z0-9_$]*`
/// and rejects reserved runtime output globals and core JS keywords.
pub fn validate_binding_global(name: &str) -> Result<(), PtcRuntimeError> {
    let reserved_words = [
        "break", "case", "catch", "class", "const", "continue", "default", "delete", "do", "else",
        "export", "extends", "finally", "for", "function", "if", "import", "in", "instanceof",
        "let", "new", "return", "super", "switch", "this", "throw", "try", "typeof", "var", "void",
        "while", "with", "yield", "await", "enum", "implements", "interface", "package", "private",
        "protected", "public", "static",
    ];
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return Err(PtcRuntimeError::InvalidBindingGlobal(name.to_owned()));
    };
    let valid_first = first.is_ascii_alphabetic() || first == '_' || first == '$';
    let valid_rest = chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$');
    if !valid_first
        || !valid_rest
        || RESERVED_BINDING_GLOBALS.contains(&name)
        || reserved_words.contains(&name)
    {
        return Err(PtcRuntimeError::InvalidBindingGlobal(name.to_owned()));
    }
    Ok(())
}

/// Resolves a [`PtcRunRequest`] into a [`PtcRunSpec`] with explicit cwd and timeout capping.
pub fn resolve_ptc_spec(
    req: &PtcRunRequest,
    default_cwd: &str,
    default_timeout_ms: u64,
    max_timeout_ms: u64,
) -> Result<PtcRunSpec, PtcRuntimeError> {
    if req.program.trim().is_empty() {
        return Err(PtcRuntimeError::EmptyProgram);
    }
    for global in &req.bindings {
        validate_binding_global(global)?;
    }
    let timeout_ms = match req.timeout_ms {
        None => Some(default_timeout_ms.min(max_timeout_ms.max(1))),
        Some(None) => None,
        Some(Some(0)) => return Err(PtcRuntimeError::InvalidTimeout),
        Some(Some(ms)) => Some(ms.min(max_timeout_ms.max(1))),
    };
    let cwd = req
        .cwd
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(default_cwd)
        .to_owned();
    Ok(PtcRunSpec {
        program: req.program.clone(),
        cwd,
        timeout_ms,
        bindings: req.bindings.clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_binding_globals_and_resolves_timeout_modes() {
        assert!(validate_binding_global("tools").is_ok());
        assert!(validate_binding_global("console").is_err());
        assert!(validate_binding_global("inspect").is_err());
        assert!(validate_binding_global("Image").is_err());
        assert!(validate_binding_global("class").is_err());
        assert!(validate_binding_global("1bad").is_err());

        let capped = resolve_ptc_spec(
            &PtcRunRequest {
                program: "return 42".into(),
                cwd: None,
                timeout_ms: Some(Some(999_999)),
                bindings: vec!["tools".into()],
            },
            "/workspace",
            10_000,
            60_000,
        )
        .unwrap();
        assert_eq!(capped.timeout_ms, Some(60_000));

        let unbounded = resolve_ptc_spec(
            &PtcRunRequest {
                program: "return 1".into(),
                cwd: None,
                timeout_ms: Some(None),
                bindings: vec![],
            },
            "/workspace",
            10_000,
            60_000,
        )
        .unwrap();
        assert_eq!(unbounded.timeout_ms, None);
    }
}
