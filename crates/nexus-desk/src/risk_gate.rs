//! Deterministic Risk Manager (`A11`) and sealed [`ExecutionPermit`] (`R-07`, `R-08`, `R-09`).

use crate::config::{AutonomyLevel, DeskConfig};
use crate::options::OptionStrategyProposal;
use crate::types::{
    AccountState, AuditVerdict, MarketSnapshot, OrderRequest, RiskDecision, RiskVerdict, TradePlan,
};

/// Sealed permit minted only when an [`OptionStrategyProposal`] passes
/// [`RiskManager::evaluate_option_strategy`].
#[derive(Debug, Clone)]
pub struct OptionRiskPermit {
    proposal: OptionStrategyProposal,
    verdict: RiskVerdict,
}

impl OptionRiskPermit {
    /// Approved strategy proposal.
    #[must_use]
    pub fn proposal(&self) -> &OptionStrategyProposal {
        &self.proposal
    }

    /// Risk verdict that authorized this proposal.
    #[must_use]
    pub fn verdict(&self) -> &RiskVerdict {
        &self.verdict
    }
}

/// Unforgeable token minted only by [`RiskManager::evaluate`] when a trade is
/// `Approved` or `Reduced`. `A12` Execution requires this permit to send orders.
#[derive(Debug, Clone)]
pub struct ExecutionPermit {
    order: OrderRequest,
    verdict: RiskVerdict,
}

impl ExecutionPermit {
    /// Validated order ready for `A12` Execution.
    #[must_use]
    pub fn order(&self) -> &OrderRequest {
        &self.order
    }

    /// Risk verdict that authorized this permit.
    #[must_use]
    pub fn verdict(&self) -> &RiskVerdict {
        &self.verdict
    }
}

/// Deterministic Red-Team (`A10`) + Risk Manager (`A11`) gatekeeper.
#[derive(Debug, Default)]
pub struct RiskManager;

impl RiskManager {
    /// Run deterministic `A10` audit checks (`R-01`..`R-16`).
    #[must_use]
    pub fn audit_plan(
        cfg: &DeskConfig,
        snapshot: &MarketSnapshot,
        plan: &TradePlan,
    ) -> AuditVerdict {
        let mut findings = Vec::new();
        if plan.client_order_id.trim().is_empty() {
            findings.push("R-14: missing client_order_id".to_owned());
        }
        if plan.snapshot_id != snapshot.snapshot_id {
            findings.push("R-12: plan snapshot_id does not match market snapshot".to_owned());
        }
        if snapshot.quote_age_s > cfg.data.quote_max_age_s {
            findings.push(format!(
                "R-03: STALE market quote ({}s > {}s)",
                snapshot.quote_age_s, cfg.data.quote_max_age_s
            ));
        }
        if snapshot.spread_mult > cfg.execution.spread_mult_max {
            findings.push(format!(
                "spread multiplier {:.2} exceeds max {:.2}",
                snapshot.spread_mult, cfg.execution.spread_mult_max
            ));
        }
        if plan.stop_loss.is_none() {
            findings.push("R4.2: mandatory stop_loss is missing".to_owned());
        }
        AuditVerdict {
            passed: findings.is_empty(),
            findings,
        }
    }

