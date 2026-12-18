# Audit Completeness

## Coverage by Area

| Area | Coverage | Evidence |
|------|----------|----------|
| Receipt chain | Complete | recover_chains(), load_last_chains(), 18 frozen vectors |
| Posture receipts | Complete | End-to-end: probe → signed receipt → persistence |
| Kill switch | Partial | Monotonicity + fail-closed verified (Kani WSL2) |
| Quorum | Complete | k-of-n Ed25519 aggregation, 7 tests |
| Measurement | Complete | Manifest + verify_manifest fail-closed |
| Fencing | Complete | claim_lease/fenced_append, ghost writer rejected |
| Session close | Complete | SessionEnd + anchor_with_failover |
| Architecture gates | Complete | no_std, acyclic, binary-linkage, BINSEC eligibility |
| TCK runner | Complete | Rust port of run-acp-tck.ps1, lanes A/B/C |
| CI parity | Complete | `sentinel-ci.yml` runs the core-invariant matrix (3 OS) and `verify_acp_vectors.py` on every PR and push to main |

## Honest Limitations

* Kani proofs: Verified in WSL2 Kali (Kani 0.68.0 + CBMC 6.11.0), not on OpenCode
* BINSEC: 0.11.3 located at `/home/sonetech/.opam/default/bin/binsec`, not integrated in CI
* acp-tck: Live run passed (lanes A/B/C conformant), not run on OpenCode
* RDD native immutable review: Unavailable on OpenCode; recorded as unavailable

## RDD Status

Receipt-driven development is ON (decided by default). Native immutable review transport unavailable on OpenCode; no artificial PASS; no mode toggle.
