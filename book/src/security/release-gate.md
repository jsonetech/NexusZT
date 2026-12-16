# Release Gate

## Pre-Release Checklist

1. All architecture assertions pass (`cargo run -p xtask -- arch`)
2. No production `std::` in `nx-crypto-ct` or `nx-assurance` (`assert_no_std_paths`)
3. Workspace dependency graph is acyclic (`assert_acyclic`)
4. `nexus-sentinel` does not link `nexus-browser`/`nexus-network`/`nexus-secrets` (`assert_sentinel_binary_linkage`)
5. No build.rs or proc-macro in `nx-crypto-ct` (BINSEC eligible)
6. Frozen vectors unchanged: `scripts/verify_acp_vectors.py` asserts the expected count plus each receipt's version, canonical bytes, payload hash, seq and prevHash chain. A new receipt kind updates the expected count; it is never relaxed.

## Binary Linkage P2-09

Enforced on `nexus-sentinel` (the user-approved ACP/enforcement binary). The network/dashboard gateway (`nexus-gateway`) still links `nexus-network`/`nexus-secrets` by design; that is outside the P2-09 boundary.

## No-Std Proof

`nx-crypto-ct` and `nx-assurance` are `#![no_std]`. Verified by xtask architecture gates.

## Tier Honesty

No tier is claimed above the real mechanism. `probe()` returns `T0` when no mechanism exists; `declared()` is aspiration only.

## See Also

* [Deployment](../operations/deployment.md)
* [Receipt Integrity](./receipt-integrity.md)
