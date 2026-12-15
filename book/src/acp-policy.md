# ACP Policy

The ACP (Agent Control Policy) layer governs what actions an agent can take on which resources.

## Receipt Kinds

| Kind | Description |
|------|-------------|
| `Decision` | An access decision (Allow/Deny/Ask) |
| `Observation` | An observed event or state |
| `AuditGap` | A gap in the audit trail |
| `Posture` | Posture probe result (e_tier, i_tier, a_tier, k_tier, platform, degraded, host_is_nested) |
| `SessionEnd` | Session close record (record_count, session_hash, duration_ms, anchor) |

## Evidence Chain

Receipts are hash-chained per session: `seq`, `prevHash`, `payload_sha256`, Ed25519 signature. The chain is verified on startup via `recover_chains()`.

## Canonical Serialization

All receipts use `canonical_strict` serialization with:
* Duplicate key rejection
* Float rejection at any depth
* Control character rejection
* Domain separation (v1.1 / v1.2)

## Ports E/I/A/K

| Port | Methods | Purpose |
|------|---------|---------|
| `EnforcementPort` | declared, probe, apply, revoke | Policy enforcement |
| `IsolationPort` | declared, probe, spawn, freeze, destroy | Process/isolation |
| `AttestationPort` | declared, measure, quote, verify | Attestation |
| `KeyCustodyPort` | declared, wrap, sign, lock | Key custody (sign only, no read_key) |
| `TimeSource` | monotonic_ns, wall_rfc3339, skew_ms | Time |
| `EntropySource` | fill | Entropy |

## Fail-Closed Rules

* If `probe() < declared()` → degrade, register, never lie
* `level > 0` ⇒ never Allow (kill switch)
* Kill switch monotonicity: `level(t+1) >= level(t)` except signed override
* Override requires verified Ed25519 signature, `target < current` for de-escalation
