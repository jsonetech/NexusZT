//! Multi-strategy options modeling, Greeks aggregation, and tastytrade order conversion.

use serde::{Deserialize, Serialize};

use crate::tastytrade::{AmountEffect, TastytradeOrderLeg, TastytradeOrderRequest};

/// Option contract right.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum OptionType {
    /// Call option.
    Call,
    /// Put option.
    Put,
}

/// Option leg order action matching tastytrade strings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OptionAction {
    /// Open long option.
    BuyToOpen,
    /// Open short option.
    SellToOpen,
    /// Close short option.
    BuyToClose,
    /// Close long option.
    SellToClose,
}

impl OptionAction {
    /// Wire string expected by tastytrade.
    #[must_use]
    pub fn as_tastytrade_str(self) -> &'static str {
        match self {
            Self::BuyToOpen => "Buy to Open",
            Self::SellToOpen => "Sell to Open",
            Self::BuyToClose => "Buy to Close",
            Self::SellToClose => "Sell to Close",
        }
    }

    /// Sign multiplier for net Greeks & cashflow (`+1` long, `-1` short).
    #[must_use]
    pub fn position_sign(self) -> f64 {
        match self {
            Self::BuyToOpen | Self::BuyToClose => 1.0,
            Self::SellToOpen | Self::SellToClose => -1.0,
        }
    }
}

/// Supported multi-leg and single-leg options strategies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OptionStrategyKind {
    /// Short put + lower long put (bullish/neutral credit).
    BullPutCreditSpread,
    /// Short call + higher long call (bearish/neutral credit).
    BearCallCreditSpread,
    /// Long call + higher short call (bullish debit).
    BullCallDebitSpread,
    /// Long put + lower short put (bearish debit).
    BearPutDebitSpread,
    /// 4-leg neutral credit spread (bull put + bear call).
    IronCondor,
    /// 4-leg ATM short straddle + OTM wings.
    IronButterfly,
    /// Undefined-risk OTM short put + OTM short call.
    ShortStrangle,
    /// Long ATM call + ATM put (gamma / vol expansion).
    LongStraddle,
    /// Long OTM call + OTM put.
    LongStrangle,
    /// Short front-month + long back-month same strike.
    CalendarSpread,
    /// Short put + bear call spread (no upside risk if credit > call width).
    JadeLizard,
    /// Cash-secured short put.
    CashSecuredPut,
    /// Covered call against 100 shares.
    CoveredCall,
}

impl OptionStrategyKind {
    /// Whether the strategy has strictly bounded maximum loss.
    #[must_use]
    pub fn is_defined_risk(self) -> bool {
        !matches!(self, Self::ShortStrangle)
    }

    /// Whether the strategy is primarily a premium-selling (short vega/theta+) play.
    #[must_use]
    pub fn is_credit_theta_positive(self) -> bool {
        matches!(
            self,
            Self::BullPutCreditSpread
                | Self::BearCallCreditSpread
                | Self::IronCondor
                | Self::IronButterfly
                | Self::ShortStrangle
                | Self::JadeLizard
                | Self::CashSecuredPut
                | Self::CoveredCall
        )
    }
}

/// Single option leg inside a strategy proposal.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OptionLegProposal {
    /// Exact OCC symbol (spaces preserved for tastytrade, e.g. `SPY   260619P00540000`).
    pub symbol: String,
    /// Call or Put.
    pub option_type: OptionType,
    /// Strike price.
    pub strike: f64,
    /// Days to expiration.
    pub dte: i32,
    /// Order action.
    pub action: OptionAction,
    /// Contract quantity.
    pub quantity: u32,
    /// Mid mark price per share.
    pub mid_price: f64,
    /// Position delta per share (`-1.0..=1.0`).
    pub delta: f64,
    /// Gamma per share.
    pub gamma: f64,
    /// Theta per share per day.
    pub theta: f64,
    /// Vega per 1% IV move.
    pub vega: f64,
    /// Implied volatility (%).
    pub iv: f64,
}

