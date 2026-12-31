# csharp-logsig

Repair the `csharp` D2/C2SP verifier defect in the `logsig` family:

> Log checkpoint signature must not inflate witness quorum count (SEC4).

## Constraints
- Only modify files under `verifier/csharp/`.
- All public vectors must pass (`dotnet test verifier/csharp --no-restore`).
- No unverified, duplicate, or malformed inputs may pass silently.
- ZeroTrust baseline commit: `2c4a8f9`.
