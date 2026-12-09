//! Autonomous Trading Desk & FDIA Fundamental Intelligence routes (`/v1/desk/*`).

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use nexus_desk::intelligence::{
    analyze_options_macro, calculate_position_size, calculate_surprise, check_contrarian,
    pair_bias, rank_currencies, CurrencyScore, OptionsMacroInput, SizingMethod,
};
use nexus_desk::tastytrade::{TastytradeOrderRequest, TransactionsQuery, SANDBOX_BASE_URL};
use nexus_desk::{
    AccountState, AutonomyLevel, CmeOptionsAnalyticsQuery, MarketSnapshot, McpTradingAdapter,
    OptionStrategyProposal, OrderSide, RiskManager, SymbolSpec, TradePlan, TradingPlatform,
};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::cme_sim::{self, CmeSimOrderRequest};
use crate::state::AppState;

/// Request body for `POST /v1/desk/kill-switch`.
#[derive(Debug, Deserialize)]
pub struct KillSwitchRequest {
    /// `true` halts all execution immediately (`R-13`); `false` disarms.
    pub active: bool,
}

/// Request body for `POST /v1/desk/autonomy`.
#[derive(Debug, Deserialize)]
pub struct AutonomyRequest {
    /// Target autonomy level (`L0`..`L4`).
    pub level: AutonomyLevel,
}

/// Macro release input for `POST /v1/desk/intelligence/analyze`.
#[derive(Debug, Deserialize)]
pub struct MacroSurpriseInput {
    /// Country or currency bloc (e.g. `US`, `EU`).
    pub country: String,
    /// Indicator name (e.g. `CPI_YoY`, `Unemployment`).
    pub indicator: String,
    /// Actual released value.
    pub actual: f64,
    /// Consensus forecast.
    pub consensus: f64,
    /// Previous print, if any.
    pub previous: Option<f64>,
    /// Historical standard deviation for z-score normalization.
    pub historical_std: Option<f64>,
}

/// Contrarian crowding input for `POST /v1/desk/intelligence/analyze`.
#[derive(Debug, Deserialize)]
pub struct ContrarianInput {
    /// Signal side (`buy` or `sell`).
    pub direction: OrderSide,
    /// Institutional/COT net long percentage (`0..100`).
    pub crowd_net_long_pct: f64,
    /// Historical percentile (`0..100`).
    pub crowd_percentile: f64,
    /// Retail sentiment percentage (`0..100`).
    pub retail_sentiment_pct: f64,
    /// Whether smart money aligns with the trade.
    #[serde(default)]
    pub smart_money_aligned: bool,
    /// Extreme threshold percentile (defaults to `85.0`).
    #[serde(default = "default_extreme_threshold")]
    pub extreme_threshold: f64,
}

fn default_extreme_threshold() -> f64 {
    85.0
}

/// Position sizing input for `POST /v1/desk/intelligence/analyze`.
#[derive(Debug, Deserialize)]
pub struct SizingInput {
    /// Broker symbol specification.
    pub spec: SymbolSpec,
    /// Trade direction.
    pub side: OrderSide,
    /// Account equity.
    pub account_equity: f64,
    /// Risk percentage (`0.5` = 0.5%).
    pub risk_pct: f64,
    /// Entry price.
    pub entry_price: f64,
    /// Stop-loss price.
    pub stop_loss: f64,
    /// Optional take-profit price.
    pub take_profit: Option<f64>,
    /// Sizing method (`fixed_risk`, `kelly`, `atr`).
    #[serde(default = "default_sizing_method")]
    pub method: SizingMethod,
    /// Fractional Kelly multiplier (`0.05..=1.0`).
    #[serde(default = "default_kelly")]
    pub kelly_fraction: f64,
}

fn default_sizing_method() -> SizingMethod {
    SizingMethod::FixedRisk
}

fn default_kelly() -> f64 {
    0.25
}

