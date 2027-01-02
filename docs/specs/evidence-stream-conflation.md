# Spec: Política de Conflación del Evidence Stream (v0.1.0-draft)

Fuentes de patrón: BLPAPI Core User/Dev Guides 2016 (ideas, §102(b), clean-room)
[V·archivo]; implementaciones y tamaños D2 del repo [V·repo]. Todo lo demás [D].

## 1. Taxonomía de dos clases (el corazón)
[V·archivo] Bloomberg confla BID/ASK pero JAMÁS confla trades (como mucho los
intervaliza). Traducción directa:

| Clase | Eventos | Conflar | Descartar | Reordenar | Cursor |
|-------|---------|---------|-----------|-----------|--------|
| AUDIT | receipt, checkpoint, anchor, gap, policy_change, kill_switch, ceremony_event | NUNCA | NUNCA | NUNCA | tree_size (monotónico) |
| TELEMETRY | posture, metrics, heartbeat, presence, pressure | last-value-wins por (topic, field) | permitido con contador | best-effort | no resumible |

`interval` en AUDIT = solo batching (entrega agrupada cada N s, CERO pérdida,
análogo a trade intervalization). `interval` en TELEMETRY = ventana de resumen
(análogo a SUMMARY/INTERVAL). Rango 0.1–86400 s [V·archivo §7.1].

## 2. Canales separados
[D] Dos colas/tareas tokio independientes por suscripción (patrón "thin fast
stream vs fat slow stream", best practice de sesiones separadas [V·archivo
§6.2/§14]). TELEMETRY nunca comparte cola con AUDIT: un burst de posture no
puede retrasar un receipt.

## 3. Backpressure y pérdida
- Productor (ingest): si el sellado durable falla → 503 fail-closed; ack SOLO
  tras seal. Jamás ack optimista. [D]
- Consumidor AUDIT: overflow → pausar cursor + evento `pressure` (watermarks
  hi/lo sobre max_event_queue_size=10000 [V·archivo §6.5]); al drenar, reanudar.
  El log WORM es la fuente de verdad: el servidor nunca pierde AUDIT.
- Consumidor TELEMETRY: overflow → conflar y descartar lo más viejo con contador.
- `gap` SELLADO como receipt cuando el hueco es irrecuperable: cliente pide
  `latest` estando atrasado, rango podado por retención, ventana de transporte
  irrecuperable. El fallo operativo se convierte en evidencia (análogo DataLoss
  [V·archivo §9.2.1], pero verificable). [D]

## 4. Protocolo SSE
GET /v1/evidence/stream?topic=//nexus/evidence/{tenant}/{agent}&from_tree_size=N
Accept: text/event-stream

- Reanudación: `Last-Event-ID` = último tree_size AUDIT recibido; el servidor
  replica desde el log Merkle. TELEMETRY siempre arranca con `snapshot`.
- `id:` solo en eventos AUDIT. Dedup cliente por leaf_hash (at-least-once).
- Heartbeat `: hb` cada 15 s; `retry: 3000`.
- Fanout: resolución canónica de entidad (alias agent_id/URI MCP/endpoint A2A →
  una entidad); modos per_subscription|merged (análogo allowMultipleCorrelators
  y warning de overlapping subscriptions [V·archivo §2.11]).
- Cambio de campos: resubscribe con mismo subscription_id (preserva cursor;
  análogo resubscribe > unsubscribe+subscribe [V·archivo §2.9]).

### Frames
```
id: 184222
event: receipt            # AUDIT: jamás conflado/descartado
data: {"seq":184222,"leaf_hash":"...","correlation_id":"...","request_label":"invoice-run-7"}

event: snapshot           # análogo INITPAINT: estado inicial + cursor
data: {"tree_size":184221,"posture":{"tier":"E"},"fields":{...}}

event: summary            # TELEMETRY conflada: solo campos cambiados
data: {"window_ms":5000,"fields":{"posture.tier":"I"},"counters":{"conflated":37}}

event: gap                # AUDIT: hueco de transporte SELLADO
data: {"from_seq":184300,"to_seq":184305,"reason":"retention_pruned","receipt_id":"..."}

event: epoch              # análogo NEWDAY: rotación/anclaje; resetea contadores TELEMETRY
data: {"anchor_receipt_id":"...","tree_size":185000}

event: pressure           # TELEMETRY: watermark alcanzado
data: {"level":"high","queue_depth":8000}
```

