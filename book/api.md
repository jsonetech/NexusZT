# API / rustdoc

## Public API entry points

### `nexus-sentinel` (CLI)
- `nexus-sentinel --setup` — Run ACP setup
- `nexus-sentinel acp` — Run ACP stdio proxy
- `nexus-sentinel acp-agent` — Run ACP agent mode
- `nexus-sentinel posture` — Emit signed posture receipt
- `nexus-sentinel verify` — Verify Ed25519 KAT

### `nexus-gateway` (HTTP)
- `GET /admin/acp/posture` — Read-only posture report (no receipt emitted)
- `GET /admin/acp/violations` — O3 binding violation signal (not a block)

### `nx-signer-service` (K2 custody)
- `setup_acl(service_principal, allowed_peers, key_id)` — ACL setup
- `sign_for_peer(peer, data)` — IPC-backed signing
- `verify_platform()` — Platform capability reporting

## Rustdoc

All public crates build documentation with `cargo doc -D warnings`:
- `nexus-agent` — cleared (G7, zero warnings)
- All other crates — verified with `cargo doc --workspace -D warnings`

See `cargo doc --open` for local browsing.