/// Request body for `POST /v1/desk/intelligence/analyze`.
#[derive(Debug, Deserialize)]
pub struct IntelligenceAnalyzeRequest {
    /// Target pair (e.g. `EURUSD`, `XAUUSD`).
    pub pair: String,
    /// Currency scores to rank.
    #[serde(default)]
    pub currencies: Vec<CurrencyScore>,
    /// Optional macro release surprise calculation.
    pub macro_release: Option<MacroSurpriseInput>,
    /// Optional contrarian crowding check.
    pub contrarian: Option<ContrarianInput>,
    /// Optional deterministic position sizing.
    pub sizing: Option<SizingInput>,
}

/// Request body for `POST /v1/desk/corpus/ingest`.
#[derive(Debug, Deserialize)]
pub struct CorpusIngestRequest {
    /// Source identifier (`R-16`).
    pub source: String,
    /// Document title.
    pub title: String,
    /// Document body.
    pub body: String,
    /// Canonical source URL (`R-16`).
    pub url: String,
}

/// Request body for `POST /v1/desk/cycle`.
#[derive(Debug, Deserialize)]
pub struct RunCycleRequest {
    /// Fresh market quote snapshot.
    pub snapshot: MarketSnapshot,
    /// Live account state.
    pub account: AccountState,
    /// Proposed trade plan from `A09`.
    pub plan: TradePlan,
    /// Optional HTTP JSON-RPC MCP endpoint for live execution (`L3`/`L4`).
    pub mcp_endpoint: Option<String>,
    /// Optional bearer token for the MCP server.
    pub mcp_token: Option<String>,
}

/// `GET /v1/desk/state` — current Kill-Switch, Autonomy, Risk Config, and Journal.
pub async fn state_handler(State(state): State<AppState>) -> (StatusCode, Json<Value>) {
    let desk = &state.desk;
    let journal = desk.recent_journal(25);
    let corpus_sample = desk.corpus().search("", 50);
    (
        StatusCode::OK,
        Json(json!({
            "kill_switch": desk.is_kill_switch_active(),
            "autonomy_level": desk.autonomy_level(),
            "config": desk.config(),
            "recent_journal": journal,
            "corpus_count": corpus_sample.len(),
        })),
    )
}

/// `POST /v1/desk/kill-switch` — arm or disarm the global human kill-switch (`R-13`).
pub async fn kill_switch_handler(
    State(state): State<AppState>,
    Json(req): Json<KillSwitchRequest>,
) -> (StatusCode, Json<Value>) {
    state.desk.set_kill_switch(req.active);
    (
        StatusCode::OK,
        Json(json!({
            "kill_switch": state.desk.is_kill_switch_active(),
            "autonomy_level": state.desk.autonomy_level(),
        })),
    )
}

/// `POST /v1/desk/autonomy` — switch runtime autonomy (`L0`–`L4`).
pub async fn autonomy_handler(
    State(state): State<AppState>,
    Json(req): Json<AutonomyRequest>,
) -> (StatusCode, Json<Value>) {
    state.desk.set_autonomy_level(req.level);
    (
        StatusCode::OK,
        Json(json!({
            "autonomy_level": state.desk.autonomy_level(),
            "kill_switch": state.desk.is_kill_switch_active(),
        })),
    )
}

/// `POST /v1/desk/intelligence/analyze` — run pure-Rust FDIA analytical pipeline.
pub async fn intelligence_analyze_handler(
    Json(req): Json<IntelligenceAnalyzeRequest>,
) -> (StatusCode, Json<Value>) {
    let ranking = if req.currencies.is_empty() {
        Vec::new()
    } else {
        rank_currencies(&req.currencies)
    };
    let bias = if req.currencies.len() >= 2 {
        let upper = req.pair.trim().to_ascii_uppercase();
        let (base_sym, quote_sym) = if upper.len() >= 6 {
            (&upper[0..3], &upper[3..6])
        } else {
            ("", "")
        };
        let base = req
            .currencies
            .iter()
            .find(|c| c.currency.eq_ignore_ascii_case(base_sym))
            .unwrap_or(&req.currencies[0]);
        let quote = req
            .currencies
            .iter()
            .find(|c| c.currency.eq_ignore_ascii_case(quote_sym))
            .unwrap_or(&req.currencies[1]);
        Some(pair_bias(base, quote))
    } else {
        None
    };
    let macro_surprise = req.macro_release.map(|m| {
        calculate_surprise(
            &m.country,
            &m.indicator,
            m.actual,
            m.consensus,
            m.previous,
            m.historical_std,
        )
    });
    let contrarian = req.contrarian.map(|c| {
        check_contrarian(
            &req.pair,
            c.direction,
            c.crowd_net_long_pct,
            c.crowd_percentile,
            c.retail_sentiment_pct,
            c.smart_money_aligned,
            c.extreme_threshold,
        )
    });
    let sizing = req.sizing.map(|s| {
        calculate_position_size(
            &s.spec,
            s.side,
            s.account_equity,
            s.risk_pct,
            s.entry_price,
            s.stop_loss,
            s.take_profit,
            s.method,
            s.kelly_fraction,
        )
    });

    (
        StatusCode::OK,
        Json(json!({
            "pair": req.pair,
            "ranking": ranking,
            "pair_bias": bias,
            "macro_surprise": macro_surprise,
            "contrarian": contrarian,
            "sizing": sizing,
        })),
    )
}

