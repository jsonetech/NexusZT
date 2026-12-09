//! Shared domain types and provenance contracts (`R-01`..`R-16`).

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Epistemic provenance tag (`R-15`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum ProvenanceTag {
    /// Read directly from market feed or broker.
    Measured,
    /// Deterministic output from a tool/algorithm.
    Calculated,
    /// Statistical model output with uncertainty.
    Estimated,
    /// Proxy metric (e.g. tick volume for spot).
    Proxy,
    /// Logical inference from measured data.
    Inferred,
    /// Qualitative agent judgment.
    Judgment,
}

/// Order direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum OrderSide {
    /// Long / Buy.
    Buy,
    /// Short / Sell.
    Sell,
}

/// Immutable market snapshot (`R-12`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MarketSnapshot {
    /// Unique snapshot identifier.
    pub snapshot_id: String,
    /// SHA-256 hash of the underlying market/indicator payload.
    pub data_hash: String,
    /// Age of the latest quote in seconds (`R-03`).
    pub quote_age_s: u64,
    /// Observed spread / baseline spread ratio.
    pub spread_mult: f64,
    /// Symbol this snapshot covers.
    pub symbol: String,
    /// Latest bid price.
    pub bid: f64,
    /// Latest ask price.
    pub ask: f64,
}

/// Broker symbol specification.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SymbolSpec {
    /// Symbol name (e.g. `EURUSD`).
    pub symbol: String,
    /// Minimum lot size (`0.01`).
    pub min_lot: f64,
    /// Maximum lot size (`100.0`).
    pub max_lot: f64,
    /// Pip size (`0.0001` or `0.01`).
    pub pip_size: f64,
    /// Pip value per 1.0 standard lot in account currency.
    pub pip_value_per_lot: f64,
}

/// Current broker account state.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AccountState {
    /// Account balance.
    pub balance: f64,
    /// Account equity.
    pub equity: f64,
    /// Margin level percent (e.g. `500.0`).
    pub margin_level_pct: f64,
    /// Current daily drawdown percent (`>= 0`).
    pub daily_dd_pct: f64,
    /// Current total drawdown percent (`>= 0`).
    pub total_dd_pct: f64,
    /// Current open portfolio heat percent (`>= 0`).
    pub open_heat_pct: f64,
    /// Number of currently open positions.
    pub open_positions: usize,
}

/// Trade plan proposed by `A09` Scenario Builder (`R-07`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TradePlan {
    /// Unique client-generated idempotency key (`R-14`).
    pub client_order_id: String,
    /// Target symbol.
    pub symbol: String,
    /// Direction.
    pub side: OrderSide,
    /// Proposed entry price.
    pub entry_price: f64,
    /// Mandatory stop loss (`R4.2`).
    pub stop_loss: Option<f64>,
    /// Primary take profit.
    pub take_profit: Option<f64>,
    /// Proposed position size in lots.
    pub lots: f64,
    /// Risk percent of equity for this trade.
    pub risk_pct: f64,
    /// Net risk-reward ratio.
    pub rr_net: f64,
    /// Expected value in R.
    pub ev_r: f64,
    /// ICA institutional confluence score (`0.0..=1.0`).
    pub ica_score: f64,
    /// Strategy/agent identifier.
    pub strategy_id: String,
    /// Snapshot ID this plan was derived from (`R-12`).
    pub snapshot_id: String,
}

/// Red-Team Auditor (`A10`) verdict.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AuditVerdict {
    /// Whether all `R-01`..`R-16` checks passed.
    pub passed: bool,
    /// Specific rule violations or warnings.
    pub findings: Vec<String>,
}

/// Risk Manager (`A11`) decision (`R-08`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum RiskDecision {
    /// Plan approved as sized.
    Approved,
    /// Plan approved with reduced lot size.
    Reduced,
    /// Absolute veto (`R-08`).
    Rejected,
}

/// Risk Manager output.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RiskVerdict {
    /// Decision (`APPROVED`, `REDUCED`, `REJECTED`).
    pub decision: RiskDecision,
    /// Approved lot size (`0.0` when `REJECTED`).
    pub approved_lots: f64,
    /// Human-readable reason.
    pub reason: String,
}

/// Validated order forwarded from `A12` Execution to [`crate::TradingPlatform`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OrderRequest {
    /// Unique idempotency key (`R-14`).
    pub client_order_id: String,
    /// Symbol.
    pub symbol: String,
    /// Side.
    pub side: OrderSide,
    /// Lot size.
    pub lots: f64,
    /// Entry price.
    pub price: f64,
    /// Stop loss price.
    pub stop_loss: f64,
    /// Optional take profit price.
    pub take_profit: Option<f64>,
    /// Strategy tag.
    pub comment: String,
}

/// Execution result produced by `A12` (`schemas.md`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExecutionReport {
    /// Idempotency key.
    pub client_order_id: String,
    /// Broker order/ticket ID (or `"SHADOW"` in `L0`).
    pub broker_order_id: String,
    /// Execution mode (`SHADOW`, `ASSISTED`, `LIVE`).
    pub mode: String,
    /// Whether an order was actually sent to the broker.
    pub executed: bool,
    /// Fill price, if filled.
    pub fill_price: Option<f64>,
    /// Status message.
    pub message: String,
}

/// Persisted journal entry (`R-12`, `A13`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct JournalEntry {
    /// Idempotency key.
    pub client_order_id: String,
    /// Snapshot ID.
    pub snapshot_id: String,
    /// Symbol.
    pub symbol: String,
    /// Risk decision.
    pub risk_decision: RiskDecision,
    /// Execution status message.
    pub status: String,
    /// Unix timestamp (seconds).
    pub ts_utc: i64,
}

/// Typed errors produced by `nexus-desk`.
#[derive(Debug, Error)]
pub enum DeskError {
    /// Human kill-switch is active (`R-13`).
    #[error("human kill-switch is active; all order execution is frozen")]
    KillSwitchActive,

    /// Risk Manager vetoed the trade (`R-08`).
    #[error("risk manager rejected trade: {0}")]
    RiskRejected(String),

    /// Duplicate `client_order_id` (`R-14`).
    #[error("duplicate client_order_id {0:?}; idempotency guard blocked re-execution")]
    DuplicateOrder(String),

    /// Broker / MCP adapter failure.
    #[error("trading platform adapter error: {0}")]
    Adapter(String),

    /// SQLite journal or corpus failure.
    #[error("storage error: {0}")]
    Storage(#[from] rusqlite::Error),
}
