//! NEXUS-ZT gateway binary (self-hosted v5 profile).

use std::sync::Arc;

use anyhow::{Context, Result};
use axum::ServiceExt;
use nexus_gateway::{bootstrap, build_app, logging};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

/// Initialise gateway logging: JSON lines on stdout, or appended to the file
/// named by `NEXUS_ZT_LOG_FILE` (a Windows service has no console).
fn init_gateway_tracing() {
    let registry = tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")));

    let log_file = logging::log_file_from_env().and_then(|path| {
        match logging::open_log_file(&path) {
            Ok(file) => Some(file),
            Err(err) => {
                // Logging is not up yet, so stderr is the only place to say so.
                eprintln!(
                    "cannot open the log file {}: {err}; logging to stdout instead",
                    path.display()
                );
                None
            }
        }
    });

    match log_file {
        Some(file) => registry
            .with(
                tracing_subscriber::fmt::layer()
                    .json()
                    .with_writer(std::sync::Mutex::new(file)),
            )
            .init(),
        None => registry
            .with(tracing_subscriber::fmt::layer().json())
            .init(),
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    match std::env::args().nth(1).as_deref() {
        Some("--setup") => return run_acp_setup(),
        Some("acp") => return run_acp_mode().await,
        Some("acp-agent") => return run_acp_agent_mode().await,
        Some("posture") => return run_posture_mode(),
        Some("verify") => return run_verify_mode(),
        _ => {}
    }

    init_gateway_tracing();

    // On Windows, when the process is launched by the Service Control Manager
    // (SCM), hand control to the service dispatcher and block until the service
    // stops. When the process is NOT launched by the SCM (an ordinary console
    // run), fall through to the regular Axum gateway bootstrap below. Non-Windows
    // targets never compile this block and are unaffected.
    #[cfg(windows)]
    {
        match nexus_gateway::service::run() {
            Ok(()) => return Ok(()),
            Err(err) if is_console_launch(&err) => {
                tracing::info!(
                    "not launched by the Service Control Manager; starting in console mode"
                );
            }
            Err(err) => return Err(err.into()),
        }
    }

    let config = bootstrap::load_config(&bootstrap::config_path())?;
    let addr = bootstrap::bind_address(&config);
    let state = bootstrap::build_state(config)?;

    let app = build_app(state)?;
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    tracing::info!(%addr, "gateway listening");

    axum::serve(listener, app.into_make_service()).await?;
    Ok(())
}

/// Windows-only: returns `true` when [`nexus_gateway::service::run`] failed
/// because the process was not started by the Service Control Manager.
///
/// `StartServiceCtrlDispatcherW` reports `ERROR_FAILED_SERVICE_CONTROLLER_CONNECT`
/// (OS error 1063) for a normal console launch; that is the signal to continue
/// as a console process rather than propagate the error.
#[cfg(windows)]
fn is_console_launch(err: &windows_service::Error) -> bool {
    /// `ERROR_FAILED_SERVICE_CONTROLLER_CONNECT` from the Win32 API.
    const ERROR_FAILED_SERVICE_CONTROLLER_CONNECT: i32 = 1063;

    matches!(
        err,
        windows_service::Error::Winapi(io_err)
            if io_err.raw_os_error() == Some(ERROR_FAILED_SERVICE_CONTROLLER_CONNECT)
    )
}

/// Terminal Auth provisioning (`nexus-gateway --setup`).
///
/// Creates/loads the Ed25519 receipt signing keypair and default workspace
/// root policy under `~/.nexus-zt/` without printing any secret material.
fn run_acp_setup() -> Result<()> {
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
fn parse_acp_roots(raw: &str) -> Vec<String> {
    raw.split([';', ','])
        .map(str::trim)
        .filter(|entry| !entry.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Runs the ACP Policy Gate Proxy over stdio (`nexus-gateway acp`).
async fn run_acp_mode() -> Result<()> {
    // Reserve stdout exclusively for ACP JSON-RPC 2.0 frames; route logs to stderr.
    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("warn")))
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

    let gate = nexus_acp_wire::PolicyGate::try_new(
        std::env::var("NEXUS_ACP_TENANT").unwrap_or_else(|_| "default".to_owned()),
        Arc::new(nexus_acp_nexus::StaticBudgetView::default()),
        Arc::new(nexus_acp_wire::SystemClock),
        Arc::new(nexus_acp_wire::StaticPolicySource::new(policy)),
        Arc::new(nexus_acp_nexus::CryptoReceiptSigner::new(signer)),
        Arc::new(nexus_acp_nexus::FileReceiptSink::new(receipt_log_path)),
    )?
    .with_initial_chains(chains);

    nexus_acp_wire::run_stdio_proxy(gate)
        .await
        .map_err(|e| anyhow::anyhow!("{e}"))
}

/// Runs the standalone NEXUS-ZT ACP terminal agent over stdio (`nexus-gateway acp-agent`).
async fn run_acp_agent_mode() -> Result<()> {
    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("warn")))
        .with(
            tracing_subscriber::fmt::layer()
                .json()
                .with_writer(std::io::stderr),
        )
        .init();

    nexus_acp_wire::run_stdio_agent()
        .await
        .map_err(|e| anyhow::anyhow!("{e}"))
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
        // `:` and `\` are not separators, so a drive letter stays with its path.
        assert_eq!(
            parse_acp_roots("C:\\work\\a;D:\\work\\b"),
            ["C:\\work\\a", "D:\\work\\b"]
        );
    }

    #[cfg(windows)]
    #[test]
    fn only_error_1063_means_the_process_was_not_started_by_the_service_manager() {
        let winapi = |code| windows_service::Error::Winapi(std::io::Error::from_raw_os_error(code));
        assert!(is_console_launch(&winapi(1063)));
        assert!(
            !is_console_launch(&winapi(5)),
            "access denied is a real failure"
        );
        assert!(!is_console_launch(&winapi(0)));
    }
}

fn run_posture_mode() -> Result<()> {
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
    let chains = nexus_acp::ReceiptStore::new(&receipt_log_path)
        .recover_chains()
        .with_context(|| {
            format!(
                "cannot continue the receipt chain in {}; inspect the file or move it aside, \
                 or set NEXUS_ACP_RECEIPT_LOG to a new path, and start again",
                receipt_log_path.display()
            )
        })?
        .chains;
    let gate = nexus_acp_wire::PolicyGate::try_new(
        std::env::var("NEXUS_ACP_TENANT").unwrap_or_else(|_| "default".to_owned()),
        Arc::new(nexus_acp_nexus::StaticBudgetView::default()),
        Arc::new(nexus_acp_wire::SystemClock),
        Arc::new(nexus_acp_wire::StaticPolicySource::new(policy)),
        Arc::new(nexus_acp_nexus::CryptoReceiptSigner::new(signer)),
        Arc::new(nexus_acp_nexus::FileReceiptSink::new(&receipt_log_path)),
    )?
    .with_initial_chains(chains);

    let declared = nx_runtime::declared_base_posture();
    let platform = format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH);
    // Mechanism-level probe details are collected by T2; this mode records the
    // reconciled tiers honestly and does not claim evidence it did not gather.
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

fn run_verify_mode() -> Result<()> {
    if !nexus_acp::ed25519_kat() {
        anyhow::bail!("KAT failed");
    }
    println!("nexus-gateway verify: ed25519 KAT passed");
    Ok(())
}