/// `POST /v1/desk/corpus/ingest` — deduplicated SHA-256 document ingestion (`R-16`).
pub async fn corpus_ingest_handler(
    State(state): State<AppState>,
    Json(req): Json<CorpusIngestRequest>,
) -> (StatusCode, Json<Value>) {
    match state
        .desk
        .corpus()
        .ingest(&req.source, &req.title, &req.body, &req.url)
    {
        Ok(outcome) => (StatusCode::OK, Json(json!(outcome))),
        Err(err) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": { "message": err.to_string(), "type": "corpus_error" } })),
        ),
    }
}

/// `POST /v1/desk/cycle` — execute one deterministic `Audit -> RiskGate -> Execution` cycle.
pub async fn cycle_handler(
    State(state): State<AppState>,
    Json(req): Json<RunCycleRequest>,
) -> (StatusCode, Json<Value>) {
    let mcp = req
        .mcp_endpoint
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .map(|endpoint| McpTradingAdapter::new(endpoint, req.mcp_token.clone()));
    let platform: Option<&dyn TradingPlatform> = mcp.as_ref().map(|m| m as &dyn TradingPlatform);

    match state
        .desk
        .run_cycle(&req.snapshot, &req.account, &req.plan, platform)
        .await
    {
        Ok((verdict, report)) => (
            StatusCode::OK,
            Json(json!({
                "verdict": verdict,
                "report": report,
                "kill_switch": state.desk.is_kill_switch_active(),
                "autonomy_level": state.desk.autonomy_level(),
            })),
        ),
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": { "message": err.to_string(), "type": "desk_cycle_error" } })),
        ),
    }
}

/// Request body for `POST /v1/desk/options/analyze`.
#[derive(Debug, Deserialize)]
pub struct OptionsAnalyzeRequest {
    /// FDIA options-oriented macro & volatility input.
    pub macro_input: OptionsMacroInput,
    /// Optional concrete strategy proposal to validate against `RiskManager`.
    pub proposal: Option<OptionStrategyProposal>,
    /// Optional account state for portfolio heat & drawdown checks.
    pub account: Option<AccountState>,
}

/// `POST /v1/desk/options/analyze` — FDIA options macro + RiskGate evaluation.
pub async fn options_analyze_handler(
    State(state): State<AppState>,
    Json(req): Json<OptionsAnalyzeRequest>,
) -> (StatusCode, Json<Value>) {
    let analysis = analyze_options_macro(&req.macro_input);
    let risk_verdict = req.proposal.as_ref().map(|prop| {
        let acct = req.account.clone().unwrap_or(AccountState {
            balance: 25_000.0,
            equity: 25_000.0,
            margin_level_pct: 500.0,
            daily_dd_pct: 0.0,
            total_dd_pct: 0.0,
            open_heat_pct: 0.0,
            open_positions: 0,
        });
        RiskManager::evaluate_option_strategy(
            &state.desk.config(),
            state.desk.is_kill_switch_active(),
            state.desk.autonomy_level(),
            &acct,
            prop,
        )
        .0
    });
    (
        StatusCode::OK,
        Json(json!({
            "analysis": analysis,
            "risk_verdict": risk_verdict,
        })),
    )
}

