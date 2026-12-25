//! ACP/enforcement command path shared by `nexus-sentinel` and `nexus-gateway`.
//!
//! This crate deliberately depends only on the receipt/policy/runtime path. It
//! must not gain dependencies on capture, network, or secrets crates: the
//! architecture gate enforces that boundary for the `nexus-sentinel` binary.

pub mod otel;

use std::sync::Arc;

use anyhow::{Context, Result};
use tracing_subscriber::{EnvFilter, layer::SubscriberExt, util::SubscriberInitExt};

/// Terminal Auth provisioning (`--setup`).
///
/// Creates/loads the Ed25519 receipt signing keypair and default workspace
/// root policy under `~/.nexus-zt/` without printing any secret material.
pub fn run_acp_setup() -> Result<()> {
    let state_dir = nexus_acp::hub::try_default_state_dir()?;
    std::fs::create_dir_all(&state_dir)?;

    let signer = nexus_acp_nexus::signing_key::load_or_create_signer(&state_dir)?;

    let policy_path = state_dir.join("acp-policy.json");
    if !policy_path.exists() {
        let cwd = std::env::current_dir()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_else(|_| ".".to_owned());
        let policy = nexus_acp::Policy::with_roots(vec![cwd]);
        std::fs::write(&policy_path, serde_json::to_string_pretty(&policy)?)?;
    }

    let pub_hex = nexus_acp::encode_hex(&signer.public_key_bytes());
    let receipt_log = state_dir.join("acp-receipts.jsonl");
    println!("NEXUS-ZT ACP setup complete.");
    println!("Public key : {pub_hex}");
    println!("Policy file: {}", policy_path.display());
    println!("Receipt log: {}", receipt_log.display());
    Ok(())
}

/// The workspace roots of `NEXUS_ACP_ROOTS`: entries separated by `;` or `,`, trimmed, blank
/// ones dropped. A value with no entries gives no roots at all, which fails closed: no path is
/// inside the roots, so nothing that touches a path is allowed on that ground.
pub fn parse_acp_roots(raw: &str) -> Vec<String> {
    raw.split([';', ','])
        .map(str::trim)
        .filter(|entry| !entry.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Runs the ACP Policy Gate Proxy over stdio.
pub async fn run_acp_mode() -> Result<()> {
    // Reserve stdout exclusively for ACP JSON-RPC 2.0 frames; route logs to stderr.
    let otel_layer = otel::tracer_from_env().map(tracing_opentelemetry::OpenTelemetryLayer::new);
    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("warn")))
        .with(otel_layer)
        .with(
            tracing_subscriber::fmt::layer()
                .json()
                .with_writer(std::io::stderr),
        )
        .init();

    let state_dir = nexus_acp::hub::try_default_state_dir()?;
    // The key is stored on first use: a key that only lives in memory leaves receipts that
    // nobody can attribute to this proxy afterwards.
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

    // Receipts are hash-chained per session. Starting again from an empty chain because the
    // log could not be read would fork the audit trail, so refuse to start instead.
    let recovery = nexus_acp::ReceiptStore::new(&receipt_log_path)
        .recover_chains()
        .with_context(|| {
            format!(
                "cannot continue the receipt chain in {}; inspect the file or move it aside, \
                 or set NEXUS_ACP_RECEIPT_LOG to a new path, and start again",
                receipt_log_path.display()
            )
        })?;
    if !recovery.skipped_lines.is_empty() {
        tracing::warn!(
            lines = ?recovery.skipped_lines,
            path = %receipt_log_path.display(),
            "ignored lines of the receipt log that are not receipts (a write torn by a crash?)"
        );
    }
    let chains = recovery.chains;
    let predecessors = recovery.predecessors;

    let gate = nexus_acp_wire::PolicyGate::try_new(
        std::env::var("NEXUS_ACP_TENANT").unwrap_or_else(|_| "default".to_owned()),
        Arc::new(nexus_acp_nexus::StaticBudgetView::default()),
        Arc::new(nexus_acp_wire::SystemClock),
        Arc::new(nexus_acp_wire::StaticPolicySource::new(policy)),
        Arc::new(nexus_acp_nexus::CryptoReceiptSigner::new(signer)),
        Arc::new(nexus_acp_nexus::FileReceiptSink::new(receipt_log_path)),
    )?
    .restore_with_predecessors(chains, predecessors)
    .with_context(|| "cannot restore the receipt chain without a predecessor link")?;

    let result = nexus_acp_wire::run_stdio_proxy(gate)
        .await
        .map_err(|e| anyhow::anyhow!("{e}"));
    otel::shutdown();
    result
}

