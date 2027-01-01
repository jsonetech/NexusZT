# Gateway (Rust)

`nexus-gateway` is the network/dashboard HTTP gateway. It delegates all ACP/enforcement functionality to `nexus-sentinel` (separate binary, P2-09 gate).

## Responsibilities

- Axum-based HTTP server (**79** `/api/harness/*` routes, **14** `/api/artex/*` routes, **2** `/api/ai-guard/*` routes, **3** `/api/scope/*` routes)
- Live external I/O adapters for `nexus-harness-core` (`crates/nexus-gateway/src/harness_adapters.rs`: SSH probe/exec, LSP stdio JSON-RPC 2.0, OTel HTTP/JSON over `ByteBoundedQueue`, TTS/STT HTTP, SSRF-hardened web fetch)
- Embedded zero-bundler Control Center UI (**31** widgets in `ui/registry.json`, including `harness.inspector`)
- Windows service bootstrap
- ACP mode delegation to `nexus_sentinel::run_*`
- Posture endpoint (read-only)

## What it does NOT do

- No direct `nexus-network` dependency for ACP enforcement (P2-09)
- No direct `nexus-secrets` dependency for ACP enforcement (P2-09)
- No direct `nexus-browser` dependency

Network and secrets dependencies remain only for dashboard/network functionality, not for the ACP enforcement path.

## Running it

```sh
cargo run -p nexus-gateway --bin nexus-gateway
```

It reads `config/nexus-zt.toml` or the file in `NEXUS_ZT_CONFIG`, and requires `NEXUS_ZT_TOKEN`. Unknown configuration keys are rejected at startup.

See [Architecture Overview](./architecture.md) for the request lifecycle and subsystem details, and [API](./api.md) for the ACP-related endpoints.
