# Security Policy

## Supported Versions

Only the latest commit on `main` (and tagged releases when published) receives security updates.

## Reporting a Vulnerability

Please do **not** open public GitHub issues for security vulnerabilities.

Report vulnerabilities privately via GitHub Security Advisories for `jsonetech/NexusZT`, or contact the maintainers directly with:

1. Affected crate, binary (`nexus-gateway` vs. `nexus-sentinel`), or route/widget.
2. Minimal reproduction steps, request shape, or fixture (redacted of real credentials and customer data).
3. Impact assessment and expected vs. actual behavior.

We aim to acknowledge reports within **72 hours** and provide an initial triage assessment within **7 business days**.

## Security Guarantees & Boundaries

- **Cryptographic receipts & Merkle log (`nexus-acp`):** Dependency-free, `forbid(unsafe_code)`, RFC 9162 Merkle log with canonical v1.2 receipt bytes and additive `ReceiptKind` codes `8..=13`.
- **Dual signing:** Optional Ed25519 + ML-DSA-65 (`DoubleSigner`). Seed loaders prefer `*_FILE` secret mounts over plaintext env vars; `nx-signer-service` supports `NXKEY1:` envelope encryption and opt-in HashiCorp Vault / OpenBao Transit (`--features vault`).
- **D2/C2SP checkpoints:** `0x01` log sig (`68B`), `0x04` Ed25519 cosig (`76B` over `cosignature/v1`), `0x06` ML-DSA-44 cosig (`2432B`), distinct-operator quorum, and fail-closed split-view detection (persisted in SQLite `ops_store` or PostgreSQL `PostgresOpsStore`).
- **Multi-tenant HA isolation (`--features postgres`):** Active-Passive single-writer advisory lock with monotonic `fencing_epoch`, database-enforced `UNIQUE (tenant_id, prev_hash)` anti-fork, and PostgreSQL Row-Level Security (`set_config('nexus.tenant_id', $1, true)`) across Evidence Plane, payloads, and salted commitments.
- **WORM archival (`anchor/worm.rs`):** `S3Transport` is strictly `PUT`-only (`If-None-Match: *`, `x-amz-checksum-sha256`, optional `x-amz-object-lock-mode: COMPLIANCE`).
- **Known boundaries:** No external cryptographic audit, third-party pentest, SOC 2, or ISO 27001 certification has been completed yet. `fips_enabled` defaults to `false`. `nexus-verify` / WASM does not yet verify ML-DSA-65/ML-DSA-44 mathematically (emits `NotChecked` / `MlDsaUnavailable`).
