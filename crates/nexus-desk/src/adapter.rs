//! Platform-agnostic trading adapters (`TradingPlatform` trait, Paper/Shadow,
//! and generic MCP JSON-RPC client for MT5 / cTrader / any broker MCP server).

use std::time::Duration;

use async_trait::async_trait;
use serde_json::{json, Value};

use crate::types::{AccountState, DeskError, ExecutionReport, OrderRequest, SymbolSpec};

/// Platform-agnostic interface matching `hermes-desk-skills/_shared/tool-contracts.md`.
#[async_trait]
pub trait TradingPlatform: Send + Sync {
    /// Fetch broker symbol specification.
    async fn get_symbol_spec(&self, symbol: &str) -> Result<SymbolSpec, DeskError>;

    /// Fetch live account equity, margin, and drawdown state.
    async fn get_account_state(&self) -> Result<AccountState, DeskError>;

    /// Submit a validated order (`A12` Execution only).
    async fn place_order(&self, order: &OrderRequest) -> Result<ExecutionReport, DeskError>;

    /// Close an open position by broker ticket ID.
    async fn close_position(&self, broker_order_id: &str) -> Result<ExecutionReport, DeskError>;
}

/// Deterministic Paper / Shadow simulator (`L0` / `L1` / testing).
#[derive(Debug, Default)]
pub struct PaperShadowAdapter;

#[async_trait]
impl TradingPlatform for PaperShadowAdapter {
    async fn get_symbol_spec(&self, symbol: &str) -> Result<SymbolSpec, DeskError> {
        let pip_size = if symbol.contains("JPY") || symbol.contains("XAU") {
            0.01
        } else {
            0.0001
        };
        Ok(SymbolSpec {
            symbol: symbol.to_owned(),
            min_lot: 0.01,
            max_lot: 100.0,
            pip_size,
            pip_value_per_lot: 10.0,
        })
    }

    async fn get_account_state(&self) -> Result<AccountState, DeskError> {
        Ok(AccountState {
            balance: 10_000.0,
            equity: 10_000.0,
            margin_level_pct: 1000.0,
            daily_dd_pct: 0.0,
            total_dd_pct: 0.0,
            open_heat_pct: 0.0,
            open_positions: 0,
        })
    }

    async fn place_order(&self, order: &OrderRequest) -> Result<ExecutionReport, DeskError> {
        Ok(ExecutionReport {
            client_order_id: order.client_order_id.clone(),
            broker_order_id: format!("PAPER-{}", order.client_order_id),
            mode: "PAPER".to_owned(),
            executed: true,
            fill_price: Some(order.price),
            message: format!(
                "Paper fill {} {} lots @ {}",
                order.symbol, order.lots, order.price
            ),
        })
    }

    async fn close_position(&self, broker_order_id: &str) -> Result<ExecutionReport, DeskError> {
        Ok(ExecutionReport {
            client_order_id: broker_order_id.to_owned(),
            broker_order_id: broker_order_id.to_owned(),
            mode: "PAPER".to_owned(),
            executed: true,
            fill_price: None,
            message: format!("Paper closed {broker_order_id}"),
        })
    }
}

/// Generic HTTP JSON-RPC MCP adapter connecting to MetaTrader 5, cTrader, or
/// any broker exposing an MCP tool server.
#[derive(Debug, Clone)]
pub struct McpTradingAdapter {
    endpoint_url: String,
    bearer_token: Option<String>,
    http: reqwest::Client,
}

impl McpTradingAdapter {
    /// Construct an HTTP MCP adapter pointing at `endpoint_url`.
    #[must_use]
    pub fn new(endpoint_url: impl Into<String>, bearer_token: Option<String>) -> Self {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(15))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());
        Self {
            endpoint_url: endpoint_url.into(),
            bearer_token,
            http,
        }
    }

    async fn call_tool(&self, name: &str, arguments: Value) -> Result<Value, DeskError> {
        let mut req = self.http.post(&self.endpoint_url).json(&json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "tools/call",
            "params": { "name": name, "arguments": arguments }
        }));
        if let Some(tok) = &self.bearer_token {
            req = req.bearer_auth(tok);
        }
        let resp = req
            .send()
            .await
            .map_err(|e| DeskError::Adapter(e.to_string()))?;
        let status = resp.status();
        let body: Value = resp
            .json()
            .await
            .map_err(|e| DeskError::Adapter(e.to_string()))?;
        if !status.is_success() {
            return Err(DeskError::Adapter(format!("MCP HTTP {status}: {body}")));
        }
        if let Some(err) = body.get("error") {
            return Err(DeskError::Adapter(format!("MCP JSON-RPC error: {err}")));
        }
        let text = body
            .pointer("/result/content/0/text")
            .and_then(Value::as_str)
            .unwrap_or("{}");
        serde_json::from_str(text).or_else(|_| Ok(json!({ "raw": text })))
    }
}

#[async_trait]
impl TradingPlatform for McpTradingAdapter {
    async fn get_symbol_spec(&self, symbol: &str) -> Result<SymbolSpec, DeskError> {
        let val = self
            .call_tool("get_symbol_spec", json!({ "symbol": symbol }))
            .await?;
        serde_json::from_value(val).map_err(|e| DeskError::Adapter(e.to_string()))
    }

    async fn get_account_state(&self) -> Result<AccountState, DeskError> {
        let val = self.call_tool("get_account_state", json!({})).await?;
        serde_json::from_value(val).map_err(|e| DeskError::Adapter(e.to_string()))
    }

    async fn place_order(&self, order: &OrderRequest) -> Result<ExecutionReport, DeskError> {
        let val = self
            .call_tool(
                "place_order",
                serde_json::to_value(order).unwrap_or_default(),
            )
            .await?;
        serde_json::from_value(val).map_err(|e| DeskError::Adapter(e.to_string()))
    }

    async fn close_position(&self, broker_order_id: &str) -> Result<ExecutionReport, DeskError> {
        let val = self
            .call_tool(
                "close_position",
                json!({ "broker_order_id": broker_order_id }),
            )
            .await?;
        serde_json::from_value(val).map_err(|e| DeskError::Adapter(e.to_string()))
    }
}
