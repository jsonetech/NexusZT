//! FDIA Options-Oriented Macro, Volatility & Skew Intelligence Engine.
//!
//! Synthesizes IV Rank, Volatility Risk Premium (`IV - RV`), Term Structure,
//! 25-delta Skew, Macro Surprise, Currency Impulse, and Contrarian Crowding
//! into actionable options strategy recommendations.

use serde::{Deserialize, Serialize};

use super::contrarian_check::ContrarianCheck;
use super::currency_ranking::PairBias;
use super::macro_surprise::MacroSurprise;
use crate::options::OptionStrategyKind;

/// Volatility regime classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum VolRegime {
    /// `IVR < 25` — cheap gamma, favor debit/calendar spreads.
    LowVol,
    /// `25 <= IVR < 50` — balanced, directional spreads or iron condors.
    NormalVol,
    /// `50 <= IVR < 75` — rich premium, favor defined-risk credit spreads / IC.
    ElevatedVol,
    /// `IVR >= 75` — crisis vol, tight wings & high VRP capture.
    CrisisVol,
}

/// Volatility term structure shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TermStructure {
    /// `back_iv > front_iv + 0.5` (normal calm market).
    Contango,
    /// Near flat curve.
    Flat,
    /// `front_iv > back_iv + 0.5` (event/stress inversion).
    Backwardation,
}

/// Options directional bias.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DirectionalBias {
    /// Upside bias.
    Bullish,
    /// Downside bias.
    Bearish,
    /// Range-bound / delta-neutral bias.
    Neutral,
}

/// Input payload for [`analyze_options_macro`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OptionsMacroInput {
    /// Underlying symbol (e.g. `SPY`, `QQQ`, `TLT`, `GLD`).
    pub underlying: String,
    /// Current underlying spot price.
    pub spot_price: f64,
    /// Implied Volatility Rank (`0.0..=100.0`).
    pub iv_rank: f64,
    /// Implied Volatility Percentile (`0.0..=100.0`).
    pub iv_percentile: f64,
    /// Front-month (~30 DTE) ATM IV (%).
    pub front_iv: f64,
    /// Back-month (~60 DTE) ATM IV (%).
    pub back_iv: f64,
    /// 20-day realized/historical volatility (%).
    pub realized_vol_20d: f64,
    /// 25-delta Put IV (%).
    pub put_25d_iv: f64,
    /// 25-delta Call IV (%).
    pub call_25d_iv: f64,
    /// Optional latest macro release surprise.
    #[serde(default)]
    pub macro_surprise: Option<MacroSurprise>,
    /// Optional currency/macro pair bias (e.g. `DXY` / `EURUSD`).
    #[serde(default)]
    pub currency_bias: Option<PairBias>,
    /// Optional contrarian crowding check.
    #[serde(default)]
    pub contrarian: Option<ContrarianCheck>,
    /// Days until next major macro/earnings catalyst (FOMC, CPI, Earnings).
    #[serde(default)]
    pub days_to_catalyst: Option<i32>,
}

/// Ranked options strategy recommendation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StrategyRecommendation {
    /// Recommended strategy archetype.
    pub strategy: OptionStrategyKind,
    /// Fit score (`0.0..=10.0`).
    pub fit_score: f64,
    /// Recommended DTE window (`[min_dte, max_dte]`).
    pub target_dte_range: [i32; 2],
    /// Target short/primary delta magnitude.
    pub target_delta: f64,
    /// Concise institutional rationale.
    pub rationale: String,
}

/// Complete FDIA options-macro diagnostic report.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OptionsMacroAnalysis {
    /// Underlying ticker.
    pub underlying: String,
    /// Volatility regime.
    pub vol_regime: VolRegime,
    /// Volatility Risk Premium (`front_iv - realized_vol_20d`).
    pub vrp_spread: f64,
    /// Term structure shape.
    pub term_structure: TermStructure,
    /// 25-delta put-call skew (`put_25d_iv - call_25d_iv`).
    pub skew_25d: f64,
    /// Synthesized directional bias.
    pub directional_bias: DirectionalBias,
    /// Macro + vol conviction score (`0.0..=10.0`).
    pub conviction_score: f64,
    /// Whether an imminent catalyst (`<= 2` days) triggers event-blackout caution.
    pub event_blackout_risk: bool,
    /// Top ranked strategies tailored to current macro + vol conditions.
    pub recommended_strategies: Vec<StrategyRecommendation>,
}

