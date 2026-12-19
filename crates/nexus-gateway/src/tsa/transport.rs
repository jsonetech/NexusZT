//! HTTP transport for RFC 3161 timestamp requests.
//!
//! Sends a DER `TimeStampReq` to a TSA over the RFC 3161 media types and
//! parses the `TimeStampResp` that comes back. The call fails closed: a
//! non-success HTTP status, an unparseable body, or a refusal status is an
//! error, never an empty token.

use std::time::Duration;

use anyhow::{bail, Context, Result};
use der::Encode;
use reqwest::header::{ACCEPT, CONTENT_TYPE};

use crate::tsa::tst::{parse_timestamp_response, TimeStampReq, TimestampToken};

/// RFC 3161 media type of a timestamp query.
pub const TIMESTAMP_QUERY: &str = "application/timestamp-query";
/// RFC 3161 media type of a timestamp reply.
pub const TIMESTAMP_REPLY: &str = "application/timestamp-reply";

/// Send `request` to `tsa_url` and return the granted token, if the TSA granted one.
///
/// `timeout` bounds the whole request; a TSA that does not answer in time is an
/// error, never a silent success.
pub async fn request_token(
    tsa_url: &str,
    request: &TimeStampReq,
    timeout: Duration,
) -> Result<Option<TimestampToken>> {
    let client = reqwest::Client::builder()
        .timeout(timeout)
        .build()
        .context("build the TSA client")?;
    let body = request.to_der().context("encode the timestamp request")?;
    let response = client
        .post(tsa_url)
        .header(CONTENT_TYPE, TIMESTAMP_QUERY)
        .header(ACCEPT, TIMESTAMP_REPLY)
        .body(body)
        .send()
        .await
        .context("send the timestamp request")?;
    if !response.status().is_success() {
        bail!("the TSA answered with HTTP {}", response.status());
    }
    let bytes = response.bytes().await.context("read the TSA response")?;
    let (status, token) = parse_timestamp_response(&bytes).context("parse the TSA response")?;
    if status != 0 && status != 1 {
        bail!("the TSA refused the request with PKI status {status}");
    }
    Ok(token)
}

#[cfg(test)]
mod tests {
    use std::net::{Ipv4Addr, SocketAddr};

    use axum::body::Bytes;
    use axum::routing::post;
    use axum::Router;
    use der::Decode;

    use super::*;

    fn fixture(name: &str) -> Vec<u8> {
        let path = format!("{}/tests/fixtures/tsa/{name}", env!("CARGO_MANIFEST_DIR"));
        std::fs::read(path).expect("read fixture")
    }

    fn request() -> TimeStampReq {
        TimeStampReq::from_der(&fixture("req.tsq")).expect("parse query")
    }

    /// Serve `reply` on a random local port; returns the base URL.
    async fn serve(reply: axum::http::StatusCode, body: Vec<u8>) -> String {
        let app = Router::new().route(
            "/tsa",
            post(move || {
                let body = body.clone();
                async move { (reply, Bytes::from(body)) }
            }),
        );
        let listener = tokio::net::TcpListener::bind(SocketAddr::from((Ipv4Addr::LOCALHOST, 0)))
            .await
            .expect("bind a local port");
        let address = listener.local_addr().expect("local address");
        tokio::spawn(async move {
            axum::serve(listener, app).await.expect("serve the fake TSA");
        });
        format!("http://{address}/tsa")
    }

    #[tokio::test]
    async fn fetches_and_parses_a_granted_token() {
        let url = serve(axum::http::StatusCode::OK, fixture("resp.tsr")).await;
        let token = request_token(&url, &request(), Duration::from_secs(5))
            .await
            .expect("request the token")
            .expect("the fixture TSA grants");
        assert_eq!(token.tst_info.policy.to_string(), "1.2.3.4.1");
    }

    #[tokio::test]
    async fn fails_closed_on_an_http_error() {
        let url = serve(axum::http::StatusCode::INTERNAL_SERVER_ERROR, Vec::new()).await;
        assert!(request_token(&url, &request(), Duration::from_secs(5))
            .await
            .is_err());
    }

    #[tokio::test]
    async fn fails_closed_on_a_garbage_body() {
        let url = serve(axum::http::StatusCode::OK, b"not a timestamp response".to_vec()).await;
        assert!(request_token(&url, &request(), Duration::from_secs(5))
            .await
            .is_err());
    }
}
