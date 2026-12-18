# Dependencies

## deny.toml

```toml
[advisories]
yanked = "warn"
unmaintained = "workspace"
unsound = "workspace"

# Ignored advisories (with expiration):
# - RUSTSEC-2026-0620 (curve25519-dalek via gotatun, exp 2027-03-31)
# - RUSTSEC-2026-0459 (rusqlite 0.31.0, exp 2027-03-31)

[bans]
multiple-versions = "warn"
wildcards = "allow"

[bans.workspace-dependencies]
duplicates = "warn"
unused = "warn"
include-path-dependencies = false

[sources]
unknown-registry = "deny"
unknown-git = "deny"
allow-registry = ["https://github.com/rust-lang/crates.io-index"]
allow-git = []

[licenses]
# Allow-list of accepted SPDX license expressions: every crate in the lock
# must be under one of these (dual-licensed crates match if either does).
allow = [
    "MIT", "MIT-0", "Apache-2.0", "0BSD", "BSD-2-Clause", "BSD-3-Clause",
    "ISC", "Unicode-DFS-2016", "Unicode-3.0", "Zlib", "MPL-2.0", "CC0-1.0",
    "Unlicense", "AGPL-3.0-only", "LicenseRef-Commercial", "WTFPL",
    "CDLA-Permissive-2.0",
]
```

The `[bans.workspace-dependencies]` rules (`duplicates`, `unused`) are warnings: they report drift but do not fail the build. `ci.yml` runs `cargo deny check bans sources`; advisories run daily in `audit.yml`.

## Key Dependencies by Crate

| Crate | Key Dependencies |
|-------|-----------------|
| nexus-acp | ed25519-dalek, serde, sha2, thiserror |
| nexus-acp-wire | nexus-acp, nexus-acp-nexus, tokio |
| nexus-acp-nexus | nexus-acp, nexus-acp-wire, rusqlite, sha2 |
| nexus-agent | nexus-acp, nexus-core, nexus-secrets, serde_json, thiserror, tracing |
| nexus-gateway | nexus-acp, nexus-acp-nexus, nexus-acp-wire, nexus-agent, nexus-sentinel, nexus-network, nexus-secrets, axum, tokio, tracing |
| nexus-sentinel | nexus-acp, nexus-acp-nexus, nexus-acp-wire, nx-runtime, demand, serde_json, tokio, tracing |
| nx-assurance | serde, thiserror, sha2, ed25519-dalek (#![no_std], alloc) |
| nx-crypto-ct | zeroize (#![no_std], #![forbid(unsafe_code)]) |
| nx-platform | thiserror |
| nx-runtime | thiserror |
| nx-signer-service | nexus-acp, nexus-core, nexus-secrets, serde_json, thiserror, tracing |
| xtask | anyhow, clap, cargo_metadata, serde_json, sha2, shell-words, clx, usage-rs |
| nx-receipt-format | serde, thiserror |

## Workspace Isolation Rules

* `libs/nx-receipt-format` does NOT depend on `crates/` (matklad isolation)
* `nexus-acp` is pure (no axum/tower/sqlx/tokio)
* `nexus-sentinel` does not link `nexus-browser`/`nexus-network`/`nexus-secrets` (P2-09)
* BINSEC-eligible crates: no build.rs, no proc-macro

## External Tooling (jdx ecosystem)

| Tool | Purpose | Config |
|------|---------|--------|
| mise | Tool versions, env, task runner | `mise.toml` |
| mr-boxington/mbx | Shared Cargo build cache | `.worktrunk/config.toml` |
| gabarit | Coding-agent jigs + MCP | `.gabarit/jigs/` |
| fnox | Encrypted/remote secret manager | `fnox.toml` |
| packslip | Signed release manifest | CI job |
| hk | Parallel linters/fixers | `hk.pkl` |
| worktrunk | Parallel git worktrees | `.worktrunk/config.toml` |
| pitchfork | Daemons with DX | `pitchfork.toml` |
| communique | AI-generated release notes | `communique.toml` |
| clx | CLI components (progress, OSC) | Workspace dep |
| demand | Rust prompt library | Workspace dep (nexus-sentinel) |
| usage | Portable KDL CLI spec | `sentinel.usage.kdl` |
