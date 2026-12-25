# Anchor Witness Deployment

The anchor aggregator (`nexus-gateway/src/anchor/aggregator.rs`) records every
published checkpoint in a `Witness`. A witness on the operator's own disk is
useful for debugging but it is **not a third party**: whoever holds the
checkpoint signing key also holds the disk.

## D2 C2SP Witness Quorum (2-of-3 distinct operators)

NexusZT implements D2 checkpoint notes (`checkpoint.note`) with a 2-of-3
distinct-operator witness quorum, enforced by the pure module
`crates/nexus-verify/src/checkpoint_note.rs` and the gateway adapter
`crates/nexus-gateway/src/anchor/checkpoint_note.rs`.

### Quorum rules

- **`cosignatures >= 2`**: at least 2 cosignatures present on the note.
- **`verified >= 2`**: at least 2 Ed25519 (type 0x04) cosignatures verified cryptographically against the canonical note body, each from a distinct `witness_id`.
- ML-DSA-44 (type 0x06) and log signatures (type 0x01) count toward `cosignatures` but **not** toward `verified`.
- Split-view detection: if any verified cosignature binds to a canonical body different from the note's declared body (origin/tree_size/root), the check fails closed.
- Legacy `nexus-zt.tlog/v1/` origins parse but are **not witnessed** (`LegacyNotWitnessed`).

### Format

```
nexus-zt.log/<64 hex>
<tree_size>
<root_b64>

— <origin> <base64(68 bytes)>
— <witness_id> <base64(64 bytes)>
```

- **Origin:** `nexus-zt.log/` + exactly 64 lowercase hex characters. Distinct from the receipt signing key (per-log checkpoint key, `LogVkey`).
- **Body:** three canonical lines — origin, tree_size (decimal u64), root base64 (RFC 4648 with padding).
- **Separator:** one blank line before any signature lines.
- **Signature line:** `— <witness_id> <base64_payload>`, prefix is em-dash U+2014 + ASCII space.
- **key_id:** `SHA-256(name || 0x0A || type || public_key)[0:4]`.

### Offline verification

`scripts/anchor/verify-bundle.sh` verifies a D2 checkpoint note offline: it checks the origin, tree_size, and root binding against `checkpoint.json` and `root.bin`, then verifies each Ed25519 cosignature against the canonical body using `witness-keys/<witness_id>.hex` (64 hex = 32-byte Ed25519 public key). Integration tests are in `crates/nexus-gateway/tests/f5_trust_anchoring.rs`.

## What makes a witness real

A witness is a third party only when the operator cannot rewrite or delete
what was published. That needs three properties together:

1. **Append-only storage.** Object storage with Object Lock (S3) or immutable
   blob containers (Azure) in *compliance* mode, or a WORM filesystem.
2. **Retention the operator cannot shorten.** The retention period and the
   legal-hold settings must be owned by another account or another
   organization. Same-account credentials can usually lift a lock.
3. **Credentials the operator does not hold.** The writer's credentials must
   not include delete or retention-override permissions.

A TimeStamp Authority token already gives an external timestamp; object lock
adds the guarantee that the recorded checkpoint cannot disappear.

## Recommended layout

| Piece | Where | Who controls it |
| --- | --- | --- |
| Checkpoint signing key | Operator HSM / keychain | Operator |
| Witness bucket (object lock) | Separate cloud account | Customer or auditor |
| TSA | Public or private TSA | Third party |
| Retention | Set at bucket creation | Bucket owner |

## Configuring the witness

`Witness` is a port: implement `append` for the storage you use and pass it to
`AnchorAggregator::new`. The bundled `FileWitness` writes one JSON line per
record through `append_line_durably` and is append-only by construction
(`the_witness_only_ever_grows` in `tests/anchor_chaos.rs` pins that every
earlier record survives a later append); it is the reference implementation
for tests, not the production witness.

For object storage, the production witness should:

- set `ObjectLockMode=COMPLIANCE` and a retention date on every put,
- never expose `DeleteObject` or `BypassGovernanceRetention` to the writer,
- enable versioning (object lock requires it),
- store each record under a key that includes `(log_id, tree_size, root)` so a
  retry is idempotent.

## Verifying the witness

An auditor reads the bucket and checks:

1. every record's root and size match the checkpoint the TSA token covers,
2. the records for one `log_id` have strictly increasing `tree_size`,
3. nothing before the earliest retained record was deleted (versioning plus
   object lock makes this checkable).

A smaller `tree_size` for the same log is the same truncation signal that
`AnchorAggregator` refuses with `TruncatedLog` and that
`recover_chains_anchored` reports as `ChainFork`.

## Future implementation: SigV4 over reqwest

The production witness client signs S3 requests itself with AWS Signature
Version 4 on top of `reqwest` (already a nexus-gateway dependency), not with
`aws-sdk-s3`.

**Why not aws-sdk-s3.** It brings the whole aws-smithy/aws-config tree
(credential providers, retries, pagination, presigning) for what is one PUT per
checkpoint plus the auditor's GET/LIST. That tree is a large compile-time and
supply-chain cost that `cargo deny` would have to vet, against this
repository's policy of keeping dependency closures small - the same reasoning
that chose the RustCrypto TSA stack.

**What to implement** (~100-150 lines, fully specified by AWS):

- `canonical_request`: method, canonical URI (each path segment URI-encoded
  exactly once), canonical query string (parameters sorted and encoded),
  canonical headers (lowercase names, trimmed values, sorted, each as
  `name:value\n`), the signed-headers list, and the payload hash.
- `string_to_sign`: `AWS4-HMAC-SHA256\n<amz-date>\n<scope>\n<sha256(canonical_request)>`
  where scope is `<date>/<region>/s3/aws4_request`.
- `signing_key`: the HMAC-SHA256 chain `AWS4<secret>` -> date -> region ->
  service -> `aws4_request`.
- Headers on every request: `host`, `x-amz-date`, `x-amz-content-sha256`
  (hex SHA-256 of the body, available through `sha2`), and
  `Authorization: AWS4-HMAC-SHA256 Credential=<key>/<scope>, SignedHeaders=...,
  Signature=<hex>`.

**Object Lock headers** on the PUT: `x-amz-object-lock-mode: COMPLIANCE` and
`x-amz-object-lock-retain-until-date: <ISO 8601>`; the bucket must be created
with versioning and object lock enabled.

**Credentials** come from the gateway configuration (access key id, secret
key, region, bucket, endpoint) - no credential chain in the first version -
and the witness account is configured outside the repository.

**Operations needed**: `PutObject` (one record per checkpoint), `GetObject`
and `ListObjectsV2` (auditor read-back).

**Verification.** Sign requests against the AWS SigV4 test vectors, then do a
round-trip against a local S3-compatible server (for example MinIO) in a test
skipped when the server is absent; object-lock behaviour itself can only be
verified against a real locked bucket.

**Prerequisite.** The locked bucket in a separate account. Until it exists the
client can be written and unit-tested but not exercised end to end.
