// SPDX-License-Identifier: Apache-2.0

//! The `Experiment` type and the `experiment.json` wire format,
//! mirroring the Strands Evals Python model
//! (`strands_evals.experiment`).
//!
//! Wire compatibility notes:
//! - `experiment.json` has EXACTLY two top-level keys: `cases` and
//!   `evaluators`. Unknown top-level keys are ignored on load; a
//!   missing required key is an error.
//! - Serialization uses 2-space indentation, UTF-8, LF, and NO trailing
//!   newline, matching `json.dumps(..., indent=2, ensure_ascii=False,
//!   allow_nan=False).encode("utf-8")`.
//! - Non-finite floats (NaN / infinity) are rejected, matching
//!   `allow_nan=False`.

use serde::ser::{Serialize, SerializeMap, Serializer};
use serde_json::{Map, Value};

use crate::case::Case;
use crate::error::EvalsError;

/// An evaluation experiment: a list of cases and a list of evaluators.
///
/// Evaluators are kept as raw wire dictionaries (`{ "evaluator_type":
/// ..., ...kwargs }`) so heterogeneous evaluator configurations
/// round-trip without a typed representation for every built-in.
#[derive(Debug, Clone)]
pub struct Experiment {
    /// The cases to evaluate.
    pub cases: Vec<Case<Value, Value>>,
    /// The evaluators, in wire form.
    pub evaluators: Vec<Value>,
}

impl Experiment {
    /// Build an experiment from cases and evaluator wire dictionaries.
    pub fn new(cases: Vec<Case<Value, Value>>, evaluators: Vec<Value>) -> Self {
        Self { cases, evaluators }
    }

    /// Parse an experiment from a JSON value.
    ///
    /// Only the `cases` and `evaluators` top-level keys are read; other
    /// keys are ignored. Each case receives a UUID v4 session id when
    /// the key is absent.
    ///
    /// # Errors
    ///
    /// Returns [`EvalsError::MissingKey`] when a required top-level key
    /// is absent, or [`EvalsError::InvalidDocument`] when a case does
    /// not match the expected shape.
    pub fn from_json_value(value: Value) -> Result<Self, EvalsError> {
        let object = value.as_object().ok_or_else(|| {
            EvalsError::InvalidDocument("experiment must be a JSON object".to_string())
        })?;

        let cases_value = object
            .get("cases")
            .ok_or_else(|| EvalsError::MissingKey("cases".to_string()))?;
        let evaluators_value = object
            .get("evaluators")
            .ok_or_else(|| EvalsError::MissingKey("evaluators".to_string()))?;

        let cases_array = cases_value.as_array().ok_or_else(|| {
            EvalsError::InvalidDocument("`cases` must be a JSON array".to_string())
        })?;
        let evaluators_array = evaluators_value.as_array().ok_or_else(|| {
            EvalsError::InvalidDocument("`evaluators` must be a JSON array".to_string())
        })?;

        let mut cases = Vec::with_capacity(cases_array.len());
        for (index, case_value) in cases_array.iter().enumerate() {
            let mut case: Case<Value, Value> = serde_json::from_value(case_value.clone())
                .map_err(|e| EvalsError::InvalidDocument(format!("case at index {index}: {e}")))?;
            if case.session_id.is_empty() {
                case.session_id = uuid::Uuid::new_v4().to_string();
            }
            cases.push(case);
        }

        Ok(Self {
            cases,
            evaluators: evaluators_array.clone(),
        })
    }

    /// Parse an experiment from a JSON string.
    ///
    /// # Errors
    ///
    /// See [`Experiment::from_json_value`].
    pub fn from_json_str(text: &str) -> Result<Self, EvalsError> {
        let value: Value = serde_json::from_str(text)?;
        Self::from_json_value(value)
    }

    /// Serialize the experiment to a JSON value with exactly the two
    /// top-level keys `cases` and `evaluators`, in that order.
    #[must_use]
    pub fn to_json_value(&self) -> Value {
        let mut object = Map::new();
        object.insert(
            "cases".to_string(),
            Value::Array(
                self.cases
                    .iter()
                    .map(|case| serde_json::to_value(case).unwrap_or(Value::Null))
                    .collect(),
            ),
        );
        object.insert(
            "evaluators".to_string(),
            Value::Array(self.evaluators.clone()),
        );
        Value::Object(object)
    }

    /// Serialize the experiment to the wire string: 2-space indent,
    /// UTF-8, LF, no trailing newline, preserving explicit declaration
    /// key order (`cases`, then `evaluators`).
    ///
    /// # Errors
    ///
    /// Returns [`EvalsError::NonFiniteNumber`] when any float is not
    /// finite, or [`EvalsError::Serialization`] for other failures.
    pub fn to_json_string(&self) -> Result<String, EvalsError> {
        let value = self.to_json_value();
        ensure_finite(&value)?;
        serde_json::to_string_pretty(self).map_err(|e| EvalsError::Serialization(e.to_string()))
    }

    /// Write the experiment to a byte vector using the wire encoding
    /// (UTF-8, 2-space indent, no trailing newline).
    ///
    /// # Errors
    ///
    /// See [`Experiment::to_json_string`].
    pub fn to_json_bytes(&self) -> Result<Vec<u8>, EvalsError> {
        Ok(self.to_json_string()?.into_bytes())
    }
}

impl Serialize for Experiment {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(2))?;
        map.serialize_entry("cases", &self.cases)?;
        map.serialize_entry("evaluators", &self.evaluators)?;
        map.end()
    }
}

/// Recursively ensure every numeric value in the tree is finite.
fn ensure_finite(value: &Value) -> Result<(), EvalsError> {
    match value {
        Value::Number(number) => {
            if let Some(float) = number.as_f64() {
                if !float.is_finite() {
                    return Err(EvalsError::NonFiniteNumber(float.to_string()));
                }
            }
            Ok(())
        }
        Value::Array(items) => {
            for item in items {
                ensure_finite(item)?;
            }
            Ok(())
        }
        Value::Object(map) => {
            for item in map.values() {
                ensure_finite(item)?;
            }
            Ok(())
        }
        _ => Ok(()),
    }
}
