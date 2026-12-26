# Global Anonymous Attestation Counter

NexusZT includes an optional, privacy-preserving global counter that aggregates **real, Ed25519-signed production attestation counts** across independent deployments (`SAZN`, `KitKraft.tools`, and future external clients).

It starts at **`0`**. No seed values, demo traffic, or CI/test receipts are ever counted.

**Official live deployment:** `https://nexus-zt-attestation-counter.sonet-bcn.workers.dev`

- JSON: `https://nexus-zt-attestation-counter.sonet-bcn.workers.dev/v1/counter`
- SSE stream: `https://nexus-zt-attestation-counter.sonet-bcn.workers.dev/v1/counter/stream`
- WebSocket stream: `wss://nexus-zt-attestation-counter.sonet-bcn.workers.dev/v1/counter/ws`
- Badge SVG: `https://nexus-zt-attestation-counter.sonet-bcn.workers.dev/v1/counter/badge.svg`

## Architecture

- **Aggregator service:** `services/attestation-counter/` — standalone Cloudflare Worker + SQLite Durable Object (outside the Rust workspace, zero runtime npm dependencies, native WebCrypto Ed25519 verification).
- **Gateway reporter:** `crates/nexus-gateway/src/counter_reporter.rs` — strictly opt-in, disabled by default, asynchronous and fire-and-forget. Outages never block or fail receipt sealing.
- **External client model:** `SAZN` and `KitKraft.tools` use the exact same onboarding flow as any future third-party customer. `ZeroTrust` stays 100% offline and only embeds the public SVG badge.

## Canonical Wire Contract

Each instance computes an anonymous identifier:

```text
log_id_hash = lowercase_hex(SHA-256(salt || 0x0A || ed25519_pubkey_bytes))
```

And signs the exact UTF-8 message:

```text
nexus-zt.counter/v1
<log_id_hash>
<tree_size>
<timestamp>
<app_tag>
```

The Durable Object verifies:

1. `env == "production"`
2. `timestamp` within `±300s` (configurable via `MAX_SKEW_SECS`)
3. Registration in the production allowlist (when `AUTH_MODE=allowlist`, the default) and matching `pubkey_b64` + `app_tag`
4. Valid 64-byte Ed25519 signature over the canonical message
5. Strict monotonicity (`tree_size > stored_tree_size`)

The global total is always `sum(max(tree_size))` across registered instances. Public responses (`GET /v1/counter`, `GET /v1/counter/stream`, `GET /v1/counter/ws`, `GET /v1/counter/badge.svg`) never expose `log_id_hash`, `pubkey_b64`, tenant IDs, receipt hashes, payloads, or IP addresses.

## Onboarding an External Client (`SAZN`, `KitKraft.tools`, or Future Customers)

### 1. Derive the instance identifier

Generate a random opaque salt (stored as a secret in the client environment) and compute:

- `pubkey_b64`: strict Base64 of the raw 32-byte Ed25519 public key used to sign the log.
- `log_id_hash`: lowercase 64-char hex of `SHA-256(salt || 0x0A || pubkey_bytes)`.

### 2. Register the production instance (operator)

```sh
curl -X POST "https://<COUNTER_HOST>/v1/admin/instances" \
  -H "Authorization: Bearer $ADMIN_TOKEN" \
  -H "Content-Type: application/json" \
  -d '{
    "log_id_hash": "<64_hex_chars>",
    "pubkey_b64": "<base64_32_bytes>",
    "app_tag": "sazn",
    "env": "production"
  }'
```

### 3. Enable opt-in reporting on the NexusZT gateway

Via TOML (`config/nexus-zt.toml`):

```toml
[telemetry]
counter_url = "https://<COUNTER_HOST>"
counter_env = "production"
counter_app_tag = "sazn"
counter_salt = "${NEXUS_ZT_COUNTER_SALT}"
counter_debounce_secs = 5
```

Or via environment variables:

```sh
NEXUS_ZT_COUNTER_URL="https://<COUNTER_HOST>"
NEXUS_ZT_COUNTER_ENV="production"
NEXUS_ZT_COUNTER_APP_TAG="sazn"
NEXUS_ZT_COUNTER_SALT="<opaque_random_salt>"
```

Reporting stays **off** unless all three (`counter_url`, `counter_env = "production"`, and `counter_salt`) are set. Non-loopback `http://` URLs are rejected.

### 4. Subscribe to live updates & embed the badge

- **JSON:** `GET https://<COUNTER_HOST>/v1/counter` (or `?app=sazn`)
- **SSE (real-time):** `GET https://<COUNTER_HOST>/v1/counter/stream`
- **WebSocket (real-time):** `wss://<COUNTER_HOST>/v1/counter/ws`
- **README badge:**

```markdown
![NexusZT production attestations](https://<COUNTER_HOST>/v1/counter/badge.svg)
```

## Revoking or Rotating a Key

```sh
curl -X DELETE "https://<COUNTER_HOST>/v1/admin/instances/<log_id_hash>" \
  -H "Authorization: Bearer $ADMIN_TOKEN"
```

Then register the new key with a fresh `salt` / `log_id_hash`.

## Self-Hosting

Any operator can deploy their own instance of `services/attestation-counter/`. Set `AUTH_MODE=open_signed` for a private fleet where any validly signed report with `env: "production"` and `pubkey_b64` is accepted (first report pins the key for that `log_id_hash`).
