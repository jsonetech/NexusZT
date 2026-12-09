//! Dasherized tastytrade API types (`rust_decimal::Decimal` for all money/quantity fields).

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

/// Cash/price effect direction returned by tastytrade.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AmountEffect {
    /// Net credit received.
    Credit,
    /// Net debit paid.
    Debit,
    /// Neutral / none.
    None,
}

/// Position quantity direction (`quantity` itself is unsigned in tastytrade).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum QuantityDirection {
    /// Long position.
    Long,
    /// Short position.
    Short,
    /// Flat / zero.
    Zero,
}

/// Account metadata inside `GET /customers/me/accounts`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct AccountDetails {
    /// Account number (e.g. `5WV12345`).
    pub account_number: String,
    /// User-defined nickname.
    #[serde(default)]
    pub nickname: Option<String>,
    /// Account type description.
    #[serde(default)]
    pub account_type_name: Option<String>,
    /// `Margin` or `Cash`.
    #[serde(default)]
    pub margin_or_cash: Option<String>,
    /// Whether the account is closed.
    #[serde(default)]
    pub is_closed: bool,
}

/// One entry in `GET /customers/me/accounts` (`data.items`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct CustomerAccountItem {
    /// Account details.
    pub account: AccountDetails,
    /// `owner`, `trade-only`, or `read-only`.
    pub authority_level: String,
}

/// Account balances from `GET /accounts/{account_number}/balances`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct AccountBalances {
    /// Cash balance.
    #[serde(with = "rust_decimal::serde::str")]
    pub cash_balance: Decimal,
    /// Net liquidating value.
    #[serde(with = "rust_decimal::serde::str")]
    pub net_liquidating_value: Decimal,
    /// Equity buying power.
    #[serde(with = "rust_decimal::serde::str")]
    pub equity_buying_power: Decimal,
    /// Derivative (options) buying power.
    #[serde(with = "rust_decimal::serde::str")]
    pub derivative_buying_power: Decimal,
    /// Maintenance margin requirement.
    #[serde(with = "rust_decimal::serde::str")]
    pub maintenance_requirement: Decimal,
    /// Cash available to withdraw.
    #[serde(with = "rust_decimal::serde::str")]
    pub cash_available_to_withdraw: Decimal,
    /// Pending cash.
    #[serde(with = "rust_decimal::serde::str")]
    pub pending_cash: Decimal,
}

/// Open position from `GET /accounts/{account_number}/positions`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct AccountPosition {
    /// Instrument symbol (OCC option symbol or equity ticker).
    pub symbol: String,
    /// `Equity`, `Equity Option`, etc.
    pub instrument_type: String,
    /// Underlying ticker.
    pub underlying_symbol: String,
    /// Unsigned quantity (use `quantity_direction` for side).
    #[serde(with = "rust_decimal::serde::str")]
    pub quantity: Decimal,
    /// `Long`, `Short`, or `Zero`.
    pub quantity_direction: QuantityDirection,
    /// Average open price.
    #[serde(with = "rust_decimal::serde::str")]
    pub average_open_price: Decimal,
    /// Previous close price.
    #[serde(with = "rust_decimal::serde::str")]
    pub close_price: Decimal,
    /// Contract multiplier (typically `100` for equity options).
    #[serde(default)]
    pub multiplier: Option<Decimal>,
    /// Live mark price (present only when `include-marks=true`).
    #[serde(default)]
    pub mark: Option<Decimal>,
}

/// Transaction record from `GET /accounts/{account_number}/transactions`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct AccountTransaction {
    /// Transaction ID.
    pub id: serde_json::Value,
    /// Transaction type.
    #[serde(default)]
    pub transaction_type: Option<String>,
    /// Transaction sub-type.
    #[serde(default)]
    pub transaction_sub_type: Option<String>,
    /// Human description.
    #[serde(default)]
    pub description: Option<String>,
    /// Symbol, if applicable.
    #[serde(default)]
    pub symbol: Option<String>,
    /// Action (`Buy to Open`, `Sell to Open`, etc.).
    #[serde(default)]
    pub action: Option<String>,
    /// Quantity as decimal string.
    #[serde(default)]
    pub quantity: Option<Decimal>,
    /// Execution price as decimal string.
    #[serde(default)]
    pub price: Option<Decimal>,
    /// Gross value as decimal string.
    #[serde(default)]
    pub value: Option<Decimal>,
    /// `Credit`, `Debit`, or `None`.
    #[serde(default)]
    pub value_effect: Option<AmountEffect>,
    /// Net value as decimal string.
    #[serde(default)]
    pub net_value: Option<Decimal>,
    /// `Credit`, `Debit`, or `None`.
    #[serde(default)]
    pub net_value_effect: Option<AmountEffect>,
    /// ISO-8601 execution timestamp.
    #[serde(default)]
    pub executed_at: Option<String>,
    /// Trade date (`YYYY-MM-DD`).
    #[serde(default)]
    pub transaction_date: Option<String>,
}

