# Release

## Release Gates

| Gate | Requirement |
|------|-------------|
| `cargo check --workspace` | Must pass |
| `cargo clippy --workspace --all-targets -- -D warnings` | Must pass (zero warnings) |
| `cargo fmt --check` | Must pass |
| `cargo test --workspace` | Must pass (except 1 pre-existing nexus-core config test) |
| `cargo run -p xtask -- arch` | Must pass (all purity assertions) |
| `cargo run -p xtask -- tck --help` | Must show real CLI |
| `cargo deny check` | Advisories OK, sources OK |

## Binary Linkage P2-09

`nexus-sentinel` (ACP/enforcement) must NOT transitively link `nexus-browser`, `nexus-network`, or `nexus-secrets`. Verified via `assert_sentinel_binary_linkage()` in xtask.

## Versioning

Workspace version: `0.1.0`. Conventional Commits are used for all commits (no `Co-Authored-By`).

## Delivery

Delivery follows ordinary repository policy: push, PR, and merge remain human decisions. RDD native immutable review is unavailable on OpenCode; recorded as unavailable, never converted into an artificial PASS.

## See Also

* [Deployment](./operations/deployment.md)
* [Release Gate](./security/release-gate.md)
