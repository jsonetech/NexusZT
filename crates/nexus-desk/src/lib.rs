//! Pure-Rust autonomous trading core unifying HERMES DESK v2.0 (`A00`–`A13`,
//! `R-01`–`R-16`, `L0`–`L4`) and FDIA fundamental/quantitative intelligence.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod adapter;
pub mod cme;
pub mod config;
pub mod engine;
pub mod finra;
pub mod intelligence;
pub mod options;
pub mod risk_gate;
pub mod tastytrade;
pub mod types;

pub use adapter::{McpTradingAdapter, PaperShadowAdapter, TradingPlatform};
pub use cme::{CmeClient, CmeConfig, CmeError, CmeOptionsAnalyticsQuery};
pub use config::{AutonomyLevel, DeskConfig, RiskLimits, RiskProfile};
pub use engine::DeskEngine;
pub use finra::{FinraClient, FinraCompareFilter, FinraConfig, FinraError};
pub use options::{
    build_iron_condor, build_vertical_credit_spread, OptionAction, OptionLegProposal,
    OptionStrategyKind, OptionStrategyProposal, OptionType,
};
pub use risk_gate::{ExecutionPermit, OptionRiskPermit, RiskManager};
pub use tastytrade::{TastytradeClient, TastytradeConfig, TastytradeError};
pub use types::{
    AccountState, AuditVerdict, DeskError, ExecutionReport, JournalEntry, MarketSnapshot,
    OrderRequest, OrderSide, ProvenanceTag, RiskDecision, RiskVerdict, SymbolSpec, TradePlan,
};
