#![forbid(unsafe_code)]

pub mod backend;
pub mod ipc;
#[cfg(feature = "vault")]
pub mod vault;

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

#[cfg(target_os = "linux")]
use std::path::Path;

use nx_assurance::spi::{CustodyError, KeyId, Signature};
use nx_crypto_ct::ct_eq;

pub use backend::{derive_key_id, LocalEnvelopeBackend, SignerBackend};

const DEFAULT_MAX_MESSAGE_SIZE: usize = 65536;
const DEFAULT_SESSION_TIMEOUT_SECS: u64 = 300;
const DEFAULT_RATE_LIMIT_PER_PEER: u32 = 100;
const RATE_WINDOW_SECS: u64 = 60;

/// Local IPC channel name and per-peer rate tracking for the K2 custody service.
///
/// Channel names are restricted to a safe, portable alphabet so they can be
/// used as filesystem-friendly identifiers without path-traversal or
/// absolute-path surprises.
pub struct IpcChannel {
    name: String,
    max_message_size: usize,
    session_timeout: Duration,
    rate_limit_per_peer: u32,
    attempts: HashMap<String, Vec<Instant>>,
}

impl IpcChannel {
    pub fn new(name: &str) -> Result<Self, String> {
        Self::validate_channel_name(name)?;
        Ok(Self {
            name: name.to_string(),
            max_message_size: DEFAULT_MAX_MESSAGE_SIZE,
            session_timeout: Duration::from_secs(DEFAULT_SESSION_TIMEOUT_SECS),
            rate_limit_per_peer: DEFAULT_RATE_LIMIT_PER_PEER,
            attempts: HashMap::new(),
        })
    }

    /// Validates an IPC channel name.
    ///
    /// Allowed characters: alphanumeric, underscore (`_`) and hyphen (`-`).
    /// Rejects empty names, `..` path segments, and absolute paths.
    pub fn validate_channel_name(name: &str) -> Result<(), String> {
        if name.is_empty() {
            return Err("channel name must not be empty".to_string());
        }
        if name.contains("..") {
            return Err("channel name must not contain '..'".to_string());
        }
        if name.starts_with('/') || name.starts_with('\\') {
            return Err("channel name must not be an absolute path".to_string());
        }
        if name.len() >= 2 && name.as_bytes()[1] == b':' {
            return Err("channel name must not be a Windows drive absolute path".to_string());
        }
        for ch in name.chars() {
            if !(ch.is_alphanumeric() || ch == '_' || ch == '-') {
                return Err(format!("invalid character in channel name: '{ch}'"));
            }
        }
        Ok(())
    }

    /// Returns `true` while `peer_id` is within its per-minute rate limit,
    /// recording the attempt. Returns `false` once the limit is reached.
    ///
    /// Uses a simple sliding window over `std::time::Instant` timestamps.
    pub fn rate_ok(&mut self, peer_id: &str) -> bool {
        let now = Instant::now();
        let window = Duration::from_secs(RATE_WINDOW_SECS);
        let entry = self.attempts.entry(peer_id.to_string()).or_default();
        entry.retain(|t| now.duration_since(*t) < window);
        if entry.len() >= self.rate_limit_per_peer as usize {
            return false;
        }
        entry.push(now);
        true
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn max_message_size(&self) -> usize {
        self.max_message_size
    }

    pub fn session_timeout(&self) -> Duration {
        self.session_timeout
    }

    pub fn rate_limit_per_peer(&self) -> u32 {
        self.rate_limit_per_peer
    }
}

/// Isolated K2 signing service: runs under a dedicated principal distinct from
/// the agent and delegates signing to an encapsulated [`SignerBackend`].
/// Never exposes `read_key()`.
pub struct SignerService {
    service_principal: String,
    allowed_peers: Vec<String>,
    backend: Arc<dyn SignerBackend>,
}

impl SignerService {
    /// Constructs a service enforcing principal separation (A4) and delegating
    /// cryptographic signing to `backend`.
    pub fn new(
        service_principal: String,
        allowed_peers: Vec<String>,
        backend: Arc<dyn SignerBackend>,
    ) -> Result<Self, CustodyError> {
        if service_principal.eq_ignore_ascii_case("LocalSystem") {
            return Err(CustodyError::Failed {
                reason: "K2 service must not run as LocalSystem",
            });
        }
        if service_principal.eq_ignore_ascii_case("root") {
            return Err(CustodyError::Failed {
                reason: "K2 service must not run as root",
            });
        }
        Ok(Self {
            service_principal,
            allowed_peers,
            backend,
        })
    }

