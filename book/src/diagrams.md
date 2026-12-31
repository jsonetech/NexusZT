# Diagrams (PlantUML)

This section indexes the lightweight, text-only **PlantUML** (`.puml`) architecture diagrams stored under `docs/diagrams/`. Committed Graphviz SVGs were removed to eliminate ~1.24 MB of repository weight and replace unreadable orthogonal layouts with structured UML diagrams.

All diagrams share `docs/diagrams/_theme.puml`.

## Diagram Index

| Diagram | Type | Description | PlantUML Source |
|---------|------|-------------|-----------------|
| Complete Architecture | Component | All 54 workspace members, Tauri desktop shell, external TSA/transparency/ZeroTrust | `docs/diagrams/complete-architecture.puml` |
| Crate Dependencies | Package | Acyclic workspace Cargo dependency layers and P2-09 boundary | `docs/diagrams/crate-dependencies.puml` |
| Type Hierarchy | Class | `SignedReceipt`, `SignatureSlot`, `DoubleSigner`, `SaltedCommitment`, `CheckResult`, assurance SPI | `docs/diagrams/type-hierarchy.puml` |
| [Workspace Architecture](./diagrams/workspace-architecture.md) | Package | Invariant/mechanism/custody layers, binaries, WASM verifier | `docs/diagrams/workspace-architecture.puml` |
| [Receipt Evidence Chain](./diagrams/receipt-evidence-chain.md) | Component | Hash-chained receipts (Ed25519 + ML-DSA-65), RFC 9162 Merkle log, TSA, D2/C2SP, landmarks | `docs/diagrams/receipt-evidence-chain.puml` |
| Receipt Pipeline | Sequence | `POST /v1/acp/receipt` & `/v1/records*` through `DoubleSigner` and SQLite | `docs/diagrams/receipt-pipeline.puml` |
| ACP Communication | Sequence | Conductor ↔ PolicyGate proxy ↔ Sentinel ↔ store ↔ anchor | `docs/diagrams/acp-communication.puml` |
| [Fencing & Lease](./diagrams/fencing-lease.md) | Sequence | Ghost-writer threat prevention with lease + fencing token (G5) | `docs/diagrams/fencing-lease.puml` |
| [Packaging Split](./diagrams/packaging-split.md) | Deployment | `nexus-gateway` vs `nexus-sentinel` vs `apps/nexus-desktop` (P2-09 gate) | `docs/diagrams/packaging-split.puml` |
| Process Communication | Deployment | Desktop, gateway, sentinel, K2 IPC, files, TSA, transparency | `docs/diagrams/process-communication.puml` |
| [Tiers Model](./tiers-model.md) | Package | E/I/A/K 0–3 model with `probe()` vs `declared()` rule | `docs/diagrams/tiers-model.puml` |
| Posture Pipeline | Activity | Probe → reconcile → emit posture receipt → verify | `docs/diagrams/posture-pipeline.puml` |
| Kill Switch Pipeline | State | Monotonic escalation L0–L4 and Ed25519 `SignedOverride` | `docs/diagrams/kill-switch-pipeline.puml` |
| Verification Pipeline | Activity | `xtask arch`, Kani, proptest, TCK, Harbor M3 (28 tasks), `merkle_root_parallel`, Aho-Corasick, WP2.3 TSA, UI 498 tests | `docs/diagrams/verification-pipeline.puml` |
| CI Pipeline | Activity | GitHub Actions workflows (`ci.yml`, `audit.yml`, `nightly-acp.yml`, `release.yml`) | `docs/diagrams/ci-pipeline.puml` |
| ODD Workflow | Activity | Organic Driven Development steps and verification gates | `docs/diagrams/odd-workflow.puml` |

## Validation & Local Rendering

```bash
# Structural check (runs in CI; also executes plantuml -checkonly when installed)
bash scripts/docs/check-diagrams.sh

# Render locally to SVG/PNG when PlantUML CLI is installed (do not commit output)
plantuml -tsvg -o /tmp/nexus-diagrams docs/diagrams/*.puml
```
