//! Reusable encoder-level round-trip guarantee.
//!
//! [`ToonEncoder`] wraps the real `toon-format` 0.7.0 `encode`/`decode` pair and
//! reinforces the F10 guarantee as a standalone primitive: a value is emitted as
//! TOON only when `decode(encode(v)) == v`. On any mismatch — or any encode /
//! decode error, such as exceeding the 256-level nesting limit — the encoder
//! silently falls back to compact JSON. The only error it can return is a
//! compact-JSON serialization failure.
//!
//! This is the building block the [`PromptPreprocessor`](crate::PromptPreprocessor)
//! uses per block, and it can be reused anywhere a caller needs "TOON if it is
//! exactly reversible, otherwise JSON".

use serde_json::Value;
use toon_format::{decode, encode, DecodeOptions, EncodeOptions};

use crate::error::ContextError;

/// Which representation an encoded block ended up in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Representation {
    /// The value round-tripped cleanly and was emitted as TOON.
    Toon,
    /// The value did not round-trip (or encoding failed) and was emitted as
    /// compact JSON.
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

/// An encoded block: the chosen representation and its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncodedBlock {
    /// Which representation was produced.
    pub representation: Representation,
    /// The serialized text (TOON or compact JSON).
    pub text: String,
}

/// Encodes a [`serde_json::Value`] to TOON with a round-trip guarantee.
///
/// Construct with [`ToonEncoder::new`] (default options) or
/// [`ToonEncoder::with_options`], then call [`encode`](ToonEncoder::encode).
#[derive(Default)]
pub struct ToonEncoder {
    encode_options: EncodeOptions,
    decode_options: DecodeOptions,
}

impl ToonEncoder {
    /// Create an encoder with the default encode and decode options.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Create an encoder with explicit encode and decode options.
    #[must_use]
    pub fn with_options(encode_options: EncodeOptions, decode_options: DecodeOptions) -> Self {
        Self {
            encode_options,
            decode_options,
        }
    }

    /// Encode `value`, emitting TOON only when it round-trips exactly.
    ///
    /// The value is encoded with [`fn@encode`] and decoded back with [`fn@decode`]. When
    /// the decoded value equals the original, the TOON text is returned with
    /// [`Representation::Toon`]. On any mismatch, encode error, or decode error,
    /// the original value is serialized as compact JSON with
    /// [`Representation::Json`].
    ///
    /// # Errors
    ///
    /// Returns [`ContextError::Json`] only when compact-JSON serialization of the
    /// value fails. TOON encode/decode failures are handled by the JSON fallback
    /// and are never surfaced.
    pub fn encode(&self, value: &Value) -> Result<EncodedBlock, ContextError> {
        if let Ok(toon) = encode(value, &self.encode_options) {
            if let Ok(decoded) = decode::<Value>(&toon, &self.decode_options) {
                if &decoded == value {
                    return Ok(EncodedBlock {
                        representation: Representation::Toon,
                        text: toon,
                    });
                }
            }
        }
        let json = serde_json::to_string(value)?;
        Ok(EncodedBlock {
            representation: Representation::Json,
            text: json,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn emits_toon_for_a_clean_tabular_value() {
        let value = json!({
            "users": [
                { "id": 1, "name": "Alice", "role": "admin" },
                { "id": 2, "name": "Bob", "role": "user" }
            ]
        });
        let encoder = ToonEncoder::new();

        let block = encoder.encode(&value).expect("encoding should succeed");

        assert_eq!(block.representation, Representation::Toon);
        let decoded: Value =
            decode(&block.text, &DecodeOptions::default()).expect("toon should decode");
        assert_eq!(decoded, value);
    }

    #[test]
    fn falls_back_to_json_on_a_round_trip_mismatch() {
        // The encoder normalizes `100000.0` to an integer token that decodes back
        // as an integer, so the round-trip is lossy and the encoder must fall back.
        let value = json!({ "score": 100000.0 });
        let encoder = ToonEncoder::new();

        let block = encoder.encode(&value).expect("encoding should succeed");

        assert_eq!(block.representation, Representation::Json);
        assert_eq!(block.text, r#"{"score":100000.0}"#);
    }

    #[test]
    fn representation_labels_are_stable() {
        assert_eq!(Representation::Toon.as_str(), "toon");
        assert_eq!(Representation::Json.as_str(), "json");
    }
}
