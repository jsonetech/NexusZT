// SPDX-License-Identifier: Apache-2.0
//! Pure statistical functions for NexusZT Eval (`WP2.2`):
//! - Integer basis-point pass rate
//! - 95% Wilson score confidence interval (floor low, ceil high)
//! - Exact one-sided McNemar test

use crate::EvalCoreError;

/// Standard normal 97.5th percentile used for 95% Wilson CI.
pub const WILSON_Z_95: f64 = 1.959_963_984_540_054;

/// Integer basis-point pass rate (`pass * 10_000 / total`).
pub fn pass_rate_bps(pass: u32, total: u32) -> Result<u32, EvalCoreError> {
    if total == 0 {
        return Err(EvalCoreError::InvalidInput(
            "total must be > 0".to_string(),
        ));
    }
    if pass > total {
        return Err(EvalCoreError::InvalidInput(
            "pass cannot exceed total".to_string(),
        ));
    }
    Ok(((u64::from(pass) * 10_000) / u64::from(total)) as u32)
}

/// 95% Wilson score confidence interval in basis points `(low_bps, high_bps)`.
/// Lower bound is floored; upper bound is ceiled; both are clamped to `[0, 10_000]`.
pub fn wilson_ci_bps(pass: u32, total: u32) -> Result<(u32, u32), EvalCoreError> {
    if total == 0 {
        return Err(EvalCoreError::InvalidInput(
            "total must be > 0".to_string(),
        ));
    }
    if pass > total {
        return Err(EvalCoreError::InvalidInput(
            "pass cannot exceed total".to_string(),
        ));
    }
    let n = f64::from(total);
    let p = f64::from(pass) / n;
    let z = WILSON_Z_95;
    let z2 = z * z;
    let denom = 1.0 + z2 / n;
    let center = (p + z2 / (2.0 * n)) / denom;
    let half = (z / denom) * ((p * (1.0 - p) / n) + (z2 / (4.0 * n * n))).sqrt();

    let low = ((center - half).max(0.0) * 10_000.0).floor() as u32;
    let high = ((center + half).min(1.0) * 10_000.0).ceil() as u32;
    Ok((low.min(10_000), high.min(10_000)))
}

/// Exact one-sided McNemar p-value:
/// `p = sum_{i=b..=m} C(m, i) / 2^m` where `m = b + c` discordant pairs.
pub fn mcnemar_one_sided_p(favorable: u32, unfavorable: u32) -> Result<f64, EvalCoreError> {
    let m = favorable
        .checked_add(unfavorable)
        .ok_or_else(|| EvalCoreError::InvalidInput("discordant pair count overflow".to_string()))?;
    if m == 0 {
        return Ok(1.0);
    }
    // Compute in log-space or exact f64 for modest m to prevent overflow.
    let mut sum = 0.0f64;
    for i in favorable..=m {
        sum += binomial_prob_half(m, i);
    }
    Ok(sum.clamp(0.0, 1.0))
}

fn binomial_prob_half(n: u32, k: u32) -> f64 {
    let k = k.min(n - k);
    let mut acc = (f64::from(n)) * -std::f64::consts::LN_2;
    for i in 1..=k {
        acc += f64::from(n - k + i).ln() - f64::from(i).ln();
    }
    acc.exp()
}
