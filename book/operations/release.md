# Release & Versioning

## Release gates

1. **Architecture gate** (`cargo run -p xtask -- arch`): enforces nexus-acp purity, libs isolation, single-platform crate, BINSEC eligibility, no_std crate roots, no production `std::` in no_std crates, acyclic dependency graph, and binary linkage (nexus-sentinel must not link nexus-browser/network/secrets).
2. **TCK** (`cargo run -p xtask -- tck --agent <binary>`): runs ACP TCK lanes A/B/C, detects B→C regressions, fails closed on missing reports or non-zero exits.
3. **Vector parity** (`python scripts/verify_acp_vectors.py`): verifies 13 v1.1 + 5 v1.2 frozen vectors byte-for-byte across Linux, Windows, and macOS.
4. **Tests**: `cargo test --workspace` must pass; `cargo clippy --all-targets -- -D warnings` must be clean; `cargo fmt --check` must pass.

## Versioning

- Conventional Commits (`feat(scope): description`, `fix(scope): description`, etc.).
- No `Co-Authored-By` or AI attribution.
- Work-unit commits on feature branches; no push/PR/merge without explicit user authorization.
- `cargo-edit` (`cargo add`, `cargo set-version`) is the recommended tool for dependency changes.

## Cargo deny

`deny.toml` is configured with:
- `[advisories]`: yanked=warn, unmaintained=workspace, unsound=workspace; ignores RUSTSEC-2026-0620 and RUSTSEC-2026-0459 (exp 2027-03-31).
- `[bans]`: multiple-versions=warn, wildcards=allow; workspace-dependencies: duplicates=deny, unused=deny.
- `[sources]`: unknown-registry=deny, unknown-git=deny; only crates.io-index allowed.
