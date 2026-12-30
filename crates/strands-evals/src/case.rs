// SPDX-License-Identifier: Apache-2.0

//! The `Case` type and its supporting shapes, mirroring the Strands
//! Evals Python data model (`strands_evals.case`). Field declaration
//! order equals the JSON wire key order, and every field is always
//! serialized (nulls included), matching `pydantic.model_dump()`.

use serde::{Deserialize, Serialize};

/// A free-form interaction expectation. All fields are optional,
/// mirroring the Python `Interaction` TypedDict.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Interaction {
    /// Optional node name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub node_name: Option<String>,
    /// Optional dependency list.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dependencies: Option<Vec<serde_json::Value>>,
    /// Optional message list.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub messages: Option<Vec<serde_json::Value>>,
}

/// An expected environment state assertion. Mirrors the Python
/// `EnvironmentState` model.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnvironmentState {
    /// State name.
    pub name: String,
    /// State value (free-form).
    pub state: serde_json::Value,
}

/// A single evaluation case.
///
/// Wire compatibility notes:
/// - Field declaration order equals the JSON key order produced by the
///   Python reference (`name`, `session_id`, `input`, ...).
/// - Every field is always present in the serialized form, including
///   `null` values, because the reference uses `model_dump()` without
///   `exclude_none`.
/// - `session_id` is auto-generated (UUID v4) when absent on load.
/// - Unknown keys on input are ignored (serde default behavior for
///   structs without `deny_unknown_fields`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Case<In, Out> {
    /// Optional case name (must be unique and non-null when a data
    /// store is used).
    #[serde(default)]
    pub name: Option<String>,
    /// Session id; auto-generated UUID v4 when absent.
    #[serde(default)]
    pub session_id: String,
    /// The case input (required).
    pub input: In,
    /// Optional expected output.
    #[serde(default)]
    pub expected_output: Option<Out>,
    /// Optional natural-language assertion about the output.
    #[serde(default)]
    pub expected_assertion: Option<String>,
    /// Optional expected trajectory (usually tool names).
    #[serde(default)]
    pub expected_trajectory: Option<Vec<serde_json::Value>>,
    /// Optional expected interactions.
    #[serde(default)]
    pub expected_interactions: Option<Vec<Interaction>>,
    /// Optional expected environment state assertions.
    #[serde(default)]
    pub expected_environment_state: Option<Vec<EnvironmentState>>,
    /// Optional free-form metadata.
    #[serde(default)]
    pub metadata: Option<serde_json::Value>,
}

impl<In, Out> Case<In, Out> {
    /// Build a case with the required input and an auto-generated
    /// session id (UUID v4).
    pub fn new(input: In) -> Self {
        Self {
            name: None,
            session_id: uuid::Uuid::new_v4().to_string(),
            input,
            expected_output: None,
            expected_assertion: None,
            expected_trajectory: None,
            expected_interactions: None,
            expected_environment_state: None,
            metadata: None,
        }
    }

    /// Set the case name.
    #[must_use]
    pub fn with_name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Set the session id explicitly.
    #[must_use]
    pub fn with_session_id(mut self, session_id: impl Into<String>) -> Self {
        self.session_id = session_id.into();
        self
    }

    /// Set the expected output.
    #[must_use]
    pub fn with_expected_output(mut self, expected_output: Out) -> Self {
        self.expected_output = Some(expected_output);
        self
    }

    /// Set the expected assertion.
    #[must_use]
    pub fn with_expected_assertion(mut self, assertion: impl Into<String>) -> Self {
        self.expected_assertion = Some(assertion.into());
        self
    }

    /// Set free-form metadata.
    #[must_use]
    pub fn with_metadata(mut self, metadata: serde_json::Value) -> Self {
        self.metadata = Some(metadata);
        self
    }
}

impl Case<serde_json::Value, serde_json::Value> {
    /// Parse a case from a JSON value, filling in a UUID v4 session id
    /// when the `session_id` key is absent. Unknown keys are ignored.
    ///
    /// # Errors
    ///
    /// Returns [`serde_json::Error`] when the value does not match the
    /// case shape.
    pub fn from_json_value(value: serde_json::Value) -> Result<Self, serde_json::Error> {
        let mut case: Self = serde_json::from_value(value)?;
        if case.session_id.is_empty() {
            case.session_id = uuid::Uuid::new_v4().to_string();
        }
        Ok(case)
    }
}
