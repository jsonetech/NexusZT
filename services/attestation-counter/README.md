# NexusZT Global Attestation Counter

Standalone Cloudflare Worker + SQLite Durable Object that aggregates **real, signed, anonymous production attestation counts** across independent NexusZT deployments (`SAZN`, `KitKraft.tools`, and future external clients).

It is intentionally **outside** the Rust Cargo workspace (`Cargo.toml`, `cargo deny`, `xtask arch`) and has **zero runtime npm dependencies** (Ed25519 verification uses native WebCrypto `crypto.subtle`).

## Principles

- **Starts at `0`.** No seeded numbers, no demo traffic, no test/CI receipts.
- **No silent phone-home.** Reporting in `nexus-gateway` is strictly opt-in (`[telemetry]`).
- **No PII or receipt data.** Only `(log_id_hash, tree_size, timestamp, app_tag, signature)` is sent; public responses only expose totals.
- **Monotonic & anti-replay.** Reports must be signed by a registered Ed25519 key (in `allowlist` mode), within `±300s`, and strictly greater than the instance's last stored `tree_size`.
- **Self-hostable.** Deploy with `AUTH_MODE=allowlist` (official counter) or `AUTH_MODE=open_signed` (private fleet).

## Endpoints

| Method | Path | Auth | Description |
|---|---|---|---|
| `GET` | `/health` | Public | Health check |
| `GET` | `/v1/counter` | Public | Global aggregate JSON (optional `?app=<tag>`) |
| `GET` | `/v1/counter/badge.svg` | Public | Dynamic flat SVG badge (optional `?app=<tag>&label=<text>`) |
| `GET` | `/v1/counter/stream` | Public | Live Server-Sent Events stream |
| `GET` | `/v1/counter/ws` | Public | Live WebSocket stream (hibernatable) |
| `POST` | `/v1/counter/report` | Ed25519 sig | Submit a signed production `tree_size` snapshot |
| `POST` | `/v1/admin/instances` | `ADMIN_TOKEN` | Register a production instance in the allowlist |
| `GET` | `/v1/admin/instances` | `ADMIN_TOKEN` | List registered instance metadata |
| `DELETE` | `/v1/admin/instances/:log_id_hash` | `ADMIN_TOKEN` | Revoke an instance |

## Local tests

Requires Node 22.12+ (uses built-in `node:test` and native TypeScript execution, no `npm install` needed):

```sh
cd services/attestation-counter
npm test
```

## Deploy

```sh
cd services/attestation-counter
npx wrangler secret put ADMIN_TOKEN
npx wrangler deploy
```

See [docs/attestation-counter.md](../../docs/attestation-counter.md) for the external client onboarding guide.
