#![forbid(unsafe_code)]

use std::collections::HashMap;
use std::time::{Duration, Instant};

#[cfg(target_os = "linux")]
use std::path::Path;

use nx_assurance::spi::{CustodyError, KeyId, Signature};
use nx_crypto_ct::SecretKeyBytes;

const DEFAULT_MAX_MESSAGE_SIZE: usize = 65536;
const DEFAULT_SESSION_TIMEOUT_SECS: u64 = 300;
const DEFAULT_RATE_LIMIT_PER_PEER: u32 = 100;
const RATE_WINDOW_SECS: u64 = 60;
const KEY_ID_LEN: usize = 8;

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

/// Isolated K2 signing service: runs under a dedicated principal distinct from the agent.
/// Never exposes `read_key()`.
pub struct SignerService {
    service_principal: String,
    allowed_peers: Vec<String>,
    key_id: KeyId,
    _secret: SecretKeyBytes,
}

impl SignerService {
    pub fn new(
        service_principal: String,
        allowed_peers: Vec<String>,
        key_id: KeyId,
        secret: SecretKeyBytes,
    ) -> Result<Self, CustodyError> {
        if service_principal.eq_ignore_ascii_case("LocalSystem") {
            return Err(CustodyError::Failed {
                reason: "K2 service must not run as LocalSystem",
            });
        }
        Ok(Self {
            service_principal,
            allowed_peers,
            key_id,
            _secret: secret,
        })
    }

    pub fn sign_for_peer(
        &self,
        peer: &PeerPrincipal,
        key_id: &KeyId,
        _msg: &[u8],
    ) -> Result<Signature, CustodyError> {
        if peer.id == self.service_principal {
            return Err(CustodyError::Failed {
                reason: "agent and signer share principal (A4 violation)",
            });
        }
        if !self.allowed_peers.contains(&peer.id) {
            return Err(CustodyError::Locked);
        }
        if key_id != &self.key_id {
            return Err(CustodyError::Failed {
                reason: "unknown key_id",
            });
        }
        Err(CustodyError::Failed {
            reason: "K2 isolated signer backend not wired; refusing to emit zero signature",
        })
    }
}

