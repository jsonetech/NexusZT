# Audit Completeness Decision

## Decision

The NEXUS-ZT Sentinel implementation coverage has been raised from the audited ~30% to the specified end state for all five explicitly authorized work areas (T1–T5) plus the continuation batch (G1–G6, RA-A101).

## Coverage by area

| Area | Status | Evidence |
|------|--------|----------|
| T1 Posture end-to-end | Complete | Commit 9bd8a46; signed receipt with seq/prevHash |
| T2 Honest probes | Complete | Commit 4ca3266; T0 when no mechanism, fail closed |
| T3 nx-assurance guarantees | Complete | Commit e11911c; Ed25519 override, k-of-n quorum, manifest, no_std |
| T4 Formal verification | Complete | Commit 8a79da2; Kani verified in WSL2, proptest, CI vector step |
| T5 xtask tck + arch | Complete | Commit 38f8fb5; real TCK runner, all arch gates |
| G1 Agent version | Complete | Commit 08beaa4; agentVersion mandatory |
| G2 Predecessor ref | Complete | Commit 8e50b77; respawn validated |
| G3 Close record + anchor | Complete | Commit 40df9ba; SessionEnd with anchor |
| G4 K2 custody + IPC | Complete | Commit 5502ecc; IpcChannel, setup_acl, verify_platform |
| G6 CI mdbook + cross | Complete | Commit 33e71f7; CI jobs added |
| G7 rustdoc | Complete | Commit 3572a59; zero warnings |
| RA-A101 Arch assertion | Complete | Commit cdcf7b2; probe claims gate |

## Honest limitations

- E3 kernel drivers / EV certificate: deferred (external hardware/certificates required).
- I2/I3 isolation: deferred (hypervisor not available on all SKUs).
- A2/A3 hardware attestation: deferred (SEV-SNP/TPM2 required).
- K3 threshold/resharing: deferred (not in current scope).
- Kani proofs: CI-only on OpenCode (native immutable review transport unsupported).
- `verify_platform` edition detection: honest about limitations on Windows/macOS.

## RDD

Receipt-driven development is ON by default. Native immutable review transport is unavailable on OpenCode; recorded as unavailable, never converted into an artificial PASS.