    /// Evaluate a [`TradePlan`] against hard limits (`R-08`).
    ///
    /// Returns `(RiskVerdict, Some(ExecutionPermit))` only when `APPROVED` or
    /// `REDUCED`. A `REJECTED` verdict never produces a permit.
    #[must_use]
    pub fn evaluate(
        cfg: &DeskConfig,
        kill_switch: bool,
        snapshot: &MarketSnapshot,
        account: &AccountState,
        plan: &TradePlan,
    ) -> (RiskVerdict, Option<ExecutionPermit>) {
        if kill_switch {
            return (
                RiskVerdict {
                    decision: RiskDecision::Rejected,
                    approved_lots: 0.0,
                    reason: "R-13: human kill-switch is active".to_owned(),
                },
                None,
            );
        }

        let audit = Self::audit_plan(cfg, snapshot, plan);
        if !audit.passed {
            return (
                RiskVerdict {
                    decision: RiskDecision::Rejected,
                    approved_lots: 0.0,
                    reason: audit.findings.join("; "),
                },
                None,
            );
        }

        let Some(stop_loss) = plan.stop_loss else {
            return (
                RiskVerdict {
                    decision: RiskDecision::Rejected,
                    approved_lots: 0.0,
                    reason: "R4.2: stop_loss required".to_owned(),
                },
                None,
            );
        };

        if plan.ica_score < cfg.risk.min_ica_score {
            return (
                RiskVerdict {
                    decision: RiskDecision::Rejected,
                    approved_lots: 0.0,
                    reason: format!(
                        "R4.1: ICA score {:.2} < {:.2}",
                        plan.ica_score, cfg.risk.min_ica_score
                    ),
                },
                None,
            );
        }
        if plan.rr_net < cfg.risk.min_rr_net {
            return (
                RiskVerdict {
                    decision: RiskDecision::Rejected,
                    approved_lots: 0.0,
                    reason: format!("R:R net {:.2} < {:.2}", plan.rr_net, cfg.risk.min_rr_net),
                },
                None,
            );
        }
        if plan.ev_r < cfg.risk.min_ev_r {
            return (
                RiskVerdict {
                    decision: RiskDecision::Rejected,
                    approved_lots: 0.0,
                    reason: format!("EV(R) {:.2} < {:.2}", plan.ev_r, cfg.risk.min_ev_r),
                },
                None,
            );
        }
        if account.daily_dd_pct >= cfg.risk.daily_dd_pct {
            return (
                RiskVerdict {
                    decision: RiskDecision::Rejected,
                    approved_lots: 0.0,
                    reason: format!(
                        "daily drawdown {:.2}% >= limit {:.2}%",
                        account.daily_dd_pct, cfg.risk.daily_dd_pct
                    ),
                },
                None,
            );
        }
        if account.total_dd_pct >= cfg.risk.total_dd_pct {
            return (
                RiskVerdict {
                    decision: RiskDecision::Rejected,
                    approved_lots: 0.0,
                    reason: format!(
                        "total drawdown {:.2}% >= limit {:.2}%",
                        account.total_dd_pct, cfg.risk.total_dd_pct
                    ),
                },
                None,
            );
        }
        if account.open_positions >= cfg.risk.max_positions {
            return (
                RiskVerdict {
                    decision: RiskDecision::Rejected,
                    approved_lots: 0.0,
                    reason: format!(
                        "open positions {} >= max {}",
                        account.open_positions, cfg.risk.max_positions
                    ),
                },
                None,
            );
        }
        if account.margin_level_pct < cfg.risk.margin_level_min_pct {
            return (
                RiskVerdict {
                    decision: RiskDecision::Rejected,
                    approved_lots: 0.0,
                    reason: format!(
                        "margin level {:.1}% < min {:.1}%",
                        account.margin_level_pct, cfg.risk.margin_level_min_pct
                    ),
                },
                None,
            );
        }

        let remaining_heat = (cfg.risk.heat_max_pct - account.open_heat_pct).max(0.0);
        if remaining_heat <= 0.0 {
            return (
                RiskVerdict {
                    decision: RiskDecision::Rejected,
                    approved_lots: 0.0,
                    reason: "portfolio heat budget exhausted".to_owned(),
                },
                None,
            );
        }

        let max_risk = cfg.risk.risk_pct[1].min(remaining_heat);
        let (decision, approved_lots, reason) = if plan.risk_pct > max_risk && plan.risk_pct > 0.0 {
            let scale = max_risk / plan.risk_pct;
            let reduced = ((plan.lots * scale) * 100.0).floor() / 100.0;
            if reduced < 0.01 {
                return (
                    RiskVerdict {
                        decision: RiskDecision::Rejected,
                        approved_lots: 0.0,
                        reason: "reduced lot size below 0.01 minimum".to_owned(),
                    },
                    None,
                );
            }
            (
                RiskDecision::Reduced,
                reduced,
                format!("risk capped to {max_risk:.2}% (heat/risk limit)"),
            )
        } else {
            (
                RiskDecision::Approved,
                plan.lots,
                "all risk gates passed".to_owned(),
            )
        };

        let verdict = RiskVerdict {
            decision,
            approved_lots,
            reason,
        };
        let order = OrderRequest {
            client_order_id: plan.client_order_id.clone(),
            symbol: plan.symbol.clone(),
            side: plan.side,
            lots: approved_lots,
            price: plan.entry_price,
            stop_loss,
            take_profit: plan.take_profit,
            comment: format!("hermes:{}:{}", plan.strategy_id, plan.snapshot_id),
        };
        let permit = ExecutionPermit {
            order,
            verdict: verdict.clone(),
        };
        (verdict, Some(permit))
    }

