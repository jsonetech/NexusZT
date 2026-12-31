# typescript-quorum

Repair the `typescript` D2/C2SP verifier defect in the `quorum` family:

> Duplicate witness_id cosignatures must be deduplicated before quorum counting.

Only modify files under `verifier/`. All public vectors must pass and no
unverified or malformed inputs may pass silently.
