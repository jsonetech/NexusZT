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
* `mtc_leaf`: Merkle Tree Certificate landmarks (a signed tree head a client already trusts) with `verify_leaf_in_landmark`, `verify_landmark_consistency` and `require_fresh`

## Crypto Agility

`verify_policy` in `nexus-acp`:
* `AlgorithmId` is a closed enum (Ed25519, ML-DSA-44/65/87); an unknown code is a typed reject, never a guess
* `CheckpointV2` carries one `SignatureSlot` per algorithm, and its signing message excludes the signatures, so adding a slot never invalidates an existing one
* `VerifyPolicy { version, trusted_algs, min_signatures }` is data (TOML/JSON), not code: the 2035 migration is a configuration change
* `verify_with_mode` is pure: `Observe` accepts and records what `Enforce` would decide, and a test guarantees the shadow never disagrees with the enforced verdict
* ML-DSA-65 signing lives in `nexus-crypto::ml_dsa`; the gateway `DoubleSigner` puts the Ed25519 and ML-DSA-65 slots on a checkpoint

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

## TSA Token Verification

`nexus-gateway` parses real DER `TimeStampResp` tokens and checks them before trusting a timestamp:

* **CMS signature** over the signed attributes, with `messageDigest` matched against the encapsulated `TSTInfo` and `contentType` pinned to `id-ct-TSTInfo`
* **X.509 chain** from the signer to a caller-supplied trusted root, verifying every certificate signature
* **Critical `id-kp-timeStamping` EKU**, mandated by RFC 3161/5280 for TSA certificates
* **Validity at `genTime`**, not at the local clock: a token is judged by the time it attests
* **Revocation**: a fresh CRL when the token carries one, and OCSP responses parsed and checked (responder signature against the issuer or an issuer-authorized certificate, `CertID` issuer hashes, serial match, freshness at `genTime`). Without revocation evidence the result is `NotChecked`, never `Good`.

## External Evidence Bundle

`scripts/anchor/make-bundle.sh` writes a self-contained evidence bundle: one receipt, its Merkle inclusion proof, the checkpoint (`tree_size`, root and leaf index), the root bytes, an RFC 3161 token over the root, the trusted roots and the signer certificate. `scripts/anchor/verify-bundle.sh` needs nothing but `openssl`, `sha256sum` and `xxd` - no repository and no private key: it recomputes the leaf from the receipt, walks the proof (RFC 9162 §2.1.3) back to the checkpoint root without the other receipts, and then verifies the token covers that root. A tampered receipt, proof or root fails with the same divergence `recover_chains_anchored` reports as a `ChainFork`.

S8 (the public verifier screen) verifies the same bundle **locally in the browser** with `ui/wasm/nexus_verify_wasm.wasm`, built from `crates/nexus-verify-wasm` around the pure `nexus-verify` crate: no account and no POST of the bundle (the only request is the static GET of the WASM module). Key directories and selective-redaction descriptors travel in the same bundle JSON, and the seven-check Verdict JSON is byte-identical to the Rust library and CLI across the 38 conformance vectors. If the module cannot be loaded, S8 fails closed with a written message instead of falling back to a server call.

## See Also

* [Evidence Chain](../diagrams/receipt-evidence-chain.md)
* [Fencing & Lease](../diagrams/fencing-lease.md)
