# typescript-format

Repair the `typescript` D2/C2SP verifier defect in the `format` family:

> Malformed note framing, CRLF/LF edge cases, and invalid key encodings must fail closed.

Only modify files under `verifier/`. All public vectors must pass and no
unverified or malformed inputs may pass silently.