/// Builds a `SignerService` from ACL inputs after validating them.
///
/// Validates that `service_principal` is not `LocalSystem` (case-insensitive),
/// that `allowed_peers` is non-empty and does not contain the service principal,
/// and that `key_id` is non-empty (exactly 8 bytes to form a `KeyId`).
pub fn setup_acl(
    service_principal: &str,
    allowed_peers: &[String],
    key_id: &[u8],
) -> Result<SignerService, CustodyError> {
    if service_principal.eq_ignore_ascii_case("LocalSystem") {
        return Err(CustodyError::Failed {
            reason: "service principal must not be LocalSystem",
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
    if key_id.len() != KEY_ID_LEN {
        return Err(CustodyError::Failed {
            reason: "key_id must be exactly 8 bytes",
        });
    }
    let mut kid = [0u8; KEY_ID_LEN];
    kid.copy_from_slice(&key_id[..KEY_ID_LEN]);
    let mut seed = [0u8; 32];
    seed[..KEY_ID_LEN].copy_from_slice(&kid);
    let secret = SecretKeyBytes::from_array(seed);
    SignerService::new(
        service_principal.to_string(),
        allowed_peers.to_vec(),
        KeyId(kid),
        secret,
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

    #[test]
    fn validate_channel_name_accepts_valid_names() {
        for name in ["chan_1", "a-b", "ABC", "peer-1_ch", "x"] {
            assert!(
                IpcChannel::validate_channel_name(name).is_ok(),
                "{name} should be valid"
            );
        }
    }

    #[test]
    fn validate_channel_name_rejects_empty() {
        assert!(IpcChannel::validate_channel_name("").is_err());
    }

    #[test]
    fn validate_channel_name_rejects_dot_dot() {
        assert!(IpcChannel::validate_channel_name("..").is_err());
        assert!(IpcChannel::validate_channel_name("a/../b").is_err());
    }

    #[test]
    fn validate_channel_name_rejects_absolute_paths() {
        assert!(IpcChannel::validate_channel_name("/abs/path").is_err());
        assert!(IpcChannel::validate_channel_name("\\\\abs\\path").is_err());
        assert!(IpcChannel::validate_channel_name("C:\\").is_err());
    }

    #[test]
    fn validate_channel_name_rejects_other_invalid_chars() {
        assert!(IpcChannel::validate_channel_name("bad name").is_err());
        assert!(IpcChannel::validate_channel_name("bad/name").is_err());
    }

    #[test]
    fn rate_ok_allows_up_to_limit_and_rejects_after() {
        let mut ch = IpcChannel::new("test-ch").unwrap();
        let mut allowed = 0;
        for _ in 0..DEFAULT_RATE_LIMIT_PER_PEER {
            if ch.rate_ok("peer-a") {
                allowed += 1;
            }
        }
        assert_eq!(allowed, DEFAULT_RATE_LIMIT_PER_PEER);
        assert!(!ch.rate_ok("peer-a"));
    }

    #[test]
    fn rate_ok_tracks_peers_independently() {
        let mut ch = IpcChannel::new("test-ch").unwrap();
        for _ in 0..DEFAULT_RATE_LIMIT_PER_PEER {
            assert!(ch.rate_ok("peer-a"));
        }
        assert!(!ch.rate_ok("peer-a"));
        // A different peer is not affected by peer-a's limit.
        assert!(ch.rate_ok("peer-b"));
    }

    #[test]
    fn ipc_channel_defaults() {
        let ch = IpcChannel::new("chan").unwrap();
        assert_eq!(ch.name(), "chan");
        assert_eq!(ch.max_message_size(), DEFAULT_MAX_MESSAGE_SIZE);
        assert_eq!(
            ch.session_timeout(),
            Duration::from_secs(DEFAULT_SESSION_TIMEOUT_SECS)
        );
        assert_eq!(ch.rate_limit_per_peer(), DEFAULT_RATE_LIMIT_PER_PEER);
    }

    #[test]
    fn setup_acl_rejects_localsystem() {
        let result = setup_acl("LocalSystem", &["peer".into()], &[1u8; 8]);
        assert!(matches!(result, Err(CustodyError::Failed { .. })));
    }

    #[test]
    fn setup_acl_rejects_localsystem_case_insensitive() {
        let result = setup_acl("localsystem", &["peer".into()], &[1u8; 8]);
        assert!(matches!(result, Err(CustodyError::Failed { .. })));
        let result = setup_acl("LOCALSYSTEM", &["peer".into()], &[1u8; 8]);
        assert!(matches!(result, Err(CustodyError::Failed { .. })));
    }

    #[test]
    fn setup_acl_rejects_shared_peer() {
        let result = setup_acl("signer", &["signer".into()], &[1u8; 8]);
        assert!(matches!(result, Err(CustodyError::Failed { .. })));
    }

    #[test]
    fn setup_acl_rejects_empty_peers() {
        let result = setup_acl("signer", &[], &[1u8; 8]);
        assert!(matches!(result, Err(CustodyError::Failed { .. })));
    }

    #[test]
    fn setup_acl_rejects_bad_key_id_len() {
        let result = setup_acl("signer", &["peer".into()], &[1u8; 4]);
        assert!(matches!(result, Err(CustodyError::Failed { .. })));
    }

    #[test]
    fn setup_acl_accepts_valid_config() {
        let svc = setup_acl("signer-svc", &["peer-a".into(), "peer-b".into()], &[1u8; 8]).unwrap();
        assert_eq!(svc.service_principal, "signer-svc");
        assert!(svc.allowed_peers.contains(&"peer-a".to_string()));
        assert!(svc.allowed_peers.contains(&"peer-b".to_string()));
    }

    #[test]
    fn verify_platform_returns_vec_without_panic() {
        let findings = verify_platform();
        assert!(!findings.is_empty());
        for f in &findings {
            assert!(!f.is_empty());
        }
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn verify_platform_windows_has_relevant_entry() {
        let findings = verify_platform();
        assert!(
            findings.iter().any(|f| f.contains("windows")),
            "windows findings: {findings:?}"
        );
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn verify_platform_macos_has_relevant_entry() {
        let findings = verify_platform();
        assert!(
            findings.iter().any(|f| f.contains("macos")),
            "macos findings: {findings:?}"
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn verify_platform_linux_has_relevant_entry() {
        let findings = verify_platform();
        assert!(
            findings.iter().any(|f| f.contains("linux")),
            "linux findings: {findings:?}"
        );
    }

    #[test]
    fn rejects_localsystem_and_shared_principal() {
        let kid = KeyId([1u8; 8]);
        assert!(SignerService::new(
            "LocalSystem".into(),
            vec!["proxy".into()],
            kid,
            SecretKeyBytes::from_array([2u8; 32]),
        )
        .is_err());

        let svc = SignerService::new(
            "sentinel-signer".into(),
            vec!["nexus-proxy".into()],
            kid,
            SecretKeyBytes::from_array([2u8; 32]),
        )
        .unwrap();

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

        // Authorized distinct peer still fails closed until a real K2 signer backend is wired
        let err = svc
            .sign_for_peer(
                &PeerPrincipal {
                    id: "nexus-proxy".into(),
                },
                &kid,
                b"msg",
            )
            .expect_err("must not emit zero-byte signature stub");
        assert!(
            matches!(err, CustodyError::Failed { reason } if reason.contains("refusing to emit zero signature"))
        );
    }
}
