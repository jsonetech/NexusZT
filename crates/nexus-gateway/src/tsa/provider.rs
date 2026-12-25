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
use crate::tsa::verify::{verify_attached_token_with_nonce, RevocationStatus};
use der::asn1::Int;
use nexus_acp::anchor::TsaResponse;

/// Configuration for a TSA provider.
#[derive(Clone, Debug)]
pub struct TsaConfig {
    /// HTTPS URL of the RFC 3161 Time-Stamp Authority.
    pub url: String,
    /// Request timeout in seconds.
    pub timeout_secs: u64,
    /// DER-encoded trusted X.509 root certificates used to verify TSA tokens.
    pub trusted_roots_der: Vec<Vec<u8>>,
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
    trusted_roots_der: Vec<Vec<u8>>,
    runtime: tokio::runtime::Runtime,
}

impl TsaProvider {
    /// Creates a provider for `url` with the given timeout in seconds and
    /// DER-encoded trusted X.509 root certificates.
    ///
    /// # Errors
    ///
    /// Returns an error if the tokio runtime cannot be built.
    pub fn new(
        url: String,
        timeout_secs: u64,
        trusted_roots_der: Vec<Vec<u8>>,
    ) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let runtime = tokio::runtime::Runtime::new().context("tokio runtime for TSA provider")?;
        Ok(Self {
            url,
            timeout: Duration::from_secs(timeout_secs),
            trusted_roots_der,
            runtime,
        })
    }

    /// Requests a timestamp token for `root`, verifies it against the
    /// configured trusted X.509 roots via CMS/RFC 3161 verification, and
    /// returns a [`TsaResponse`] reflecting the real verification result.
    /// Fails closed on any transport, format, imprint, chain, or signature error.
    #[tracing::instrument(
        name = "tsa.request",
        skip_all,
        fields(tsa.url = %self.url, status = tracing::field::Empty)
    )]
    pub fn request(&self, root: &[u8; 32]) -> Result<TsaResponse, &'static str> {
        if self.trusted_roots_der.is_empty() {
            tracing::Span::current().record("status", "no_trusted_roots");
            return Err("no TSA trusted roots configured");
        }
        let request = self.build_request(root)?;
        let expected_nonce = request.nonce.clone();

        let result =
            self.runtime
                .block_on(request_token_response(&self.url, &request, self.timeout));

        match result {
            Ok((_, Some(_token), Some(token_der))) => {
                let verified = self.verify_token_der(&token_der, root, expected_nonce.as_ref())?;
                tracing::Span::current().record("status", "granted");
                Ok(TsaResponse {
                    status_granted: true,
                    message_imprint: *root,
                    cert_valid_now: true,
                    cert_not_revoked: matches!(verified.revocation, RevocationStatus::Good),
                    signature_valid: true,
                    token_bytes: token_der,
                })
            }
            Ok((_, None, _)) => {
                tracing::Span::current().record("status", "not_granted");
                Err("the TSA did not grant a token")
            }
            Ok((_, Some(_), None)) => {
                tracing::Span::current().record("status", "missing_der");
                Err("the TSA token has no DER encoding")
            }
            Err(_) => {
                tracing::Span::current().record("status", "transport_error");
                Err("the TSA request failed")
            }
        }
    }

    /// Verifies a raw DER `TimeStampResp` against the configured trusted roots,
    /// expected checkpoint root bytes, and optional anti-replay nonce.
    #[tracing::instrument(
        name = "tsa.verify_token_der",
        skip_all,
        fields(trusted_roots = self.trusted_roots_der.len(), outcome = tracing::field::Empty)
    )]
    pub fn verify_token_der(
        &self,
        token_der: &[u8],
        root: &[u8; 32],
        expected_nonce: Option<&Int>,
    ) -> Result<crate::tsa::verify::VerifiedToken, &'static str> {
        verify_attached_token_with_nonce(
            token_der,
            &self.trusted_roots_der,
            Some(root),
            expected_nonce,
        )
        .inspect(|_| {
            tracing::Span::current().record("outcome", "ok");
        })
        .map_err(|err| {
            tracing::Span::current().record("outcome", "failed");
            tracing::warn!(error = %err, "TSA token verification failed closed");
            "TSA token verification failed"
        })
    }

    /// Builds an RFC 3161 `TimeStampReq` over the SHA-256 digest of `root`
    /// with a random 128-bit positive nonce for anti-replay protection.
    fn build_request(&self, root: &[u8; 32]) -> Result<TimeStampReq, &'static str> {
        use crate::tsa::tst::MessageImprint;
        use der::asn1::{ObjectIdentifier, OctetString};
        use sha2::{Digest, Sha256};
        use spki::AlgorithmIdentifierOwned;

        let mut nonce_bytes = [0u8; 16];
        getrandom::fill(&mut nonce_bytes).map_err(|_| "failed to generate TSA nonce")?;
        // Keep the DER INTEGER non-negative without leading 0x00 redundancy.
        nonce_bytes[0] &= 0x7f;
        nonce_bytes[0] |= 0x01;
        let nonce = Int::new(&nonce_bytes).map_err(|_| "failed to encode TSA nonce")?;

        let hashed = Sha256::digest(root);
        Ok(TimeStampReq {
            version: 1,
            message_imprint: MessageImprint {
                hash_algorithm: AlgorithmIdentifierOwned {
                    oid: ObjectIdentifier::new_unwrap("2.16.840.1.101.3.4.2.1"),
                    parameters: Some(der::Any::null()),
                },
                hashed_message: OctetString::new(hashed.to_vec()).expect("octets"),
            },
            req_policy: None,
            nonce: Some(nonce),
            cert_req: true,
            extensions: None,
        })
    }
}

#[cfg(test)]
fn sha256_digest(input: &[u8]) -> Vec<u8> {
    use sha2::{Digest, Sha256};
    Sha256::digest(input).to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn provider_builds_request_with_sha256_imprint() {
        let provider =
            TsaProvider::new("http://localhost:12345/tsa".to_owned(), 5, Vec::new()).unwrap();
        let root = [42u8; 32];
        let req = provider.build_request(&root).expect("build request");
        assert_eq!(req.version, 1);
        assert_eq!(
            req.message_imprint.hashed_message.as_ref(),
            &sha256_digest(&root)
        );
        assert!(req.cert_req);
        assert!(
            req.nonce.is_some(),
            "request must include anti-replay nonce"
        );
        let req2 = provider.build_request(&root).expect("build second request");
        assert_ne!(req.nonce, req2.nonce, "nonces must be random per request");
    }

    #[test]
    fn provider_fails_closed_without_trusted_roots() {
        let provider =
            TsaProvider::new("http://localhost:12345/tsa".to_owned(), 1, Vec::new()).unwrap();
        let err = provider.request(&[7u8; 32]).unwrap_err();
        assert_eq!(err, "no TSA trusted roots configured");
    }

    #[test]
    fn provider_rejects_invalid_token_der() {
        let provider = TsaProvider::new(
            "http://localhost:12345/tsa".to_owned(),
            1,
            vec![vec![0x30, 0x00]],
        )
        .unwrap();
        let err = provider.verify_token_der(&[0xde, 0xad, 0xbe, 0xef], &[9u8; 32], None);
        assert!(err.is_err());
    }
}
