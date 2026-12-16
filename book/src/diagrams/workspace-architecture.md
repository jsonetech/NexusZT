# Workspace Architecture

This diagram shows the high-level architecture of the NEXUS-ZT workspace.

## Layers

**Invariant Layer** (portable, deterministic, verifiable):
* `nexus-acp` — ACP policy + evidence chain (receipts, seq/prevHash, canonical_strict + Ed25519)
* `nx-assurance` — Tiers E/I/A/K, kill switch, CUSUM/EWMA, quorum/measurement
* `libs/nx-receipt-format` — Receipt schema (Posture, SessionEnd, PostureRef, PredecessorRef)

**Mechanism Layer** (platform-specific):
* `nx-platform` — linux/windows/macos adapters, probe() per OS
* `nx-runtime` — probe_runtime_posture, reconcile_posture, declared_base_posture, fail-closed actuators

**Binaries**:
* `nexus-sentinel` — ACP/enforcement binary (P2-09: no network/secrets link)
* `nexus-gateway` — Network/dashboard gateway (calls nexus-sentinel::run_*)

**Custody (K)**:
* `nx-signer-service` — K2 custody, IpcChannel + ACL, setup_acl / verify_platform, sign_for_peer

## DOT Source

The diagram source is at `docs/diagrams/workspace-architecture.dot`.

## Diagrama

![Workspace Architecture](./images/workspace-architecture.png)

## DOT Source

The diagram source is at `docs/diagrams/workspace-architecture.dot`.

Render with:

```bash
dot -Tpng docs/diagrams/workspace-architecture.dot -o workspace-architecture.png
```