    /// Evaluate a multi-leg [`OptionStrategyProposal`] against options-specific
    /// hard limits (DTE floor, IV Rank floor for credit strategies, undefined-risk
    /// autonomy gate, portfolio drawdown, and max-loss heat cap).
    #[must_use]
    pub fn evaluate_option_strategy(
        cfg: &DeskConfig,
        kill_switch: bool,
        autonomy: AutonomyLevel,
        account: &AccountState,
        proposal: &OptionStrategyProposal,
    ) -> (RiskVerdict, Option<OptionRiskPermit>) {
        let reject = |reason: String| {
            (
                RiskVerdict {
                    decision: RiskDecision::Rejected,
                    approved_lots: 0.0,
                    reason,
                },
                None,
            )
        };

        if kill_switch {
            return reject("R-13: human kill-switch is active".to_owned());
        }
        if proposal.legs.is_empty() {
            return reject("options strategy has zero legs".to_owned());
        }
        if proposal.min_dte < 7 {
            return reject(format!(
                "min_dte {} < 7 DTE floor (0-6 DTE gamma lottery blocked)",
                proposal.min_dte
            ));
        }
        if !proposal.defined_risk && !matches!(autonomy, AutonomyLevel::L3 | AutonomyLevel::L4) {
            return reject(format!(
                "undefined-risk strategy {:?} requires L3/L4 autonomy (current {autonomy:?})",
                proposal.strategy
            ));
        }
        if proposal.strategy.is_credit_theta_positive() && proposal.iv_rank < 25.0 {
            return reject(format!(
                "credit strategy {:?} blocked at low IVR ({:.1} < 25.0)",
                proposal.strategy, proposal.iv_rank
            ));
        }
        if account.daily_dd_pct >= cfg.risk.daily_dd_pct {
            return reject("daily drawdown limit reached".to_owned());
        }
        if account.total_dd_pct >= cfg.risk.total_dd_pct {
            return reject("total drawdown limit reached".to_owned());
        }
        if proposal.ica_score < 0.50 {
            return reject(format!("ICA {:.2} < 0.50", proposal.ica_score));
        }
        if proposal.ev_r < cfg.risk.min_ev_r {
            return reject(format!(
                "EV {:.2}R < min {:.2}R",
                proposal.ev_r, cfg.risk.min_ev_r
            ));
        }

        if let Some(max_loss) = proposal.max_loss_usd {
            let max_allowed_usd =
                (account.equity.max(0.0) * (cfg.risk.heat_max_pct / 100.0)).max(1.0);
            if max_loss > max_allowed_usd {
                return reject(format!(
                    "strategy max loss ${max_loss:.2} exceeds portfolio heat budget ${max_allowed_usd:.2}"
                ));
            }
        }

        let verdict = RiskVerdict {
            decision: RiskDecision::Approved,
            approved_lots: 1.0,
            reason: "all options risk gates passed".to_owned(),
        };
        let permit = OptionRiskPermit {
            proposal: proposal.clone(),
            verdict: verdict.clone(),
        };
        (verdict, Some(permit))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::OrderSide;

    fn sample_snapshot() -> MarketSnapshot {
        MarketSnapshot {
            snapshot_id: "snap-1".into(),
            data_hash: "abc".into(),
            quote_age_s: 1,
            spread_mult: 1.0,
            symbol: "EURUSD".into(),
            bid: 1.1000,
            ask: 1.1002,
        }
    }

    fn sample_account() -> AccountState {
        AccountState {
            balance: 10_000.0,
            equity: 10_000.0,
            margin_level_pct: 500.0,
            daily_dd_pct: 0.2,
            total_dd_pct: 0.5,
            open_heat_pct: 0.5,
            open_positions: 1,
        }
    }

    fn sample_plan() -> TradePlan {
        TradePlan {
            client_order_id: "ord-1".into(),
            symbol: "EURUSD".into(),
            side: OrderSide::Buy,
            entry_price: 1.1002,
            stop_loss: Some(1.0952),
            take_profit: Some(1.1102),
            lots: 0.10,
            risk_pct: 0.50,
            rr_net: 2.0,
            ev_r: 0.30,
            ica_score: 0.72,
            strategy_id: "macro-breakout".into(),
            snapshot_id: "snap-1".into(),
        }
    }

    #[test]
    fn rejects_stale_data_missing_sl_and_active_kill_switch() {
        let cfg = DeskConfig::default();
        let snap = sample_snapshot();
        let acct = sample_account();
        let plan = sample_plan();

        let (v_ks, p_ks) = RiskManager::evaluate(&cfg, true, &snap, &acct, &plan);
        assert_eq!(v_ks.decision, RiskDecision::Rejected);
        assert!(p_ks.is_none());

        let mut stale = snap.clone();
        stale.quote_age_s = 10;
        let (v_stale, p_stale) = RiskManager::evaluate(&cfg, false, &stale, &acct, &plan);
        assert_eq!(v_stale.decision, RiskDecision::Rejected);
        assert!(p_stale.is_none());

        let mut no_sl = plan.clone();
        no_sl.stop_loss = None;
        let (v_sl, p_sl) = RiskManager::evaluate(&cfg, false, &snap, &acct, &no_sl);
        assert_eq!(v_sl.decision, RiskDecision::Rejected);
        assert!(p_sl.is_none());

        let (v_ok, p_ok) = RiskManager::evaluate(&cfg, false, &snap, &acct, &plan);
        assert_eq!(v_ok.decision, RiskDecision::Approved);
        assert!(p_ok.is_some());
    }
}
