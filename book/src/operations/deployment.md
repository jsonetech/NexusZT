# Deployment

NEXUS-ZT can be self-hosted on Linux, Windows, and macOS.

## Entry Points

| Binary | Purpose |
|--------|---------|
| `nexus-sentinel --setup` | Creates/loads Ed25519 keypair + root policy under `~/.nexus-zt/` |
| `nexus-sentinel acp` | ACP Policy Gate Proxy over stdio |
| `nexus-sentinel acp-agent` | Standalone ACP terminal agent |
| `nexus-sentinel posture [--interactive]` | Probe runtime posture, emit signed receipt |
| `nexus-sentinel verify` | Boot-time Ed25519 KAT |
| `nexus-gateway` | Network/dashboard gateway (HTTP + WebSocket) |

## Tier Table

| OS | Enforcement | Isolation | Attestation | Custody |
|----|-------------|-----------|-------------|---------|
| Linux | E1 → E2 (seccomp/Landlock) | I1 → I2 (KVM) | A1 → A2 (k-of-n) | K1 → K2 (IPC) |
| Windows | E1 → E2 (AppContainer/Job) | I1 → I2 (Hyper-V) | A1 | K1 |
| macOS | E1 → E2 (seatbelt) | I1 → I2 (VZ) | A1 | K1 |

## Environment Variables

| Variable | Purpose | Default |
|----------|---------|---------|
| `NEXUS_ACP_TENANT` | Tenant identifier | `"default"` |
| `NEXUS_ACP_ROOTS` | Policy roots (semicolon/comma separated) | cwd |
| `NEXUS_ACP_RECEIPT_LOG` | Receipt log path | `~/.nexus-zt/acp-receipts.jsonl` |

## See Also

* [Architecture Overview](../architecture.md)
* [Release](./release.md)
* [Diagrams](../diagrams.md)
