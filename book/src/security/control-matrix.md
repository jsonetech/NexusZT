# Control Matrix

| Control ID | Implemented | Tier | Notes |
|------------|-------------|------|-------|
| Invariant layer | Yes | E1/I0/A1/K1 | Portable, deterministic, verifiable |
| Tier model E/I/A/K 0-3 | Yes | 0-3 | probe() decides real tier |
| Evidence chain (seq/prevHash) | Yes | L5 | Hash-chained, Ed25519 signed |
| Canonical serialization | Yes | L5 | canonical_strict, duplicate/float/control char rejection |
| Kill switch monotonic | Partial | L0-L3 | Monotonicity verified; L3 freeze depends on IsolationPort (registered at I0); signed override verified (T3) |
| CUSUM/EWMA | Yes | Pure math | In anomaly.rs |
| Quorum k-of-n | Yes | L3 threshold auth (A3 deferred) | Signature aggregation, no Shamir/Lagrange |
| Measurement manifest | Yes | Fail-closed | canonical_bytes + verify_manifest |
| No-std (nx-crypto-ct, nx-assurance) | Yes | #![no_std] | Verified by xtask gates |
| Binary linkage P2-09 | Yes | nexus-sentinel | No nexus-browser/network/secrets in sentinel closure |
| Fencing (lease + append) | Yes | G5 | claim_lease/fenced_append, ghost writer rejected |
| Session close + anchor | Yes | G3 | SessionEnd + anchor_with_failover |
| Agent version on posture | Yes | G1 | agentVersion mandatory in productive path |
| Predecessor ref | Yes | G2 | Produced + validated on respawn |
| K2 custody IPC | Partial | G4 | IpcChannel + ACL in nx-signer-service |
| E2 native enforcement | Partial | S4 | Honest T0 stubs, no real OS mechanism yet |
| I2 isolation | Partial | S6 | Not implemented |
| A3 threshold | Deferred | S7 | Lagrange reconstruction deferred |
| E3 kernel enforcement | Deferred | S7 | Opt-in, hardware-gated |

## Honest Limitations

* E2/E3: No real OS enforcement mechanism (stubs return T0 honestly)
* I2/I3: No VM/hardware isolation implemented
* A3: No threshold/Lagrange reconstruction (deferred to S7)
* Kill switch override: Actor excluded from signed message (documented)
* Quorum: Signature aggregation, not secret reconstruction