    /// Returns the algorithm name advertised by the underlying backend.
    #[must_use]
    pub fn algorithm(&self) -> &'static str {
        self.backend.algorithm()
    }

    /// Returns the canonical `KeyId` managed by this service.
    #[must_use]
    pub fn key_id(&self) -> KeyId {
        self.backend.key_id()
    }

    /// Returns the public verifying key (never private material).
    pub fn public_key(&self) -> Result<Vec<u8>, CustodyError> {
        self.backend.public_key()
    }

    /// Signs `msg` on behalf of an authorized, distinct peer principal.
    pub fn sign_for_peer(
        &self,
        peer: &PeerPrincipal,
        key_id: &KeyId,
        msg: &[u8],
    ) -> Result<Signature, CustodyError> {
        if peer.id.eq_ignore_ascii_case(&self.service_principal) {
            return Err(CustodyError::Failed {
                reason: "agent and signer share principal (A4 violation)",
            });
        }
        if !self.allowed_peers.iter().any(|p| p == &peer.id) {
            return Err(CustodyError::Locked);
        }
        let expected = self.backend.key_id();
        if !ct_eq(&key_id.0, &expected.0) {
            return Err(CustodyError::Failed {
                reason: "unknown key_id",
            });
        }
        self.backend.sign(msg)
    }
}

/// Builds a [`SignerService`] from ACL inputs and an explicit [`SignerBackend`].
///
/// Validates that `service_principal` is neither `LocalSystem` nor `root`
/// (case-insensitive), that `allowed_peers` is non-empty, and that it does not
/// contain `service_principal`. Never synthesizes or zero-pads key material.
pub fn setup_acl(
    service_principal: &str,
    allowed_peers: &[String],
    backend: Arc<dyn SignerBackend>,
) -> Result<SignerService, CustodyError> {
    if service_principal.eq_ignore_ascii_case("LocalSystem") {
        return Err(CustodyError::Failed {
            reason: "service principal must not be LocalSystem",
        });
    }
    if service_principal.eq_ignore_ascii_case("root") {
        return Err(CustodyError::Failed {
            reason: "service principal must not be root",
        });
    }
    if allowed_peers.is_empty() {
        return Err(CustodyError::Failed {
            reason: "allowed_peers must not be empty",
        });
    }
    if allowed_peers
        .iter()
        .any(|peer| peer.eq_ignore_ascii_case(service_principal))
    {
        return Err(CustodyError::Failed {
            reason: "allowed_peers must not contain the service principal",
        });
    }
    SignerService::new(
        service_principal.to_string(),
        allowed_peers.to_vec(),
        backend,
    )
}