/// Runs the standalone NEXUS-ZT ACP terminal agent over stdio.
pub async fn run_acp_agent_mode() -> Result<()> {
    let otel_layer = otel::tracer_from_env().map(tracing_opentelemetry::OpenTelemetryLayer::new);
    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("warn")))
        .with(otel_layer)
        .with(
            tracing_subscriber::fmt::layer()
                .json()
                .with_writer(std::io::stderr),
        )
        .init();

    let result = nexus_acp_wire::run_stdio_agent()
        .await
        .map_err(|e| anyhow::anyhow!("{e}"));
    otel::shutdown();
    result
}

/// Probes the runtime posture and emits a signed, hash-chained posture receipt.
pub fn run_posture_mode() -> Result<()> {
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
        Arc::new(nexus_acp_nexus::StaticBudgetView::default()),
        Arc::new(nexus_acp_wire::SystemClock),
        Arc::new(nexus_acp_wire::StaticPolicySource::new(policy)),
        Arc::new(nexus_acp_nexus::CryptoReceiptSigner::new(signer)),
        Arc::new(nexus_acp_nexus::FileReceiptSink::new(&receipt_log_path)),
    )?
    .restore_with_predecessors(recovery.chains, recovery.predecessors)
    .with_context(|| "cannot restore the receipt chain without a predecessor link")?;

    let declared = nx_runtime::declared_base_posture();
    let platform = format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH);
    // Mechanism-level probe details are collected separately; this mode records
    // the reconciled tiers honestly and does not claim evidence it did not gather.
    let probe_evidence = serde_json::json!({});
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

/// Runs the boot-time Ed25519 known-answer test.
pub fn run_verify_mode() -> Result<()> {
    if !nexus_acp::ed25519_kat() {
        anyhow::bail!("KAT failed");
    }
    println!("verify: ed25519 KAT passed");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roots_are_split_on_semicolons_and_commas() {
        assert_eq!(parse_acp_roots("/srv/a"), ["/srv/a"]);
        assert_eq!(parse_acp_roots("/srv/a;/srv/b"), ["/srv/a", "/srv/b"]);
        assert_eq!(parse_acp_roots("/srv/a,/srv/b"), ["/srv/a", "/srv/b"]);
        assert_eq!(
            parse_acp_roots("/srv/a;/srv/b,/srv/c"),
            ["/srv/a", "/srv/b", "/srv/c"]
        );
    }

    #[test]
    fn roots_are_trimmed_and_blank_entries_dropped() {
        assert_eq!(
            parse_acp_roots("  /srv/a ; ; /srv/b ,, "),
            ["/srv/a", "/srv/b"]
        );
        assert_eq!(parse_acp_roots("/srv/a\n"), ["/srv/a"]);
    }

    #[test]
    fn a_value_without_entries_gives_no_roots() {
        for empty in ["", " ", ";", " ; , ;"] {
            assert!(parse_acp_roots(empty).is_empty(), "{empty:?}");
        }
    }

    #[test]
    fn windows_drive_paths_survive_the_split() {
        assert_eq!(
            parse_acp_roots("C:\\work\\a;D:\\work\\b"),
            ["C:\\work\\a", "D:\\work\\b"]
        );
    }
}
