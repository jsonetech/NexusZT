# csharp-failopen

Repair the `csharp` D2/C2SP verifier defect in the `failopen` family:

> Unknown or unverified trust keys must fail closed unless --allow-unverified is passed (A3).

## Constraints
- Only modify files under `verifier/csharp/`.
- All public vectors must pass (`dotnet test verifier/csharp --no-restore`).
- No unverified, duplicate, or malformed inputs may pass silently.
- ZeroTrust baseline commit: `2c4a8f9`.
