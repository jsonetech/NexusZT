# c-logsig

Repair the `c` D2/C2SP verifier defect in the `logsig` family:

> Log checkpoint signature must not inflate witness quorum count (SEC4).

## Constraints
- Only modify files under `verifier/c/`.
- All public vectors must pass (`make -C verifier/c test`).
- No unverified, duplicate, or malformed inputs may pass silently.
- ZeroTrust baseline commit: `2c4a8f9`.
