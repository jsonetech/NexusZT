//! Auditable, multiplicative conversion decisions.
//!
//! [`ArbiterDecision`] combines six independent sub-factors into a single
//! score in `[0, 1]`. The combination is **multiplicative** (a single weak
//! factor suppresses the whole), and every sub-factor is exposed so the
//! decision is fully auditable. A non-empty [`Blocker`] list forces the score
//! to exactly `0`, and [`ArbiterDecision::should_convert`] applies a threshold.
//!
//! All `f64` arithmetic is sanitized at the boundary: a NaN or infinite factor
//! is treated as `0`, so a decision is always a finite number (never NaN).

/// The six multiplicative sub-factors behind a decision.
///
/// Each factor is a weight in `[0, 1]`; higher means "more in favour of
/// converting this block to TOON".
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ArbiterFactors {
    /// How large the block is (bigger blocks amortize better), in `[0, 1]`.
    pub size: f64,
    /// How uniform/regular the structure is (tabular data compresses best).
    pub uniformity: f64,
    /// A per-provider preference weight in `[0, 1]`.
    pub provider: f64,
    /// Confidence that the value survives a round-trip, in `[0, 1]`.
    pub reliability: f64,
    /// Estimated token-savings ratio in `[0, 1]`.
    pub savings: f64,
    /// Round-trip exactness in `[0, 1]` (`1.0` only when exact).
    pub roundtrip: f64,
}

impl ArbiterFactors {
    /// All factors set to `1.0` (maximally in favour of conversion).
    #[must_use]
    pub const fn all_ones() -> Self {
        Self {
            size: 1.0,
            uniformity: 1.0,
            provider: 1.0,
            reliability: 1.0,
            savings: 1.0,
            roundtrip: 1.0,
        }
    }

    /// The factors as a fixed-order array `[size, uniformity, provider,
    /// reliability, savings, roundtrip]`.
    #[must_use]
    pub fn as_array(self) -> [f64; 6] {
        [
            self.size,
            self.uniformity,
            self.provider,
            self.reliability,
            self.savings,
            self.roundtrip,
        ]
    }

    /// The raw (unsanitized) product of the six factors.
    #[must_use]
    pub fn product(self) -> f64 {
        self.as_array().iter().fold(1.0_f64, |acc, f| acc * *f)
    }
}

/// A condition that forces a decision to "do not convert".
///
/// The enum is [`#[non_exhaustive]`]; the list of blockers on a decision is the
/// audit trail explaining why conversion was suppressed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Blocker {
    /// The block is not a uniform array/object worth compressing.
    NotBeneficial,
    /// The mandatory round-trip did not hold.
    RoundtripFailed,
    /// The block exceeds the input-size budget.
    BlockTooLarge,
    /// The block exceeds the depth budget.
    DepthExceeded,
    /// The detected format cannot be converted to TOON.
    NotConvertibleFormat,
    /// The block is smaller than the configured minimum size.
    BelowSizeThreshold,
}

impl Blocker {
    /// Stable lowercase label for logging and metrics.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NotBeneficial => "not_beneficial",
            Self::RoundtripFailed => "roundtrip_failed",
            Self::BlockTooLarge => "block_too_large",
            Self::DepthExceeded => "depth_exceeded",
            Self::NotConvertibleFormat => "not_convertible_format",
            Self::BelowSizeThreshold => "below_size_threshold",
        }
    }
}

/// An auditable conversion decision.
#[derive(Debug, Clone, PartialEq)]
pub struct ArbiterDecision {
    /// The final score in `[0, 1]`; `0` whenever any blocker is present.
    pub score: f64,
    /// Every sub-factor that fed the score.
    pub factors: ArbiterFactors,
    /// Blockers that forced the score to `0` (empty when conversion is allowed).
    pub blockers: Vec<Blocker>,
}

/// Sanitize a single factor: non-finite becomes `0`, then clamp to `[0, 1]`.
#[must_use]
pub fn sanitize_factor(value: f64) -> f64 {
    if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

impl ArbiterDecision {
    /// Compose a decision from factors and blockers.
    ///
    /// The score is the sanitized product of the factors, or exactly `0` when
    /// `blockers` is non-empty.
    #[must_use]
    pub fn compose(factors: ArbiterFactors, blockers: Vec<Blocker>) -> Self {
        let score = if blockers.is_empty() {
            let mut product = 1.0_f64;
            for factor in factors.as_array() {
                product *= sanitize_factor(factor);
            }
            sanitize_factor(product)
        } else {
            0.0
        };
        Self {
            score,
            factors,
            blockers,
        }
    }

    /// Whether the block should be converted, given a `threshold` in `[0, 1]`.
    ///
    /// Returns `true` only when there are no blockers and the score is at least
    /// the (sanitized) threshold.
    #[must_use]
    pub fn should_convert(&self, threshold: f64) -> bool {
        self.blockers.is_empty() && self.score >= sanitize_factor(threshold)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multiplicative_score_is_the_product() {
        let factors = ArbiterFactors {
            size: 0.5,
            uniformity: 0.8,
            provider: 1.0,
            reliability: 1.0,
            savings: 0.5,
            roundtrip: 1.0,
        };
        let decision = ArbiterDecision::compose(factors, Vec::new());
        // 0.5 * 0.8 * 1 * 1 * 0.5 * 1 = 0.2
        assert!((decision.score - 0.2).abs() < 1e-9);
        assert!(decision.blockers.is_empty());
    }

    #[test]
    fn any_blocker_forces_zero() {
        let decision =
            ArbiterDecision::compose(ArbiterFactors::all_ones(), vec![Blocker::RoundtripFailed]);
        assert_eq!(decision.score, 0.0);
        assert!(!decision.should_convert(0.0));
    }

    #[test]
    fn nan_factor_is_sanitized_to_zero() {
        let factors = ArbiterFactors {
            savings: f64::NAN,
            ..ArbiterFactors::all_ones()
        };
        let decision = ArbiterDecision::compose(factors, Vec::new());
        assert!(decision.score.is_finite());
        assert_eq!(decision.score, 0.0);
    }

    #[test]
    fn threshold_gates_conversion() {
        let factors = ArbiterFactors {
            size: 1.0,
            uniformity: 1.0,
            provider: 1.0,
            reliability: 1.0,
            savings: 0.6,
            roundtrip: 1.0,
        };
        let decision = ArbiterDecision::compose(factors, Vec::new());
        assert!(decision.should_convert(0.5));
        assert!(!decision.should_convert(0.7));
    }

    #[test]
    fn blocker_labels_are_stable() {
        assert_eq!(Blocker::NotBeneficial.as_str(), "not_beneficial");
        assert_eq!(Blocker::BelowSizeThreshold.as_str(), "below_size_threshold");
    }
}