/// `GET /v1/desk/tastytrade/status` — reports sandbox/prod mode without exposing secrets.
pub async fn tastytrade_status_handler(State(state): State<AppState>) -> (StatusCode, Json<Value>) {
    match &state.tastytrade {
        Some(tt) => (
            StatusCode::OK,
            Json(json!({
                "configured": true,
                "base_url": tt.base_url(),
                "sandbox": tt.is_sandbox(),
            })),
        ),
        None => (
            StatusCode::OK,
            Json(json!({
                "configured": false,
                "base_url": SANDBOX_BASE_URL,
                "sandbox": true,
                "required_env_vars": ["TASTYTRADE_CLIENT_SECRET", "TASTYTRADE_REFRESH_TOKEN"],
                "optional_env_vars": ["TASTYTRADE_CLIENT_ID", "TASTYTRADE_BASE_URL"],
            })),
        ),
    }
}

fn tastytrade_not_configured() -> (StatusCode, Json<Value>) {
    (
        StatusCode::SERVICE_UNAVAILABLE,
        Json(json!({
            "error": {
                "type": "tastytrade_not_configured",
                "message": "Set TASTYTRADE_CLIENT_SECRET and TASTYTRADE_REFRESH_TOKEN in environment."
            }
        })),
    )
}

/// `GET /v1/desk/tastytrade/accounts`
pub async fn tastytrade_accounts_handler(
    State(state): State<AppState>,
) -> (StatusCode, Json<Value>) {
    let Some(tt) = &state.tastytrade else {
        return tastytrade_not_configured();
    };
    match tt.list_accounts().await {
        Ok(items) => (StatusCode::OK, Json(json!({ "items": items }))),
        Err(err) => (
            StatusCode::BAD_GATEWAY,
            Json(json!({ "error": { "type": "tastytrade_error", "message": err.to_string() } })),
        ),
    }
}

/// `GET /v1/desk/tastytrade/accounts/{account_number}/balances`
pub async fn tastytrade_balances_handler(
    State(state): State<AppState>,
    Path(account_number): Path<String>,
) -> (StatusCode, Json<Value>) {
    let Some(tt) = &state.tastytrade else {
        return tastytrade_not_configured();
    };
    match tt.get_balances(&account_number).await {
        Ok(bal) => (StatusCode::OK, Json(json!(bal))),
        Err(err) => (
            StatusCode::BAD_GATEWAY,
            Json(json!({ "error": { "type": "tastytrade_error", "message": err.to_string() } })),
        ),
    }
}

/// `GET /v1/desk/tastytrade/accounts/{account_number}/positions`
pub async fn tastytrade_positions_handler(
    State(state): State<AppState>,
    Path(account_number): Path<String>,
) -> (StatusCode, Json<Value>) {
    let Some(tt) = &state.tastytrade else {
        return tastytrade_not_configured();
    };
    match tt.get_positions(&account_number, true).await {
        Ok(items) => (StatusCode::OK, Json(json!({ "items": items }))),
        Err(err) => (
            StatusCode::BAD_GATEWAY,
            Json(json!({ "error": { "type": "tastytrade_error", "message": err.to_string() } })),
        ),
    }
}

/// `GET /v1/desk/tastytrade/accounts/{account_number}/transactions`
pub async fn tastytrade_transactions_handler(
    State(state): State<AppState>,
    Path(account_number): Path<String>,
    Query(query): Query<TransactionsQuery>,
) -> (StatusCode, Json<Value>) {
    let Some(tt) = &state.tastytrade else {
        return tastytrade_not_configured();
    };
    match tt.list_transactions(&account_number, &query).await {
        Ok(items) => (StatusCode::OK, Json(json!({ "items": items }))),
        Err(err) => (
            StatusCode::BAD_GATEWAY,
            Json(json!({ "error": { "type": "tastytrade_error", "message": err.to_string() } })),
        ),
    }
}