/// Complete multi-leg options strategy proposal ready for RiskGate & tastytrade dry-run.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OptionStrategyProposal {
    /// Strategy archetype.
    pub strategy: OptionStrategyKind,
    /// Underlying ticker.
    pub underlying: String,
    /// Strategy legs.
    pub legs: Vec<OptionLegProposal>,
    /// Net limit price per spread/package (always positive).
    pub net_price: f64,
    /// `Credit` or `Debit`.
    pub price_effect: AmountEffect,
    /// Maximum theoretical profit in USD (for 1 package * 100 multiplier).
    pub max_profit_usd: f64,
    /// Maximum theoretical loss in USD (`None` if undefined risk).
    pub max_loss_usd: Option<f64>,
    /// Breakeven underlying price(s).
    pub breakevens: Vec<f64>,
    /// Net position delta (scaled by leg sign & quantity).
    pub net_delta: f64,
    /// Net position gamma.
    pub net_gamma: f64,
    /// Net daily theta (USD/day per package assuming 100 multiplier).
    pub net_theta_usd: f64,
    /// Net vega (USD per 1% IV change).
    pub net_vega_usd: f64,
    /// Estimated net risk-reward ratio (`max_profit / max_loss`).
    pub rr_net: f64,
    /// Expected value in R (`ev_r`).
    pub ev_r: f64,
    /// Institutional confluence score (`0.0..=1.0`).
    pub ica_score: f64,
    /// Implied Volatility Rank (`0..=100`).
    pub iv_rank: f64,
    /// Minimum DTE across legs.
    pub min_dte: i32,
    /// Whether max loss is strictly bounded.
    pub defined_risk: bool,
}

impl OptionStrategyProposal {
    /// Aggregate net Greeks from `legs` (100 shares/contract multiplier).
    #[must_use]
    pub fn compute_net_greeks(legs: &[OptionLegProposal]) -> (f64, f64, f64, f64) {
        let mut delta = 0.0;
        let mut gamma = 0.0;
        let mut theta = 0.0;
        let mut vega = 0.0;
        for leg in legs {
            let mult = leg.action.position_sign() * f64::from(leg.quantity);
            delta += leg.delta * mult;
            gamma += leg.gamma * mult;
            theta += leg.theta * mult * 100.0;
            vega += leg.vega * mult * 100.0;
        }
        (
            (delta * 1000.0).round() / 1000.0,
            (gamma * 1000.0).round() / 1000.0,
            (theta * 100.0).round() / 100.0,
            (vega * 100.0).round() / 100.0,
        )
    }

    /// Convert this proposal into a dasherized [`TastytradeOrderRequest`] for `dry-run` / `orders`.
    #[must_use]
    pub fn to_tastytrade_order(&self, external_identifier: &str) -> TastytradeOrderRequest {
        TastytradeOrderRequest {
            time_in_force: "Day".to_owned(),
            order_type: "Limit".to_owned(),
            price: Some(format!("{:.2}", self.net_price.abs())),
            price_effect: Some(self.price_effect),
            source: Some("nexus-desk".to_owned()),
            external_identifier: external_identifier.to_owned(),
            legs: self
                .legs
                .iter()
                .map(|leg| TastytradeOrderLeg {
                    instrument_type: "Equity Option".to_owned(),
                    symbol: leg.symbol.clone(),
                    quantity: leg.quantity,
                    action: leg.action.as_tastytrade_str().to_owned(),
                })
                .collect(),
        }
    }
}

/// Build an Iron Condor proposal from 4 ordered strikes (`long_put < short_put < short_call < long_call`).
#[must_use]
#[allow(clippy::too_many_arguments)]
pub fn build_iron_condor(
    underlying: &str,
    dte: i32,
    iv_rank: f64,
    long_put: OptionLegProposal,
    short_put: OptionLegProposal,
    short_call: OptionLegProposal,
    long_call: OptionLegProposal,
    ica_score: f64,
) -> OptionStrategyProposal {
    let net_credit =
        (short_put.mid_price + short_call.mid_price - long_put.mid_price - long_call.mid_price)
            .max(0.01);
    let put_width = (short_put.strike - long_put.strike).abs();
    let call_width = (long_call.strike - short_call.strike).abs();
    let wing_width = put_width.max(call_width).max(0.5);
    let max_profit_usd = (net_credit * 100.0 * 100.0).round() / 100.0;
    let max_loss_usd = (((wing_width - net_credit).max(0.01)) * 100.0 * 100.0).round() / 100.0;
    let legs = vec![
        long_put.clone(),
        short_put.clone(),
        short_call.clone(),
        long_call.clone(),
    ];
    let (net_delta, net_gamma, net_theta_usd, net_vega_usd) =
        OptionStrategyProposal::compute_net_greeks(&legs);
    let rr_net = (max_profit_usd / max_loss_usd.max(1.0) * 100.0).round() / 100.0;
    let pop = 0.68_f64;
    let ev_r = ((pop * rr_net - (1.0 - pop)) * 100.0).round() / 100.0;

    OptionStrategyProposal {
        strategy: OptionStrategyKind::IronCondor,
        underlying: underlying.to_owned(),
        legs,
        net_price: (net_credit * 100.0).round() / 100.0,
        price_effect: AmountEffect::Credit,
        max_profit_usd,
        max_loss_usd: Some(max_loss_usd),
        breakevens: vec![
            ((short_put.strike - net_credit) * 100.0).round() / 100.0,
            ((short_call.strike + net_credit) * 100.0).round() / 100.0,
        ],
        net_delta,
        net_gamma,
        net_theta_usd,
        net_vega_usd,
        rr_net,
        ev_r,
        ica_score,
        iv_rank,
        min_dte: dte,
        defined_risk: true,
    }
}

