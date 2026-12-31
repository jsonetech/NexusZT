# java-quorum

Repair the `java` D2/C2SP verifier defect in the `quorum` family:

> Duplicate witness_id cosignatures must be deduplicated before quorum counting.

## Constraints
- Only modify files under `verifier/java/`.
- All public vectors must pass (`cd verifier/java && ./gradlew test --offline`).
- No unverified, duplicate, or malformed inputs may pass silently.
- ZeroTrust baseline commit: `2c4a8f9`.
