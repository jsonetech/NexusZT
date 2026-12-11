//! `nexus-acp` — ACP (Agent Client Protocol) Policy Gate Proxy with Signed Ed25519 Receipts.
//!
//! Enforces deterministic permission and elicitation policies at the ACP raw
//! JSON-RPC layer and emits Ed25519-signed audit receipts without any browser,
//! network, or secret-capture dependencies.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod hub;
pub mod policy;
pub mod proxy;
pub mod receipt;

pub use policy::{decide, decide_elicitation, Budget, Decision, Policy, Verdict, SPEC_TOOL_KINDS};
pub use proxy::{run_stdio_proxy, PolicyGate, ProxyConfig};
pub use receipt::{
    build as build_receipt, canonical, decode_hex, encode_hex, sha256_hex, sign_receipt,
    verify_receipt, ReceiptError, ReceiptStore, SignedReceipt,
};
