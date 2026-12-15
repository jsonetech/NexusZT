# Gateway (Rust)

`nexus-gateway` is the network/dashboard HTTP gateway. It delegates all ACP/enforcement functionality to `nexus-sentinel` (separated binary, P2-09 gate).

## Responsibilities

- Axum-based HTTP server
- Windows service bootstrap
- ACP mode delegation to `nexus_sentinel::run_*`
- Posture endpoint (read-only)

## What it does NOT do

- No direct `nexus-network` dependency for ACP enforcement (P2-09)
- No direct `nexus-secrets` dependency for ACP enforcement (P2-09)
- No direct `nexus-browser` dependency

Network/secrets dependencies remain only for dashboard/network functionality, not for the ACP enforcement path.
