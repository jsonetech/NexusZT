//! Drives the verifier MCP server through rmcp's own client over Streamable
//! HTTP, serving the same transport service the binary mounts at `/mcp`.

mod common;

use rmcp::transport::streamable_http_client::StreamableHttpClientTransportConfig;
use rmcp::transport::StreamableHttpClientTransport;
use rmcp::ServiceExt;

#[tokio::test]
async fn streamable_http_client_lists_tools_and_gets_verdicts() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind an ephemeral port");
    let address = listener.local_addr().expect("local address");
    let app =
        axum::Router::new().fallback_service(nexus_mcp::streamable_http_service(Vec::new(), None));
    let server = tokio::spawn(async move { axum::serve(listener, app).await });

    let transport = StreamableHttpClientTransport::from_config(
        StreamableHttpClientTransportConfig::with_uri(format!("http://{address}/mcp")),
    );
    let client = ().serve(transport).await.expect("initialize HTTP client");

    common::assert_verifier_roundtrip(&client).await;

    client.cancel().await.expect("cancel HTTP client");
    server.abort();
    let _ = server.await;
}
