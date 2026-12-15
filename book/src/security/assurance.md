# Assurance

## Tier Guarantees

Base tier: **E1 / I0 / A1 / K1** across Linux, Windows, macOS.

* **E1**: ProtocolEnforcer (stub → real signal via capability detection)
* **I0**: None (not available → limitation recorded)
* **A1**: Single signer (Ed25519, quote/verify)
* **K1**: Software (SE-wrapped P-256; sign only, no read_key)

## Kill Switch

Portable logic in `nx-assurance::kill`:
* Monotonicity: `level(t+1) >= level(t)` except signed override
* `level > 0` ⇒ never Allow
* Transition emits K0 `mode_transition` receipt

## Custody Service

`nx-signer-service` (K2):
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

* [Kill Switch](./kill-switch.md)
* [Quorum](./quorum.md)
* [Measurement Manifest](./measurement-manifest.md)
* [No-Std Compliance](./no-std-compliance.md)
