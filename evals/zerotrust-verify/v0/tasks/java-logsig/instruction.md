# java-logsig

Repair the `java` D2/C2SP verifier defect in the `logsig` family:

> Log checkpoint signature must not inflate witness quorum count (SEC4).

## Constraints
- Only modify files under `verifier/java/`.
- All public vectors must pass (`cd verifier/java && ./gradlew test --offline`).
- No unverified, duplicate, or malformed inputs may pass silently.
- ZeroTrust baseline commit: `2c4a8f9`.
