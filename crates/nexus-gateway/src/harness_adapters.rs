// SPDX-License-Identifier: Apache-2.0
//! Live external I/O adapters for `nexus-harness-core`.
//!
//! Keeps `nexus-harness-core` pure and `#![forbid(unsafe_code)]` while
//! providing real, timeout-bounded, fail-closed OS/network transports here in
//! `nexus-gateway`:
//! 1. **SSH transport** (`tokio::process::Command("ssh")` with strict host-key
//!    checking, batch mode, option-injection rejection, and byte caps).
//! 2. **LSP stdio client** (JSON-RPC 2.0 `Content-Length` framing over piped
//!    child `stdin`/`stdout` with `kill_on_drop(true)`).
//! 3. **OTel HTTP exporter** (network OTLP/JSON export backed by
//!    `nexus_harness_core::ByteBoundedQueue`).
//! 4. **TTS/STT HTTP adapters** (OpenAI-compatible `/audio/speech` and
//!    `/audio/transcriptions` endpoints configured via `NEXUS_ZT_TTS_URL` and
//!    `NEXUS_ZT_STT_URL`).
//! 5. **SSRF-hardened web fetch** (scheme allowlist, private/loopback IP
//!    blocking by default, redirect cap, byte cap, timeout).

use std::net::IpAddr;
use std::process::Stdio;
use std::time::Duration;

use nexus_harness_core::{validate_ssh_config, ByteBoundedQueue, SshConfig};
use reqwest::Url;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::process::Command;

/// Default maximum bytes captured from stdout/stderr or HTTP bodies.
pub const DEFAULT_ADAPTER_MAX_BYTES: usize = 64 * 1024;
/// Hard upper bound for adapter HTTP body capture.
pub const HARD_ADAPTER_MAX_BYTES: usize = 256 * 1024;
/// Hard upper bound for adapter request timeouts.
pub const HARD_ADAPTER_TIMEOUT_MS: u64 = 30_000;

/// Returns `true` if `url` uses HTTPS, or HTTP solely on a loopback host.
fn is_allowed_transport_url(url: &Url) -> bool {
    match url.scheme() {
        "https" => true,
        "http" => is_loopback_host(url.host_str().unwrap_or_default()),
        _ => false,
    }
}

fn is_loopback_host(host: &str) -> bool {
    let trimmed = host.trim_matches(|c| c == '[' || c == ']');
    if trimmed.eq_ignore_ascii_case("localhost") {
        return true;
    }
    trimmed.parse::<IpAddr>().is_ok_and(|ip| ip.is_loopback())
}

fn is_private_or_special_v4(v4: std::net::Ipv4Addr) -> bool {
    v4.is_private()
        || v4.is_loopback()
        || v4.is_link_local()
        || v4.is_broadcast()
        || v4.is_documentation()
        || v4.is_unspecified()
        || v4.is_multicast()
        || (v4.octets()[0] == 100 && (64..=127).contains(&v4.octets()[1]))
}

fn is_private_or_special_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => is_private_or_special_v4(v4),
        IpAddr::V6(v6) => {
            let s = v6.segments();
            if v6.is_loopback()
                || v6.is_unspecified()
                || v6.is_multicast()
                // Unique local fc00::/7 and link-local fe80::/10.
                || ((s[0] & 0xfe00) == 0xfc00)
                || ((s[0] & 0xffc0) == 0xfe80)
                // Deprecated site-local fec0::/10 (RFC 3879).
                || ((s[0] & 0xffc0) == 0xfec0)
            {
                return true;
            }
            // IPv4-mapped ::ffff:0:0/96 (RFC 4291).
            if let Some(v4) = v6.to_ipv4_mapped() {
                return is_private_or_special_v4(v4);
            }
            let embedded_v4 =
                || std::net::Ipv4Addr::from((u32::from(s[6]) << 16) | u32::from(s[7]));
            // SIIT translation prefix ::ffff:0:0:0/96 (RFC 6052), distinct
            // from IPv4-mapped ::ffff:0:0/96.
            if s[0] == 0 && s[1] == 0 && s[2] == 0 && s[3] == 0 && s[4] == 0xffff && s[5] == 0 {
                return is_private_or_special_v4(embedded_v4());
            }
            // IPv4-compatible ::/96 (deprecated) and IPv4-translatable ::/96.
            if s[0] == 0 && s[1] == 0 && s[2] == 0 && s[3] == 0 && s[4] == 0 && s[5] == 0 {
                return is_private_or_special_v4(embedded_v4());
            }
            // Well-known NAT64 64:ff9b::/96 (RFC 6052).
            if s[0] == 0x0064 && s[1] == 0xff9b && s[2] == 0 && s[3] == 0 && s[4] == 0 && s[5] == 0
            {
                return is_private_or_special_v4(embedded_v4());
            }
            // Local-use NAT64 64:ff9b:1::/48 (RFC 8215): fail closed.
            if s[0] == 0x0064 && s[1] == 0xff9b && s[2] == 1 {
                return true;
            }
            // 6to4 2002::/16 (RFC 3056): embedded IPv4 spans s[1] and s[2].
            if s[0] == 0x2002 {
                let v4_bits = (u32::from(s[1]) << 16) | u32::from(s[2]);
                return is_private_or_special_v4(std::net::Ipv4Addr::from(v4_bits));
            }
            // Teredo 2001::/32 (RFC 4380): server IPv4 in s[2], client IPv4
            // obfuscated in s[3] -> fail closed on the whole prefix.
            s[0] == 0x2001 && s[1] == 0
        }
    }
}

