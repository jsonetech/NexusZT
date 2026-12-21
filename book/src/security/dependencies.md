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

The `[bans.workspace-dependencies]` rules (`duplicates`, `unused`) are warnings: they report drift but do not fail the build. `ci.yml` runs `cargo deny check bans sources licenses`; advisories run daily in `audit.yml`.

## Coordinated version pins

Two requirements are held back on purpose because their latest upstream releases do not agree with the rest of the graph:

* **rusqlite 0.31** - `agentscope-durable-sqlite` (even its latest 0.4.0) requires `rusqlite ^0.31`, while rusqlite itself is much newer. Two `libsqlite3-sys` versions cannot both link the native `sqlite3` library, so rusqlite stays at the version the durable backend supports.
* **der 0.7 / spki 0.7 / x509-cert 0.2 with cms 0.2** - `cms` 0.2.3 is the latest *stable* CMS release and is built on the der 0.7 / x509-cert 0.2 generation. der 0.8 with cms 0.2 puts two der generations in one signature path and does not compile. cms 0.3 is still a release candidate.

Revisit both when the upstream crates publish aligned stable releases.

## Key Dependencies by Crate

| Crate | Key Dependencies |
|-------|-----------------|
| nexus-acp | ed25519-dalek, serde, serde_json, sha2, thiserror (dev: hex, proptest) |
| nexus-acp-wire | agent-client-protocol, ed25519-dalek, nexus-acp, serde_json, tokio, tracing |
| nexus-acp-nexus | nexus-acp, nexus-acp-wire, nexus-crypto, rusqlite, serde, serde_json, sha2, tokio |
| nexus-acp-ffi | nexus-acp, nexus-acp-nexus, nexus-crypto, serde_json |
| nexus-agent | nexus-acp, nexus-core, nexus-secrets, serde_json, strands, thiserror, toon-format, tokio, tracing |
| nexus-auth | base64, chacha20poly1305, keyring, nexus-core, rand, rusqlite, serde, serde_json, thiserror, zeroize |
| nexus-crypto | aws-lc-rs, ed25519-dalek, rustls, rustls-native-certs, thiserror |
| nexus-gateway | the ACP trio, agent, auth, context, core, crypto, durable, network, providers, secrets, sentinel, nx-assurance, nx-runtime, axum, aws-lc-rs, cms, der, spki, x509-cert, prometheus, reqwest, rusqlite, rustls, serde, serde_json, sha2, strands, thiserror, tokio, tower, tower-http, tower-resilience, tracing, tracing-subscriber |
| nexus-sentinel | nexus-acp, nexus-acp-nexus, nexus-acp-wire, nx-runtime, demand, serde_json, tokio, tracing, tracing-subscriber |
| nx-assurance | ed25519-dalek, serde, sha2, thiserror (#![no_std], alloc; dev: proptest) |
| nx-crypto-ct | zeroize (#![no_std], #![forbid(unsafe_code)]) |
| nx-platform | nx-assurance, thiserror |
| nx-runtime | nexus-acp, nexus-acp-wire, nx-assurance, nx-platform, serde_json, thiserror |
| nx-signer-service | nx-assurance, nx-crypto-ct, thiserror |
| xtask | anyhow, cargo_metadata, clap, clx, console, serde_json, sha2, shell-words |
| nx-receipt-format | serde, serde_json, thiserror |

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
