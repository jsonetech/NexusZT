//! Binary entry point: serves the verifier over stdio by default, or over
//! Streamable HTTP with `--http`.

use std::error::Error;
use std::fs;
use std::path::PathBuf;

use nexus_acp::decode_hex;
use nexus_acp::verify_policy::VerifyPolicy;

const USAGE: &str = "\
usage: nexus-mcp [--http [--bind ADDR]] [--trusted-key HEX]... [--trusted-policy PATH]

  (no arguments)  serve MCP over stdio
  --http          serve MCP over Streamable HTTP at /mcp
  --bind ADDR     address for --http (default 127.0.0.1:8931)
  --trusted-key HEX   64-hex-char Ed25519 public key trust anchor (repeatable)
  --trusted-policy PATH   path to a JSON file containing a VerifyPolicy";

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let mut http = false;
    let mut bind = String::from("127.0.0.1:8931");
    let mut trusted_keys: Vec<[u8; 32]> = Vec::new();
    let mut trusted_policy_path: Option<PathBuf> = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--http" => http = true,
            "--bind" => bind = args.next().ok_or("--bind requires an address")?,
            "--trusted-key" => {
                let hex = args.next().ok_or("--trusted-key requires a hex value")?;
                let bytes = decode_hex(&hex).map_err(|e| format!("--trusted-key: {e}"))?;
                let key: [u8; 32] = bytes.try_into().map_err(|v: Vec<u8>| {
                    format!("--trusted-key: expected 32 bytes, got {}", v.len())
                })?;
                trusted_keys.push(key);
            }
            "--trusted-policy" => {
                trusted_policy_path = Some(PathBuf::from(
                    args.next().ok_or("--trusted-policy requires a path")?,
                ));
            }
            "--help" | "-h" => {
                eprintln!("{USAGE}");
                return Ok(());
            }
            other => return Err(format!("unknown argument: {other}\n\n{USAGE}").into()),
        }
    }

    let trusted_policy = match trusted_policy_path {
        Some(path) => {
            let content = fs::read_to_string(&path)
                .map_err(|e| format!("cannot read --trusted-policy {}: {e}", path.display()))?;
            Some(
                serde_json::from_str::<VerifyPolicy>(&content)
                    .map_err(|e| format!("--trusted-policy is not a VerifyPolicy: {e}"))?,
            )
        }
        None => None,
    };

    if http {
        let listener = tokio::net::TcpListener::bind(&bind).await?;
        let router = axum::Router::new().fallback_service(nexus_mcp::streamable_http_service(
            trusted_keys.clone(),
            trusted_policy.clone(),
        ));
        eprintln!("nexus-mcp: serving Streamable HTTP on http://{bind}/mcp");
        axum::serve(listener, router).await?;
    } else {
        let server = nexus_mcp::NexusMcp::with_trusted_keys(trusted_keys, trusted_policy);
        nexus_mcp::serve_stdio(server).await?;
    }
    Ok(())
}