/// Run hyper-detailed FDIA macro & volatility synthesis for options trading.
#[must_use]
pub fn analyze_options_macro(input: &OptionsMacroInput) -> OptionsMacroAnalysis {
    let vol_regime = if input.iv_rank >= 75.0 {
        VolRegime::CrisisVol
    } else if input.iv_rank >= 50.0 {
        VolRegime::ElevatedVol
    } else if input.iv_rank >= 25.0 {
        VolRegime::NormalVol
    } else {
        VolRegime::LowVol
    };

    let vrp_spread = ((input.front_iv - input.realized_vol_20d) * 100.0).round() / 100.0;
    let term_diff = input.back_iv - input.front_iv;
    let term_structure = if term_diff >= 0.5 {
        TermStructure::Contango
    } else if term_diff <= -0.5 {
        TermStructure::Backwardation
    } else {
        TermStructure::Flat
    };
    let skew_25d = ((input.put_25d_iv - input.call_25d_iv) * 100.0).round() / 100.0;

    // Synthesize directional score (-3.0 .. +3.0)
    let mut dir_score = 0.0_f64;
    if let Some(m) = &input.macro_surprise {
        // Hawkish macro surprise tends to pressure duration/equity multiples unless growth-led.
        dir_score += if m.impact_hawkish { -0.8 } else { 0.8 };
    }
    if let Some(cb) = &input.currency_bias {
        if cb.bias == "BULLISH" {
            dir_score += 0.7;
        } else if cb.bias == "BEARISH" {
            dir_score -= 0.7;
        }
    }
    if let Some(c) = &input.contrarian {
        if c.recommendation == "CONTRA_SIGNAL" {
            dir_score += match c.direction {
                crate::types::OrderSide::Buy => 1.0,
                crate::types::OrderSide::Sell => -1.0,
            };
        }
    }

    let directional_bias = if dir_score >= 0.75 {
        DirectionalBias::Bullish
    } else if dir_score <= -0.75 {
        DirectionalBias::Bearish
    } else {
        DirectionalBias::Neutral
    };

    let event_blackout_risk = input.days_to_catalyst.is_some_and(|d| d <= 2);

    let mut recs = Vec::new();
    let rich_premium = input.iv_rank >= 45.0 && vrp_spread > 1.0;

    if rich_premium {
        match directional_bias {
            DirectionalBias::Neutral => {
                recs.push(StrategyRecommendation {
                    strategy: OptionStrategyKind::IronCondor,
                    fit_score: 9.2,
                    target_dte_range: [30, 45],
                    target_delta: 0.16,
                    rationale: format!(
                        "High IVR ({:.1}) with positive VRP ({vrp_spread:+.2}%) and neutral macro bias favors 16-delta Iron Condor.",
                        input.iv_rank
                    ),
                });
                recs.push(StrategyRecommendation {
                    strategy: OptionStrategyKind::IronButterfly,
                    fit_score: 8.1,
                    target_dte_range: [21, 35],
                    target_delta: 0.50,
                    rationale: "Elevated IV and range-bound regime support defined-risk Iron Butterfly theta capture.".to_owned(),
                });
            }
            DirectionalBias::Bullish => {
                recs.push(StrategyRecommendation {
                    strategy: OptionStrategyKind::BullPutCreditSpread,
                    fit_score: 9.0,
                    target_dte_range: [30, 45],
                    target_delta: 0.25,
                    rationale: format!(
                        "Bullish macro/contrarian impulse + steep put skew ({skew_25d:+.2}%) makes Bull Put Credit Spread optimal."
                    ),
                });
                if skew_25d >= 3.0 {
                    recs.push(StrategyRecommendation {
                        strategy: OptionStrategyKind::JadeLizard,
                        fit_score: 8.3,
                        target_dte_range: [30, 45],
                        target_delta: 0.25,
                        rationale: "Rich put skew allows Jade Lizard (zero upside risk when total credit > call spread width).".to_owned(),
                    });
                }
            }
            DirectionalBias::Bearish => {
                recs.push(StrategyRecommendation {
                    strategy: OptionStrategyKind::BearCallCreditSpread,
                    fit_score: 8.9,
                    target_dte_range: [30, 45],
                    target_delta: 0.25,
                    rationale:
                        "Bearish macro catalyst with elevated IVR favors Bear Call Credit Spread."
                            .to_owned(),
                });
            }
        }
    } else {
        // Low / Normal IV: buy convex debit spreads, calendars, or long gamma before catalyst
        if event_blackout_risk && term_structure == TermStructure::Contango {
            recs.push(StrategyRecommendation {
                strategy: OptionStrategyKind::LongStraddle,
                fit_score: 8.5,
                target_dte_range: [14, 30],
                target_delta: 0.50,
                rationale: "Cheap front-month IV ahead of imminent macro catalyst favors long gamma convexity.".to_owned(),
            });
        }
        match directional_bias {
            DirectionalBias::Bullish => recs.push(StrategyRecommendation {
                strategy: OptionStrategyKind::BullCallDebitSpread,
                fit_score: 8.7,
                target_dte_range: [30, 60],
                target_delta: 0.45,
                rationale:
                    "Low IVR favors defined-risk Bull Call Debit Spread to reduce vega drag."
                        .to_owned(),
            }),
            DirectionalBias::Bearish => recs.push(StrategyRecommendation {
                strategy: OptionStrategyKind::BearPutDebitSpread,
                fit_score: 8.7,
                target_dte_range: [30, 60],
                target_delta: 0.45,
                rationale: "Low IVR + bearish macro impulse favors Bear Put Debit Spread."
                    .to_owned(),
            }),
            DirectionalBias::Neutral => recs.push(StrategyRecommendation {
                strategy: OptionStrategyKind::CalendarSpread,
                fit_score: 8.4,
                target_dte_range: [25, 45],
                target_delta: 0.50,
                rationale: "Low IVR in contango favors long-vega ATM Calendar Spread.".to_owned(),
            }),
        }
    }

    recs.sort_by(|a, b| {
        b.fit_score
            .partial_cmp(&a.fit_score)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    recs.truncate(3);

    let base_conviction = 5.0
        + (vrp_spread.abs().min(6.0) * 0.35)
        + (dir_score.abs().min(2.5) * 0.8)
        + if event_blackout_risk { -0.7 } else { 0.4 };
    let conviction_score = (base_conviction.clamp(0.0, 10.0) * 100.0).round() / 100.0;

    OptionsMacroAnalysis {
        underlying: input.underlying.clone(),
        vol_regime,
        vrp_spread,
        term_structure,
        skew_25d,
        directional_bias,
        conviction_score,
        event_blackout_risk,
        recommended_strategies: recs,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intelligence::calculate_surprise;

    #[test]
    fn high_ivr_positive_vrp_recommends_credit_strategies() {
        let out = analyze_options_macro(&OptionsMacroInput {
            underlying: "SPY".into(),
            spot_price: 560.0,
            iv_rank: 68.0,
            iv_percentile: 74.0,
            front_iv: 22.5,
            back_iv: 20.8,
            realized_vol_20d: 14.0,
            put_25d_iv: 25.0,
            call_25d_iv: 18.0,
            macro_surprise: Some(calculate_surprise(
                "US",
                "CPI_YoY",
                2.7,
                3.0,
                Some(3.0),
                Some(0.15),
            )),
            currency_bias: None,
            contrarian: None,
            days_to_catalyst: Some(10),
        });
        assert_eq!(out.vol_regime, VolRegime::ElevatedVol);
        assert_eq!(out.term_structure, TermStructure::Backwardation);
        assert_eq!(out.directional_bias, DirectionalBias::Bullish);
        assert_eq!(
            out.recommended_strategies[0].strategy,
            OptionStrategyKind::BullPutCreditSpread
        );
    }
}
