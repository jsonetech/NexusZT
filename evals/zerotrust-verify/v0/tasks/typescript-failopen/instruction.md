# typescript-failopen

Repair the `typescript` D2/C2SP verifier defect in the `failopen` family:

> Unknown or unverified trust keys must fail closed unless --allow-unverified is passed (A3).

Only modify files under `verifier/`. All public vectors must pass and no
unverified or malformed inputs may pass silently.