/// Fail-closed `reqwest::dns::Resolve` implementation that only ever returns
/// the pre-validated `SocketAddr`s, preventing DNS rebinding between policy
/// validation and TCP/TLS connect.
struct PinnedResolver {
    host: String,
    addrs: Vec<std::net::SocketAddr>,
}

impl reqwest::dns::Resolve for PinnedResolver {
    fn resolve(&self, name: reqwest::dns::Name) -> reqwest::dns::Resolving {
        let expected = self
            .host
            .trim_matches(|c| c == '[' || c == ']')
            .to_ascii_lowercase();
        let requested = name
            .as_str()
            .trim_matches(|c| c == '[' || c == ']')
            .to_ascii_lowercase();
        let result = if requested == expected {
            Ok(Box::new(self.addrs.clone().into_iter()) as reqwest::dns::Addrs)
        } else {
            Err(format!("refusing unpinned DNS resolution for '{requested}'").into())
        };
        Box::pin(std::future::ready(result))
    }
}

/// Validates `url` against SSRF policy and returns it together with every
/// checked `SocketAddr`, so callers can pin those addresses at connect time.
async fn resolve_validated_url(raw: &str) -> Result<(Url, Vec<std::net::SocketAddr>), String> {
    let url = Url::parse(raw).map_err(|e| format!("invalid URL: {e}"))?;
    if !matches!(url.scheme(), "http" | "https") {
        return Err("only http:// and https:// schemes are allowed".into());
    }
    let host = url
        .host_str()
        .ok_or_else(|| "URL must include a host".to_owned())?;
    let trimmed = host.trim_matches(|c| c == '[' || c == ']');
    let port = url.port_or_known_default().unwrap_or(80);
    let addrs: Vec<std::net::SocketAddr> = if let Ok(ip) = trimmed.parse::<IpAddr>() {
        if is_private_or_special_ip(ip) {
            return Err(format!("blocked private/special IP address: {ip}"));
        }
        vec![std::net::SocketAddr::new(ip, port)]
    } else {
        let resolved = tokio::net::lookup_host((trimmed, port))
            .await
            .map_err(|e| format!("DNS resolution failed for {trimmed}: {e}"))?;
        let mut checked = Vec::new();
        for addr in resolved {
            if is_private_or_special_ip(addr.ip()) {
                return Err(format!(
                    "blocked host '{trimmed}' resolving to private/special IP {}",
                    addr.ip()
                ));
            }
            checked.push(addr);
        }
        if checked.is_empty() {
            return Err(format!("DNS returned no addresses for {trimmed}"));
        }
        checked
    };
    Ok((url, addrs))
}

