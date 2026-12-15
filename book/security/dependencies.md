# Dependencies

## Cargo deny configuration (`deny.toml`)

```toml
[advisories]
yanked = "warn"
unmaintained = "workspace"
unsound = "workspace"

ignore = [
  { id = "RUSTSEC-2026-0620", reason = "curve25519-dalek via gotatun, exp 2027-03-31" },
  { id = "RUSTSEC-2026-0459", reason = "rusqlite 0.31.0, exp 2027-03-31" },
]

[bans]
multiple-versions = "warn"
wildcards = "allow"

[bans.workspace-dependencies]
duplicates = "deny"
unused = "deny"

[sources]
unknown-registry = "deny"
unknown-git = "deny"
allow-registry = ["crates.io-index"]
allow-git = []
```

## Key dependencies by crate

| Crate | Key deps | Notes |
|-------|----------|-------|
| `nexus-acp` | ed25519-dalek, serde, sha2, thiserror | No tokio/axum/sqlx (purity gate) |
| `nx-assurance` | serde, thiserror, sha2, ed25519-dalek | `#![no_std]`, default-features=false |
| `nx-crypto-ct` | zeroize | `#![no_std]`, `#![forbid(unsafe_code)]` |
| `nx-platform` | thiserror | E1/I0/A1/K1 stubs, honest T0 |
| `nx-runtime` | thiserror | Probe wiring, posture emission |
| `nexus-gateway` | axum, tokio, tracing, nexus-sentinel | Delegates ACP to sentinel |
| `nexus-sentinel` | nexus-acp, nexus-acp-nexus, nexus-acp-wire, nx-runtime | No network/secrets/browser |
| `nx-signer-service` | nx-assurance (thiserror) | K2 custody, IPC |
| `libs/nx-receipt-format` | serde, thiserror | No crate deps (isolation enforced) |
| `xtask` | anyhow, clap, cargo_metadata, serde_json, sha2 | Arch gates + TCK runner |

## Workspace isolation

- `libs/nx-receipt-format` does not depend on any `crates/` crate (enforced by `xtask arch`).
- `nexus-acp` has no tokio/axum/sqlx dependency (enforced by `xtask arch`).
- `nexus-sentinel` has no `nexus-browser`/`nexus-network`/`nexus-secrets` dependency (P2-09 gate).