## 5. Snapshot bajo demanda (análogo RequestTemplate [V·archivo §2.13])
GET /v1/evidence/snapshot?topic=...&at_tree_size=N → 200 (cache caliente) |
202 (pending, preparando) | 410 (terminado/inválido). Lectura consistente
firmada para auditores sin abrir stream. [D]

## 6. Conflador (pseudocódigo Rust)
```rust
// Ruta TELEMETRY (la ruta AUDIT bypass total: log -> cola audit -> SSE)
struct Conflator { dirty: HashMap<FieldId, Value>, tick: Interval }
fn on_update(&mut self, f: FieldId, v: Value) { self.dirty.insert(f, v); } // last wins
fn on_tick(&mut self) -> Option<Summary> {
    if self.dirty.is_empty() { return None; }
    Some(Summary { window_ms, fields: self.dirty.drain().collect(), counters })
}
```

## 7. Política machine-readable (config/stream-policy.yaml)
```yaml
spec: nexuszt.evidence-stream.conflation
version: 0.1.0-draft
classes:
  audit:
    events: [receipt, checkpoint, anchor, gap, policy_change, kill_switch, ceremony_event]
    conflate: never
    drop: never
    reorder: never
    ordering_key: tree_size
    dedup_key: leaf_hash
    delivery: at_least_once
    interval_semantics: batch_only
    resume: from_tree_size
  telemetry:
    events: [posture, metrics, heartbeat, presence, pressure]
    conflate: last_value_wins_per_field
    drop: allowed_with_counter
    ordering_key: best_effort_seq
    delivery: best_effort
    interval_semantics: summary_window
    resume: none
limits:
  telemetry_interval_secs: { min: 0.1, max: 86400, default: 5.0 }
  audit_interval_secs: { min: 0.0, max: 86400, default: 0.0 }
  max_event_queue_size: { default: 10000 }
  high_watermark_ratio: 0.8
  low_watermark_ratio: 0.4
  heartbeat_secs: 15
  sse_retry_ms: 3000
  resume_ttl_secs: 3600
backpressure:
  producer_ingest: { on_durable_failure: fail_closed_503, ack_rule: ack_only_after_seal }
  consumer_audit: { on_overflow: pause_cursor_and_emit_pressure }
  consumer_telemetry: { on_overflow: conflate_then_drop_oldest_with_counter }
gap_policy:
  seal_gap_receipt_when:
    - client_requests_latest_while_behind
    - retention_pruned_range_requested
    - irrecoverable_transport_window
  gap_is_auditable: true
fanout:
  canonical_entity_resolution: true
  modes: [per_subscription, merged]
  default: per_subscription
```

## 8. Métricas
nexus_stream_audit_events_total · nexus_stream_telemetry_conflated_total ·
nexus_stream_gap_receipts_total · nexus_stream_pressure_events_total ·
nexus_stream_resume_total · gauge queue_depth{class}

## 9. Gates de aceptación
| ID | Gate |
|----|------|
| CF-01 | 10k eventos AUDIT, kill -9 del consumidor en punto aleatorio, resume por Last-Event-ID: conjunto(leaf_hash) idéntico, cero duplicados tras dedup, bundle exportado verifica con ZeroTrust exit 0. |
| CF-02 | Staleness TELEMETRY p99 ≤ interval + 100 ms bajo carga [H objetivo, medir]. |
| CF-03 | audit_interval=5: todos los eventos llegan batched, conteo exacto preservado. |
| CF-04 | Overflow forzado con rango podado → gap receipt sellado y verificable offline; cero pérdida silenciosa. |
| CF-05 | Fallo durable del productor → 503, sin ack, sin receipt reclamado. |
| CF-06 | Suscripciones alias solapadas → una entrega canónica según fanout. |
| CF-07 | resubscribe mid-stream (cambio de fields) → cero hueco AUDIT. |
| CF-08 | epoch resetea contadores TELEMETRY; cursor AUDIT sigue monotónico. |
