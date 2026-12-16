# Assurance

## Tier Guarantees

Base tier: **E1 / I0 / A1 / K1** across Linux, Windows, macOS.

* **E1**: ProtocolEnforcer (stub → real signal via capability detection)
* **I0**: None (not available → limitation recorded)
* **A1**: Measured image hash + signed manifest (single Ed25519 signer)
* **K1**: OS store (Keychain / Credential Manager / keyring); sign only, no read_key

## Kill Switch

Portable logic in `nx-assurance::kill`:
* Monotonicity: `level(t+1) >= level(t)` except signed override
* `level > 0` ⇒ never Allow
* Transition emits K0 `mode_transition` receipt

## Custody Service

`nx-signer-service` (custody service for hardware-bound K2 keys where available):
* Dedicated process with non-LocalSystem account
* IPC channel with ACL verification
* `setup_acl()`, `verify_platform()`, `sign_for_peer()`
* LocalSystem rejected

## Fencing (G5)

`FileReceiptSink::append` delegates to `claim_lease`/`fenced_append`:
* Ghost writer rejected BEFORE writing bytes
* `append_line_durably()` is the ONLY write site
* Rollback on write error (no silent corruption)

## See Also

* [Sentinel Assurance](../sentinel-assurance.md) — kill switch, quorum, measurement manifest, no_std compliance
