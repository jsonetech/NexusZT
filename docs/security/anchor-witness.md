# Anchor Witness Deployment

The anchor aggregator (`nexus-gateway/src/anchor/aggregator.rs`) records every
published checkpoint in a `Witness`. A witness on the operator's own disk is
useful for debugging but it is **not a third party**: whoever holds the
checkpoint signing key also holds the disk.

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