fn reject_unsafe_ssh_token(token: &str, label: &str) -> Result<(), String> {
    if token.is_empty()
        || token.starts_with('-')
        || token.chars().any(|c| c.is_whitespace() || c.is_control())
    {
        return Err(format!("unsafe {label}: must not be empty, start with '-', or contain whitespace/control chars"));
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// 1. Live SSH transport adapter
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SshProbeResult {
    pub valid_config: bool,
    pub ssh_available: bool,
    pub ssh_version: Option<String>,
    pub host: String,
    pub command_preview: Vec<String>,
}

/// Validates an [`SshConfig`], builds the hardened `ssh` argv, and probes local `ssh -V`.
pub async fn probe_ssh_transport(cfg: &SshConfig) -> Result<SshProbeResult, String> {
    validate_ssh_config(cfg).map_err(|e| e.to_string())?;
    reject_unsafe_ssh_token(&cfg.host, "host")?;
    reject_unsafe_ssh_token(&cfg.helper, "helper")?;

    let timeout_secs = cfg
        .request_timeout_ms
        .unwrap_or(10_000)
        .clamp(1_000, HARD_ADAPTER_TIMEOUT_MS)
        / 1_000;
    let argv = vec![
        "ssh".to_owned(),
        "-o".to_owned(),
        "BatchMode=yes".to_owned(),
        "-o".to_owned(),
        "StrictHostKeyChecking=yes".to_owned(),
        "-o".to_owned(),
        format!("ConnectTimeout={}", timeout_secs.max(1)),
        "--".to_owned(),
        cfg.host.clone(),
        cfg.helper.clone(),
    ];

    let version_output = tokio::time::timeout(
        Duration::from_secs(5),
        Command::new("ssh")
            .arg("-V")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .output(),
    )
    .await;

    let (ssh_available, ssh_version) = match version_output {
        Ok(Ok(out)) => {
            let text = if !out.stderr.is_empty() {
                String::from_utf8_lossy(&out.stderr).trim().to_owned()
            } else {
                String::from_utf8_lossy(&out.stdout).trim().to_owned()
            };
            (out.status.success() || !text.is_empty(), Some(text))
        }
        _ => (false, None),
    };

    Ok(SshProbeResult {
        valid_config: true,
        ssh_available,
        ssh_version,
        host: cfg.host.clone(),
        command_preview: argv,
    })
}

/// Runs a bounded remote helper call via real `ssh` subprocess.
pub async fn run_ssh_helper(
    cfg: &SshConfig,
    stdin_payload: Option<&str>,
    timeout_ms: u64,
) -> Result<(Option<i32>, String, String), String> {
    validate_ssh_config(cfg).map_err(|e| e.to_string())?;
    reject_unsafe_ssh_token(&cfg.host, "host")?;
    reject_unsafe_ssh_token(&cfg.helper, "helper")?;

    let capped_ms = timeout_ms.clamp(500, HARD_ADAPTER_TIMEOUT_MS);
    let connect_secs = (capped_ms / 1_000).max(1);

    let mut child = Command::new("ssh")
        .args([
            "-o",
            "BatchMode=yes",
            "-o",
            "StrictHostKeyChecking=yes",
            "-o",
            &format!("ConnectTimeout={connect_secs}"),
            "--",
            &cfg.host,
            &cfg.helper,
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|e| format!("failed to spawn ssh: {e}"))?;

    if let Some(payload) = stdin_payload {
        if let Some(mut stdin) = child.stdin.take() {
            stdin
                .write_all(payload.as_bytes())
                .await
                .map_err(|e| format!("failed writing ssh stdin: {e}"))?;
        }
    } else {
        drop(child.stdin.take());
    }

    let output = tokio::time::timeout(Duration::from_millis(capped_ms), child.wait_with_output())
        .await
        .map_err(|_| format!("ssh helper timed out after {capped_ms}ms"))?
        .map_err(|e| format!("ssh helper wait failed: {e}"))?;

    let stdout = truncate_utf8(&output.stdout, DEFAULT_ADAPTER_MAX_BYTES);
    let stderr = truncate_utf8(&output.stderr, DEFAULT_ADAPTER_MAX_BYTES);
    Ok((output.status.code(), stdout, stderr))
}

fn truncate_utf8(bytes: &[u8], max_bytes: usize) -> String {
    let slice = &bytes[..bytes.len().min(max_bytes)];
    String::from_utf8_lossy(slice).into_owned()
}

// ---------------------------------------------------------------------------
// 2. Live LSP stdio JSON-RPC 2.0 adapter
// ---------------------------------------------------------------------------

/// Encodes a JSON-RPC 2.0 message using LSP `Content-Length` framing.
pub fn encode_jsonrpc_frame(body: &Value) -> Result<Vec<u8>, String> {
    let json_bytes = serde_json::to_vec(body).map_err(|e| format!("json encode failed: {e}"))?;
    let header = format!("Content-Length: {}\r\n\r\n", json_bytes.len());
    let mut frame = Vec::with_capacity(header.len() + json_bytes.len());
    frame.extend_from_slice(header.as_bytes());
    frame.extend_from_slice(&json_bytes);
    Ok(frame)
}

/// Reads a single LSP `Content-Length` framed JSON-RPC 2.0 message from `reader`.
pub async fn read_jsonrpc_frame<R: tokio::io::AsyncRead + Unpin>(
    reader: &mut BufReader<R>,
    max_bytes: usize,
) -> Result<Value, String> {
    let mut content_length: Option<usize> = None;
    loop {
        let mut line = String::new();
        let n = reader
            .read_line(&mut line)
            .await
            .map_err(|e| format!("lsp read header failed: {e}"))?;
        if n == 0 {
            return Err("unexpected EOF while reading LSP headers".into());
        }
        let trimmed = line.trim_end_matches(&['\r', '\n'][..]);
        if trimmed.is_empty() {
            break;
        }
        if let Some((k, v)) = trimmed.split_once(':') {
            if k.trim().eq_ignore_ascii_case("Content-Length") {
                let len = v
                    .trim()
                    .parse::<usize>()
                    .map_err(|e| format!("invalid Content-Length: {e}"))?;
                if len > max_bytes {
                    return Err(format!("LSP frame {len} exceeds max_bytes {max_bytes}"));
                }
                content_length = Some(len);
            }
        }
    }
    let len = content_length.ok_or_else(|| "missing Content-Length header".to_owned())?;
    let mut buf = vec![0u8; len];
    reader
        .read_exact(&mut buf)
        .await
        .map_err(|e| format!("lsp read body failed: {e}"))?;
    serde_json::from_slice(&buf).map_err(|e| format!("invalid LSP JSON body: {e}"))
}

#[derive(Debug, Clone, Deserialize)]
pub struct LspProbeRequest {
    pub command: String,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub root_uri: Option<String>,
    #[serde(default = "default_timeout_ms")]
    pub timeout_ms: u64,
}

fn default_timeout_ms() -> u64 {
    5_000
}

#[derive(Debug, Clone, Serialize)]
pub struct LspProbeResult {
    pub command: String,
    pub initialized: bool,
    pub server_info: Option<Value>,
    pub capabilities_keys: Vec<String>,
}

/// Spawns an LSP server over stdio, performs JSON-RPC `initialize`, sends
/// `shutdown`/`exit`, and returns its negotiated capability keys.
pub async fn probe_lsp_stdio(req: &LspProbeRequest) -> Result<LspProbeResult, String> {
    if req.command.trim().is_empty() {
        return Err("LSP command must be non-empty".into());
    }
    let timeout = Duration::from_millis(req.timeout_ms.clamp(500, HARD_ADAPTER_TIMEOUT_MS));

    let mut child = Command::new(&req.command)
        .args(&req.args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .map_err(|e| format!("failed to spawn LSP server '{}': {e}", req.command))?;

    let mut stdin = child
        .stdin
        .take()
        .ok_or_else(|| "LSP child stdin unavailable".to_owned())?;
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| "LSP child stdout unavailable".to_owned())?;
    let mut reader = BufReader::new(stdout);

    let init_msg = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": {
            "processId": std::process::id(),
            "rootUri": req.root_uri,
            "capabilities": {}
        }
    });
    let frame = encode_jsonrpc_frame(&init_msg)?;

    let response = tokio::time::timeout(timeout, async {
        stdin
            .write_all(&frame)
            .await
            .map_err(|e| format!("failed writing LSP initialize: {e}"))?;
        stdin
            .flush()
            .await
            .map_err(|e| format!("failed flushing LSP stdin: {e}"))?;
        read_jsonrpc_frame(&mut reader, DEFAULT_ADAPTER_MAX_BYTES).await
    })
    .await
    .map_err(|_| format!("LSP initialize timed out after {}ms", timeout.as_millis()))??;

    // Best-effort graceful shutdown.
    if let Ok(shutdown) = encode_jsonrpc_frame(&json!({
        "jsonrpc": "2.0",
        "id": 2,
        "method": "shutdown",
        "params": Value::Null
    })) {
        let _ = stdin.write_all(&shutdown).await;
    }
    if let Ok(exit) = encode_jsonrpc_frame(&json!({
        "jsonrpc": "2.0",
        "method": "exit"
    })) {
        let _ = stdin.write_all(&exit).await;
    }
    let _ = stdin.flush().await;
    let _ = tokio::time::timeout(Duration::from_millis(500), child.wait()).await;

    let result = response.get("result").cloned().unwrap_or(Value::Null);
    let server_info = result.get("serverInfo").cloned();
    let capabilities_keys = result
        .get("capabilities")
        .and_then(Value::as_object)
        .map(|obj| obj.keys().cloned().collect())
        .unwrap_or_default();

    Ok(LspProbeResult {
        command: req.command.clone(),
        initialized: response.get("result").is_some(),
        server_info,
        capabilities_keys,
    })
}