/// Honest platform capability findings for the K2 custody service.
///
/// Never fails; returns warnings only. Never claims a capability that cannot be
/// confirmed from the standard library alone.
pub fn verify_platform() -> Vec<String> {
    let mut findings: Vec<String> = Vec::new();

    #[cfg(target_os = "windows")]
    {
        findings.push(
            "windows: Hyper-V requires Pro/Enterprise/Server edition; Home edition is excluded"
                .to_string(),
        );
        findings.push(
            "windows: edition detection is not implemented via std; edition cannot be confirmed"
                .to_string(),
        );
    }

    #[cfg(target_os = "macos")]
    {
        findings.push(
            "macos: ESF entitlement (com.apple.security.device.encryption.*) check not implemented; documented but unverified"
                .to_string(),
        );
    }

    #[cfg(target_os = "linux")]
    {
        findings.push(format!(
            "linux: /dev/kvm available: {}",
            Path::new("/dev/kvm").exists()
        ));
        findings.push(format!(
            "linux: unprivileged userns sysctl path exists: {}",
            Path::new("/proc/sys/kernel/unprivileged_userns_clone").exists()
        ));
    }

    findings.push(format!("platform: {}", std::env::consts::OS));
    findings
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PeerPrincipal {
    pub id: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::encode_hex;
    use crate::ipc::{dispatch_ipc_frame, read_frame, write_frame, IpcSignRequest};
    use base64::engine::general_purpose::STANDARD as BASE64;
    use base64::Engine as _;
    use nexus_crypto::verify_ed25519_receipt;
    use nx_crypto_ct::SecretKeyBytes;
    use std::io::Cursor;

    fn test_backend() -> Arc<dyn SignerBackend> {
        Arc::new(LocalEnvelopeBackend::from_secret_seed(
            SecretKeyBytes::from_array([0x33u8; 32]),
        ))
    }

    #[test]
    fn validate_channel_name_accepts_valid_names() {
        for name in ["chan_1", "a-b", "ABC", "peer-1_ch", "x"] {
            assert!(IpcChannel::validate_channel_name(name).is_ok());
        }
    }

    #[test]
    fn validate_channel_name_rejects_invalid_inputs() {
        for bad in [
            "",
            "..",
            "a/../b",
            "/abs/path",
            "\\\\abs\\path",
            "C:\\",
            "bad name",
            "bad/name",
        ] {
            assert!(IpcChannel::validate_channel_name(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn rate_ok_tracks_peers_independently() {
        let mut ch = IpcChannel::new("test-ch").unwrap();
        for _ in 0..DEFAULT_RATE_LIMIT_PER_PEER {
            assert!(ch.rate_ok("peer-a"));
        }
        assert!(!ch.rate_ok("peer-a"));
        assert!(ch.rate_ok("peer-b"));
    }

    #[test]
    fn setup_acl_enforces_principal_rules() {
        let backend = test_backend();
        assert!(setup_acl("LocalSystem", &["peer".into()], backend.clone()).is_err());
        assert!(setup_acl("localsystem", &["peer".into()], backend.clone()).is_err());
        assert!(setup_acl("root", &["peer".into()], backend.clone()).is_err());
        assert!(setup_acl("signer", &["signer".into()], backend.clone()).is_err());
        assert!(setup_acl("signer", &[], backend.clone()).is_err());
        assert!(setup_acl("signer-svc", &["peer-a".into()], backend).is_ok());
    }

    #[test]
    fn signs_real_ed25519_for_authorized_distinct_peer_only() {
        let backend = test_backend();
        let kid = backend.key_id();
        let pubkey: [u8; 32] = backend.public_key().unwrap().try_into().unwrap();
        let svc = setup_acl("sentinel-signer", &["nexus-proxy".into()], backend).unwrap();

        // Shared principal rejected (A4)
        assert!(svc
            .sign_for_peer(
                &PeerPrincipal {
                    id: "sentinel-signer".into()
                },
                &kid,
                b"msg"
            )
            .is_err());

        // Unauthorized peer locked
        assert!(matches!(
            svc.sign_for_peer(&PeerPrincipal { id: "rogue".into() }, &kid, b"msg"),
            Err(CustodyError::Locked)
        ));

        // Wrong key id rejected
        assert!(svc
            .sign_for_peer(
                &PeerPrincipal {
                    id: "nexus-proxy".into()
                },
                &KeyId([0xffu8; 8]),
                b"msg"
            )
            .is_err());

        // Authorized peer gets a mathematically valid Ed25519 signature
        let sig = svc
            .sign_for_peer(
                &PeerPrincipal {
                    id: "nexus-proxy".into(),
                },
                &kid,
                b"canonical payload",
            )
            .unwrap();
        let sig_arr: [u8; 64] = sig.0.try_into().unwrap();
        verify_ed25519_receipt(&pubkey, b"canonical payload", &sig_arr).unwrap();
    }

    #[test]
    fn ipc_framing_and_dispatch_verify_end_to_end() {
        let backend = test_backend();
        let kid = backend.key_id();
        let pubkey: [u8; 32] = backend.public_key().unwrap().try_into().unwrap();
        let svc = setup_acl("sentinel-signer", &["nexus-proxy".into()], backend).unwrap();
        let mut channel = IpcChannel::new("k2-ipc").unwrap();

        let req = IpcSignRequest {
            request_id: "req-1".into(),
            key_id_hex: encode_hex(&kid.0),
            message_b64: BASE64.encode(b"ipc signed payload"),
        };
        let encoded = serde_json::to_vec(&req).unwrap();
        let mut wire = Vec::new();
        write_frame(&mut wire, &encoded, channel.max_message_size()).unwrap();
        let decoded_frame =
            read_frame(&mut Cursor::new(&wire), channel.max_message_size()).unwrap();
        let resp = dispatch_ipc_frame(
            &svc,
            &mut channel,
            &PeerPrincipal {
                id: "nexus-proxy".into(),
            },
            &decoded_frame,
        );
        assert!(resp.ok, "{resp:?}");
        let sig_vec = BASE64.decode(resp.signature_b64.unwrap()).unwrap();
        let sig_arr: [u8; 64] = sig_vec.try_into().unwrap();
        verify_ed25519_receipt(&pubkey, b"ipc signed payload", &sig_arr).unwrap();

        // Oversized frame rejected before allocation
        let too_big = (channel.max_message_size() as u32 + 1).to_be_bytes();
        assert!(read_frame(&mut Cursor::new(too_big), channel.max_message_size()).is_err());
    }

    #[test]
    fn verify_platform_returns_findings() {
        let findings = verify_platform();
        assert!(!findings.is_empty());
    }
}
