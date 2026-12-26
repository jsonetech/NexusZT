//! Opt-in reporter for the anonymous global attestation counter.
//!
//! Strictly disabled by default: nothing leaves the host unless the operator
//! explicitly configures `telemetry.counter_url` (or `NEXUS_ZT_COUNTER_URL`),
//! sets `telemetry.counter_env = "production"`, and provides an opaque
//! `telemetry.counter_salt`.
//!
//! Only `(log_id_hash, tree_size, timestamp, app_tag, env, signature_b64)` is
//! transmitted (never `tenant_id`, payloads, receipt hashes, or secrets).
//! Reporting is asynchronous and fire-and-forget so counter outages can never
//! block or fail receipt sealing.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use nexus_acp::{encode_hex, ReceiptSigner};
use nexus_core::config::{Config, TelemetryConfig};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::anchor::worm::base64_std_encode;

/// Shared domain prefix verified identically by `services/attestation-counter`.
pub const COUNTER_MESSAGE_PREFIX: &str = "nexus-zt.counter/v1";

/// Request timeout when posting snapshots to the counter service.
const REPORT_TIMEOUT: Duration = Duration::from_secs(5);

/// Global opt-in reporter installed once during gateway bootstrap.
static GLOBAL_REPORTER: OnceLock<Arc<CounterReporter>> = OnceLock::new();

/// Signed snapshot posted to `POST /v1/counter/report`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CounterReport {
    /// Anonymous instance identifier: `SHA-256(salt || 0x0A || pubkey)` as 64 lowercase hex chars.
    pub log_id_hash: String,
    /// Optional raw Ed25519 public key (required only on first report to `open_signed` servers).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pubkey_b64: Option<String>,
    /// Current monotonic log tree size.
    pub tree_size: u64,
    /// Unix timestamp in seconds when this report was signed.
    pub timestamp: u64,
    /// Public category slug (e.g. `"sazn"`, `"kitkraft"`, `"other"`).
    pub app_tag: String,
    /// Always `"production"` when emitted by the reporter.
    pub env: String,
    /// Base64-encoded 64-byte Ed25519 signature over [`canonical_counter_message`].
    pub signature_b64: String,
}

/// Validated runtime settings for the opt-in counter reporter.
#[derive(Debug, Clone)]
pub struct ReporterSettings {
    /// Full endpoint URL (`<base>/v1/counter/report`).
    pub report_url: String,
    /// Public category tag bound into the signature.
    pub app_tag: String,
    /// Opaque per-instance salt for `log_id_hash`.
    pub salt: String,
    /// Debounce interval before flushing coalesced updates.
    pub debounce: Duration,
    /// Whether to attach `pubkey_b64` to every report.
    pub include_pubkey: bool,
}

impl ReporterSettings {
    /// Resolves settings from `[telemetry]` with optional `NEXUS_ZT_COUNTER_*`
    /// env overrides. Returns `Ok(None)` when disabled or not `"production"`.
    pub fn from_config_and_env(config: &Config) -> Result<Option<Self>, String> {
        let mut cfg = config.telemetry.clone().unwrap_or_default();
        if let Ok(val) = std::env::var("NEXUS_ZT_COUNTER_URL") {
            let trimmed = val.trim();
            if !trimmed.is_empty() {
                cfg.counter_url = Some(trimmed.to_owned());
            }
        }
        if let Ok(val) = std::env::var("NEXUS_ZT_COUNTER_ENV") {
            let trimmed = val.trim();
            if !trimmed.is_empty() {
                cfg.counter_env = trimmed.to_owned();
            }
        }
        if let Ok(val) = std::env::var("NEXUS_ZT_COUNTER_APP_TAG") {
            let trimmed = val.trim();
            if !trimmed.is_empty() {
                cfg.counter_app_tag = trimmed.to_owned();
            }
        }
        if let Ok(val) = std::env::var("NEXUS_ZT_COUNTER_SALT") {
            let trimmed = val.trim();
            if !trimmed.is_empty() {
                cfg.counter_salt = Some(trimmed.to_owned());
            }
        }
        Self::from_telemetry(&cfg)
    }