// ---------------------------------------------------------------------------
// 3. Live OTel HTTP/JSON exporter backed by ByteBoundedQueue
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
pub struct OtelExportRequest {
    pub endpoint: String,
    pub payloads: Vec<Value>,
    #[serde(default = "default_timeout_ms")]
    pub timeout_ms: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct OtelExportResult {
    pub ok: bool,
    pub status: u16,
    pub endpoint: String,
    pub queued_count: usize,
    pub queued_bytes: usize,
    pub dropped_count: usize,
}

/// Buffers telemetry items in `nexus_harness_core::ByteBoundedQueue` and POSTs
/// an OTLP/JSON envelope to the configured HTTPS (or loopback HTTP) endpoint.
pub async fn export_otel_http(req: &OtelExportRequest) -> Result<OtelExportResult, String> {
    let url = Url::parse(&req.endpoint).map_err(|e| format!("invalid OTel endpoint URL: {e}"))?;
    if !is_allowed_transport_url(&url) {
        return Err("OTel endpoint must use https:// (or http:// on loopback only)".into());
    }
    let host = url
        .host_str()
        .ok_or_else(|| "OTel endpoint must include a host".to_owned())?
        .trim_matches(|c| c == '[' || c == ']')
        .to_ascii_lowercase();
    let (_, checked_addrs) = resolve_validated_url(&req.endpoint).await?;

    let mut queue = ByteBoundedQueue::new(DEFAULT_ADAPTER_MAX_BYTES);
    let mut dropped = 0usize;
    for payload in &req.payloads {
        if !queue.enqueue(payload.clone()) {
            dropped += 1;
        }
    }
    let queued_count = queue.len();
    let queued_bytes = queue.used_bytes();
    let items = queue.shutdown();

    let timeout = Duration::from_millis(req.timeout_ms.clamp(500, HARD_ADAPTER_TIMEOUT_MS));
    let client = reqwest::Client::builder()
        .timeout(timeout)
        .redirect(reqwest::redirect::Policy::none())
        .dns_resolver(PinnedResolver {
            host,
            addrs: checked_addrs,
        })
        .build()
        .map_err(|e| format!("failed to build OTel HTTP client: {e}"))?;

    let envelope = json!({
        "resourceLogs": [{
            "scopeLogs": [{
                "scope": { "name": "nexus-harness-core" },
                "logRecords": items,
            }]
        }]
    });

    let resp = client
        .post(url)
        .header("Content-Type", "application/json")
        .json(&envelope)
        .send()
        .await
        .map_err(|e| format!("OTel export request failed: {e}"))?;

    let status = resp.status().as_u16();
    Ok(OtelExportResult {
        ok: resp.status().is_success(),
        status,
        endpoint: req.endpoint.clone(),
        queued_count,
        queued_bytes,
        dropped_count: dropped,
    })
}

// ---------------------------------------------------------------------------
// 4. Live TTS & STT HTTP adapters (OpenAI-compatible)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize)]
pub struct SpeechAdapterStatus {
    pub tts_configured: bool,
    pub tts_url_env: &'static str,
    pub stt_configured: bool,
    pub stt_url_env: &'static str,
}

/// Reports whether live TTS/STT HTTP backends are configured via environment.
pub fn speech_adapter_status() -> SpeechAdapterStatus {
    SpeechAdapterStatus {
        tts_configured: std::env::var("NEXUS_ZT_TTS_URL")
            .ok()
            .is_some_and(|v| !v.trim().is_empty()),
        tts_url_env: "NEXUS_ZT_TTS_URL",
        stt_configured: std::env::var("NEXUS_ZT_STT_URL")
            .ok()
            .is_some_and(|v| !v.trim().is_empty()),
        stt_url_env: "NEXUS_ZT_STT_URL",
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct TtsRequest {
    pub text: String,
    #[serde(default = "default_tts_voice")]
    pub voice: String,
    #[serde(default = "default_tts_model")]
    pub model: String,
}

fn default_tts_voice() -> String {
    "alloy".into()
}
fn default_tts_model() -> String {
    "tts-1".into()
}

#[derive(Debug, Clone, Serialize)]
pub struct TtsResult {
    pub configured: bool,
    pub status: u16,
    pub content_type: Option<String>,
    pub audio_bytes: usize,
}

/// Synthesizes speech via `NEXUS_ZT_TTS_URL` (OpenAI `/v1/audio/speech` contract).
pub async fn synthesize_tts_http(req: &TtsRequest) -> Result<TtsResult, String> {
    let raw_url = std::env::var("NEXUS_ZT_TTS_URL")
        .map_err(|_| "TTS backend not configured (set NEXUS_ZT_TTS_URL)".to_owned())?;
    let url = Url::parse(raw_url.trim()).map_err(|e| format!("invalid NEXUS_ZT_TTS_URL: {e}"))?;
    if !is_allowed_transport_url(&url) {
        return Err("NEXUS_ZT_TTS_URL must use https:// (or http:// on loopback only)".into());
    }
    let host = url
        .host_str()
        .ok_or_else(|| "NEXUS_ZT_TTS_URL must include a host".to_owned())?
        .trim_matches(|c| c == '[' || c == ']')
        .to_ascii_lowercase();
    let checked_addrs = if is_loopback_host(&host) {
        let port = url.port_or_known_default().unwrap_or(80);
        let addrs: Vec<std::net::SocketAddr> = tokio::net::lookup_host((host.as_str(), port))
            .await
            .map_err(|e| format!("DNS resolution failed for {host}: {e}"))?
            .filter(|a| a.ip().is_loopback())
            .collect();
        if addrs.is_empty() {
            return Err(format!(
                "loopback TTS host '{host}' did not resolve to a loopback IP"
            ));
        }
        addrs
    } else {
        resolve_validated_url(raw_url.trim()).await?.1
    };
    if req.text.trim().is_empty() {
        return Err("TTS text must be non-empty".into());
    }

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(15))
        .redirect(reqwest::redirect::Policy::none())
        .dns_resolver(PinnedResolver {
            host,
            addrs: checked_addrs,
        })
        .build()
        .map_err(|e| format!("failed to build TTS client: {e}"))?;

    let mut request = client.post(url).json(&json!({
        "model": req.model,
        "voice": req.voice,
        "input": req.text,
    }));
    if let Ok(key) = std::env::var("NEXUS_ZT_TTS_API_KEY") {
        if !key.trim().is_empty() {
            request = request.bearer_auth(key.trim());
        }
    }

    let mut resp = request
        .send()
        .await
        .map_err(|e| format!("TTS request failed: {e}"))?;
    let status = resp.status().as_u16();
    let content_type = resp
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned);
    if let Some(len) = resp
        .headers()
        .get(reqwest::header::CONTENT_LENGTH)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<usize>().ok())
    {
        if len > HARD_ADAPTER_MAX_BYTES {
            return Err(format!(
                "TTS body Content-Length {len} exceeds max_bytes {HARD_ADAPTER_MAX_BYTES}"
            ));
        }
    }