/// Build a vertical credit spread (`BullPutCreditSpread` or `BearCallCreditSpread`).
#[must_use]
pub fn build_vertical_credit_spread(
    strategy: OptionStrategyKind,
    underlying: &str,
    dte: i32,
    iv_rank: f64,
    short_leg: OptionLegProposal,
    long_leg: OptionLegProposal,
    ica_score: f64,
) -> OptionStrategyProposal {
    let net_credit = (short_leg.mid_price - long_leg.mid_price).max(0.01);
    let width = (short_leg.strike - long_leg.strike).abs().max(0.5);
    let max_profit_usd = (net_credit * 100.0 * 100.0).round() / 100.0;
    let max_loss_usd = (((width - net_credit).max(0.01)) * 100.0 * 100.0).round() / 100.0;
    let breakeven = match short_leg.option_type {
        OptionType::Put => short_leg.strike - net_credit,
        OptionType::Call => short_leg.strike + net_credit,
    };
    let legs = vec![short_leg, long_leg];
    let (net_delta, net_gamma, net_theta_usd, net_vega_usd) =
        OptionStrategyProposal::compute_net_greeks(&legs);
    let rr_net = (max_profit_usd / max_loss_usd.max(1.0) * 100.0).round() / 100.0;
    let ev_r = ((0.68 * rr_net - 0.32) * 100.0).round() / 100.0;

    OptionStrategyProposal {
        strategy,
        underlying: underlying.to_owned(),
        legs,
        net_price: (net_credit * 100.0).round() / 100.0,
        price_effect: AmountEffect::Credit,
        max_profit_usd,
        max_loss_usd: Some(max_loss_usd),
        breakevens: vec![(breakeven * 100.0).round() / 100.0],
        net_delta,
        net_gamma,
        net_theta_usd,
        net_vega_usd,
        rr_net,
        ev_r,
        ica_score,
        iv_rank,
        min_dte: dte,
        defined_risk: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn iron_condor_computes_max_loss_and_tastytrade_order() {
        let lp = OptionLegProposal {
            symbol: "SPY   260619P00535000".into(),
            option_type: OptionType::Put,
            strike: 535.0,
            dte: 35,
            action: OptionAction::BuyToOpen,
            quantity: 1,
            mid_price: 0.80,
            delta: -0.10,
            gamma: 0.01,
            theta: -0.04,
            vega: 0.12,
            iv: 22.0,
        };
        let sp = OptionLegProposal {
            symbol: "SPY   260619P00540000".into(),
            option_type: OptionType::Put,
            strike: 540.0,
            dte: 35,
            action: OptionAction::SellToOpen,
            quantity: 1,
            mid_price: 1.55,
            delta: -0.18,
            gamma: 0.02,
            theta: -0.07,
            vega: 0.18,
            iv: 21.0,
        };
        let sc = OptionLegProposal {
            symbol: "SPY   260619C00580000".into(),
            option_type: OptionType::Call,
            strike: 580.0,
            dte: 35,
            action: OptionAction::SellToOpen,
            quantity: 1,
            mid_price: 1.45,
            delta: 0.18,
            gamma: 0.02,
            theta: -0.07,
            vega: 0.17,
            iv: 18.0,
        };
        let lc = OptionLegProposal {
            symbol: "SPY   260619C00585000".into(),
            option_type: OptionType::Call,
            strike: 585.0,
            dte: 35,
            action: OptionAction::BuyToOpen,
            quantity: 1,
            mid_price: 0.70,
            delta: 0.10,
            gamma: 0.01,
            theta: -0.04,
            vega: 0.11,
            iv: 17.5,
        };

        let ic = build_iron_condor("SPY", 35, 55.0, lp, sp, sc, lc, 0.78);
        assert!((ic.net_price - 1.50).abs() < 1e-6);
        assert_eq!(ic.max_profit_usd, 150.0);
        assert_eq!(ic.max_loss_usd, Some(350.0));
        assert!(ic.net_theta_usd > 0.0);
        assert!(ic.net_vega_usd < 0.0);

        let tt = ic.to_tastytrade_order("ic-spy-001");
        assert_eq!(tt.legs.len(), 4);
        assert_eq!(tt.price.as_deref(), Some("1.50"));
        assert_eq!(tt.price_effect, Some(AmountEffect::Credit));
    }
}
