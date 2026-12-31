# swift-format

Repair the `swift` D2/C2SP verifier defect in the `format` family:

> Malformed note framing, CRLF/LF edge cases, and invalid key encodings must fail closed.

## Constraints
- Only modify files under `verifier/swift/`.
- All public vectors must pass (`cd verifier/swift && swift test --skip-update`).
- No unverified, duplicate, or malformed inputs may pass silently.
- ZeroTrust baseline commit: `2c4a8f9`.
