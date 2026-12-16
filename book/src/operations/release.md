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
| `cargo deny check` | Advisories OK, sources OK |
| `just docs-check` | Documentation links, chapters and AGENTS.md drift clean |

## Binary linkage P2-09

`nexus-sentinel` (ACP/enforcement) must NOT transitively link `nexus-browser`, `nexus-network`, or `nexus-secrets`. Verified via `assert_sentinel_binary_linkage()` in `xtask`.

## Versioning

Workspace version: `0.1.0`. Conventional Commits are used for all commits (no `Co-Authored-By`).

## Delivery

Delivery follows ordinary repository policy: push, PR, and merge remain human decisions. RDD native immutable review is unavailable on OpenCode; it is recorded as unavailable, never converted into an artificial PASS.

## See also

* [Deployment](./deployment.md)
* [Release Gate](../security/release-gate.md)