/// Top-level pagination metadata from tastytrade list responses.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct PaginationMeta {
    /// Page size requested.
    pub per_page: usize,
    /// Zero-based page index.
    pub page_offset: usize,
    /// Item offset.
    pub item_offset: usize,
    /// Total matching items.
    pub total_items: usize,
    /// Total pages.
    pub total_pages: usize,
    /// Count of items in the current response.
    pub current_item_count: usize,
}

/// Query parameters for `GET /accounts/{account_number}/transactions`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TransactionsQuery {
    /// Inclusive start date (`YYYY-MM-DD`).
    pub start_date: Option<String>,
    /// Inclusive end date (`YYYY-MM-DD`).
    pub end_date: Option<String>,
    /// Optional symbol filter.
    pub symbol: Option<String>,
    /// Optional instrument type filter (`Equity`, `Equity Option`, etc.).
    pub instrument_type: Option<String>,
    /// Optional `types[]` filters.
    #[serde(default)]
    pub types: Vec<String>,
    /// `Desc` (default) or `Asc`.
    pub sort: Option<String>,
    /// Page size (defaults to `250`).
    pub per_page: Option<usize>,
}

/// One strike entry inside `GET /option-chains/{symbol}/nested`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct OptionStrike {
    /// Strike price.
    #[serde(with = "rust_decimal::serde::str")]
    pub strike_price: Decimal,
    /// Exact OCC call symbol (spaces preserved).
    pub call: String,
    /// Exact OCC put symbol (spaces preserved).
    pub put: String,
    /// Call streamer symbol, if provided.
    #[serde(default)]
    pub call_streamer_symbol: Option<String>,
    /// Put streamer symbol, if provided.
    #[serde(default)]
    pub put_streamer_symbol: Option<String>,
}

/// One expiration inside `GET /option-chains/{symbol}/nested`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct OptionExpiration {
    /// Expiration date (`YYYY-MM-DD`).
    pub expiration_date: String,
    /// Days to expiration.
    pub days_to_expiration: i32,
    /// Expiration type (`Regular`, `Weekly`, etc.).
    #[serde(default)]
    pub expiration_type: Option<String>,
    /// Strikes available for this expiration.
    #[serde(default)]
    pub strikes: Vec<OptionStrike>,
}

/// Nested option chain returned by `GET /option-chains/{symbol}/nested`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct OptionChainNested {
    /// Underlying symbol.
    pub underlying_symbol: String,
    /// Root symbol.
    #[serde(default)]
    pub root_symbol: Option<String>,
    /// Shares per contract (typically `100`).
    #[serde(default)]
    pub shares_per_contract: Option<u32>,
    /// Expirations with strikes and OCC symbols.
    #[serde(default)]
    pub expirations: Vec<OptionExpiration>,
}

/// Single leg of a tastytrade order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct TastytradeOrderLeg {
    /// `Equity` or `Equity Option`.
    pub instrument_type: String,
    /// Exact ticker or OCC option symbol (spaces preserved).
    pub symbol: String,
    /// Positive integer/decimal quantity.
    pub quantity: u32,
    /// `Buy to Open`, `Sell to Open`, `Buy to Close`, or `Sell to Close`.
    pub action: String,
}

/// Order payload for `POST /accounts/{account_number}/orders[/dry-run]`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct TastytradeOrderRequest {
    /// `Day`, `GTC`, `GTD`, `Ext`, or `IOC`.
    pub time_in_force: String,
    /// `Limit`, `Market`, `Stop`, `Stop Limit`.
    pub order_type: String,
    /// Net limit price across all legs (as decimal string).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price: Option<String>,
    /// `Debit` or `Credit`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price_effect: Option<AmountEffect>,
    /// Application source tag.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// Unique client idempotency identifier (mandatory before dry-run/submit).
    pub external_identifier: String,
    /// Order legs (1 for equity/single option, 2+ for spreads/condors).
    pub legs: Vec<TastytradeOrderLeg>,
}

/// Preflight output from `POST /accounts/{account_number}/orders/dry-run`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct DryRunResult {
    /// Buying power impact returned by tastytrade.
    #[serde(default)]
    pub buying_power_effect: serde_json::Value,
    /// Fee breakdown returned by tastytrade.
    #[serde(default)]
    pub fee_calculation: serde_json::Value,
    /// Any warnings (treated as a hard stop before live routing).
    #[serde(default)]
    pub warnings: Vec<serde_json::Value>,
    /// Raw order echo from tastytrade.
    #[serde(default)]
    pub order: serde_json::Value,
}
