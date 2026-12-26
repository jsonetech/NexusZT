//! HashiCorp Vault / OpenBao Transit remote signing backend (`--features vault`).
//!
//! Uses `reqwest` with `rustls` (zero C libraries, identical across Windows,
//! Linux, and macOS). Private Ed25519 keys never leave Vault / OpenBao.
//! Plaintext `http://` URLs are rejected for non-loopback hosts so tokens and
//! payloads cannot traverse a network unencrypted.

use std::time::Duration;

use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine as _;
use nx_assurance::spi::{CustodyError, KeyId, Signature};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use crate::backend::{derive_key_id, SignerBackend};

const DEFAULT_MOUNT: &str = "transit";
const DEFAULT_TIMEOUT_SECS: u64 = 10;

/// Configuration for [`VaultTransitBackend`].
#[derive(Clone, Debug)]
pub struct VaultTransitConfig {
    /// Base URL of Vault or OpenBao (e.g. `https://vault.internal:8200`).
    /// Non-loopback `http://` URLs are refused.
    pub address: String,
    /// Transit secrets engine mount path (defaults to `"transit"`).
    pub mount: String,
    /// Name of the Ed25519 key in Transit.
    pub key_name: String,
    /// Authentication token (`X-Vault-Token`), zeroized on drop.
    pub token: Zeroizing<String>,
    /// Optional Vault Enterprise namespace (`X-Vault-Namespace`).
    pub namespace: Option<String>,
    /// Per-request timeout.
    pub timeout: Duration,
}

impl VaultTransitConfig {
    /// Builds a configuration using the default `"transit"` mount and 10s timeout.
    pub fn new(
        address: impl Into<String>,
        key_name: impl Into<String>,
        token: impl Into<String>,
    ) -> Result<Self, CustodyError> {
        let address = address.into().trim_end_matches('/').to_owned();
        validate_vault_address(&address)?;
        let key_name = key_name.into().trim().to_owned();
        if key_name.is_empty() || key_name.contains('/') || key_name.contains("..") {
            return Err(CustodyError::Failed {
                reason: "invalid Vault Transit key_name",
            });
        }
        let token = Zeroizing::new(token.into().trim().to_owned());
        if token.is_empty() {
            return Err(CustodyError::Failed {
                reason: "Vault token must not be empty",
            });
        }
        Ok(Self {
            address,
            mount: DEFAULT_MOUNT.to_owned(),
            key_name,
            token,
            namespace: None,
            timeout: Duration::from_secs(DEFAULT_TIMEOUT_SECS),
        })
    }

    /// Overrides the Transit engine mount path.
    pub fn with_mount(mut self, mount: impl Into<String>) -> Result<Self, CustodyError> {
        let mount = mount.into().trim_matches('/').to_owned();
        if mount.is_empty() || mount.contains("..") {
            return Err(CustodyError::Failed {
                reason: "invalid Vault Transit mount path",
            });
        }
        self.mount = mount;
        Ok(self)
    }

    /// Sets an optional Vault Enterprise namespace.
    #[must_use]
    pub fn with_namespace(mut self, namespace: impl Into<String>) -> Self {
        let ns = namespace.into().trim().to_owned();
        self.namespace = (!ns.is_empty()).then_some(ns);
        self
    }
}

/// Refuses non-loopback `http://` URLs so bearer tokens require TLS.
pub fn validate_vault_address(address: &str) -> Result<(), CustodyError> {
    if address.starts_with("https://") {
        return Ok(());
    }
    if let Some(rest) = address.strip_prefix("http://") {
        let host = rest
            .split('/')
            .next()
            .unwrap_or("")
            .split(':')
            .next()
            .unwrap_or("");
        if host == "127.0.0.1" || host == "localhost" || host == "[::1]" {
            return Ok(());
        }
        return Err(CustodyError::Failed {
            reason: "Vault address must use https:// for non-loopback hosts",
        });
    }
    Err(CustodyError::Failed {
        reason: "Vault address must start with https:// (or http:// on loopback)",
    })
}

