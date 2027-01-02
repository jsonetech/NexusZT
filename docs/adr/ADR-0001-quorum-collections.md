# ADR-0001: Ceremonia de Cuórum ZeroTrust (`/v1/quorum-collections`)

- Estado: Propuesto [D]
- Fecha: 2027-01-02
- Decisores: jsonetech (owner), pendiente revisión externa
- Contrato: api/quorum-collections.openapi.yaml (v0.1.0-draft)

## Contexto
[V·repo] ZeroTrust exige B1 (firma de log del origin), B2 (quórum ≥2 operadores
distintos, dedup por operator) y fail-closed (exit 17 sin claves/quórum). Hoy B2
es un check PASIVO sobre bundles ya firmados: no existe API para ORQUESTAR la
recolección de cosignaturas de witnesses.
[V·archivo] Fabric Operations Console (Apache-2.0) modela un workflow completo
de recolección multi-org: orgs2sign, distribute none|all|missing,
current_policy.number_of_signatures, status open|closed, visibility inbox|archive,
authorize.hash_ver. Es el patrón que falta, legalmente reutilizable.

## Decisión
Nuevo crate `nexus-quorum` (o módulo en `nx-assurance`), handlers en
`nexus-gateway` (axum), firma vía `nx-signer-service`, distribución con
`tower-resilience` (retry/circuit breaker/time limiter) [V·repo: deps existentes].

### Invariantes (Q1–Q9)
| ID | Invariante |
|----|-----------|
| Q1 | Fail-closed: nunca `closed` sin B1 válida + B2 satisfecho criptográficamente. |
| Q2 | El operador se resuelve server-side desde el trust store del tenant (`GET /v1/tenant/keys` [V·repo]); jamás se acepta del body. |
| Q3 | Claves solo pre-ancladas (key_id). Clave no anclada → POLICY(18). Sin inyección dinámica (mismo principio que los MCP servers ZeroTrust [V·repo]). |
| Q4 | Cada evento de la ceremonia se sella como receipt Merkle: created, cosig_appended, cosig_rejected, distributed, closed, cancelled, expired, archived. La ceremonia es meta-evidencia auditable. |
| Q5 | Append-only: no existe DELETE. `archive` solo cambia visibilidad del registro; el log WORM no se toca. |
| Q6 | Anti-replay: cada cosig se verifica sobre el cuerpo canónico v1.2 del checkpoint de ESTA ceremonia (origin+tree_size+root); línea válida de otra ceremonia → CRYPTO(10). |
| Q7 | Dedup natural por (witness_id, hash de línea) + Idempotency-Key 24h. Un rechazo también se sella (evidencia del intento). |
| Q8 | Máquina de estados: open → closed (auto, al satisfacer quórum) / cancelled (manager) / expired (deadline). Terminales rechazan append con 409. |
| Q9 | dry_run valida y proyecta veredicto sin sellar ni mutar (gate de supervisión humana, patrón dry_run_mode [V·archivo]). |

### Mapeo de errores al contrato ZeroTrust [V·repo exit codes]
| HTTP | code | verifier_exit_code |
|------|------|--------------------|
| 422 | USAGE / READ / FORMAT | 2 / 3 / 4 |
| 422 | CRYPTO | 10 |
| 422 | QUORUM | 17 |
| 422 | POLICY (incl. key_not_pinned, B1 ausente) | 18 |
| 409 | CONFLICT_STATE | — (estado, no verificación) |
| 401/403/404/429 | UNAUTHORIZED/FORBIDDEN/NOT_FOUND/RATE_LIMITED | — |

### Anti-patrones de Fabric explícitamente NO adoptados [D]
210/222 como códigos de éxito (usamos 200+discriminador); credenciales en query
params; BasicAuth global; TRUST_UNKNOWN_CERTS; allow_default_password;
x-pentest-ignore. Cuotas separadas /v1 (máquina) vs /admin (UI) sí se adoptan
[V·archivo: MAX_REQ_PER_MIN vs _AK].

### Contrato del inbox del witness [D borrador]
`POST {witness.endpoint}` (HTTPS): {collection_id, note_b64, canonical_version,
requested_witness_id, deadline_ts} → 200 {cosig_line_b64} | 202 {pending:true}.
Lo implementa el cliente de ceremonia ZeroTrust (rol nuevo: firmante, no solo
verificador). Especificación completa: entregable separado.

## Alternativas rechazadas
1. Intercambio out-of-band (email/Slack de cosigs): sin meta-evidencia, sin B2 server-side.
2. Copiar Fabric con operadores declarados por cliente: viola Q2/Q3, fail-open.
3. Consensus on-chain para el quórum: infraestructura nueva, fricción contraria al interruptor.

## Consecuencias
+ B2 pasa de check pasivo a protocolo operativo; ceremonia auditable end-to-end.
+ Registro de aprobación humana reutilizable como evidencia (AI Act Art. 14) [H mapeo, no dictamen legal].
− Superficie API nueva que mantener; requiere clientes de ceremonia en los 7 lenguajes (incremental: Go primero [D]).

## Procedencia y licencias
[V·archivo] Patrón de workflow y vocabulario x-validate adaptados de Fabric
Operations Console, Apache-2.0 → atribución en NOTICE. Implementación Rust
clean-room; sin copia de código. BLPAPI solo aporta ideas (§102(b)), no expresión.

## Gates de aceptación (bloquean release)
| ID | Gate |
|----|------|
| QC-01 | 2 witnesses del mismo operador NO cierran (B2); tercer operador distinto → closed. |
| QC-02 | Cosig inválida → receipt cosig_rejected + state invalid; exit mapping 10. |
| QC-03 | Nota sin firma 0x01 del origin (con logs[] en política) → 422 POLICY(18) al crear. |
| QC-04 | Append sobre closed/cancelled/expired → 409. |
| QC-05 | dry_run: cero receipts sellados, cero mutaciones; veredicto proyectado correcto. |
| QC-06 | redistribute missing solo toca pending/unreachable. |
| QC-07 | Deadline vencido → expired + receipt; append tardío → 409. |
| QC-08 | GET receipts verifica offline con ZeroTrust (exit 0 sobre el bundle exportado). |
| QC-09 | Replay con Idempotency-Key → misma respuesta, mismo receipt_id, sin doble append. |
| QC-10 | key_id no anclado → 422 POLICY(18); jamás OK. |

## Preguntas abiertas [H]
- ¿Cosig ML-DSA-65 de witnesses además de 0x04/0x06? (hoy: tamaños 76B/2432B [V·repo]).
- ¿Vectores QC en testdata/vectors/manifest.json de ZeroTrust (24 casos actuales [V·repo])? Propuesta: añadir QC-01..10 como familia nueva.
