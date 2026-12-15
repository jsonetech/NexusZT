//! NEXUS-SENTINEL ACP/enforcement binary.
//!
//! This binary is intentionally separate from the network/dashboard gateway so
//! its dependency closure cannot link capture, network, or secrets crates.

use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
    match std::env::args().nth(1).as_deref() {
        Some("--setup") => nexus_sentinel::run_acp_setup(),
        Some("acp") => nexus_sentinel::run_acp_mode().await,
        Some("acp-agent") => nexus_sentinel::run_acp_agent_mode().await,
        Some("posture") => nexus_sentinel::run_posture_mode(),
        Some("verify") => nexus_sentinel::run_verify_mode(),
        _ => {
            eprintln!("usage: nexus-sentinel [--setup|acp|acp-agent|posture|verify]");
            std::process::exit(2);
        }
    }
}