/// Parses Vault Transit's `vault:vN:<base64_sig>` output and enforces 64-byte
/// Ed25519 signature length.
pub fn parse_transit_signature(raw: &str) -> Result<[u8; 64], CustodyError> {
    let mut parts = raw.splitn(3, ':');
    let prefix = parts.next().unwrap_or("");
    let version = parts.next().unwrap_or("");
    let b64 = parts.next().unwrap_or("");
    if prefix != "vault"
        || !version.starts_with('v')
        || version.len() < 2
        || !version[1..].bytes().all(|b| b.is_ascii_digit())
    {
        return Err(CustodyError::Failed {
            reason: "malformed Vault Transit signature prefix (expected vault:vN:...)",
        });
    }
    let decoded = BASE64
        .decode(b64.trim())
        .map_err(|_| CustodyError::Failed {
            reason: "Vault Transit signature is not valid base64",
        })?;
    decoded.try_into().map_err(|_| CustodyError::Failed {
        reason: "Vault Transit Ed25519 signature must be exactly 64 bytes",
    })
}

#[derive(Serialize)]
struct TransitSignBody {
    input: String,
}

#[derive(Deserialize)]
struct TransitSignEnvelope {
    data: TransitSignData,
}

#[derive(Deserialize)]
struct TransitSignData {
    signature: String,
}

/// Remote Ed25519 signer backed by HashiCorp Vault or OpenBao Transit.
pub struct VaultTransitBackend {
    config: VaultTransitConfig,
    client: Client,
    key_id: KeyId,
    public_key: [u8; 32],
}

impl VaultTransitBackend {
    /// Constructs a backend with a caller-verified 32-byte Ed25519 public key.
    pub fn new(config: VaultTransitConfig, public_key: [u8; 32]) -> Result<Self, CustodyError> {
        let client = Client::builder()
            .timeout(config.timeout)
            .build()
            .map_err(|_| CustodyError::Failed {
                reason: "failed to construct Vault HTTP client",
            })?;
        let key_id = derive_key_id(&public_key);
        Ok(Self {
            config,
            client,
            key_id,
            public_key,
        })
    }

    /// Calls `POST /v1/<mount>/sign/<key_name>` asynchronously and returns a
    /// verified-length 64-byte Ed25519 signature.
    pub async fn sign_async(&self, message: &[u8]) -> Result<Signature, CustodyError> {
        let url = format!(
            "{}/v1/{}/sign/{}",
            self.config.address, self.config.mount, self.config.key_name
        );
        let mut req = self
            .client
            .post(url)
            .header("X-Vault-Token", self.config.token.as_str())
            .json(&TransitSignBody {
                input: BASE64.encode(message),
            });
        if let Some(ns) = &self.config.namespace {
            req = req.header("X-Vault-Namespace", ns.as_str());
        }
        let resp = req.send().await.map_err(|_| CustodyError::Failed {
            reason: "Vault Transit sign request failed (network/timeout)",
        })?;
        if !resp.status().is_success() {
            return Err(CustodyError::Failed {
                reason: "Vault Transit rejected sign request",
            });
        }
        let env: TransitSignEnvelope = resp.json().await.map_err(|_| CustodyError::Failed {
            reason: "malformed Vault Transit JSON response",
        })?;
        let sig = parse_transit_signature(&env.data.signature)?;
        Ok(Signature(sig.to_vec()))
    }
}