    let mut audio_bytes = 0usize;
    while let Some(chunk) = resp
        .chunk()
        .await
        .map_err(|e| format!("TTS body read failed: {e}"))?
    {
        audio_bytes = audio_bytes
            .checked_add(chunk.len())
            .ok_or_else(|| "TTS body size overflow".to_owned())?;
        if audio_bytes > HARD_ADAPTER_MAX_BYTES {
            return Err(format!(
                "TTS body exceeds max_bytes {HARD_ADAPTER_MAX_BYTES}"
            ));
        }
    }

    Ok(TtsResult {
        configured: true,
        status,
        content_type,
        audio_bytes,
    })
}

// ---------------------------------------------------------------------------
// 5. SSRF-hardened live web fetch adapter
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
pub struct WebFetchAdapterRequest {
    pub url: String,
    #[serde(default = "default_web_max_bytes")]
    pub max_bytes: usize,
    #[serde(default = "default_web_timeout_ms")]
    pub timeout_ms: u64,
}

fn default_web_max_bytes() -> usize {
    DEFAULT_ADAPTER_MAX_BYTES
}
fn default_web_timeout_ms() -> u64 {
    10_000
}

#[derive(Debug, Clone, Serialize)]
pub struct WebFetchAdapterResult {
    pub url: String,
    pub status: u16,
    pub content_type: Option<String>,
    pub body: String,
    pub truncated: bool,
}

