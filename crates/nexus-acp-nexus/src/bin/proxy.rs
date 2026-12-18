// SPDX-License-Identifier: Apache-2.0
//! Composition root binary `nexus-acp-proxy` wiring `nexus-acp`, `nexus-acp-wire`,
//! and `nexus-acp-nexus`.

#![forbid(unsafe_code)]

use std::sync::Arc;

use nexus_acp::hub::try_default_state_dir;
use nexus_acp::{Policy, ReceiptStore};
use nexus_acp_nexus::signing_key::load_or_create_signer;
use nexus_acp_nexus::{CryptoReceiptSigner, FileReceiptSink, StaticBudgetView};
use nexus_acp_wire::{run_stdio_proxy, PolicyGate, StaticPolicySource, SystemClock};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let state_dir = try_default_state_dir()?;
    // The key is stored, so receipts written now can still be attributed to this proxy later.
    let signer = CryptoReceiptSigner::new(load_or_create_signer(&state_dir)?);
    let receipt_path = nexus_acp::hub::receipt_log_path(&state_dir);

    // Receipts are hash-chained per session. Starting again from an empty chain because the
    // log could not be read would fork the audit trail, so refuse to start instead.
    let recovery = ReceiptStore::new(&receipt_path)
        .recover_chains()
        .map_err(|err| {
            format!(
                "cannot continue the receipt chain in {}: {err}. Inspect the file or move it \
                 aside, or set NEXUS_ACP_RECEIPT_LOG to a new path, and start again.",
                receipt_path.display()
            )
        })?;
    if !recovery.skipped_lines.is_empty() {
        // stdout carries the ACP stream, so this goes to stderr.
        eprintln!(
            "warning: ignored lines {:?} of {}: not receipts (a write torn by a crash?)",
            recovery.skipped_lines,
            receipt_path.display()
        );
    }
    let chains = recovery.chains;
    let predecessors = recovery.predecessors;

    let gate = PolicyGate::try_new(
        "default",
        Arc::new(StaticBudgetView::default()),
        Arc::new(SystemClock),
        Arc::new(StaticPolicySource::new(Policy::default())),
        Arc::new(signer),
        Arc::new(FileReceiptSink::new(receipt_path)),
    )?
    .restore_with_predecessors(chains, predecessors)
    .map_err(|err| {
        format!("cannot restore the receipt chain: {err}. Starting at seq 0 would fork the audit trail.")
    })?;
    run_stdio_proxy(gate).await
}