    /// Validates and normalizes a [`TelemetryConfig`].
    pub fn from_telemetry(cfg: &TelemetryConfig) -> Result<Option<Self>, String> {
        let Some(base_url) = cfg
            .counter_url
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        else {
            return Ok(None);
        };
        if cfg.counter_env.trim() != "production" {
            tracing::debug!(
                counter_env = %cfg.counter_env,
                "attestation counter reporter stays disabled outside production"
            );
            return Ok(None);
        }
        cfg.validate()?;
        let salt = cfg
            .counter_salt
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| "telemetry.counter_salt must not be empty".to_owned())?;
        let trimmed = base_url.trim_end_matches('/');
        let report_url = if trimmed.ends_with("/v1/counter/report") {
            trimmed.to_owned()
        } else {
            format!("{trimmed}/v1/counter/report")
        };
        Ok(Some(Self {
            report_url,
            app_tag: cfg.counter_app_tag.trim().to_owned(),
            salt: salt.to_owned(),
            debounce: Duration::from_secs(cfg.counter_debounce_secs),
            include_pubkey: cfg.counter_include_pubkey,
        }))
    }
}

/// Exact canonical message signed by Rust and verified by WebCrypto Ed25519.
#[must_use]
pub fn canonical_counter_message(
    log_id_hash: &str,
    tree_size: u64,
    timestamp: u64,
    app_tag: &str,
) -> String {
    format!("{COUNTER_MESSAGE_PREFIX}\n{log_id_hash}\n{tree_size}\n{timestamp}\n{app_tag}")
}

/// Computes the anonymous instance identifier: `SHA-256(salt || 0x0A || pubkey)`.
#[must_use]
pub fn compute_log_id_hash(salt: &str, pubkey_bytes: &[u8; 32]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(salt.as_bytes());
    hasher.update([0x0A]);
    hasher.update(pubkey_bytes);
    let digest = hasher.finalize();
    encode_hex(&digest)
}

/// Signs one anonymous `tree_size` snapshot using the log's Ed25519 key.
pub fn build_signed_report<S: ReceiptSigner>(
    signer: &S,
    salt: &str,
    tree_size: u64,
    timestamp: u64,
    app_tag: &str,
    include_pubkey: bool,
) -> Result<CounterReport, String> {
    let pubkey = signer.public_key_bytes();
    let log_id_hash = compute_log_id_hash(salt, &pubkey);
    let message = canonical_counter_message(&log_id_hash, tree_size, timestamp, app_tag);
    let signature = signer
        .sign(message.as_bytes())
        .map_err(|err| format!("failed to sign attestation counter report: {err}"))?;
    if signature.len() != 64 {
        return Err(format!(
            "expected 64-byte Ed25519 signature, got {} bytes",
            signature.len()
        ));
    }
    Ok(CounterReport {
        log_id_hash,
        pubkey_b64: include_pubkey.then(|| base64_std_encode(&pubkey)),
        tree_size,
        timestamp,
        app_tag: app_tag.to_owned(),
        env: "production".to_owned(),
        signature_b64: base64_std_encode(&signature),
    })
}

/// Asynchronous coalescing reporter pushing only the highest `tree_size` per `log_id_hash`.
pub struct CounterReporter {
    settings: ReporterSettings,
    pending: Arc<Mutex<HashMap<String, CounterReport>>>,
    notify: Arc<tokio::sync::Notify>,
}

impl CounterReporter {
    /// Creates a reporter and spawns its background sender task on the current
    /// Tokio runtime (if available).
    #[must_use]
    pub fn start(settings: ReporterSettings) -> Arc<Self> {
        let pending: Arc<Mutex<HashMap<String, CounterReport>>> =
            Arc::new(Mutex::new(HashMap::new()));
        let notify = Arc::new(tokio::sync::Notify::new());
        let reporter = Arc::new(Self {
            settings: settings.clone(),
            pending: pending.clone(),
            notify: notify.clone(),
        });

        if let Ok(handle) = tokio::runtime::Handle::try_current() {
            let client = reqwest::Client::builder()
                .timeout(REPORT_TIMEOUT)
                .build()
                .ok();
            if let Some(client) = client {
                handle.spawn(run_flush_loop(settings, pending, notify, client));
            } else {
                tracing::warn!("failed to build HTTP client for attestation counter reporter");
            }
        } else {
            tracing::debug!(
                "no active Tokio runtime; counter reporter background loop not spawned"
            );
        }
        reporter
    }

