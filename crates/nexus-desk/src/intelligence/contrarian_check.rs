//! Contrarian crowding validation (FDIA `contrarian_check.py`).

use serde::{Deserialize, Serialize};

use crate::types::OrderSide;

/// Result of checking a signal against COT & retail crowd positioning.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ContrarianCheck {
    /// Currency pair.
    pub pair: String,
    /// Signal direction.
    pub direction: OrderSide,
    /// Crowd direction (`LONG`, `SHORT`, `BALANCED`).
    pub crowd_direction: String,
    /// Whether the signal opposes the crowd.
    pub is_contrarian: bool,
    /// Whether positioning is at an extreme (`>= threshold`).
    pub crowd_extreme: bool,
    /// Crowding score (`0.0..=10.0`).
    pub crowding_score: f64,
    /// Recommended adjustment to SSM score.
    pub adjustment_to_ssm: f64,
    /// Recommendation (`CONTRA_SIGNAL`, `WITH_CROWD`, `NEUTRAL`).
    pub recommendation: String,
    /// Diagnostic explanation.
    pub reasoning: String,
}

/// Evaluate crowd positioning vs trade direction.
#[must_use]
pub fn check_contrarian(
    pair: &str,
    direction: OrderSide,
    crowd_net_long_pct: f64,
    crowd_percentile: f64,
    retail_sentiment_pct: f64,
    smart_money_aligned: bool,
    extreme_threshold: f64,
) -> ContrarianCheck {
    let crowd_direction = if crowd_net_long_pct >= 60.0 || retail_sentiment_pct >= 65.0 {
        "LONG"
    } else if crowd_net_long_pct <= 40.0 || retail_sentiment_pct <= 35.0 {
        "SHORT"
    } else {
        "BALANCED"
    };

    let crowd_extreme =
        crowd_percentile >= extreme_threshold || crowd_percentile <= (100.0 - extreme_threshold);
    let signal_str = match direction {
        OrderSide::Buy => "LONG",
        OrderSide::Sell => "SHORT",
    };
    let is_contrarian = crowd_direction != "BALANCED" && crowd_direction != signal_str;
    let crowding_score = ((crowd_percentile - 50.0).abs() / 5.0).clamp(0.0, 10.0);

    let (adjustment_to_ssm, recommendation, reasoning): (f64, &str, &str) =
        if crowd_extreme && is_contrarian {
            let bonus = if smart_money_aligned { 1.25 } else { 0.75 };
            (
                bonus,
                "CONTRA_SIGNAL",
                "Extreme crowd positioning opposes signal; unwind tailwind expected.",
            )
        } else if crowd_extreme && !is_contrarian {
            (
                -1.0,
                "WITH_CROWD",
                "Crowded trade at extreme percentile in same direction; elevated squeeze risk.",
            )
        } else {
            (
                0.0,
                "NEUTRAL",
                "Positioning within normal historical bounds.",
            )
        };

    ContrarianCheck {
        pair: pair.to_owned(),
        direction,
        crowd_direction: crowd_direction.to_owned(),
        is_contrarian,
        crowd_extreme,
        crowding_score: (crowding_score * 100.0).round() / 100.0,
        adjustment_to_ssm: (adjustment_to_ssm * 100.0).round() / 100.0,
        recommendation: recommendation.to_owned(),
        reasoning: reasoning.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extreme_crowded_long_penalizes_long_and_boosts_short() {
        let with_crowd = check_contrarian("EURUSD", OrderSide::Buy, 85.0, 95.0, 82.0, false, 80.0);
        assert_eq!(with_crowd.recommendation, "WITH_CROWD");
        assert!(with_crowd.adjustment_to_ssm < 0.0);

        let contra = check_contrarian("EURUSD", OrderSide::Sell, 85.0, 95.0, 82.0, true, 80.0);
        assert_eq!(contra.recommendation, "CONTRA_SIGNAL");
        assert!(contra.adjustment_to_ssm > 0.0);
    }
}
