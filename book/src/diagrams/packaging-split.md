# Packaging Split

This diagram shows the separation of the ACP/enforcement binary (`nexus-sentinel`) from the network/dashboard gateway (`nexus-gateway`).

## The Problem (P2-09)

The architecture gate requires that the ACP/enforcement binary must NOT link `nexus-browser`, `nexus-network`, or `nexus-secrets`.

The original `nexus-gateway` linked all three (directly and transitively via `nexus-agent`). The fix:

1. Moved `BudgetGuardView` from `nexus-acp-nexus` to `nexus-agent/src/acp_budget.rs`
2. Created `crates/nexus-sentinel` with the ACP functions (`run_acp_setup`, `run_acp_mode`, `run_acp_agent_mode`, `run_posture_mode`, `run_verify_mode`)
3. `nexus-gateway` now calls `nexus_sentinel::run_*` instead of duplicating ACP functions
4. Retargeted the P2-09 arch gate to `nexus-sentinel`

## Diagram (PlantUML)

Source: `docs/diagrams/packaging-split.puml`

```plantuml
{{#include ../../../docs/diagrams/packaging-split.puml}}
```