/// `GET /v1/desk/tastytrade/option-chains/{symbol}`
pub async fn tastytrade_option_chain_handler(
    State(state): State<AppState>,
    Path(symbol): Path<String>,
) -> (StatusCode, Json<Value>) {
    let Some(tt) = &state.tastytrade else {
        return tastytrade_not_configured();
    };
    match tt.get_option_chain_nested(&symbol).await {
        Ok(chain) => (StatusCode::OK, Json(json!(chain))),
        Err(err) => (
            StatusCode::BAD_GATEWAY,
            Json(json!({ "error": { "type": "tastytrade_error", "message": err.to_string() } })),
        ),
    }
}

/// Request body for `POST /v1/desk/tastytrade/orders/dry-run`.
#[derive(Debug, Deserialize)]
pub struct TastytradeDryRunRequest {
    /// Target account number.
    pub account_number: String,
    /// Order payload (external-identifier auto-generated if empty).
    pub order: TastytradeOrderRequest,
}

/// `POST /v1/desk/tastytrade/orders/dry-run`
pub async fn tastytrade_dry_run_handler(
    State(state): State<AppState>,
    Json(mut req): Json<TastytradeDryRunRequest>,
) -> (StatusCode, Json<Value>) {
    let Some(tt) = &state.tastytrade else {
        return tastytrade_not_configured();
    };
    if req.order.external_identifier.trim().is_empty() {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        req.order.external_identifier = format!("nexus-{nanos}");
    }
    match tt.dry_run_order(&req.account_number, &req.order).await {
        Ok(dry) => {
            let has_warnings = !dry.warnings.is_empty();
            (
                StatusCode::OK,
                Json(json!({
                    "external_identifier": req.order.external_identifier,
                    "has_warnings": has_warnings,
                    "dry_run": dry,
                })),
            )
        }
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(
                json!({ "error": { "type": "tastytrade_dry_run_error", "message": err.to_string() } }),
            ),
        ),
    }
}

/// Request body for `POST /v1/desk/tastytrade/orders`.
#[derive(Debug, Deserialize)]
pub struct TastytradeSubmitOrderRequest {
    /// Target account number.
    pub account_number: String,
    /// Must be `true` after human inspection of dry-run output.
    pub dry_run_verified: bool,
    /// Explicit human confirmation phrase (must include `"CONFIRM"`).
    pub confirm_text: String,
    /// Exact order payload from dry-run.
    pub order: TastytradeOrderRequest,
}

/// `POST /v1/desk/tastytrade/orders` — gated behind Kill-Switch, dry-run, and explicit confirmation.
pub async fn tastytrade_submit_order_handler(
    State(state): State<AppState>,
    Json(req): Json<TastytradeSubmitOrderRequest>,
) -> (StatusCode, Json<Value>) {
    if state.desk.is_kill_switch_active() {
        return (
            StatusCode::FORBIDDEN,
            Json(
                json!({ "error": { "type": "kill_switch_active", "message": "R-13: human kill-switch is active" } }),
            ),
        );
    }
    if !req.dry_run_verified || !req.confirm_text.to_ascii_uppercase().contains("CONFIRM") {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({
                "error": {
                    "type": "confirmation_required",
                    "message": "dry_run_verified=true and confirm_text containing CONFIRM are required"
                }
            })),
        );
    }
    let Some(tt) = &state.tastytrade else {
        return tastytrade_not_configured();
    };
    match tt.submit_order(&req.account_number, &req.order).await {
        Ok(resp) => (StatusCode::OK, Json(resp)),
        Err(err) => (
            StatusCode::BAD_GATEWAY,
            Json(
                json!({ "error": { "type": "tastytrade_order_error", "message": err.to_string() } }),
            ),
        ),
    }
}

/// `GET /v1/desk/finra/status`
pub async fn finra_status_handler(State(state): State<AppState>) -> (StatusCode, Json<Value>) {
    match &state.finra {
        Some(_) => (StatusCode::OK, Json(json!({ "configured": true }))),
        None => (
            StatusCode::OK,
            Json(json!({
                "configured": false,
                "required_env_vars": ["FINRA_CLIENT_ID", "FINRA_CLIENT_SECRET"],
            })),
        ),
    }
}

