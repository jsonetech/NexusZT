//! Drives the verifier MCP server through rmcp's own client over stdio,
//! spawning the real `nexus-mcp` binary as a child process.

mod common;

use rmcp::transport::TokioChildProcess;
use rmcp::ServiceExt;
use tokio::process::Command;

#[tokio::test]
async fn stdio_client_lists_tools_and_gets_verdicts() {
    let transport = TokioChildProcess::new(Command::new(env!("CARGO_BIN_EXE_nexus-mcp")))
        .expect("spawn nexus-mcp child process");
    let client = ().serve(transport).await.expect("initialize stdio client");

    common::assert_verifier_roundtrip(&client).await;

    client.cancel().await.expect("cancel stdio client");
}
