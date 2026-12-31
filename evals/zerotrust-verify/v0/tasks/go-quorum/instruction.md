# go-quorum

Repair the `go` D2/C2SP verifier defect in the `quorum` family:

> Duplicate witness_id cosignatures must be deduplicated before quorum counting.

## Constraints
- Only modify files under `verifier/go/`.
- All public vectors must pass (`cd verifier/go && go test ./...`).
- No unverified, duplicate, or malformed inputs may pass silently.
- ZeroTrust baseline commit: `2c4a8f9`.
