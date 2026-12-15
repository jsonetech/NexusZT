# Receipt Evidence Chain

This diagram shows the hash-chained receipt lifecycle for a single session.

## Chain

Each receipt contains:
* `seq` — monotonically increasing sequence number
* `prevHash` — hash of the previous receipt (or GENESIS for the first)
* `payload_sha256` — SHA-256 of the receipt payload
* Ed25519 signature

The chain is verified on startup via `recover_chains()` and restored via `load_last_chains()`.

## Session Close (G3)

When a session closes:
1. A `SessionEnd` receipt is emitted (record_count, session_hash, duration_ms, anchor)
2. The `anchor` field carries the TSA-anchored root hash via `anchor_with_failover`
3. If all anchor providers fail, `Pending` is recorded (never an unsigned local clock)
4. Any attempt to truncate/replay after close fails closed if the anchor root doesn't match (`verify_close_anchor`)

## Diagrama

![Receipt Evidence Chain](./images/receipt-evidence-chain.png)

## DOT Source

The diagram source is at `docs/diagrams/receipt-evidence-chain.dot`.
