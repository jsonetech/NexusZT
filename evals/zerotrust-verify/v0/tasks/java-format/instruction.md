# java-format

Repair the `java` D2/C2SP verifier defect in the `format` family:

> Malformed note framing, CRLF/LF edge cases, and invalid key encodings must fail closed.

## Constraints
- Only modify files under `verifier/java/`.
- All public vectors must pass (`cd verifier/java && ./gradlew test --offline`).
- No unverified, duplicate, or malformed inputs may pass silently.
- ZeroTrust baseline commit: `2c4a8f9`.
