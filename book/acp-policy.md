# ACP Policy

The NEXUS-ACP (Agent-Client Protocol) policy layer is the portable invariant of the Sentinel platform. It defines how receipts are emitted, signed, chained, and verified across all platform tiers.

## Receipt kinds

| Kind | Description | Status |
|------|-------------|--------|
| `Decision` | ACP decision receipt | Implemented |
| `Observation` | Observation receipt | Implemented |
| `AuditGap` | Audit gap marker | Implemented |
| `Posture` | Posture/tier probe receipt | Implemented (T1–T5 wiring) |
| `SessionEnd` | Session close record with anchor | Implemented (G3) |

## Evidence chain

Every receipt carries `seq` and `prevHash` to form a tamper-evident chain. `load_last_chains` reloads the chain from disk on restart. `canonical_strict` serialization rejects duplicate keys, control characters, and non-finite floats. Ed25519 signatures provide domain-separated verification.

## Ports (E/I/A/K)

Six enforcement ports are defined in `nx-assurance/src/spi.rs`:

- `EnforcementPort` — declared / probe / apply / revoke
- `IsolationPort` — declared / probe / spawn / freeze / destroy
- `AttestationPort` — declared / measure / quote / verify
- `KeyCustodyPort` — declared / wrap / sign / lock (no `read_key`)
- `TimeSource` — monotonic_ns / wall_rfc3339 / skew_ms
- `EntropySource` — fill

`KeyCustodyPort` deliberately exposes only `sign`, never `read_key`. `wrap()` returns a `WrappedKey{key_id, tier, blob}`.

## Fail-closed rules

- `probe()` decides the real tier; `declared()` is aspiration.
- If `probe() < declared()`, degrade honestly and record it.
- Absent mechanisms report `T0` and fail closed.
- Never claim a tier above the real mechanism.
