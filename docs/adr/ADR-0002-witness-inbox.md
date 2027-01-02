# ADR-0002: Inbox del Witness — rol firmante del protocolo de ceremonia

- Estado: Propuesto [D] · Fecha: 2027-01-02
- Contraparte: ADR-0001 (`/v1/quorum-collections`, coordinador NexusZT)
- Contrato: api/witness-inbox.openapi.yaml v0.1.0-draft
- Implementación: Go, solo stdlib (ZeroTrust `internal/ceremony`, `cmd/witness-inbox`)

## Contexto
[V·repo] ZeroTrust ya verifica B1/B2 fail-closed en 7 lenguajes, pero es
PASIVO: comprueba bundles ya firmados. ADR-0001 añade el coordinador; falta
el otro extremo: un servicio que el operador testigo despliegue en SU
infraestructura y que firme tras verificar. Sin esto, B2 no es operable.

## Decisión
Servicio HTTP independiente (default 127.0.0.1:9443), sin dependencias
externas, con dos superficies separadas y cuotas independientes
(patrón /ak vs /api de Fabric, Apache-2.0).

### Invariantes W1–W12
| ID | Invariante |
|----|-----------|
| W1 | Claves (testigo y orígenes) ancladas en ARRANQUE desde disco/HSM. Ninguna clave entra por API. Mismo principio que los MCP servers ZeroTrust. |
| W2 | Nunca firma a ciegas: parse canónico v1.2 + B1 (firma 0x01 del origin contra claves ancladas) + allow-list de orígenes, ANTES de firmar. |
| W3 | `requested_witness_id` debe coincidir con el witness_id local. Firmar "como otro testigo" → POLICY(18). |
| W4 | `operator` lo declara el testigo; el coordinador lo resuelve de su trust store (Q2 de ADR-0001). Nunca se acepta del body. |
| W5 | Ruta de firma SIN bypass. `require_b1=false` o `signing_bypass_allowed=true` → el proceso NO arranca. No existe equivalente a `--allow-unverified` aquí. |
| W6 | Identidad del coordinador resuelta de mTLS (SPIFFE) o token anclado. Jamás del body. |
| W7 | Diario append-only encadenado por SHA-256. Sin DELETE, sin purge. Cada recepción/firma/rechazo/aprobación/expiración/replay queda registrado. |
| W8 | Idempotencia doble: `Idempotency-Key` (24h) + dedup natural por sha256(nota canónica). Replay devuelve la MISMA cosignatura; no re-firma. |
| W9 | `dry_run` no firma, no muta diario, no crea registro. Solo proyección + métrica. |
| W10 | Estados: pending → signed / refused / expired. Terminales rechazan approve/refuse con 409. Expiración por deadline_ts. |
| W11 | Cosignaturas byte-exactas: 0x04 = 76 B, 0x06 = 2432 B [V·repo]. Deben verificar con los 7 clientes existentes. |
| W12 | Verifier adapter no cableado ⇒ rechaza TODO con POLICY(18). El binario nunca puede firmar sin verificación real. |

### Refinamiento del borrador de ADR-0001 [D]
El inbox devuelve `cosignatures[]` (múltiples algoritmos) **y** `cosig_line_b64`
(primaria, compatibilidad con el borrador). El append de ADR-0001 ya acepta
arrays, y B2 deduplica por operador: dos líneas del mismo testigo cuentan 1.

### Mapeo de errores (idéntico al contrato CLI ZeroTrust)
| HTTP | code | exit |
|------|------|------|
| 422 | USAGE / FORMAT / CRYPTO / QUORUM / POLICY | 2 / 4 / 10 / 17 / 18 |
| 409 | CONFLICT_STATE, IDEMPOTENCY_CONFLICT | — |
| 401/403/404/429/500 | UNAUTHORIZED/FORBIDDEN/NOT_FOUND/RATE_LIMITED/INTERNAL | — |

### Anti-patrones de Fabric NO adoptados [D]
210/222 como éxito; credenciales en query; BasicAuth; TRUST_UNKNOWN_CERTS;
allow_default_password; x-pentest-ignore. Sí se adoptan: superficies y cuotas
separadas, dry_run, autodescripción `/openapi`, `limit/skip`.

## Alternativas rechazadas
1. Firmar en el coordinador con claves del testigo → rompe independencia (el foso).
2. Auto-firma sin verificación "porque el coordinador ya verificó" → fail-open.
3. Cola de mensajes (NATS/Kafka) → infraestructura nueva, contra el interruptor.

## Gates (bloquean release) — ver tabla WI-01..WI-14 en la spec
## Preguntas abiertas [H]
- Layout exacto de la línea (key_hash‖timestamp‖sig): confirmar contra
  `internal/d2note` antes de activar el signer. WI-11 lo bloquea.
- ¿Cosigs ML-DSA-65 además de 44? Hoy 0x06=2432B ⇒ 44 [V·repo].
- Rotación de claves del testigo: ¿solapamiento con dos key_id activos?
