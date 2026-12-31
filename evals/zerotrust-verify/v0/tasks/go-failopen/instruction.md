# go-failopen

Repair the `go` D2/C2SP verifier defect in the `failopen` family:

> Unknown or unverified trust keys must fail closed unless --allow-unverified is passed (A3).

## Constraints
- Only modify files under `verifier/go/`.
- All public vectors must pass (`cd verifier/go && go test ./...`).
- No unverified, duplicate, or malformed inputs may pass silently.
- ZeroTrust baseline commit: `2c4a8f9`.
