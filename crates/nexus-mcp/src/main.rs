//! Binary entry point: serves the verifier over stdio by default, or over
//! Streamable HTTP with `--http`.

use std::error::Error;

const USAGE: &str = "\
usage: nexus-mcp [--http [--bind ADDR]]

  (no arguments)  serve MCP over stdio
  --http          serve MCP over Streamable HTTP at /mcp
  --bind ADDR     address for --http (default 127.0.0.1:8931)";

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let mut http = false;
    let mut bind = String::from("127.0.0.1:8931");
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--http" => http = true,
            "--bind" => bind = args.next().ok_or("--bind requires an address")?,
            "--help" | "-h" => {
                eprintln!("{USAGE}");
                return Ok(());
            }
            other => return Err(format!("unknown argument: {other}\n\n{USAGE}").into()),
        }
    }

    if http {
        let listener = tokio::net::TcpListener::bind(&bind).await?;
        let router = axum::Router::new().fallback_service(nexus_mcp::streamable_http_service());
        eprintln!("nexus-mcp: serving Streamable HTTP on http://{bind}/mcp");
        axum::serve(listener, router).await?;
    } else {
        nexus_mcp::serve_stdio().await?;
    }
    Ok(())
}