/// Validates that `url` is `http`/`https` and does not resolve to a private,
/// loopback, link-local, multicast, or unspecified IP address.
pub async fn validate_public_fetch_url(raw: &str) -> Result<Url, String> {
    resolve_validated_url(raw).await.map(|(url, _)| url)
}

/// Performs an SSRF-hardened, byte-capped, timeout-bounded HTTP GET fetch.
pub async fn fetch_web_url(req: &WebFetchAdapterRequest) -> Result<WebFetchAdapterResult, String> {
    let (url, checked_addrs) = resolve_validated_url(&req.url).await?;
    let host = url
        .host_str()
        .ok_or_else(|| "URL must include a host".to_owned())?
        .trim_matches(|c| c == '[' || c == ']')
        .to_ascii_lowercase();
    let max_bytes = req.max_bytes.clamp(1, HARD_ADAPTER_MAX_BYTES);
    let timeout = Duration::from_millis(req.timeout_ms.clamp(500, HARD_ADAPTER_TIMEOUT_MS));

    let client = reqwest::Client::builder()
        .timeout(timeout)
        .redirect(reqwest::redirect::Policy::none())
        .user_agent("NexusZT-Harness-WebFetch/1.0")
        .dns_resolver(PinnedResolver {
            host,
            addrs: checked_addrs,
        })
        .build()
        .map_err(|e| format!("failed to build web fetch client: {e}"))?;

    let mut resp = client
        .get(url.clone())
        .send()
        .await
        .map_err(|e| format!("web fetch failed: {e}"))?;

    let status = resp.status().as_u16();
    let content_type = resp
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned);

    let mut collected = Vec::new();
    let mut truncated = false;
    while let Some(chunk) = resp
        .chunk()
        .await
        .map_err(|e| format!("web fetch body error: {e}"))?
    {
        let remaining = max_bytes.saturating_sub(collected.len());
        if chunk.len() > remaining {
            collected.extend_from_slice(&chunk[..remaining]);
            truncated = true;
            break;
        }
        collected.extend_from_slice(&chunk);
    }

    Ok(WebFetchAdapterResult {
        url: url.to_string(),
        status,
        content_type,
        body: String::from_utf8_lossy(&collected).into_owned(),
        truncated,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn lsp_jsonrpc_frame_roundtrip() {
        let msg = json!({"jsonrpc": "2.0", "id": 7, "result": {"ok": true}});
        let bytes = encode_jsonrpc_frame(&msg).expect("encode");
        let mut reader = BufReader::new(std::io::Cursor::new(bytes));
        let decoded = read_jsonrpc_frame(&mut reader, 4096).await.expect("decode");
        assert_eq!(decoded, msg);
    }

    #[tokio::test]
    async fn lsp_jsonrpc_frame_rejects_oversized() {
        let raw = b"Content-Length: 999999\r\n\r\n{}";
        let mut reader = BufReader::new(std::io::Cursor::new(raw.as_slice()));
        let err = read_jsonrpc_frame(&mut reader, 1024)
            .await
            .expect_err("must reject");
        assert!(err.contains("exceeds max_bytes"));
    }

    #[tokio::test]
    async fn web_fetch_blocks_ssrf_targets() {
        for bad in [
            "http://127.0.0.1/secret",
            "http://169.254.169.254/latest/meta-data/",
            "http://10.0.0.1/",
            "file:///etc/passwd",
            "http://[::1]/",
        ] {
            assert!(
                validate_public_fetch_url(bad).await.is_err(),
                "must block {bad}"
            );
        }
    }

    #[test]
    fn ssh_rejects_option_injection() {
        assert!(reject_unsafe_ssh_token("-oProxyCommand=evil", "host").is_err());
        assert!(reject_unsafe_ssh_token("host name", "host").is_err());
        assert!(reject_unsafe_ssh_token("host.example.com", "host").is_ok());
    }

    #[test]
    fn transport_url_requires_https_except_loopback() {
        assert!(is_allowed_transport_url(
            &Url::parse("https://otel.example.com/v1/logs").unwrap()
        ));
        assert!(is_allowed_transport_url(
            &Url::parse("http://127.0.0.1:4318/v1/logs").unwrap()
        ));
        assert!(!is_allowed_transport_url(
            &Url::parse("http://otel.example.com/v1/logs").unwrap()
        ));
    }

    #[test]
    fn private_or_special_ip_blocks_ipv4_mapped_and_translation_prefixes() {
        for bad in [
            "::ffff:169.254.169.254",
            "::ffff:127.0.0.1",
            "::ffff:100.64.0.1",
            "::ffff:10.0.0.1",
            "64:ff9b::a9fe:a9fe",
            "64:ff9b::7f00:1",
            "64:ff9b:1::",
            "64:ff9b:1::a9fe:a9fe",
            "2002::",
            "2002:7f00:1::",
            "::ffff:0:169.254.169.254",
            "::169.254.169.254",
            "fec0::1",
            "2001::1",
        ] {
            let ip: IpAddr = bad.parse().expect("valid IPv6 literal");
            assert!(
                is_private_or_special_ip(ip),
                "must block translated/special IPv6 {bad}"
            );
        }
        for allowed in [
            "8.8.8.8",
            "1.1.1.1",
            "93.184.216.34",
            "2606:2800:220:1:248:1893:25c8:1946",
            "2001:4860:4860::8888",
            "64:ff9b::808:808",
        ] {
            let ip: IpAddr = allowed.parse().expect("valid public IP literal");
            assert!(
                !is_private_or_special_ip(ip),
                "must allow public IP {allowed}"
            );
        }
    }

    #[tokio::test]
    async fn web_fetch_blocks_translated_ipv6_literals() {
        for bad in [
            "http://[::ffff:169.254.169.254]/latest/meta-data/",
            "http://[::ffff:127.0.0.1]/",
            "http://[::ffff:100.64.0.1]/",
            "http://[64:ff9b::a9fe:a9fe]/",
            "http://[64:ff9b:1::]/",
            "http://[2002::]/",
        ] {
            assert!(
                validate_public_fetch_url(bad).await.is_err(),
                "must block {bad}"
            );
        }
        assert!(
            validate_public_fetch_url("http://[2606:2800:220:1:248:1893:25c8:1946]/")
                .await
                .is_ok()
        );
        assert!(validate_public_fetch_url("https://8.8.8.8/").await.is_ok());
    }

    #[tokio::test]
    async fn pinned_resolver_prevents_rebinding_to_unvalidated_host() {
        use reqwest::dns::Resolve;
        let public: std::net::SocketAddr = "93.184.216.34:443".parse().unwrap();
        let resolver = PinnedResolver {
            host: "safe.example.com".to_owned(),
            addrs: vec![public],
        };
        let resolved = resolver
            .resolve("safe.example.com".parse().unwrap())
            .await
            .expect("pinned name resolves")
            .collect::<Vec<_>>();
        assert_eq!(resolved, vec![public]);
        assert!(
            resolver
                .resolve("rebind.example.com".parse().unwrap())
                .await
                .is_err(),
            "must refuse unpinned DNS names"
        );
    }

    #[tokio::test]
    async fn pinned_resolver_only_returns_resolve_validated_addrs() {
        use reqwest::dns::Resolve;
        let raw = "https://[2606:2800:220:1:248:1893:25c8:1946]:8443/path";
        let (url, addrs) = resolve_validated_url(raw).await.expect("public IPv6");
        let host = url
            .host_str()
            .unwrap()
            .trim_matches(|c| c == '[' || c == ']')
            .to_ascii_lowercase();
        let resolver = PinnedResolver {
            host,
            addrs: addrs.clone(),
        };
        let resolved = resolver
            .resolve(url.host_str().unwrap().parse().unwrap())
            .await
            .expect("pinned resolution");
        let resolved: Vec<_> = resolved.collect();
        assert_eq!(resolved, addrs);
    }

    #[tokio::test]
    async fn export_otel_http_rejects_private_resolved_ips() {
        for endpoint in [
            "https://127.0.0.1:4318/v1/logs",
            "https://[::1]:4318/v1/logs",
            "https://[::ffff:169.254.169.254]/v1/logs",
            "https://[64:ff9b::a9fe:a9fe]/v1/logs",
            "https://[2002::]/v1/logs",
        ] {
            let req = OtelExportRequest {
                endpoint: endpoint.to_owned(),
                payloads: vec![json!({"test": true})],
                timeout_ms: 1_000,
            };
            let err = export_otel_http(&req)
                .await
                .expect_err("must reject private/special OTel endpoint");
            assert!(
                err.contains("blocked private/special IP"),
                "unexpected error for {endpoint}: {err}"
            );
        }
    }

    #[tokio::test]
    async fn synthesize_tts_http_rejects_oversized_body() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind loopback listener");
        let port = listener.local_addr().unwrap().port();
        let server = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.expect("accept");
            let mut buf = [0u8; 4096];
            loop {
                let n = socket.read(&mut buf).await.unwrap_or(0);
                if n == 0 || buf[..n].windows(4).any(|w| w == b"\r\n\r\n") {
                    break;
                }
            }
            let oversized = vec![b'A'; HARD_ADAPTER_MAX_BYTES + 1];
            let header = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: audio/mpeg\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                oversized.len()
            );
            socket.write_all(header.as_bytes()).await.unwrap();
            socket.write_all(&oversized).await.unwrap();
            let _ = socket.shutdown().await;
        });

        let previous = std::env::var("NEXUS_ZT_TTS_URL").ok();
        std::env::set_var(
            "NEXUS_ZT_TTS_URL",
            format!("http://127.0.0.1:{port}/v1/audio/speech"),
        );
        let req = TtsRequest {
            text: "hello".to_owned(),
            voice: default_tts_voice(),
            model: default_tts_model(),
        };
        let err = synthesize_tts_http(&req)
            .await
            .expect_err("must reject oversized TTS body");
        match previous {
            Some(v) => std::env::set_var("NEXUS_ZT_TTS_URL", v),
            None => std::env::remove_var("NEXUS_ZT_TTS_URL"),
        }
        let _ = tokio::time::timeout(Duration::from_secs(2), server).await;
        assert!(err.contains("exceeds max_bytes"), "unexpected error: {err}");
    }
}
