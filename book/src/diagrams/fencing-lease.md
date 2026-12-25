# Fencing & Lease

This diagram shows the lease + fencing mechanism that prevents ghost-writer attacks on the receipt chain.

## Threat Model

**Ghost-writer**: Proxy-A holds a stale lease, Proxy-B takes over. Proxy-A must be rejected BEFORE writing any bytes.

## Mechanism

1. `claim_lease(session_id, owner)` → generation `g`, Busy if within TTL
2. `fenced_append(session_id, generation, bytes)` → `WHERE generation <= my_gen`, returns `StaleGeneration` if rejected
3. `FileReceiptSink::append` delegates to `append_fenced` — `append_line_durably()` is the ONLY write site, after the fence succeeds
4. On write error, rollback occurs (no silent corruption)

## Diagram (PlantUML)

Source: `docs/diagrams/fencing-lease.puml`

```plantuml
{{#include ../../../docs/diagrams/fencing-lease.puml}}
```
