//! Economic macro surprise scoring (FDIA `macro_surprise.py`).

use serde::{Deserialize, Serialize};

/// A single economic release surprise vs market consensus.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MacroSurprise {
    /// ISO country/currency code (`US`, `EU`, `GB`, `JP`, etc.).
    pub country: String,
    /// Indicator name (`CPI`, `NFP`, `GDP`, `PMI`, etc.).
    pub indicator: String,
    /// Actual released value.
    pub actual: f64,
    /// Consensus expectation.
    pub consensus: f64,
    /// Optional previous period value.
    pub previous: Option<f64>,
    /// `actual - consensus`.
    pub surprise: f64,
    /// Percentage surprise relative to `|consensus|`.
    pub surprise_pct: f64,
    /// Standardized surprise z-score.
    pub surprise_zscore: f64,
    /// `"positive"`, `"negative"`, or `"in_line"`.
    pub direction: String,
    /// Whether the release is hawkish for the currency.
    pub impact_hawkish: bool,
}

/// Calculate macro surprise and z-score for an economic release.
#[must_use]
pub fn calculate_surprise(
    country: &str,
    indicator: &str,
    actual: f64,
    consensus: f64,
    previous: Option<f64>,
    historical_std: Option<f64>,
) -> MacroSurprise {
    let surprise = actual - consensus;
    let denom = consensus.abs().max(1e-9);
    let surprise_pct = (surprise / denom) * 100.0;
    let std_dev = historical_std
        .filter(|s| *s > 1e-9)
        .unwrap_or_else(|| (consensus.abs() * 0.05).max(1e-6));
    let z = surprise / std_dev;
    let direction = if z.abs() < 0.25 {
        "in_line"
    } else if surprise > 0.0 {
        "positive"
    } else {
        "negative"
    };
    let lower_ind = indicator.to_ascii_lowercase();
    let inverse_hawkish = lower_ind.contains("unemployment") || lower_ind.contains("claims");
    let impact_hawkish = if inverse_hawkish {
        surprise < 0.0
    } else {
        surprise > 0.0
    };

    MacroSurprise {
        country: country.to_owned(),
        indicator: indicator.to_owned(),
        actual,
        consensus,
        previous,
        surprise: (surprise * 10_000.0).round() / 10_000.0,
        surprise_pct: (surprise_pct * 100.0).round() / 100.0,
        surprise_zscore: (z * 100.0).round() / 100.0,
        direction: direction.to_owned(),
        impact_hawkish,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn positive_cpi_surprise_is_hawkish_while_higher_unemployment_is_dovish() {
        let cpi = calculate_surprise("US", "CPI_YoY", 3.4, 3.1, Some(3.1), Some(0.15));
        assert!(cpi.impact_hawkish);
        assert_eq!(cpi.direction, "positive");
        assert!(cpi.surprise_zscore > 1.5);

        let unemp = calculate_surprise("US", "Unemployment_Rate", 4.3, 4.0, Some(4.0), Some(0.1));
        assert!(!unemp.impact_hawkish);
    }
}
