# Receipt Integrity

## Evidence chain

Every signed receipt carries `seq` and `prevHash` forming a tamper-evident chain. `load_last_chains` reloads the chain from disk on restart. Chain recovery verifies monotonicity (`seq` non-decreasing per session) and `prevHash` continuity.

## Canonical serialization

`canonical_strict` serialization:
- Rejects duplicate keys (typed `DuplicateKey` error).
- Rejects control characters (typed `ControlCharError`).
- Rejects non-finite floats (`FloatForbidden`).
- Domain separation: `nexus-acp/receipt/v1.1\0` and `nexus-acp/receipt/v1.2\0`.

## Signature verification

- Ed25519 signatures verified via `verify_strict`.
- Domain-separated messages prevent cross-kind forgery.
- `verify_receipt_trusted` closes the self-signed gap.

## Predecessor reference (G2)

`PredecessorRef { sessionId, lastSeq, terminalHash }` is attached before signing on respawn/restore paths. `validate_restore_predecessors` rejects missing, mismatched, or stray references as chain bifurcations (`ChainFork`).

## Session close (G3)

`SessionEndPayload { record_count, session_hash, duration_ms, anchor: Option<String> }` is emitted at real session close. The `anchor` field carries the TSA-anchored root hash when an anchor provider succeeds; `Pending` when all providers fail. Truncation after close is detected by anchor mismatch.
