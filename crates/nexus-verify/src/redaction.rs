//! Selective redaction: exporting payload fields hash-only while the receipt
//! proofs stay valid.
//!
//! The proofs of a bundle cover the signed receipt, never the display
//! `payload`, so a producer can leave payload fields out without touching the
//! signature or the Merkle path. The descriptor records what was left out:
//!
//! ```json
//! "redaction": {
//!   "fields": [
//!     {"path": "cook.name", "sha256": "<64 hex>", "reason": "personal data"},
//!     {"path": "readings[0].celsius", "sha256": "<64 hex>"}
//!   ]
//! }
//! ```
//!
//! and the payload holds a marker instead of the value:
//!
//! ```json
//! "payload": {
//!   "cook": {"name": {"redactedByProducer": {"sha256": "<same hex>"}}},
//!   "readings": [{"celsius": {"redactedByProducer": {"sha256": "<same hex>"}}}]
//! }
//! ```
//!
//! `sha256` is the producer's commitment to the original value (by convention
//! SHA-256 of its canonical JSON bytes). The verifier cannot open it: it only
//! checks that the marker and the descriptor agree, and it reports the field
//! as redacted by the producer, never as verified content.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Object key of a hash-only field marker.
pub const REDACTED_MARKER: &str = "redactedByProducer";

/// One field the producer exported hash-only.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RedactionField {
    /// Dot path into the payload, with optional array indices
    /// (`cook.name`, `readings[0].celsius`).
    pub path: String,
    /// The producer's hash commitment to the original value, lowercase hex.
    pub sha256: String,
    /// Why the field was redacted; optional and never trusted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// What a producer redacted from the payload.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RedactionDescriptor {
    /// The redacted fields, in export order.
    #[serde(default)]
    pub fields: Vec<RedactionField>,
}

/// What a payload value is with respect to redaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Redacted<'a> {
    /// The value is ordinary content.
    None,
    /// The value is a well-formed hash-only marker with this commitment.
    Marker(&'a str),
    /// The value looks like a marker but carries no readable `sha256`.
    MalformedMarker,
}

/// Classifies `value` as a hash-only marker or ordinary content.
#[must_use]
pub fn marker_of(value: &Value) -> Redacted<'_> {
    let Some(object) = value.as_object() else {
        return Redacted::None;
    };
    let Some(inner) = object.get(REDACTED_MARKER) else {
        return Redacted::None;
    };
    if object.len() != 1 {
        return Redacted::MalformedMarker;
    }
    match inner
        .as_object()
        .and_then(|inner| inner.get("sha256"))
        .and_then(Value::as_str)
    {
        Some(sha256) if inner.as_object().is_some_and(|inner| inner.len() == 1) => {
            Redacted::Marker(sha256)
        }
        _ => Redacted::MalformedMarker,
    }
}

/// Why a redaction path cannot be read.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum PathError {
    /// The path is empty.
    #[error("the redaction path is empty")]
    Empty,
    /// A dot-separated segment is empty (`a..b`, `.a`, `a.`).
    #[error("the redaction path has an empty segment")]
    EmptySegment,
    /// A `[` index is not closed.
    #[error("the redaction path has an unclosed index")]
    UnclosedIndex,
    /// An index is not a number.
    #[error("the redaction path index is not a decimal number")]
    InvalidIndex,
    /// Text follows an index or a segment without a dot.
    #[error("the redaction path has trailing characters after an index")]
    TrailingCharacters,
}

/// One step of a parsed path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Segment<'a> {
    Key(&'a str),
    Index(usize),
}

/// Parses a dot path with optional array indices into its steps.
fn segments(path: &str) -> Result<Vec<Segment<'_>>, PathError> {
    if path.is_empty() {
        return Err(PathError::Empty);
    }
    let mut steps = Vec::new();
    for part in path.split('.') {
        if part.is_empty() {
            return Err(PathError::EmptySegment);
        }
        let key_end = part.find('[').unwrap_or(part.len());
        let key = &part[..key_end];
        if key.is_empty() {
            return Err(PathError::EmptySegment);
        }
        steps.push(Segment::Key(key));
        let mut rest = &part[key_end..];
        while !rest.is_empty() {
            let inner = rest
                .strip_prefix('[')
                .ok_or(PathError::TrailingCharacters)?;
            let close = inner.find(']').ok_or(PathError::UnclosedIndex)?;
            let index: usize = inner[..close]
                .parse()
                .map_err(|_| PathError::InvalidIndex)?;
            steps.push(Segment::Index(index));
            rest = &inner[close + 1..];
        }
    }
    Ok(steps)
}

/// Resolves `path` in `root`: `Ok(Some(value))` when it exists, `Ok(None)` when
/// a step is missing, `Err` when the path itself is malformed.
///
/// # Errors
///
/// Returns [`PathError`] for an empty path, an empty segment, an unclosed or
/// non-numeric index, or trailing characters after an index.
pub fn resolve_path<'a>(root: &'a Value, path: &str) -> Result<Option<&'a Value>, PathError> {
    let mut current = root;
    for step in segments(path)? {
        current = match step {
            Segment::Key(key) => match current.get(key) {
                Some(value) => value,
                None => return Ok(None),
            },
            Segment::Index(index) => match current.get(index) {
                Some(value) => value,
                None => return Ok(None),
            },
        };
    }
    Ok(Some(current))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn paths_resolve_objects_and_arrays() {
        let payload =
            json!({"cook": {"name": "Ana"}, "readings": [{"celsius": 71.5}, {"celsius": 72.0}]});
        assert_eq!(
            resolve_path(&payload, "cook.name").expect("path"),
            Some(&json!("Ana"))
        );
        assert_eq!(
            resolve_path(&payload, "readings[1].celsius").expect("path"),
            Some(&json!(72.0))
        );
        assert_eq!(resolve_path(&payload, "cook.age").expect("path"), None);
        assert_eq!(resolve_path(&payload, "readings[2]").expect("path"), None);
    }

    #[test]
    fn malformed_paths_are_typed_errors() {
        let payload = json!({});
        assert_eq!(resolve_path(&payload, ""), Err(PathError::Empty));
        assert_eq!(resolve_path(&payload, "a..b"), Err(PathError::EmptySegment));
        assert_eq!(resolve_path(&payload, ".a"), Err(PathError::EmptySegment));
        assert_eq!(resolve_path(&payload, "a["), Err(PathError::UnclosedIndex));
        assert_eq!(resolve_path(&payload, "a[x]"), Err(PathError::InvalidIndex));
        assert_eq!(
            resolve_path(&payload, "a[0]b"),
            Err(PathError::TrailingCharacters)
        );
    }

    #[test]
    fn markers_are_read_strictly() {
        assert_eq!(marker_of(&json!("Ana")), Redacted::None);
        assert_eq!(marker_of(&json!({"other": 1})), Redacted::None);
        assert_eq!(
            marker_of(&json!({"redactedByProducer": {"sha256": "ab"}})),
            Redacted::Marker("ab")
        );
        assert_eq!(
            marker_of(&json!({"redactedByProducer": {"sha256": "ab"}, "extra": 1})),
            Redacted::MalformedMarker
        );
        assert_eq!(
            marker_of(&json!({"redactedByProducer": {"sha256": 7}})),
            Redacted::MalformedMarker
        );
    }
}
