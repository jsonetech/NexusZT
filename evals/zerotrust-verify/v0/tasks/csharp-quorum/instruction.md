# csharp-quorum

Repair the `csharp` D2/C2SP verifier defect in the `quorum` family:

> Duplicate witness_id cosignatures must be deduplicated before quorum counting.

## Constraints
- Only modify files under `verifier/csharp/`.
- All public vectors must pass (`dotnet test verifier/csharp --no-restore`).
- No unverified, duplicate, or malformed inputs may pass silently.
- ZeroTrust baseline commit: `2c4a8f9`.