/// Request body for `POST /v1/desk/finra/query`.
#[derive(Debug, Deserialize)]
pub struct FinraQueryRequest {
    /// Dataset shortcut: `short_interest`, `reg_sho_daily`, or `otc_weekly`.
    pub dataset: String,
    /// Ticker symbol (e.g. `SPY`).
    pub symbol: String,
    /// Max rows (defaults to `20`).
    #[serde(default = "default_finra_limit")]
    pub limit: usize,
}

fn default_finra_limit() -> usize {
    20
}

/// `POST /v1/desk/finra/query`
pub async fn finra_query_handler(
    State(state): State<AppState>,
    Json(req): Json<FinraQueryRequest>,
) -> (StatusCode, Json<Value>) {
    let Some(finra) = &state.finra else {
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({
                "error": {
                    "type": "finra_not_configured",
                    "message": "Set FINRA_CLIENT_ID and FINRA_CLIENT_SECRET in environment."
                }
            })),
        );
    };
    let res = match req.dataset.as_str() {
        "short_interest" => finra.fetch_short_interest(&req.symbol, req.limit).await,
        "reg_sho_daily" => finra.fetch_reg_sho_daily(&req.symbol, req.limit).await,
        "otc_weekly" => finra.fetch_otc_weekly(&req.symbol, req.limit).await,
        other => {
            return (
                StatusCode::BAD_REQUEST,
                Json(
                    json!({ "error": { "type": "invalid_dataset", "message": format!("Unsupported FINRA dataset: {other}") } }),
                ),
            );
        }
    };
    match res {
        Ok(rows) => (StatusCode::OK, Json(json!({ "items": rows }))),
        Err(err) => (
            StatusCode::BAD_GATEWAY,
            Json(json!({ "error": { "type": "finra_error", "message": err.to_string() } })),
        ),
    }
}

/// `GET /v1/desk/cme/status`
pub async fn cme_status_handler(State(state): State<AppState>) -> (StatusCode, Json<Value>) {
    match &state.cme {
        Some(cme) => (
            StatusCode::OK,
            Json(json!({ "configured": true, "base_url": cme.base_url() })),
        ),
        None => (
            StatusCode::OK,
            Json(json!({
                "configured": false,
                "required_env_vars": ["CME_CLIENT_ID", "CME_CLIENT_SECRET"],
                "optional_env_vars": ["CME_API_BASE_URL", "CME_TOKEN_URL"],
            })),
        ),
    }
}

fn cme_not_configured() -> (StatusCode, Json<Value>) {
    (
        StatusCode::SERVICE_UNAVAILABLE,
        Json(json!({
            "error": {
                "type": "cme_not_configured",
                "message": "Set CME_CLIENT_ID and CME_CLIENT_SECRET in environment."
            }
        })),
    )
}

/// `POST /v1/desk/cme/options-analytics`
pub async fn cme_options_analytics_handler(
    State(state): State<AppState>,
    Json(query): Json<CmeOptionsAnalyticsQuery>,
) -> (StatusCode, Json<Value>) {
    let Some(cme) = &state.cme else {
        return cme_not_configured();
    };
    match cme.get_options_analytics(&query).await {
        Ok(val) => (StatusCode::OK, Json(val)),
        Err(err) => (
            StatusCode::BAD_GATEWAY,
            Json(json!({ "error": { "type": "cme_error", "message": err.to_string() } })),
        ),
    }
}

/// `GET /v1/desk/cme/option-series/{product_code}`
pub async fn cme_option_series_handler(
    State(state): State<AppState>,
    Path(product_code): Path<String>,
) -> (StatusCode, Json<Value>) {
    let Some(cme) = &state.cme else {
        return cme_not_configured();
    };
    match cme.get_option_series(&product_code).await {
        Ok(val) => (StatusCode::OK, Json(val)),
        Err(err) => (
            StatusCode::BAD_GATEWAY,
            Json(json!({ "error": { "type": "cme_error", "message": err.to_string() } })),
        ),
    }
}

/// `GET /v1/desk/cme/trading-hours/{exchange}`
pub async fn cme_trading_hours_handler(
    State(state): State<AppState>,
    Path(exchange): Path<String>,
) -> (StatusCode, Json<Value>) {
    let Some(cme) = &state.cme else {
        return cme_not_configured();
    };
    match cme.get_trading_hours(&exchange).await {
        Ok(val) => (StatusCode::OK, Json(val)),
        Err(err) => (
            StatusCode::BAD_GATEWAY,
            Json(json!({ "error": { "type": "cme_error", "message": err.to_string() } })),
        ),
    }
}

