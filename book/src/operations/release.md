# Release

## Release gates

| Gate | Requirement |
|---|---|
| `cargo check --workspace` | Must pass |
| `cargo clippy --workspace --all-targets -- -D warnings` | Must pass (zero warnings) |
| `cargo fmt --all -- --check` | Must pass (also the desktop workspace: `cargo fmt --manifest-path apps/nexus-desktop/Cargo.toml -- --check`) |
| `cargo test --workspace` | Must pass |
| `cargo run -p xtask -- arch` | Must pass (all purity assertions) |
| `cargo run -p xtask -- tck --help` | Must show the real CLI |
| `cargo deny check bans sources` | Bans and sources OK (the `deny` CI job) |
| `cargo deny check advisories` | No unignored advisory (run daily by `audit.yml`) |
| `just docs-check` | Documentation links, chapters and AGENTS.md drift clean |

## Release workflow (`.github/workflows/release.yml`)

Triggered by a `v*.*.*` tag:

1. `verify-tag` checks the tag against the workspace version (`scripts/ci/check_release_tag.py`).
2. `ci` reuses `.github/workflows/ci.yml`: fmt, Clippy, tests and smoke boot must pass before anything is published.
3. `release` (granted `contents: write` for this job only) builds `nexus-gateway.exe` on Windows, runs the `authMethods` preflight against the binary, packages `nexus-gateway-windows-x86_64.zip`, and publishes the archive with its SHA-256 as GitHub Release assets.

`nightly-acp.yml` complements it: each day on windows-latest it runs a pinned gate (fmt, Clippy, workspace tests, frozen vectors, 3-lane TCK) that blocks on regression, plus a non-blocking tripwire that re-runs the TCK against upstream `main` to surface spec drift early.

## Binary linkage P2-09

`nexus-sentinel` (ACP/enforcement) must NOT transitively link `nexus-browser`, `nexus-network`, or `nexus-secrets`. Verified via `assert_sentinel_binary_linkage()` in `xtask`.

## Versioning

Workspace version: `0.1.0`. Conventional Commits are used for all commits (no `Co-Authored-By`).

## Delivery

Delivery follows ordinary repository policy: push, PR, and merge remain human decisions. RDD native immutable review is unavailable on OpenCode; it is recorded as unavailable, never converted into an artificial PASS.

## See also

* [Deployment](./deployment.md)
* [Release Gate](../security/release-gate.md)
