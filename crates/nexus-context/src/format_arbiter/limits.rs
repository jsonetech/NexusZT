//! Resource limits for safe parsing and conversion.
//!
//! [`ToonLimits`] bounds how much input the arbiter will accept and how much
//! structure it will walk. Three ready-made profiles are provided:
//!
//! - [`ToonLimits::agent`] — tight budgets for interactive request paths.
//! - [`ToonLimits::desk`] — balanced defaults (used by [`ToonLimits::default`]).
//! - [`ToonLimits::batch`] — loose budgets for offline bulk processing.
//!
//! Every limit is enforced with a typed [`ArbiterError`](crate::ArbiterError);
//! nothing here panics.

/// Resource budgets enforced while validating and converting a block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ToonLimits {
    /// Maximum accepted input size, in bytes.
    pub max_input_bytes: u64,
    /// Maximum nesting depth (matches the toon-format limit of 256 at most).
    pub max_depth: u32,
    /// Maximum number of value nodes (scalars + containers) walked.
    pub max_nodes: u64,
    /// Maximum size of any single string, in bytes.
    pub max_string_bytes: u64,
}

impl ToonLimits {
    /// Tight budgets for interactive, latency-sensitive request paths.
    #[must_use]
    pub const fn agent() -> Self {
        Self {
            max_input_bytes: 64 * 1024,
            max_depth: 32,
            max_nodes: 10_000,
            max_string_bytes: 8 * 1024,
        }
    }

    /// Balanced defaults for general use.
    #[must_use]
    pub const fn desk() -> Self {
        Self {
            max_input_bytes: 256 * 1024,
            max_depth: 64,
            max_nodes: 100_000,
            max_string_bytes: 32 * 1024,
        }
    }

    /// Loose budgets for offline, high-throughput batch processing.
    #[must_use]
    pub const fn batch() -> Self {
        Self {
            max_input_bytes: 4 * 1024 * 1024,
            max_depth: 128,
            max_nodes: 1_000_000,
            max_string_bytes: 256 * 1024,
        }
    }
}

impl Default for ToonLimits {
    fn default() -> Self {
        Self::desk()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profiles_are_ordered_loosest_to_tightest() {
        assert!(ToonLimits::agent().max_input_bytes < ToonLimits::desk().max_input_bytes);
        assert!(ToonLimits::desk().max_input_bytes < ToonLimits::batch().max_input_bytes);
        assert!(ToonLimits::agent().max_depth < ToonLimits::desk().max_depth);
        assert!(ToonLimits::desk().max_depth < ToonLimits::batch().max_depth);
    }

    #[test]
    fn default_is_the_desk_profile() {
        assert_eq!(ToonLimits::default(), ToonLimits::desk());
    }

    #[test]
    fn depth_never_exceeds_the_toon_hard_limit() {
        // toon-format caps nesting at 256; no profile may exceed it.
        assert!(ToonLimits::agent().max_depth <= 256);
        assert!(ToonLimits::desk().max_depth <= 256);
        assert!(ToonLimits::batch().max_depth <= 256);
    }
}
