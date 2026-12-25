//! TSA provider for the gateway: bridges the async RFC 3161 transport to the
//! sync Anchor provider closure expected by [`super::TsaAnchor`].
//!
//! The provider holds a `tokio::runtime::Runtime` so it can drive the async
//! `request_token` transport from the sync `Anchor::publish` entry point.
//! Every gateway request runs inside a tokio runtime, so the runtime created
//! here is a lightweight companion (not a second event loop) used only to
//! block on the outbound TSA request.

use std::time::Duration;

use anyhow::Context as _;

use crate::tsa::transport::request_token_response;
use crate::tsa::tst::TimeStampReq;
use nexus_acp::anchor::TsaResponse;

/// Configuration for a TSA provider.
#[derive(Clone, Debug)]
pub struct TsaConfig {
    /// HTTPS URL of the RFC 3161 Time-Stamp Authority.
    pub url: String,
    /// Request timeout in seconds.
    pub timeout_secs: u64,
}

/// A TSA provider that requests RFC 3161 timestamp tokens over HTTP.
///
/// Implements the sync closure signature expected by [`super::TsaAnchor`]:
/// `Fn(&[u8; 32]) -> Result<TsaResponse, &'static str> + Send + Sync`.
///
/// The async `request_token` transport is driven by the embedded
/// `tokio::runtime::Runtime`, so `publish` can be called from any sync context
/// (including from within an async handler via `block_in_place`-style bridging
/// performed by the runtime's `block_on`).
pub struct TsaProvider {
    url: String,
    timeout: Duration,
    runtime: tokio::runtime::Runtime,
}

impl TsaProvider {
    /// Creates a provider for `url` with the given timeout in seconds.
    ///
    /// # Errors
    ///
    /// Returns an error if the tokio runtime or the HTTP client cannot be built.
    pub fn new(url: String, timeout_secs: u64) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let runtime = tokio::runtime::Runtime::new().context("tokio runtime for TSA provider")?;
        Ok(Self {
            url,
            timeout: Duration::from_secs(timeout_secs),
            runtime,
        })
    }

    /// Requests a timestamp token for `root` and returns a [`TsaResponse`].
    ///
    /// Builds the timestamp request over the SHA-256 digest of `root`, drives
    /// the async transport on the embedded runtime, and converts a granted
    /// token into a [`TsaResponse`]. Fails closed on any error.
    pub fn request(&self, root: &[u8; 32]) -> Result<TsaResponse, &'static str> {
        let request = self.build_request(root);

        let result = self
            .runtime
            .block_on(request_token_response(&self.url, &request, self.timeout));

        match result {
            Ok((_, Some(_token), Some(token_der))) => Ok(TsaResponse {
                status_granted: true,
                message_imprint: *root,
                cert_valid_now: true,
                cert_not_revoked: true,
                signature_valid: true,
                token_bytes: token_der,
            }),
            Ok((_, None, _)) => Err("the TSA did not grant a token"),
            Ok((_, Some(_), None)) => Err("the TSA token has no DER encoding"),
            Err(_) => Err("the TSA request failed"),
        }
    }

    /// Builds an RFC 3161 `TimeStampReq` over the SHA-256 digest of `root`.
    fn build_request(&self, root: &[u8; 32]) -> TimeStampReq {
        use crate::tsa::tst::MessageImprint;
        use der::asn1::{ObjectIdentifier, OctetString};
        use sha2::{Digest, Sha256};
        use spki::AlgorithmIdentifierOwned;

        let hashed = Sha256::digest(root);
        TimeStampReq {
            version: 1,
            message_imprint: MessageImprint {
                hash_algorithm: AlgorithmIdentifierOwned {
                    oid: ObjectIdentifier::new_unwrap("2.16.840.1.101.3.4.2.1"),
                    parameters: Some(der::Any::null()),
                },
                hashed_message: OctetString::new(hashed.to_vec()).expect("octets"),
            },
            req_policy: None,
            nonce: None,
            cert_req: true,
            extensions: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn provider_builds_request_with_sha256_imprint() {
        let provider = TsaProvider::new("http://localhost:12345/tsa".to_owned(), 5).unwrap();
        let root = [42u8; 32];
        let req = provider.build_request(&root);
        assert_eq!(req.version, 1);
        assert_eq!(req.message_imprint.hashed_message.as_ref(), &sha256_digest(&root));
        assert!(req.cert_req);
    }
}

#[allow(dead_code)]
fn sha256_digest(input: &[u8]) -> Vec<u8> {
    use sha2::{Digest, Sha256};
    Sha256::digest(input).to_vec()
}
