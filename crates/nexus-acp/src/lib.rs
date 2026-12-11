//! `nexus-acp` — Pure ACP Policy Gate core, SPI ports, v1.1 Ed25519 receipts, and ACP Hub catalog.
//!
//! Contains **zero** NEXUS crate dependencies and **zero** ACP SDK dependencies
//! so `G-LEGAL-PRODUCT` and SPI purity are mechanically verifiable via `cargo tree -p nexus-acp`.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod hub;
pub mod policy;
pub mod receipt;
pub mod spi;

pub use policy::{
    decide, decide_elicitation, decide_with_context, verdict_cache_key, Budget, Decision,
    DecisionContext, Policy, PolicyProfile, Verdict, SPEC_TOOL_KINDS,
};
pub use receipt::{
    build_v1_1, canonical, canonical_strict, canonical_strict_str, compute_kid, decode_hex,
    domain_separated_bytes, ed25519_kat, encode_hex, sha256_hex, sign_with_spi,
    verify_receipt_strict, DecidedBy, ReceiptBuildInput, ReceiptError, ReceiptStore, SignedReceipt,
    GENESIS_PREV_HASH, RECEIPT_DOMAIN, RECEIPT_VERSION,
};
pub use spi::{
    BudgetState, BudgetView, Clock, CompleteOnce, EpochGuard, PolicySource, ReceiptSigner,
    ReceiptSink, Scope, SignError, SinkError, TurnCounterStore, TurnCounters,
};