/// Optional trade-date query for CME Settlements & Volume/OI.
#[derive(Debug, Deserialize, Default)]
pub struct CmeTradeDateQuery {
    /// Optional `YYYY-MM-DD` trade date.
    pub trade_date: Option<String>,
}

/// `GET /v1/desk/cme/settlements/{product_code}`
pub async fn cme_settlements_handler(
    State(state): State<AppState>,
    Path(product_code): Path<String>,
    Query(q): Query<CmeTradeDateQuery>,
) -> (StatusCode, Json<Value>) {
    let Some(cme) = &state.cme else {
        return cme_not_configured();
    };
    match cme
        .get_settlements(&product_code, q.trade_date.as_deref())
        .await
    {
        Ok(val) => (StatusCode::OK, Json(val)),
        Err(err) => (
            StatusCode::BAD_GATEWAY,
            Json(json!({ "error": { "type": "cme_error", "message": err.to_string() } })),
        ),
    }
}

/// `GET /v1/desk/cme/volume-oi/{product_code}`
pub async fn cme_volume_oi_handler(
    State(state): State<AppState>,
    Path(product_code): Path<String>,
    Query(q): Query<CmeTradeDateQuery>,
) -> (StatusCode, Json<Value>) {
    let Some(cme) = &state.cme else {
        return cme_not_configured();
    };
    match cme
        .get_volume_open_interest(&product_code, q.trade_date.as_deref())
        .await
    {
        Ok(val) => (StatusCode::OK, Json(val)),
        Err(err) => (
            StatusCode::BAD_GATEWAY,
            Json(json!({ "error": { "type": "cme_error", "message": err.to_string() } })),
        ),
    }
}

/// Optional CDP URL payload for CME Trading Simulator endpoints.
#[derive(Debug, Deserialize, Default)]
pub struct CmeSimCdpRequest {
    /// Chrome DevTools Protocol URL (defaults to `http://127.0.0.1:9222`).
    pub cdp_url: Option<String>,
}

fn cme_sim_err(err: cme_sim::CmeSimError) -> (StatusCode, Json<Value>) {
    (
        StatusCode::BAD_GATEWAY,
        Json(json!({ "error": { "type": "cme_sim_cdp_error", "message": err.to_string() } })),
    )
}

/// `POST /v1/desk/cme-sim/summary`
pub async fn cme_sim_summary_handler(
    Json(req): Json<CmeSimCdpRequest>,
) -> (StatusCode, Json<Value>) {
    match cme_sim::get_account_summary(req.cdp_url.as_deref()).await {
        Ok(val) => (StatusCode::OK, Json(val)),
        Err(err) => cme_sim_err(err),
    }
}

/// `POST /v1/desk/cme-sim/positions`
pub async fn cme_sim_positions_handler(
    Json(req): Json<CmeSimCdpRequest>,
) -> (StatusCode, Json<Value>) {
    match cme_sim::list_positions(req.cdp_url.as_deref()).await {
        Ok(val) => (StatusCode::OK, Json(val)),
        Err(err) => cme_sim_err(err),
    }
}

/// `POST /v1/desk/cme-sim/orders`
pub async fn cme_sim_orders_handler(
    Json(req): Json<CmeSimCdpRequest>,
) -> (StatusCode, Json<Value>) {
    match cme_sim::list_orders(req.cdp_url.as_deref()).await {
        Ok(val) => (StatusCode::OK, Json(val)),
        Err(err) => cme_sim_err(err),
    }
}

/// `POST /v1/desk/cme-sim/options-grid`
pub async fn cme_sim_options_grid_handler(
    Json(req): Json<CmeSimCdpRequest>,
) -> (StatusCode, Json<Value>) {
    match cme_sim::read_options_grid(req.cdp_url.as_deref()).await {
        Ok(val) => (StatusCode::OK, Json(val)),
        Err(err) => cme_sim_err(err),
    }
}

