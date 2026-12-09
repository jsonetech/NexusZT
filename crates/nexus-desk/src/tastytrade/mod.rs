//! First-class tastytrade API client (OAuth2 refresh-token flow, sandbox-first,
//! dasherized JSON, `rust_decimal` money parsing, and mandatory order dry-run).

pub mod client;
pub mod types;

pub use client::{TastytradeClient, TastytradeConfig, TastytradeError, SANDBOX_BASE_URL};
pub use types::{
    AccountBalances, AccountDetails, AccountPosition, AccountTransaction, AmountEffect,
    CustomerAccountItem, DryRunResult, OptionChainNested, OptionExpiration, OptionStrike,
    PaginationMeta, QuantityDirection, TastytradeOrderLeg, TastytradeOrderRequest,
    TransactionsQuery,
};
