//! Composition root binary `nexus-acp-proxy` wiring `nexus-acp`, `nexus-acp-wire`,
//! and `nexus-acp-nexus`.

#![forbid(unsafe_code)]

use std::sync::Arc;

use nexus_acp::hub::default_state_dir;
use nexus_acp::{Policy, ReceiptStore};
use nexus_acp_nexus::{CryptoReceiptSigner, FileReceiptSink, StaticBudgetView};
use nexus_acp_wire::{run_stdio_proxy, PolicyGate, StaticPolicySource, SystemClock};
use nexus_crypto::Ed25519ReceiptSigner;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let state_dir = default_state_dir();
    let signer = CryptoReceiptSigner::new(Ed25519ReceiptSigner::generate()?);
    let receipt_path = std::env::var("NEXUS_ACP_RECEIPT_LOG")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| state_dir.join("acp-receipts.jsonl"));

    let chains = ReceiptStore::new(&receipt_path)
        .load_last_chains()
        .unwrap_or_default();

    let gate = PolicyGate::try_new(
        "default",
        Arc::new(StaticBudgetView::default()),
        Arc::new(SystemClock),
        Arc::new(StaticPolicySource::new(Policy::default())),
        Arc::new(signer),
        Arc::new(FileReceiptSink::new(receipt_path)),
    )?
    .with_initial_chains(chains);
    run_stdio_proxy(gate).await
}
