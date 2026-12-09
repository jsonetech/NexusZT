//! Deterministic FX/CFD position sizing (FDIA `position_sizing.py`).

use serde::{Deserialize, Serialize};

use crate::types::{OrderSide, SymbolSpec};

/// Sizing methodology.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SizingMethod {
    /// Fixed percentage of equity at risk.
    FixedRisk,
    /// Fractional Kelly scaling.
    Kelly,
    /// ATR-normalized stop distance.
    Atr,
}

/// Deterministic position sizing output.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PositionSizeResult {
    /// Target symbol.
    pub symbol: String,
    /// Trade direction.
    pub side: OrderSide,
    /// Position size in broker lots.
    pub position_size_lots: f64,
    /// Dollar risk at stop loss.
    pub risk_amount: f64,
    /// Stop loss distance in pips.
    pub stop_distance_pips: f64,
    /// Risk-reward ratio to primary TP, if provided.
    pub risk_reward_ratio: Option<f64>,
    /// Sizing method used.
    pub method: SizingMethod,
}

/// Compute position size in lots clamped to `spec.min_lot..=spec.max_lot`.
#[must_use]
#[allow(clippy::too_many_arguments)]
pub fn calculate_position_size(
    spec: &SymbolSpec,
    side: OrderSide,
    account_equity: f64,
    risk_pct: f64,
    entry_price: f64,
    stop_loss: f64,
    take_profit: Option<f64>,
    method: SizingMethod,
    kelly_fraction: f64,
) -> PositionSizeResult {
    let raw_dist = (entry_price - stop_loss).abs();
    let pip_size = spec.pip_size.max(1e-8);
    let stop_distance_pips = (raw_dist / pip_size).max(0.1);
    let effective_risk_pct = match method {
        SizingMethod::Kelly => (risk_pct * kelly_fraction.clamp(0.05, 1.0)).max(0.05),
        SizingMethod::FixedRisk | SizingMethod::Atr => risk_pct.max(0.0),
    };
    let risk_amount = (account_equity.max(0.0) * effective_risk_pct) / 100.0;
    let denom = stop_distance_pips * spec.pip_value_per_lot.max(0.01);
    let raw_lots = risk_amount / denom;
    let step = spec.min_lot.max(0.01);
    let stepped = ((raw_lots / step) + 1e-9).floor() * step;
    let position_size_lots = stepped.clamp(0.0, spec.max_lot);

    let risk_reward_ratio = take_profit.map(|tp| {
        let reward = (tp - entry_price).abs();
        if raw_dist > 1e-9 {
            ((reward / raw_dist) * 100.0).round() / 100.0
        } else {
            0.0
        }
    });

    PositionSizeResult {
        symbol: spec.symbol.clone(),
        side,
        position_size_lots: (position_size_lots * 100.0).round() / 100.0,
        risk_amount: (risk_amount * 100.0).round() / 100.0,
        stop_distance_pips: (stop_distance_pips * 10.0).round() / 10.0,
        risk_reward_ratio,
        method,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_risk_sizing_computes_exact_lots_and_rr() {
        let spec = SymbolSpec {
            symbol: "EURUSD".into(),
            min_lot: 0.01,
            max_lot: 100.0,
            pip_size: 0.0001,
            pip_value_per_lot: 10.0,
        };
        let res = calculate_position_size(
            &spec,
            OrderSide::Buy,
            10_000.0,
            0.5,
            1.1000,
            1.0950,
            Some(1.1100),
            SizingMethod::FixedRisk,
            0.10,
        );
        // $50 risk / (50 pips * $10/pip) = 0.10 lots; RR = 100 / 50 = 2.0
        assert!((res.position_size_lots - 0.10).abs() < 1e-6);
        assert_eq!(res.risk_reward_ratio, Some(2.0));
    }
}
