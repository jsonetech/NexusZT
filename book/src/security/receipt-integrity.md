# Receipt Integrity

## Evidence Chain

Receipts are hash-chained per session:
* `seq` — monotonically increasing sequence number
* `prevHash` — hash of the previous receipt (GENESIS for first)
* `payload_sha256` — SHA-256 of receipt payload
* Ed25519 signature over canonical bytes

Verified on startup via `recover_chains()`. Restored via `load_last_chains()`.

## Canonical Serialization

All receipts use `canonical_strict`:
* Duplicate key rejection
* Float rejection at any depth
* Control character rejection
* Domain separation (v1.1 / v1.2)

## Signature Verification

* `verify_receipt_strict` — full signature verification
* `verify_receipt_trusted` — closes self-signed gap
* Empty signatures rejected; forged signatures rejected

## Predecessor Ref (G2)

`PredecessorRef { sessionId, lastSeq, terminalHash }`:
* Produced on respawn/restore from recovered chain state
* Validated by `validate_restore_predecessors` before chain continuation
* Missing/mismatch/stray → `ChainFork` error, fail closed

## Session Close + Anchor (G3)

* `SessionEnd` receipt with `anchor: Option<String>`
* Anchor from `anchor_with_failover` (TSA RFC3161 / Merkle)
* `Pending` when all providers fail (never unsigned local clock)
* Truncate/replay after close detected by anchor mismatch (`verify_close_anchor`)

## See Also

* [Evidence Chain](../diagrams/receipt-evidence-chain.md)
* [Fencing & Lease](../diagrams/fencing-lease.md)
