//! G10 currency relative strength ranking (FDIA `currency_ranking.py`).

use serde::{Deserialize, Serialize};

/// Fundamental score components for a single currency (`0.0..=10.0`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CurrencyScore {
    /// Currency code (`USD`, `EUR`, `GBP`, `JPY`, `XAU`, etc.).
    pub currency: String,
    /// Interest rate / policy direction (`0.25` weight).
    pub rate_score: f64,
    /// Growth momentum (`0.20` weight).
    pub growth_score: f64,
    /// Inflation trend (`0.15` weight).
    pub inflation_score: f64,
    /// Capital flow direction (`0.15` weight).
    pub flow_score: f64,
    /// Trade balance (`0.10` weight).
    pub trade_score: f64,
    /// COT positioning sentiment (`0.15` weight).
    pub positioning_score: f64,
    /// Manual/event adjustment.
    #[serde(default)]
    pub custom_adjustments: f64,
}

impl Default for CurrencyScore {
    fn default() -> Self {
        Self {
            currency: "USD".to_owned(),
            rate_score: 5.0,
            growth_score: 5.0,
            inflation_score: 5.0,
            flow_score: 5.0,
            trade_score: 5.0,
            positioning_score: 5.0,
            custom_adjustments: 0.0,
        }
    }
}

impl CurrencyScore {
    /// Compute weighted fundamental score (`0.0..=10.0` + adjustments).
    #[must_use]
    pub fn total(&self) -> f64 {
        let weighted = self.rate_score * 0.25
            + self.growth_score * 0.20
            + self.inflation_score * 0.15
            + self.flow_score * 0.15
            + self.trade_score * 0.10
            + self.positioning_score * 0.15;
        ((weighted + self.custom_adjustments) * 100.0).round() / 100.0
    }

    /// Categorical strength label.
    #[must_use]
    pub fn rank_label(&self) -> &'static str {
        let t = self.total();
        if t >= 7.0 {
            "STRONG"
        } else if t >= 5.5 {
            "MODERATE"
        } else if t >= 4.0 {
            "WEAK"
        } else {
            "VERY_WEAK"
        }
    }
}

/// Ranked currency summary.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CurrencyRank {
    /// Currency code.
    pub currency: String,
    /// Weighted total score.
    pub total_score: f64,
    /// Strength label.
    pub rank_label: String,
}

/// Relative pair bias derived from base vs quote scores.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PairBias {
    /// Pair symbol (e.g. `EURUSD`).
    pub pair: String,
    /// `base_score - quote_score`.
    pub differential: f64,
    /// `BULLISH`, `BEARISH`, or `NEUTRAL`.
    pub bias: String,
}

/// Rank currencies descending by fundamental score.
#[must_use]
pub fn rank_currencies(scores: &[CurrencyScore]) -> Vec<CurrencyRank> {
    let mut ranked: Vec<CurrencyRank> = scores
        .iter()
        .map(|s| CurrencyRank {
            currency: s.currency.clone(),
            total_score: s.total(),
            rank_label: s.rank_label().to_owned(),
        })
        .collect();
    ranked.sort_by(|a, b| {
        b.total_score
            .partial_cmp(&a.total_score)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    ranked
}

/// Compute pair fundamental bias from base and quote [`CurrencyScore`]s.
#[must_use]
pub fn pair_bias(base: &CurrencyScore, quote: &CurrencyScore) -> PairBias {
    let diff = ((base.total() - quote.total()) * 100.0).round() / 100.0;
    let bias = if diff >= 0.75 {
        "BULLISH"
    } else if diff <= -0.75 {
        "BEARISH"
    } else {
        "NEUTRAL"
    };
    PairBias {
        pair: format!("{}{}", base.currency, quote.currency),
        differential: diff,
        bias: bias.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranks_hawkish_currency_above_dovish() {
        let usd = CurrencyScore {
            currency: "USD".into(),
            rate_score: 8.5,
            growth_score: 7.5,
            ..Default::default()
        };
        let jpy = CurrencyScore {
            currency: "JPY".into(),
            rate_score: 2.0,
            growth_score: 4.0,
            ..Default::default()
        };
        let ranked = rank_currencies(&[jpy.clone(), usd.clone()]);
        assert_eq!(ranked[0].currency, "USD");
        assert_eq!(pair_bias(&usd, &jpy).bias, "BULLISH");
    }
}
