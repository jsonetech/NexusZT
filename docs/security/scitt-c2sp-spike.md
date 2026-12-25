# Spike: SCITT and C2SP against our bundle and checkpoint format

Date: 2026-12-23 · Status: decided · Scope: F2 (bundle), F5 (witnesses), F8 (SCITT)

BLUEPRINT v3.0 §2 corrects the v2.0 on two points: SCITT (RFC 9943
architecture, RFC 9942 COSE receipts) exists and belongs to F8, and the bundle
format must be decided before it is fixed; a custom witness protocol is
replaced by C2SP `tlog-witness` and `tlog-cosignature`. This spike makes that
decision. **D2 C2SP checkpoints are implemented** (PR #93, commit `7cb7036`,
merged to `main` `9f48d59`).

## What we have today

| Piece | Shape | Signed by |
| --- | --- | --- |
| Receipt | JSON v1.2 `SignedReceipt` (`receipt`, `payloadSha256`, `signatureHex`, `publicKeyHex`, `kid`, `alg`) | Ed25519 over `nexus-acp/receipt/v1.2\0` + canonical receipt |
| Log | RFC 9162 Merkle tree over `canonical_strict(SignedReceipt)` leaves, one JSONL file per tenant | chain `prevHash`, one tenant key |
| Checkpoint | `{ tree_size, root }` (`nexus_acp::spi::Checkpoint`); `CheckpointV2` adds Ed25519 + ML-DSA-65 slots (`verify_policy`) | nothing in the bundle today; D2 checkpoint note (`checkpoint.note`) adds witness-signed checkpoint |
| Bundle | canonical receipt + envelope + canonical leaf + inclusion proof + root + optional RFC 3161 token over `root` + optional D2 checkpoint note (`checkpoint.note`) | receipt key (Ed25519), TSA (over root only), witness quorum (Ed25519 cosignatures over note) |

## D2 C2SP Checkpoints (implemented)

The pure module `crates/nexus-verify/src/checkpoint_note.rs` implements the D2
format: opaque log origin `nexus-zt.log/<hex>`, canonical body lines
(origin/tree_size/root_b64), blank separator, em-dash U+2014 signature lines,
`key_id = SHA-256(name||0x0A||type||pubkey)[:4]`, signature types 0x01 (log)
/ 0x04 (Ed25519 cosignature) / 0x06 (ML-DSA-44 cosignature), per-log checkpoint
key (`LogVkey`) distinct from the receipt key, legacy `nexus-zt.tlog/v1/`
reader (parses, not witnessed), and 2-of-3 distinct-operator witness quorum
with split-view detection that fails closed.

The gateway adapter `crates/nexus-gateway/src/anchor/checkpoint_note.rs`
re-exports `nexus_verify::checkpoint_note` types rather than duplicating them,
and implements `QuorumCheckpointPublisher` plus `CheckpointPublisher`.

The offline bundle verifier `scripts/anchor/verify-bundle.sh` is updated for
D2: it checks the note's origin, tree_size, and root against `checkpoint.json`
and `root.bin`, then verifies each Ed25519 cosignature against the canonical
body using `witness-keys/<witness_id>.hex`.

Integration tests are in `crates/nexus-gateway/tests/f5_trust_anchoring.rs`
(8/8 pass) and `crates/nexus-verify/tests/checkpoint_quorum.rs`.

Gap H11 noted the last row: `tree_size` and `leaf_index` are not signed - the
TSA stamps only the root, and the proof walk is what binds the size and index.
The bundle format written by `nexus-bundle` is now the real-receipt format
(the scripts no longer use demo receipts); this spike decides what it should
adopt before it is frozen.

## SCITT (RFC 9943 / RFC 9942)

SCITT models a Transparency Service: a client submits a *Signed Statement* (a
COSE_Sign1 over a statement payload, with issuer metadata) and gets a
*receipt* (RFC 9942, COSE) that the statement was registered in a Merkle log.

- Mapping is close: our receipt is the registration proof, our log is the
  transparency service, our tenant is one service instance.
- The wire types are CBOR/COSE. Adopting them internally would change the
  bytes every receipt signs, break every stored receipt's verification, and
  need new dependencies (`ciborium`, `coset`) that the workspace does not
  have - each needs explicit approval (BLUEPRINT execution constraints).
- SCITT's registration API also assumes a statement store/TSA-like service
  with its own identity model, not our per-tenant log-and-key layout.

**Decision: export, do not adopt.** F8 adds a SCITT export artifact (statement
+ COSE receipt) beside the native bundle. The receipt format stays v1.2 and
existing logs stay valid.

## C2SP tlog-cosignature and tlog-witness

C2SP's `tlog-checkpoint` is the note format: an origin line, the tree size,
the base64 root, then signature lines (`-- <name> <base64>`), and
`tlog-cosignature` is a witness's signature over exactly that note.
`tlog-witness` is the protocol by which a log submits a checkpoint (with a
consistency proof from the last witnessed size) and receives that
cosignature.

- **Adopt `tlog-cosignature` for witnesses.** A witness signature over the
  checkpoint note covers `tree_size` and `root` together - it closes the H11
  residual that the TSA token leaves. It is also the format a third-party
  witness already speaks, so we do not invent one.
- **Adopt `tlog-witness` for the witness exchange** (F5: quorum 2 of 3,
  split-view detection). Our `AnchorAggregator`/`Witness` port stays the
  internal seam; the C2SP protocol is the wire.
- **Keep the RFC 3161 token.** A witness cosignature is not a timestamp; the
  TSA gives an independent time.
- **Reject a wholesale move to the note format for the internal checkpoint.**
  The TSA imprint is the root bytes, unchanged either way, but `CheckpointV2`
  already carries our post-quantum migration slots, and rewriting the
  checkpoint JSON now would touch the aggregator, the witness records and
  every verifier for no cryptographic gain. The note is produced at the
  witness boundary.

## Recommended bundle format (the decision)

**Freeze bundle v2 as exported now** (canonical receipt, envelope, canonical
leaf, inclusion proof, root, optional TSA token; `verify-bundle.sh` checks
signature + inclusion + root + token). **Then, additively:**

1. `checkpoint.note` - a C2SP note over `{tree_size, root}` signed by the
   tenant checkpoint key, with zero or more witness cosignatures. When
   present, the verifier requires the note's size and root to equal
   `checkpoint.json` - this is what makes `tree_size` and `leaf_index` size
   attacks visible.
2. SCITT export (F8) as a separate file set, never the native format.

`verify-bundle.sh` treats `checkpoint.note` as optional; a bundle without it
is still verified for signature, inclusion and TSA, and says in its verdict
that the checkpoint size is not signed.

## Migration cost

| Step | Cost | When |
| --- | --- | --- |
| `checkpoint.note` writer + verifier (Rust and bash) | ~1 week; additive, no log change | F3-F5 |
| Witness cosignature exchange (C2SP protocol, quorum policy, key distribution) | ~2-3 weeks + the locked witness bucket | F5 |
| SCITT/COSE export + dependencies approval | ~3-4 weeks; new deps need approval | F8 |
| Re-signing receipts | none: the receipt format does not change | - |

Rejected alternatives, recorded: (a) COSE for internal receipts - breaks every
stored receipt and adds unapproved deps; (b) a custom witness protocol - the
blueprint forbids it; (c) keeping unsigned checkpoints - leaves H11 open.
