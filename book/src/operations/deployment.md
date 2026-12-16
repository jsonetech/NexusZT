# Deployment

NEXUS-ZT can be self-hosted on Linux, Windows, and macOS.

## Entry points

| Binary | Purpose |
|---|---|
| `nexus-sentinel --setup` | Creates/loads the Ed25519 keypair and root policy under `~/.nexus-zt/` |
| `nexus-sentinel acp` | ACP Policy Gate proxy over stdio |
| `nexus-sentinel acp-agent` | Standalone ACP terminal agent |
| `nexus-sentinel posture [--interactive]` | Probe runtime posture and emit a signed receipt |
| `nexus-sentinel verify` | Boot-time Ed25519 KAT |
| `nexus-gateway` | Network/dashboard gateway (HTTP + WebSocket); also `--setup`, `acp`, `acp-agent` delegating to Sentinel |

## Posture per OS

The base built today is **E1 / I0 / A1 / K1** on all three operating systems. Higher tiers are opt-in backends whose availability depends on the OS and hardware:

| OS | Available backends (from the tier model) |
|---|---|
| Linux | E2 (seccomp+Landlock+ns), E3 (eBPF LSM, opt-in); I1/I2 (KVM, Firecracker), I3 (Unikraft+KVM); A2 (TPM 2.0 quote), A3 (SEV-SNP/TDX on capable hardware); K2 (TPM-sealed) |
| Windows | E2 (AppContainer+Job+WDAC); I1/I2 (Hyper-V, not on Home); A2 (TPM 2.0 via CNG / VBS); K2 (CNG Platform Crypto Provider) |
| macOS | E2 (sandbox profile + entitlements); I1/I2 (Virtualization.framework); A2 (Secure Enclave quote); K2 (SE-wrapped) |

See [Tier Model E/I/A/K](../tiers-model.md) for the full matrix and [Sentinel Assurance](../sentinel-assurance.md) for the degradation rules.

## Environment variables

| Variable | Purpose | Default |
|---|---|---|
| `NEXUS_ZT_TOKEN` | Gateway bearer token (**required**) | none |
| `NEXUS_ZT_CONFIG` | Gateway configuration file | `config/nexus-zt.toml` |
| `NEXUS_ACP_TENANT` | Tenant identifier | `"default"` |
| `NEXUS_ACP_ROOTS` | Policy roots (semicolon/comma separated) | cwd |
| `NEXUS_ACP_RECEIPT_LOG` | Receipt log path | `~/.nexus-zt/acp-receipts.jsonl` |

Unknown configuration keys are rejected at gateway startup.

## See also

* [Architecture Overview](../architecture.md)
* [Release](./release.md)
* [Diagrams](../diagrams.md)
