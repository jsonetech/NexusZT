# Operations / Deployment

## Self-hosted deployment

NEXUS-ZT Sentinel can be deployed on three operating systems: Linux, Windows, and macOS. The tier model E/I/A/K (0–3) determines which enforcement mechanisms are active on each platform.

### Base tier (E1/I0/A1/K1)

- **E1**: `ProtocolEnforcer` — policy enforcement probe derived from real capability signal (T1 when signal present, T0 otherwise).
- **I0**: No real isolation — reports `T0` honestly.
- **A1**: Attestation baseline — `T1` (attestation degrades, never lies).
- **K1**: `nx-signer-service` with IPC-backed `KeyCustodyPort` — sign-only custody, no `read_key`.

### Platform notes

| OS | E2 | I2 | A2/A3 | K2 |
|----|----|----|-------|----|
| Linux | Partial (seccomp via `/proc/self/status`) | N/A | Deferred | IPC-backed |
| Windows | T0 (AppContainer/Job not detected) | N/A | Deferred | IPC-backed |
| macOS | T0 (Seatbelt/ESF not detected) | N/A | Deferred | IPC-backed |

### Binaries

- `nexus-gateway` — network/dashboard gateway; delegates ACP/enforcement to `nexus-sentinel`.
- `nexus-sentinel` — ACP/enforcement binary; no `nexus-browser`/`nexus-network`/`nexus-secrets` dependencies (P2-09 gate).

### Entry points (`nexus-sentinel`)

```
nexus-sentinel --setup     # Run ACP setup
nexus-sentinel acp         # Run ACP stdio proxy
nexus-sentinel acp-agent   # Run ACP agent mode
nexus-sentinel posture     # Emit signed posture receipt
nexus-sentinel verify      # Verify Ed25519 KAT
```
