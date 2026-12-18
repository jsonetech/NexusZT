//! NEXUS-SENTINEL ACP/enforcement binary.
//!
//! This binary is intentionally separate from the network/dashboard gateway so
//! its dependency closure cannot link capture, network, or secrets crates.
//!
//! CLI parsing is manual (std::env::args) so the binary stays dependency-light.
//! The `posture` subcommand supports an optional `--interactive` mode powered
//! by `demand` (Confirm/Input/Select prompts). A portable `usage-rs` KDL spec
//! lives at `sentinel.usage.kdl` for help/completion/doc generation.

use anyhow::{Context, Result};
use demand::{Confirm, DemandOption, Input, Select};
use nexus_sentinel::{
    parse_acp_roots, run_acp_agent_mode, run_acp_mode, run_acp_setup, run_posture_mode,
    run_verify_mode,
};
use nx_runtime;

#[tokio::main]
async fn main() -> Result<()> {
    match std::env::args().nth(1).as_deref() {
        Some("--setup") => run_acp_setup(),
        Some("acp") => run_acp_mode().await,
        Some("acp-agent") => run_acp_agent_mode().await,
        Some("posture") => {
            if std::env::args().any(|a| a == "--interactive" || a == "-i") {
                run_posture_interactive()
            } else {
                run_posture_mode()
            }
        }
        Some("verify") => run_verify_mode(),
        _ => {
            eprintln!(
                "usage: nexus-sentinel [--setup|acp|acp-agent|posture [--interactive]|verify]"
            );
            std::process::exit(2);
        }
    }
}

/// Interactive posture mode: confirm the declared tier with `demand`, then
/// emit the signed receipt. All receipts remain signed and hash-chained; the
/// interactive prompts only gate the human's decision to proceed.
fn run_posture_interactive() -> Result<()> {
    let confirmed = Confirm::new("Emit signed posture receipt?")
        .description("The receipt will be signed, hash-chained, and persisted.")
        .affirmative("Yes, emit")
        .negative("Cancel")
        .run()
        .context("interactive confirmation cancelled")?;

    if !confirmed {
        eprintln!("posture emission cancelled by operator");
        std::process::exit(0);
    }

    let platform_override = Select::new("Platform override")
        .description("Optional platform hint for the posture evidence.")
        .option(
            DemandOption::new("none")
                .label("None (auto-detect)")
                .selected(true),
        )
        .option(DemandOption::new("linux").label("Linux"))
        .option(DemandOption::new("windows").label("Windows"))
        .option(DemandOption::new("macos").label("macOS"))
        .run()
        .context("platform selection cancelled")?;

    let platform = match platform_override {
        "none" => format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH),
        other => format!("{}-{}", other, std::env::consts::ARCH),
    };

    let note = Input::new("Operator note")
        .description("Free-text note recorded in the posture evidence.")
        .placeholder("e.g. post-maintenance re-probe")
        .run()
        .context("operator note input cancelled")?;

    let state_dir = nexus_acp::hub::try_default_state_dir()?;
    let signer = nexus_acp_nexus::signing_key::load_or_create_signer(&state_dir)?;

    let policy_path = state_dir.join("acp-policy.json");
    let policy = if policy_path.exists() {
        let raw = std::fs::read_to_string(&policy_path)?;
        serde_json::from_str::<nexus_acp::Policy>(&raw)?
    } else if let Ok(roots) = std::env::var("NEXUS_ACP_ROOTS") {
        nexus_acp::Policy::with_roots(parse_acp_roots(&roots))
    } else {
        let cwd = std::env::current_dir()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_else(|_| ".".to_owned());
        nexus_acp::Policy::with_roots(vec![cwd])
    };

    let receipt_log_path = nexus_acp::hub::receipt_log_path(&state_dir);
    let recovery = nexus_acp::ReceiptStore::new(&receipt_log_path)
        .recover_chains()
        .with_context(|| {
            format!(
                "cannot continue the receipt chain in {}; inspect the file or move it aside, \
                 or set NEXUS_ACP_RECEIPT_LOG to a new path, and start again",
                receipt_log_path.display()
            )
        })?;
    let gate = nexus_acp_wire::PolicyGate::try_new(
        std::env::var("NEXUS_ACP_TENANT").unwrap_or_else(|_| "default".to_owned()),
        std::sync::Arc::new(nexus_acp_nexus::StaticBudgetView::default()),
        std::sync::Arc::new(nexus_acp_wire::SystemClock),
        std::sync::Arc::new(nexus_acp_wire::StaticPolicySource::new(policy)),
        std::sync::Arc::new(nexus_acp_nexus::CryptoReceiptSigner::new(signer)),
        std::sync::Arc::new(nexus_acp_nexus::FileReceiptSink::new(&receipt_log_path)),
    )?
    .restore_with_predecessors(recovery.chains, recovery.predecessors)
    .with_context(|| "cannot restore the receipt chain without a predecessor link")?;

    let declared = nx_runtime::declared_base_posture();
    let probe_evidence = serde_json::json!({
        "platform_override": platform,
        "operator_note": if note.is_empty() { None } else { Some(&note) },
    });
    let (report, receipt) = nx_runtime::emit_posture_receipt(
        &gate,
        declared,
        "default",
        &platform,
        Some(&probe_evidence),
    );
    println!("{}", serde_json::to_string_pretty(&report)?);
    match receipt {
        Some(signed) => println!(
            "posture receipt: seq={} hash={}",
            signed.receipt["seq"], signed.payload_sha256
        ),
        None => anyhow::bail!("posture receipt could not be signed or persisted"),
    }
    Ok(())
}
