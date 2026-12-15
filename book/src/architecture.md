# Architecture Overview

NEXUS-ZT implements the **DEV-SPEC-00** specification: *"SENTINEL sobre NEXUS-ZT: un producto, tres SO, garantías graduadas."*

## Core Principle

The architecture separates the **invariant layer** (portable, deterministic, verifiable) from the **mechanism layer** (platform-specific enforcement).

> "Lo que se vende es el invariante; se instala el mecanismo."

| Layer | Responsibility | Examples |
|-------|---------------|----------|
| **Invariant** | Policy, evidence chain, canonical serialization, monotonic kill switch, CUSUM/EWMA, tier model E/I/A/K 0-3 | `nexus-acp`, `nx-assurance`, `libs/nx-receipt-format` |
| **Mechanism** | Platform-specific enforcement adapters per OS | `nx-platform` (linux/windows/macos), `nx-runtime` |

## Workspace Layout

```
nexus-zt-rust/
├── crates/              (22 crates + nexus-sentinel)
│   ├── nexus-acp/       ACP policy + evidence chain
│   ├── nexus-acp-wire/  PolicyGate + stdio proxy
│   ├── nexus-acp-nexus/ Receipt store + lease/fencing
│   ├── nexus-sentinel/  ACP/enforcement binary (P2-09 boundary)
│   ├── nexus-gateway/   Network/dashboard gateway
│   ├── nx-assurance/    Tiers, kill, quorum, measurement (#![no_std])
│   ├── nx-platform/     OS-specific E/I/A/K adapters
│   ├── nx-runtime/      probe_runtime_posture, reconcile_posture
│   └── ...
├── libs/
│   └── nx-receipt-format/ Receipt schema (Posture, SessionEnd, ...)
├── xtask/               Architecture gates + TCK runner
├── book/                Enterprise documentation (mdBook)
├── docs/                Specifications + Graphviz diagrams
├── odd/                 ODD task tracking
└── .gabarit/jigs/       Coding-agent jigs
```

## Guarantees S0–S7

| Phase | Description | Status |
|-------|-------------|--------|
| S0 | ADR, no code (~2d) | Complete |
| S1 | `nx-assurance` pure (~1sem) | Complete |
| S2 | `nx-platform` E1/I0/A1/K1 ×3 SO (~1sem) | Complete (honest probes) |
| S3 | Posture receipt (~3d) | Complete (end-to-end) |
| S4 | E2 native (~2sem) | Partial (honest T0 stubs) |
| S5 | A2/K2 hardware (~2sem) | Partial (K2 software IPC) |
| S6 | I2 (~2sem) | Partial |
| S7 | E3 opt-in + A3 threshold (deferred) | Deferred |

## See Also

* [Diagrams](./diagrams.md)
* [Tier Model](./tiers-model.md)
* [Tiers Model (E/I/A/K ports)](./tiers-model.md)
