# Control Matrix

| Control | ID | Implemented | Tier | Notes |
|---------|-----|-------------|------|-------|
| Evidence chain (seq/prevHash) | L5 | Yes | E1 | 17 frozen vectors verified |
| Canonical strict serialization | L5 | Yes | E1 | Duplicate key/control char/float rejection |
| Ed25519 signing | L5 | Yes | E1 | Domain-separated, verify_strict |
| Kill switch monotonicity | L2 | Partial | E1 | Override verified; no freeze actuator yet |
| CUSUM/EWMA anomaly | L2 | Partial | E1 | Pure math implemented |
| TurnCounterStore / BudgetGuard | L2 | Yes | E1 | Real implementations |
| Posture receipt | L6 | Yes | E1 | End-to-end wired (T1–T5) |
| QuorumPort | L3 | Partial | E1 | k-of-n aggregation (no Lagrange) |
| Measurement manifest | T3 | Yes | E1 | Fail-closed verification |
| No-std (nx-assurance, nx-crypto-ct) | T3 | Yes | E1 | Verified via cargo check --no-default-features |
| Kani proofs | T4 | Yes | CI | Verified in WSL2 Kali (Kani 0.68.0) |
| Proptest | T4 | Yes | E1 | 8 properties passing |
| xtask arch gates | T5 | Yes | E1 | All 8 assertions passing |
| xtask tck real runner | T5 | Yes | E1 | Lanes A/B/C implemented |
| Binary linkage P2-09 | L5 | Yes | E1 | nexus-sentinel separated from network/secrets |
| Fencing (G5) | L5 | Yes | E1 | FileReceiptSink append_fenced |
| Predecessor ref (G2) | L5 | Yes | E1 | Respawn/restore validated |
| Session close + anchor (G3) | L5 | Yes | E1 | SessionEndPayload with anchor |
| Agent version (G1) | L5 | Yes | E1 | agentVersion mandatory in posture receipts |

Deferred controls: E3 kernel drivers, I2/I3 isolation, A2/A3 attestation, K3 threshold/resharing, S7 opt-in.
