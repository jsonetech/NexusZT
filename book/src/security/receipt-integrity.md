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
* Anchored checkpoint verification: `recover_chains_anchored(&Checkpoint { tree_size, root })` fails closed on truncation or rewrite (`ChainFork`)
* `Anchor` port (`spi::Anchor`): publishes checkpoints externally; implementations must fail closed or alert, never degrade silently to operator-only
* Production `Anchor` implementations live in `nexus-gateway` (`TsaAnchor`, `FileCheckpointAnchor`), never in `nexus-acp-nexus` (Sentinel links it)

## Merkle Log (RFC 9162)

`merkle` in `nexus-acp`:
* Leaf: `SHA-256(0x00 || canonical_strict(record))`; node: `SHA-256(0x01 || left || right)`
* `merkle_root` over leaf hashes (empty tree = SHA-256 of the empty string)
* `inclusion_proof` / `verify_inclusion` (RFC 9162 §2.1.3): prove one receipt is in a tree of a given size without handing over the log
* `consistency_proof` / `verify_consistency` (§2.1.4): prove a newer tree extends an older one
* Tested against the known Certificate Transparency tree heads for the eight-leaf corpus

## Anchor Observability

`anchor_pending_total` (counter, registered in the gateway's Prometheus registry) counts anchor publications that failed closed because no TSA produced a valid token. Any increase means checkpoints are not reaching the witness, so the attestation has dropped to operator-only. Recommended alert:

```yaml
- alert: AnchorPending
  expr: increase(anchor_pending_total[5m]) > 0
  for: 5m
  labels: { severity: page }
  annotations:
    summary: "ACP checkpoints are not being anchored"
    description: "anchor_pending_total increased: the TSA failed closed for at least one checkpoint."
```

The `[acp.anchor]` configuration section types the anchor settings: `enabled`, `providers` (TSA URLs tried in order), `roots_file` (trusted TSA roots), `timeout_secs`, `checkpoint_interval_secs` and `require_anchor` (default `true`: fail closed instead of degrading).

## See Also

* [Evidence Chain](../diagrams/receipt-evidence-chain.md)
* [Fencing & Lease](../diagrams/fencing-lease.md)