impl SignerBackend for VaultTransitBackend {
    fn algorithm(&self) -> &'static str {
        "ed25519"
    }

    fn key_id(&self) -> KeyId {
        self.key_id
    }

    fn public_key(&self) -> Result<Vec<u8>, CustodyError> {
        Ok(self.public_key.to_vec())
    }

    fn sign(&self, message: &[u8]) -> Result<Signature, CustodyError> {
        // Execute on a clean current-thread runtime inside a dedicated worker
        // thread so sync callers work identically inside or outside Tokio.
        let msg = message.to_vec();
        let config = self.config.clone();
        let public_key = self.public_key;
        std::thread::spawn(move || {
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .map_err(|_| CustodyError::Failed {
                    reason: "failed to build Vault Transit worker runtime",
                })?;
            let backend = VaultTransitBackend::new(config, public_key)?;
            rt.block_on(backend.sign_async(&msg))
        })
        .join()
        .map_err(|_| CustodyError::Failed {
            reason: "Vault Transit worker thread panicked",
        })?
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::extract::State;
    use axum::http::{HeaderMap, StatusCode};
    use axum::routing::post;
    use axum::{Json, Router};
    use nexus_crypto::{verify_ed25519_receipt, Ed25519ReceiptSigner};
    use std::sync::Arc;
    use tokio::net::TcpListener;

    #[test]
    fn validates_vault_tls_policy() {
        assert!(validate_vault_address("https://vault.example.com:8200").is_ok());
        assert!(validate_vault_address("http://127.0.0.1:8200").is_ok());
        assert!(validate_vault_address("http://localhost:8200").is_ok());
        assert!(validate_vault_address("http://vault.example.com:8200").is_err());
        assert!(validate_vault_address("ftp://vault.example.com").is_err());
    }

    #[test]
    fn parses_transit_signature_prefix_and_length() {
        let sig = [0xABu8; 64];
        let encoded = format!("vault:v2:{}", BASE64.encode(sig));
        assert_eq!(parse_transit_signature(&encoded).unwrap(), sig);
        assert!(parse_transit_signature("bad:v1:AAAA").is_err());
        assert!(
            parse_transit_signature(&format!("vault:v1:{}", BASE64.encode([1u8; 32]))).is_err()
        );
    }

    #[derive(Clone)]
    struct MockVault {
        signer: Arc<Ed25519ReceiptSigner>,
        expected_token: &'static str,
        expected_ns: &'static str,
    }

    async fn mock_sign(
        State(mock): State<MockVault>,
        headers: HeaderMap,
        Json(body): Json<serde_json::Value>,
    ) -> (StatusCode, Json<serde_json::Value>) {
        if headers.get("x-vault-token").and_then(|v| v.to_str().ok()) != Some(mock.expected_token) {
            return (StatusCode::FORBIDDEN, Json(serde_json::json!({})));
        }
        if headers
            .get("x-vault-namespace")
            .and_then(|v| v.to_str().ok())
            != Some(mock.expected_ns)
        {
            return (StatusCode::FORBIDDEN, Json(serde_json::json!({})));
        }
        let input_b64 = body["input"].as_str().unwrap_or("");
        let msg = BASE64.decode(input_b64).unwrap();
        let sig = mock.signer.sign(&msg);
        (
            StatusCode::OK,
            Json(serde_json::json!({
                "data": { "signature": format!("vault:v1:{}", BASE64.encode(sig)) }
            })),
        )
    }

    #[tokio::test]
    async fn signs_against_mock_vault_openbao_transit_endpoint() {
        let signer = Arc::new(Ed25519ReceiptSigner::from_bytes(&[9u8; 32]));
        let pubkey = signer.public_key_bytes();
        let mock = MockVault {
            signer,
            expected_token: "s.test-token",
            expected_ns: "eu-prod",
        };
        let app = Router::new()
            .route("/v1/transit/sign/nexus-ed25519", post(mock_sign))
            .with_state(mock);
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });

        let cfg =
            VaultTransitConfig::new(format!("http://{addr}"), "nexus-ed25519", "s.test-token")
                .unwrap()
                .with_namespace("eu-prod");
        let backend = VaultTransitBackend::new(cfg, pubkey).unwrap();
        let sig = backend.sign_async(b"hello vault transit").await.unwrap();
        let sig_arr: [u8; 64] = sig.0.try_into().unwrap();
        verify_ed25519_receipt(&pubkey, b"hello vault transit", &sig_arr).unwrap();

        server.abort();
    }
}
