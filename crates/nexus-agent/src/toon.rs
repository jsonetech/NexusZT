//! TOON (Token-Oriented Object Notation) context formatting with a round-trip
//! safety net.
//!
//! [`ToonContextFormatter`] serializes a [`serde_json::Value`] context payload
//! to TOON using the real `toon-format` 0.7.0 API (`encode`/`decode`,
//! [`EncodeOptions`], [`DecodeOptions`]). TOON is emitted only when the value
//! survives a `decode(encode(v)) == v` round-trip; otherwise the formatter
//! falls back to compact JSON. This neutralizes upstream parser defects
//! (toon-rust issues #56/#61) without patching the dependency: a value the
//! decoder would corrupt is never sent to the model as TOON.
//!
//! The policy is "TOON for reading, JSON for writing": TOON is a compact,
//! human-readable *read* format for the model, while JSON stays the
//! authoritative *write* format because its round-trip is exact.
//!
//! The real 0.7.0 surface is intentionally narrow: `EncodeOptions` carries only
//! `delimiter` and `indent`, `DecodeOptions` only `strict` and `indent`, and the
//! nesting limit is 256 levels. `KeyFoldingMode` and `PathExpansionMode` do not
//! exist in 0.7.0 and are not referenced here.

use serde_json::Value;
use toon_format::{decode, encode, DecodeOptions, EncodeOptions, ToonError};

/// Which representation a formatted context ended up in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Representation {
    /// The payload round-tripped cleanly and was emitted as TOON.
    Toon,
    /// The payload did not round-trip and was emitted as compact JSON.
    Json,
}

impl Representation {
    /// Stable lowercase label for serialization and logging.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Toon => "toon",
            Self::Json => "json",
        }
    }
}

/// A formatted context payload: the chosen representation and its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormattedContext {
    /// Which representation was produced.
    pub representation: Representation,
    /// The serialized text (TOON or compact JSON).
    pub text: String,
}

/// Errors produced while formatting a context payload.
#[derive(Debug, thiserror::Error)]
pub enum ToonFormatError {
    /// The TOON encoder or decoder rejected the payload.
    #[error("toon error: {0}")]
    Toon(#[from] ToonError),
    /// Compact-JSON fallback serialization failed.
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
}

/// Serializes a [`serde_json::Value`] to TOON with a round-trip guarantee.
#[derive(Default)]
pub struct ToonContextFormatter {
    encode_options: EncodeOptions,
    decode_options: DecodeOptions,
}

impl ToonContextFormatter {
    /// Create a formatter with the default encode and decode options.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Create a formatter with explicit encode and decode options.
    #[must_use]
    pub fn with_options(encode_options: EncodeOptions, decode_options: DecodeOptions) -> Self {
        Self {
            encode_options,
            decode_options,
        }
    }

    /// Format `value`, emitting TOON only when it round-trips exactly.
    ///
    /// The value is encoded with [`fn@encode`], decoded back with [`fn@decode`], and
    /// compared to the original. When the two are equal the TOON text is
    /// returned with [`Representation::Toon`]; otherwise the original value is
    /// serialized as compact JSON with [`Representation::Json`].
    ///
    /// # Errors
    ///
    /// Returns [`ToonFormatError::Toon`] when the TOON encoder or decoder fails
    /// (for example when the payload exceeds the 256-level nesting limit), or
    /// [`ToonFormatError::Json`] when compact-JSON serialization fails.
    pub fn format(&self, value: &Value) -> Result<FormattedContext, ToonFormatError> {
        let toon = encode(value, &self.encode_options)?;
        let decoded: Value = decode(&toon, &self.decode_options)?;
        if &decoded == value {
            return Ok(FormattedContext {
                representation: Representation::Toon,
                text: toon,
            });
        }
        let json = serde_json::to_string(value)?;
        Ok(FormattedContext {
            representation: Representation::Json,
            text: json,
        })
    }

    /// Format `value` as TOON unconditionally, skipping the round-trip check.
    ///
    /// This is the `ToonAlways` building block: it never falls back to JSON, so
    /// a value the decoder would corrupt is emitted as-is. Callers that need the
    /// safety guarantee should use [`format`](Self::format) instead.
    ///
    /// # Errors
    ///
    /// Returns [`ToonFormatError::Toon`] when the TOON encoder fails.
    pub fn format_toon(&self, value: &Value) -> Result<String, ToonFormatError> {
        let toon = encode(value, &self.encode_options)?;
        Ok(toon)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use toon_format::{DecodeOptions, Delimiter, EncodeOptions, Indent};

    #[test]
    fn round_trips_a_tabular_payload_as_toon() {
        let value = json!({
            "users": [
                { "id": 1, "name": "Alice", "role": "admin" },
                { "id": 2, "name": "Bob", "role": "user" }
            ]
        });
        let formatter = ToonContextFormatter::new();

        let formatted = formatter.format(&value).expect("formatting should succeed");

        assert_eq!(formatted.representation, Representation::Toon);
        let decoded: Value =
            decode(&formatted.text, &DecodeOptions::default()).expect("toon should decode");
        assert_eq!(decoded, value);
    }

    #[test]
    fn falls_back_to_compact_json_when_round_trip_mismatches() {
        // A float that the encoder normalizes to an integer token decodes back as
        // an integer, so `decode(encode(v)) != v`. The formatter must detect the
        // mismatch and fall back to compact JSON instead of emitting lossy TOON.
        let value = json!({ "score": 100000.0 });
        let formatter = ToonContextFormatter::new();

        let formatted = formatter.format(&value).expect("formatting should succeed");

        assert_eq!(formatted.representation, Representation::Json);
        assert_eq!(formatted.text, r#"{"score":100000.0}"#);
    }

    #[test]
    fn format_toon_emits_toon_without_falling_back() {
        let value = json!({ "score": 100000.0 });
        let formatter = ToonContextFormatter::new();

        let toon = formatter
            .format_toon(&value)
            .expect("toon encoding should succeed");

        assert!(!toon.is_empty());
    }

    #[test]
    fn honors_custom_delimiter_and_indent_options() {
        let value = json!({ "tags": ["a", "b", "c"] });
        let formatter = ToonContextFormatter::with_options(
            EncodeOptions::new()
                .with_delimiter(Delimiter::Pipe)
                .with_indent(Indent::Spaces(4)),
            DecodeOptions::default(),
        );

        let formatted = formatter.format(&value).expect("formatting should succeed");

        assert_eq!(formatted.representation, Representation::Toon);
        assert!(formatted.text.contains('|'));
    }

    #[test]
    fn representation_labels_are_stable() {
        assert_eq!(Representation::Toon.as_str(), "toon");
        assert_eq!(Representation::Json.as_str(), "json");
    }
}
