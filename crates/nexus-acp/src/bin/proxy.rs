//! Standalone binary entrypoint for `nexus-acp-proxy`.

#![forbid(unsafe_code)]

use nexus_acp::{run_stdio_proxy, ProxyConfig};
use nexus_crypto::Ed25519ReceiptSigner;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let signer = Ed25519ReceiptSigner::generate()?;
    run_stdio_proxy(ProxyConfig::default(), signer).await
}