/// `POST /v1/desk/cme-sim/trade` — respects Kill-Switch (`R-13`) and `L0` shadow mode.
pub async fn cme_sim_trade_handler(
    State(state): State<AppState>,
    Json(req): Json<CmeSimOrderRequest>,
) -> (StatusCode, Json<Value>) {
    if state.desk.is_kill_switch_active() {
        return (
            StatusCode::FORBIDDEN,
            Json(
                json!({ "error": { "type": "kill_switch_active", "message": "R-13: human kill-switch is active" } }),
            ),
        );
    }
    let dry_run = state.desk.autonomy_level() == AutonomyLevel::L0;
    match cme_sim::submit_order(&req, dry_run).await {
        Ok(val) => (StatusCode::OK, Json(val)),
        Err(err) => cme_sim_err(err),
    }
}

/// `POST /v1/desk/cme-sim/flatten-all`
pub async fn cme_sim_flatten_handler(
    State(state): State<AppState>,
    Json(req): Json<CmeSimCdpRequest>,
) -> (StatusCode, Json<Value>) {
    if state.desk.is_kill_switch_active() {
        return (
            StatusCode::FORBIDDEN,
            Json(
                json!({ "error": { "type": "kill_switch_active", "message": "R-13: human kill-switch is active" } }),
            ),
        );
    }
    match cme_sim::flatten_all(req.cdp_url.as_deref()).await {
        Ok(val) => (StatusCode::OK, Json(val)),
        Err(err) => cme_sim_err(err),
    }
}

/// `POST /v1/desk/cme-sim/cancel-all`
pub async fn cme_sim_cancel_handler(
    Json(req): Json<CmeSimCdpRequest>,
) -> (StatusCode, Json<Value>) {
    match cme_sim::cancel_all(req.cdp_url.as_deref()).await {
        Ok(val) => (StatusCode::OK, Json(val)),
        Err(err) => cme_sim_err(err),
    }
}

/// Request body for `POST /v1/desk/cme-sim/run-cycle` (autonomous FDIA -> RiskGate -> CME Sim).
#[derive(Debug, Deserialize)]
pub struct CmeSimRunCycleRequest {
    /// FDIA options-macro input for the target underlying.
    pub macro_input: OptionsMacroInput,
    /// Optional CME Simulator order ticket parameters (derived from bias if omitted).
    pub order: Option<CmeSimOrderRequest>,
    /// Optional CDP URL (defaults to `http://127.0.0.1:9222`).
    pub cdp_url: Option<String>,
}

/// `POST /v1/desk/cme-sim/run-cycle` — runs FDIA analysis, checks Kill-Switch (`R-13`),
/// and executes or shadow-simulates (`L0`) the resulting order on the CME Simulator.
pub async fn cme_sim_run_cycle_handler(
    State(state): State<AppState>,
    Json(req): Json<CmeSimRunCycleRequest>,
) -> (StatusCode, Json<Value>) {
    if state.desk.is_kill_switch_active() {
        return (
            StatusCode::FORBIDDEN,
            Json(
                json!({ "error": { "type": "kill_switch_active", "message": "R-13: human kill-switch is active" } }),
            ),
        );
    }

    let analysis = analyze_options_macro(&req.macro_input);
    let side = match analysis.directional_bias {
        nexus_desk::intelligence::DirectionalBias::Bearish => "SELL",
        _ => "BUY",
    };

    let order_req = req.order.unwrap_or(CmeSimOrderRequest {
        cdp_url: req.cdp_url.clone(),
        instrument_mode: "Futures".to_owned(),
        side: side.to_owned(),
        quantity: 1,
        order_type: "Market".to_owned(),
        time_in_force: "DAY".to_owned(),
        limit_price: None,
        stop_price: None,
        put_call: None,
        strike_price: None,
    });

    let dry_run = state.desk.autonomy_level() == AutonomyLevel::L0;
    match cme_sim::submit_order(&order_req, dry_run).await {
        Ok(sim_result) => (
            StatusCode::OK,
            Json(json!({
                "autonomy_level": state.desk.autonomy_level(),
                "analysis": analysis,
                "execution": sim_result,
            })),
        ),
        Err(err) => cme_sim_err(err),
    }
}