    /// Enqueues a signed snapshot, coalescing out-of-order reports monotonically.
    pub fn enqueue(&self, report: CounterReport) {
        let mut map = self
            .pending
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let should_replace = map
            .get(&report.log_id_hash)
            .is_none_or(|prev| report.tree_size > prev.tree_size);
        if should_replace {
            map.insert(report.log_id_hash.clone(), report);
            drop(map);
            self.notify.notify_one();
        }
    }

    /// Returns reporter settings (for logging/tests).
    #[must_use]
    pub fn settings(&self) -> &ReporterSettings {
        &self.settings
    }
}

async fn run_flush_loop(
    settings: ReporterSettings,
    pending: Arc<Mutex<HashMap<String, CounterReport>>>,
    notify: Arc<tokio::sync::Notify>,
    client: reqwest::Client,
) {
    loop {
        notify.notified().await;
        if !settings.debounce.is_zero() {
            tokio::time::sleep(settings.debounce).await;
        }
        let batch: Vec<CounterReport> = {
            let mut map = pending
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            map.drain().map(|(_, report)| report).collect()
        };
        for report in batch {
            match client.post(&settings.report_url).json(&report).send().await {
                Ok(resp) if resp.status().is_success() => {
                    tracing::debug!(
                        tree_size = report.tree_size,
                        app_tag = %report.app_tag,
                        "reported production attestation count"
                    );
                }
                Ok(resp) => {
                    tracing::warn!(
                        status = %resp.status(),
                        tree_size = report.tree_size,
                        "attestation counter rejected report"
                    );
                }
                Err(err) => {
                    tracing::debug!(
                        error = %err,
                        tree_size = report.tree_size,
                        "attestation counter report failed (seal unaffected)"
                    );
                }
            }
        }
    }
}

/// Installs the global opt-in reporter once during gateway bootstrap.
pub fn install_global(config: &Config) -> Result<bool, String> {
    let Some(settings) = ReporterSettings::from_config_and_env(config)? else {
        return Ok(false);
    };
    if GLOBAL_REPORTER.get().is_some() {
        return Ok(true);
    }
    tracing::info!(
        report_url = %settings.report_url,
        app_tag = %settings.app_tag,
        debounce_secs = settings.debounce.as_secs(),
        "global attestation counter reporter enabled (opt-in production mode)"
    );
    let _ = GLOBAL_REPORTER.set(CounterReporter::start(settings));
    Ok(true)
}

