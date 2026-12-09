//! Configuration types matching `hermes-desk-skills/_shared/desk_config.yaml`.

use serde::{Deserialize, Serialize};

/// Desk autonomy levels (`L0` shadow/paper up to `L4` full autonomous).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, Default)]
pub enum AutonomyLevel {
    /// Shadow mode: analyzes, scores, and journals, never submits live orders.
    #[default]
    L0,
    /// Assisted: prepares plans for explicit human confirmation.
    L1,
    /// Semi-autonomous: executes approved plans within conservative caps.
    L2,
    /// Autonomous: executes within full risk envelope.
    L3,
    /// Full autonomous desk with automated post-trade adaptation.
    L4,
}

/// Risk profile preset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum RiskProfile {
    /// Conservative institutional preset (`desk_config.yaml` default).
    #[default]
    Conservative,
    /// Institutional balanced preset.
    Institutional,
    /// Aggressive preset.
    Aggressive,
}

/// Hard risk limits enforced deterministically by [`crate::RiskManager`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RiskLimits {
    /// `[min_pct, max_pct]` risk per trade.
    pub risk_pct: [f64; 2],
    /// Maximum daily drawdown percent (`1.5`).
    pub daily_dd_pct: f64,
    /// Maximum total drawdown percent (`5.0`).
    pub total_dd_pct: f64,
    /// Maximum aggregate portfolio heat percent (`2.0`).
    pub heat_max_pct: f64,
    /// Maximum concurrent open positions (`3`).
    pub max_positions: usize,
    /// Fractional Kelly cap (`0.10`).
    pub kelly_fraction: f64,
    /// Minimum net risk-reward ratio (`1.5`).
    pub min_rr_net: f64,
    /// Minimum expected value in R (`0.15`).
    pub min_ev_r: f64,
    /// Minimum free margin level percent (`300.0`).
    pub margin_level_min_pct: f64,
    /// Minimum ICA confluence score (`0.50`).
    pub min_ica_score: f64,
}

impl Default for RiskLimits {
    fn default() -> Self {
        Self {
            risk_pct: [0.25, 0.50],
            daily_dd_pct: 1.5,
            total_dd_pct: 5.0,
            heat_max_pct: 2.0,
            max_positions: 3,
            kelly_fraction: 0.10,
            min_rr_net: 1.5,
            min_ev_r: 0.15,
            margin_level_min_pct: 300.0,
            min_ica_score: 0.50,
        }
    }
}

/// Data freshness thresholds (`R-03`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DataFreshnessConfig {
    /// Maximum age of market quotes in seconds (`3`).
    pub quote_max_age_s: u64,
    /// Maximum feed loss in seconds (`10`).
    pub feed_loss_max_s: u64,
    /// Minimum data coverage (`0.98`).
    pub coverage_min: f64,
}

impl Default for DataFreshnessConfig {
    fn default() -> Self {
        Self {
            quote_max_age_s: 3,
            feed_loss_max_s: 10,
            coverage_min: 0.98,
        }
    }
}

/// Execution constraints.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ExecutionConfig {
    /// Maximum slippage/deviation in points (`30`).
    pub max_dev_pts: u32,
    /// Maximum retries (`3`).
    pub max_retries: u32,
    /// Latency budget in ms (`800`).
    pub latency_budget_ms: u64,
    /// Maximum spread multiplier vs baseline (`2.5`).
    pub spread_mult_max: f64,
}

impl Default for ExecutionConfig {
    fn default() -> Self {
        Self {
            max_dev_pts: 30,
            max_retries: 3,
            latency_budget_ms: 800,
            spread_mult_max: 2.5,
        }
    }
}

/// Top-level HERMES DESK v2.0 configuration.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DeskConfig {
    /// Protocol version.
    pub desk_version: String,
    /// Tradable symbol universe.
    pub universe: Vec<String>,
    /// Active autonomy level (defaults to `L0` shadow).
    pub autonomy_level: AutonomyLevel,
    /// Active risk profile.
    pub risk_profile: RiskProfile,
    /// Hard risk limits.
    pub risk: RiskLimits,
    /// Freshness thresholds.
    pub data: DataFreshnessConfig,
    /// Execution constraints.
    pub execution: ExecutionConfig,
}

impl Default for DeskConfig {
    fn default() -> Self {
        Self {
            desk_version: "2.0.0".to_owned(),
            universe: vec![
                "XAUUSD".to_owned(),
                "EURUSD".to_owned(),
                "GBPUSD".to_owned(),
                "USDJPY".to_owned(),
                "EURGBP".to_owned(),
            ],
            autonomy_level: AutonomyLevel::L0,
            risk_profile: RiskProfile::Conservative,
            risk: RiskLimits::default(),
            data: DataFreshnessConfig::default(),
            execution: ExecutionConfig::default(),
        }
    }
}

impl DeskConfig {
    /// Parse a `desk_config.yaml` string.
    ///
    /// # Errors
    ///
    /// Returns [`serde_yaml::Error`] if the YAML is invalid.
    pub fn from_yaml(yaml: &str) -> Result<Self, serde_yaml::Error> {
        serde_yaml::from_str(yaml)
    }
}
