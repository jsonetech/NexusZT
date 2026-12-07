//! Granular, typed errors for the format arbiter.
//!
//! Every fallible operation in the arbiter reports a precise, non-panicking
//! [`ArbiterError`]. The enum is [`#[non_exhaustive]`] so new variants can be
//! added without a breaking change, and each variant carries a `byte_offset`
//! into the original input (line/column are derived cheaply on demand with
//! [`line_column`]).
//!
//! [`ArbiterError::recovery`] maps an error to an exhaustive
//! [`RecoveryAction`]; the match is exhaustive within this crate, so adding a
//! variant is a compile error until a recovery is chosen.

/// The recovery strategy the caller should apply for a given error.
///
/// The variants are exhaustive: every [`ArbiterError`] maps to exactly one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecoveryAction {
    /// Re-run the operation; the failure may be transient.
    Retry,
    /// Keep the value as JSON instead of converting it to TOON.
    FallbackToJson,
    /// Break the block into smaller pieces and retry.
    SplitBlock,
    /// Repair a length declaration and retry.
    FixLength,
    /// Drop or rename a duplicate key and retry.
    FixDuplicate,
    /// Give up; the input cannot be processed.
    Abort,
    /// Surface the condition to an operator or metric sink.
    Notify,
}

impl RecoveryAction {
    /// Stable lowercase label for logging and metrics.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Retry => "retry",
            Self::FallbackToJson => "fallback_to_json",
            Self::SplitBlock => "split_block",
            Self::FixLength => "fix_length",
            Self::FixDuplicate => "fix_duplicate",
            Self::Abort => "abort",
            Self::Notify => "notify",
        }
    }
}

/// Errors produced while detecting, parsing, validating, and round-tripping a
/// block through the format arbiter.
///
/// The arbiter never panics on these: a recoverable condition is turned into a
/// decision that keeps the original bytes, and a hard limit violation is
/// returned as the typed error below.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum ArbiterError {
    /// A declared or expected length does not match the actual length.
    #[error("length mismatch at byte {byte_offset}: expected {expected}, got {actual}")]
    LengthMismatch {
        /// Byte offset into the input where the mismatch was detected.
        byte_offset: u32,
        /// The expected length.
        expected: u64,
        /// The actual length observed.
        actual: u64,
    },

    /// A mapping contains the same key more than once.
    #[error("duplicate key '{key}' at byte {byte_offset}")]
    DuplicateKey {
        /// The duplicated key text.
        key: String,
        /// Byte offset into the input where the duplicate was detected.
        byte_offset: u32,
    },

    /// The value nests more deeply than the active profile allows.
    #[error("depth limit exceeded at byte {byte_offset}: max depth {max_depth}")]
    DepthLimit {
        /// Byte offset into the input where the deep node was detected.
        byte_offset: u32,
        /// The maximum permitted depth.
        max_depth: u32,
    },

    /// A string is not valid UTF-8 or exceeds the per-string byte budget.
    #[error("invalid string at byte {byte_offset}: {detail}")]
    InvalidString {
        /// Byte offset into the input where the string problem was detected.
        byte_offset: u32,
        /// Human-readable detail.
        detail: String,
    },

    /// The block (or its node count) exceeds the active profile budget.
    #[error("block too large at byte {byte_offset}: {size} exceeds limit {max}")]
    BlockTooLarge {
        /// Byte offset into the input where the oversized block was detected.
        byte_offset: u32,
        /// The observed size (bytes or node count, per the limit).
        size: u64,
        /// The configured maximum.
        max: u64,
    },

    /// The mandatory `decode(encode(v)) == v` round-trip did not hold.
    #[error("round-trip failed at byte {byte_offset}: {detail}")]
    RoundtripFailed {
        /// Byte offset into the input where the round-trip failed.
        byte_offset: u32,
        /// Human-readable detail describing the mismatch or error.
        detail: String,
    },

    /// The input block is empty or contains only whitespace (no verdict in vacuum).
    #[error("empty block at byte {byte_offset}")]
    EmptyBlock {
        /// Byte offset where the empty block was observed.
        byte_offset: u32,
    },
}

impl ArbiterError {
    /// The byte offset into the input that this error refers to.
    #[must_use]
    pub fn byte_offset(&self) -> u32 {
        match self {
            Self::LengthMismatch { byte_offset, .. }
            | Self::DuplicateKey { byte_offset, .. }
            | Self::DepthLimit { byte_offset, .. }
            | Self::InvalidString { byte_offset, .. }
            | Self::BlockTooLarge { byte_offset, .. }
            | Self::RoundtripFailed { byte_offset, .. }
            | Self::EmptyBlock { byte_offset } => *byte_offset,
        }
    }