/// Fire-and-forget notification invoked right after a new receipt is committed.
///
/// No-op unless the operator explicitly opted into production reporting.
pub fn notify_sealed<S: ReceiptSigner>(signer: &S, tree_size: u64) {
    let Some(reporter) = GLOBAL_REPORTER.get() else {
        return;
    };
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    match build_signed_report(
        signer,
        &reporter.settings.salt,
        tree_size,
        timestamp,
        &reporter.settings.app_tag,
        reporter.settings.include_pubkey,
    ) {
        Ok(report) => reporter.enqueue(report),
        Err(err) => tracing::warn!(error = %err, "failed to prepare attestation counter report"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nexus_acp::decode_hex;
    use nexus_acp_nexus::CryptoReceiptSigner;
    use nexus_crypto::{verify_ed25519_receipt, Ed25519ReceiptSigner};

    #[test]
    fn canonical_message_matches_worker_contract() {
        let hash = "a".repeat(64);
        assert_eq!(
            canonical_counter_message(&hash, 42, 1_798_270_000, "sazn"),
            format!("nexus-zt.counter/v1\n{hash}\n42\n1798270000\nsazn")
        );
    }

    #[test]
    fn disabled_by_default_and_outside_production() {
        let cfg = Config::default();
        assert!(ReporterSettings::from_config_and_env(&cfg)
            .expect("default config is valid")
            .is_none());

        let dev = TelemetryConfig {
            counter_url: Some("https://counter.example.com".to_owned()),
            counter_env: "development".to_owned(),
            counter_salt: Some("salt".to_owned()),
            ..TelemetryConfig::default()
        };
        assert!(ReporterSettings::from_telemetry(&dev)
            .expect("dev env stays disabled")
            .is_none());
    }

    #[test]
    fn rejects_insecure_non_loopback_url_and_missing_salt() {
        let insecure = TelemetryConfig {
            counter_url: Some("http://counter.example.com".to_owned()),
            counter_env: "production".to_owned(),
            counter_salt: Some("salt".to_owned()),
            ..TelemetryConfig::default()
        };
        assert!(ReporterSettings::from_telemetry(&insecure).is_err());

        let missing_salt = TelemetryConfig {
            counter_url: Some("https://counter.example.com".to_owned()),
            counter_env: "production".to_owned(),
            counter_salt: None,
            ..TelemetryConfig::default()
        };
        assert!(ReporterSettings::from_telemetry(&missing_salt).is_err());

        let loopback = TelemetryConfig {
            counter_url: Some("http://127.0.0.1:8787".to_owned()),
            counter_env: "production".to_owned(),
            counter_app_tag: "sazn".to_owned(),
            counter_salt: Some("opaque-salt".to_owned()),
            counter_debounce_secs: 0,
            counter_include_pubkey: true,
        };
        let resolved = ReporterSettings::from_telemetry(&loopback)
            .expect("loopback production config succeeds")
            .expect("reporter enabled");
        assert_eq!(
            resolved.report_url,
            "http://127.0.0.1:8787/v1/counter/report"
        );
    }

    #[test]
    fn signed_report_verifies_strictly_with_ed25519() {
        let inner = Ed25519ReceiptSigner::from_bytes(&[7u8; 32]);
        let signer = CryptoReceiptSigner::new(inner);
        let report = build_signed_report(&signer, "sazn-salt", 19, 1_798_270_000, "sazn", true)
            .expect("sign report");
        assert_eq!(report.log_id_hash.len(), 64);
        assert_eq!(report.env, "production");
        assert_eq!(report.app_tag, "sazn");
        assert_eq!(report.tree_size, 19);
        assert!(report.pubkey_b64.is_some());

        let expected_hash = compute_log_id_hash("sazn-salt", &signer.public_key_bytes());
        assert_eq!(report.log_id_hash, expected_hash);

        let message = canonical_counter_message(
            &report.log_id_hash,
            report.tree_size,
            report.timestamp,
            &report.app_tag,
        );
        let raw_sig = signer.sign(message.as_bytes()).expect("re-sign");
        let sig_arr: [u8; 64] = raw_sig.try_into().expect("64-byte Ed25519 signature");
        verify_ed25519_receipt(&signer.public_key_bytes(), message.as_bytes(), &sig_arr)
            .expect("Ed25519 signature must verify");
        assert_eq!(
            encode_hex(&decode_hex(&report.log_id_hash).expect("valid hex")),
            report.log_id_hash
        );
    }

    #[test]
    fn enqueue_coalesces_monotonically_per_log_id_hash() {
        let settings = ReporterSettings {
            report_url: "http://127.0.0.1:8787/v1/counter/report".to_owned(),
            app_tag: "sazn".to_owned(),
            salt: "salt".to_owned(),
            debounce: Duration::from_secs(60),
            include_pubkey: false,
        };
        let reporter = CounterReporter::start(settings);
        let signer = CryptoReceiptSigner::new(Ed25519ReceiptSigner::from_bytes(&[3u8; 32]));
        let r5 = build_signed_report(&signer, "salt", 5, 1_798_270_000, "sazn", false).unwrap();
        let r3 = build_signed_report(&signer, "salt", 3, 1_798_270_001, "sazn", false).unwrap();
        let r9 = build_signed_report(&signer, "salt", 9, 1_798_270_002, "sazn", false).unwrap();
        reporter.enqueue(r5);
        reporter.enqueue(r3);
        reporter.enqueue(r9);

        let pending = reporter.pending.lock().unwrap();
        assert_eq!(pending.len(), 1);
        assert_eq!(pending.values().next().unwrap().tree_size, 9);
    }
}
