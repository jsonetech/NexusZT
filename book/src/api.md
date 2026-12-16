# API / rustdoc

## Public API entry points

### `nexus-sentinel` (CLI)

The ACP/enforcement binary, separate from the gateway:

- `nexus-sentinel --setup` — run ACP setup
- `nexus-sentinel acp` — run the ACP stdio proxy
- `nexus-sentinel acp-agent` — run ACP agent mode
- `nexus-sentinel posture` — emit a signed posture receipt
- `nexus-sentinel verify` — verify the Ed25519 KAT

### `nexus-gateway` (HTTP)

- `GET /admin/acp/posture` — read-only posture report (no receipt is emitted)
- `GET /admin/acp/violations` — binding-violation signal (reported, not a block)

The full gateway HTTP surface (model routes, metrics, ready, admin) is documented in [Gateway](./gateway.md); the ACP receipt and hub routes in [ACP Policy](./acp-policy.md).

### `nx-signer-service` (K2 custody)

- `setup_acl(service_principal, allowed_peers, key_id)` — ACL setup
- `sign_for_peer(peer, data)` — IPC-backed signing
- `verify_platform()` — platform capability reporting

## Rustdoc

The workspace is expected to build documentation without warnings:

```sh
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
```

`nexus-agent` was cleared of rustdoc warnings in G7. See `cargo doc --open` for local browsing.
