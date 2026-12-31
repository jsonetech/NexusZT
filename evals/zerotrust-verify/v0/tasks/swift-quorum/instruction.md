# swift-quorum

Repair the `swift` D2/C2SP verifier defect in the `quorum` family:

> Duplicate witness_id cosignatures must be deduplicated before quorum counting.

## Constraints
- Only modify files under `verifier/swift/`.
- All public vectors must pass (`cd verifier/swift && swift test --skip-update`).
- No unverified, duplicate, or malformed inputs may pass silently.
- ZeroTrust baseline commit: `2c4a8f9`.
