// SPDX-License-Identifier: Apache-2.0
//! `nexus-acp` — Pure ACP Policy Gate core, SPI ports, v1.1 Ed25519 receipts, and ACP Hub catalog.
//!
//! Contains **zero** NEXUS crate dependencies and **zero** ACP SDK dependencies
//! so `G-LEGAL-PRODUCT` and SPI purity are mechanically verifiable via `cargo tree -p nexus-acp`.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod anchor;
pub mod domain;
pub mod hub;
pub mod links;
pub mod merkle;
pub mod mtc_leaf;
pub mod policy;
pub mod receipt;
pub mod safe_resolver;
pub mod salted_commitment;
pub mod spi;
pub mod verify_policy;

pub use links::{guard_links, RULE_SYMLINK_IN_PATH};
pub use policy::{
    decide, decide_elicitation, decide_with_context, verdict_cache_key, Budget, Decision,
    DecisionContext, Policy, PolicyProfile, Verdict, SPEC_TOOL_KINDS,
};
pub use receipt::{
    append_line_durably, build_posture, build_session_end, build_v1_1, build_v1_2, canonical,
    canonical_strict, canonical_strict_str, compliance_verify, compute_kid, decode_hex,
    domain_separated_bytes, ed25519_kat, encode_hex, evidence_plane_default_map, is_signed_by,
    sha256_hex, sign_with_spi, validate_restore_predecessors, verify_receipt_strict,
    verify_receipt_trusted, ChainRecovery, ComplianceError, ComplianceMap, DecidedBy, DecisionRef,
    PostureBuildInput, PosturePayloadFields, PosturePayloadSource, PostureRef,
    PostureWithAgentVersion, PredecessorRef, ReceiptBuildInput, ReceiptError, ReceiptKind,
    ReceiptStore, ReceiptV12BuildInput, SessionEndBuildInput, SignedReceipt, GENESIS_PREV_HASH,
    RECEIPT_DOMAIN, RECEIPT_DOMAIN_V1_2, RECEIPT_VERSION, RECEIPT_VERSION_V1_2,
};
pub use spi::{
    Anchor, AnchorError, AnchorReceipt, BudgetState, BudgetView, Checkpoint, Clock, CompleteOnce,
    EpochGuard, PolicySource, ReceiptSigner, ReceiptSink, Scope, SignError, SinkError,
    TurnCounterStore, TurnCounters,
};
