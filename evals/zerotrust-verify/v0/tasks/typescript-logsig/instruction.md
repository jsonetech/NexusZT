# typescript-logsig

Repair the `typescript` D2/C2SP verifier defect in the `logsig` family:

> Log checkpoint signature must not inflate witness quorum count (SEC4).

Only modify files under `verifier/`. All public vectors must pass and no
unverified or malformed inputs may pass silently.