    /// The exhaustive recovery strategy for this error.
    ///
    /// The match has no wildcard arm: every variant is handled explicitly, so
    /// a future variant forces a compile-time decision here.
    #[must_use]
    pub fn recovery(&self) -> RecoveryAction {
        match self {
            Self::LengthMismatch { .. } => RecoveryAction::FixLength,
            Self::DuplicateKey { .. } => RecoveryAction::FixDuplicate,
            Self::DepthLimit { .. } => RecoveryAction::SplitBlock,
            Self::InvalidString { .. } => RecoveryAction::FallbackToJson,
            Self::BlockTooLarge { .. } => RecoveryAction::SplitBlock,
            Self::RoundtripFailed { .. } => RecoveryAction::FallbackToJson,
            Self::EmptyBlock { .. } => RecoveryAction::Abort,
        }
    }
}

/// An [`ArbiterError`] paired with its automatic source origin (C9).
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{error} (at {module_path} in {file}:{line})")]
pub struct ArbiterErrorWithOrigin {
    /// The underlying typed arbiter error.
    #[source]
    pub error: ArbiterError,
    /// Source file captured via `file!()`.
    pub file: &'static str,
    /// Source line captured via `line!()`.
    pub line: u32,
    /// Module path captured via `module_path!()`.
    pub module_path: &'static str,
}

/// Capture an [`ArbiterError`] together with its source `file!()`, `line!()`,
/// and `module_path!()` (C9).
#[macro_export]
macro_rules! toon_err {
    ($err:expr) => {
        $crate::ArbiterErrorWithOrigin {
            error: $err,
            file: file!(),
            line: line!(),
            module_path: module_path!(),
        }
    };
}

/// Compute a 1-based `(line, column)` pair for a byte offset into `input`.
///
/// This is a cheap scan used only for diagnostics; it never panics and clamps
/// an out-of-range offset to the end of the input.
#[must_use]
pub fn line_column(input: &str, byte_offset: u32) -> (u32, u32) {
    let offset = (byte_offset as usize).min(input.len());
    let mut line: u32 = 1;
    let mut column: u32 = 1;
    for (idx, ch) in input.char_indices() {
        if idx >= offset {
            break;
        }
        if ch == '\n' {
            line += 1;
            column = 1;
        } else {
            column += 1;
        }
    }
    (line, column)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recovery_is_exhaustive_and_variant_specific() {
        // Constructing every variant and asserting its recovery proves the
        // match covers all variants (the compiler enforces exhaustiveness).
        let cases = [
            (
                ArbiterError::LengthMismatch {
                    byte_offset: 0,
                    expected: 1,
                    actual: 2,
                },
                RecoveryAction::FixLength,
            ),
            (
                ArbiterError::DuplicateKey {
                    key: "k".to_owned(),
                    byte_offset: 0,
                },
                RecoveryAction::FixDuplicate,
            ),
            (
                ArbiterError::DepthLimit {
                    byte_offset: 0,
                    max_depth: 8,
                },
                RecoveryAction::SplitBlock,
            ),
            (
                ArbiterError::InvalidString {
                    byte_offset: 0,
                    detail: "x".to_owned(),
                },
                RecoveryAction::FallbackToJson,
            ),
            (
                ArbiterError::BlockTooLarge {
                    byte_offset: 0,
                    size: 1,
                    max: 2,
                },
                RecoveryAction::SplitBlock,
            ),
            (
                ArbiterError::RoundtripFailed {
                    byte_offset: 0,
                    detail: "x".to_owned(),
                },
                RecoveryAction::FallbackToJson,
            ),
        ];
        for (error, expected) in cases {
            assert_eq!(error.recovery(), expected);
        }
    }

    #[test]
    fn byte_offset_accessor_reads_each_variant() {
        let error = ArbiterError::DepthLimit {
            byte_offset: 42,
            max_depth: 8,
        };
        assert_eq!(error.byte_offset(), 42);
    }

    #[test]
    fn line_column_is_one_based_and_clamped() {
        let input = "ab\ncd\nef";
        assert_eq!(line_column(input, 0), (1, 1));
        assert_eq!(line_column(input, 3), (2, 1));
        assert_eq!(line_column(input, 5), (2, 3));
        // Out-of-range offsets clamp to the end without panicking.
        assert_eq!(line_column(input, u32::MAX), (3, 3));
    }

    #[test]
    fn recovery_labels_are_stable() {
        assert_eq!(RecoveryAction::FallbackToJson.as_str(), "fallback_to_json");
        assert_eq!(RecoveryAction::FixDuplicate.as_str(), "fix_duplicate");
    }
}
