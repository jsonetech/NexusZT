# NexusZT — BLUEPRINT v3.0
## Plataforma de evidencia verificable multi-industria: auditoría, evaluación, arquitectura, UI/UX y ejecución

Fecha: 22 de diciembre de 2026 · Base auditada: `jsonetech/NexusZT`, commit `6aad99d` (merge del PR #76)

**Precedencia.** Las secciones 0–12 sustituyen a la v2.0 en todo lo que contradigan. La v2.0 completa se conserva en el Anexo C como especificación de detalle (contrato de widgets, motor de layout, sub-fases de producción).

| § | Contenido |
|---|---|
| 0 | Veredicto |
| 1 | Auditoría del código |
| 2 | Correcciones a la v2.0 |
| 3 | Potencial real y estrategia |
| 4 | Evaluación de 23 ideas de cliente |
| 5 | Agnosticismo real: 6 arquetipos |
| 6 | Arquitectura y repositorio |
| 7 | UI/UX |
| 8 | Fases, criterios de salida y KPIs |
| 9 | Medición y evidencia |
| 10 | Determinantes no tratados antes |
| 11 | Riesgos y decisiones pendientes |
| 12 | Fuentes |

---

## 0. Veredicto

1. **El enfoque es viable:** una plataforma, una UI y un kernel para muchas industrias. Pero no basta con "un TOML por industria". Basta con un TOML **dentro de un arquetipo de interacción ya construido** (§5). Hoy solo hay uno a medias: registro manual.
2. **F0 no está cerrada.** Cualquier persona que se registre accede a las rutas de operador, incluidos los recibos de otros tenants. Reproducido con pruebas.
3. **El log se rompe con escrituras concurrentes** y después rechaza todo sellado nuevo. En la prueba fallaron 156 de 160 sellados.
4. **La cadena de valor externa no está conectada:** las atestaciones no se anclan, no se pueden exportar como bundle y el verificador de bundles no comprueba la firma del recibo.
5. **No debe haber ningún despliegue expuesto ni piloto con datos reales** hasta cerrar R0 y R1.
6. **Vertical de entrada recomendado:** evidencia de decisiones y acciones de agentes de IA (lo más cercano a lo ya construido). HACCP segundo, preferentemente integrado en software existente. Es una recomendación de producto; la plataforma sigue siendo horizontal.

---

## 1. Auditoría del código

### 1.1 Método y límites

Lectura de `nexus-gateway`, partes de `nexus-acp`, `config/`, `ui/` y `scripts/`; ejecución de pruebas propias con Rust 1.100.1 (el fijado en `rust-toolchain.toml`) sobre una copia; `node --test tests/ui` (109/109 en verde).

**No auditado:** proveedores de modelos, `nexus-sentinel`, escritorio, WASM, FFI. No ejecuté `cargo test --workspace`, clippy, deny ni mutación: lo que diga `odd/tasks/blueprint-execution.md` sobre ellos no está reverificado.

### 1.2 Lo que está bien y se reutiliza

- Argon2id, sesiones opacas guardadas como hash, comparación en tiempo constante del token estático.
- Roles tipados y con `CHECK` en base de datos; las rutas nuevas (usuarios, perfil, layout) sí aplican rol y tenant.
- Kernel: recibos firmados, JSON canónico, Merkle RFC 9162, recuperación de cadena (detectó correctamente la corrupción provocada), piezas RFC 3161.
- Perfiles como datos con validación cruzada, registro de 20 manifests, motor de layout validado en servidor.

### 1.3 Hallazgos

| ID | Sev. | Hallazgo | Evidencia | Dónde |
|---|---|---|---|---|
| H1 | **P0** | Un tenant recién registrado lee `/admin/acp/receipts` (con el payload de otro tenant), `/admin/overview`, cola de revisión, configuración del hub, `/admin/errors`, `/metrics`, y puede conmutar el árbitro. | Prueba HTTP: 200 en todas | `lib.rs`: el router `protected` solo aplica `auth_middleware`, que admite cualquier sesión viva |
| H2 | **P0** | Un `verifier` (solo lectura) sella recibos. | `POST /v1/acp/receipt` → 200 | Igual que H1; `ROUTE_ROLES` cubre solo las rutas de sesión |
| H3 | **P0** | Sellados concurrentes rompen la cadena (`prevHash chain mismatch`); todo sellado posterior falla. | 156/160 fallidos | `append_attestation`: leer cabeza y añadir no es atómico |
| H4 | **P0** | Registro público sin control + `CorsLayer::permissive()`. El preflight responde `*`. Combinado con H1, una web abierta en el navegador del operador puede registrar una cuenta contra un gateway local (sujeto a las protecciones de red local de cada navegador; el ataque completo desde navegador no se probó). | Preflight 200, `allow-origin: *` | `lib.rs` |
| H5 | P1 | El rate limit se evita rotando `X-Forwarded-For`; sin cabecera, todos comparten la clave `unknown`. | 30 intentos fallidos, 0 respuestas 429 | `routes/authn.rs::client_ip` |
| H6 | P1 | El perfil HACCP usa `kind_code = 2` (Observation), que el endpoint de sellado rechaza. **HACCP no puede sellar con sus propios esquemas.** | 400 "emitted by its own flow" | `config/profiles/haccp.toml`, `routes/receipts.rs` |
| H7 | P1 | Claves JSON duplicadas se aceptan y firman por HTTP (el parser las colapsa antes de `canonical_strict`). | `{"a":1,"a":2}` → 200 | `post_receipt` usa `Json<…>` |
| H8 | P1 | El payload se guarda en claro aunque el recibo declara `redaction: "hash-only"`. | El texto del payload aparece en la lectura | `append_attestation` |
| H9 | P1 | El recibo no lleva tenant; hay una sola cadena y una sola clave de instalación. | Lectura de código | `ATTESTATION_SESSION`, `signing_key` |
| H10 | P1 | `AnchorAggregator`, `TsaAnchor` y `recover_chains_anchored` no se usan en ninguna ruta de producción encontrada (solo módulos y tests). | Búsqueda en `crates/` | `nexus-gateway/src/anchor*` |
| H11 | P1 | `make-bundle.sh` genera ocho recibos de demostración; no exporta recibos reales. `verify-bundle.sh` comprueba inclusión y token TSA, **no la firma Ed25519**; `leaf_index` y `tree_size` no van firmados. | Lectura de los scripts | `scripts/anchor/` |
| H12 | P2 | Solo 2 de 20 widgets tienen renderer (`seal.form`, `history.table`). Fuentes como `receipts.list`, `receipts.stats` y `verify.bundle` no tienen la ruta `/v1` que la v2.0 define. | `renderers.js`, `registry.json`, router | `ui/`, gateway |
| H13 | P2 | Cada sellado lee el log completo dos veces: coste lineal por recibo, cuadrático acumulado. No medido a escala. | Lectura de código | `append_attestation` |
| H14 | P2 | Los nombres de tenant no son únicos; el login por nombre resuelve al más antiguo (ocupación de nombres). | Lectura de código | `lookup_credential` |

**Reproducción:** `audit_regression.rs` (entregado junto a este documento) contiene cinco pruebas para H1–H3, H5 y H7. Las cinco fallan hoy. Se copian a `crates/nexus-gateway/tests/` y pasan a ser criterio de salida de R0/R1.

### 1.4 Estado corregido

| Fase v2.0 | Declarado | Real |
|---|---|---|
| F0 | Completa | **Reabierta**: incumple "0 fugas" y "100 % de rutas clasificadas por rol" (H1, H2) |
| F1 | V1–V4 | V1–V4 como andamiaje; perfil HACCP no operativo (H6); V5–V7 pendientes |
| F2–F7 | Pendientes | Pendientes. Hay piezas de kernel para F4 sin conectar (H10) |

**Causa de proceso:** la matriz de roles se probó sobre la tabla `ROUTE_ROLES`, no sobre todas las rutas del router. Regla nueva: una prueba **enumera el router** y falla si una ruta no tiene política.

---

## 2. Correcciones a la v2.0

| v2.0 dice | Situación | Cambio |
|---|---|---|
| AI Act de alto riesgo desde agosto 2026 | El Reglamento (UE) 2026/1744 lo aplazó: Anexo III **2-dic-2027**, Anexo I **2-ago-2028**; el art. 50 aplica desde 2-ago-2026 [F1] | Hay unos 11 meses para vender preparación; no vender urgencia inexistente |
| "El kernel produce exactamente lo que pide el art. 12" | El art. 12 exige registro automático y trazabilidad; no prescribe firma ni Merkle | Claim: "ayuda a demostrar integridad del registro", nunca "cumple el art. 12" |
| No menciona SCITT | RFC 9943 (arquitectura) y RFC 9942 (recibos COSE), junio 2026 [F2] | Añadir exportación compatible (F8); decidirlo antes de fijar el formato de bundle |
| Protocolo de witness propio | Existen `tlog-witness` y `tlog-cosignature` de C2SP [F3] | Adoptarlos en lugar de diseñar uno |
| No trata la vía legal europea de ledgers | eIDAS 2 (arts. 45k/45l): la presunción de integridad es solo para ledgers cualificados de un QTSP [F4] | NexusZT no la tiene; vía socio QTSP |
| Crypto-shredding resuelve el RGPD | El EDPB adoptó en julio 2026 las directrices finales sobre blockchain y datos personales [F5] | Revisión jurídica; minimizar; compromisos con sal, nunca hash directo de datos de baja entropía |
| HASH del plaintext en el recibo | Temperaturas, nombres o matrículas se adivinan por fuerza bruta | `commitment = HMAC-SHA-256(sal_por_registro, canónico)`; la sal se destruye al suprimir |
| Sin cambio de formato de recibo y a la vez aislamiento por tenant | Compatible si el aislamiento es **por log y clave** | Un log y una clave por workspace; el origen del log identifica al tenant |
| Offline: el servidor firma al sincronizar y detecta colas manipuladas | Sin clave en el dispositivo el servidor no puede detectarlo | Clave no extraíble (WebCrypto) por dispositivo desde F2; no protege frente al dueño del dispositivo |
| El wizard asigna "perfil y rol" según respuestas | Un rol no debe salir de una autodeclaración | Quien registra es Owner; los demás reciben rol por invitación |
| Las preguntas viven en cada perfil | Añadir un perfil obliga a revisar los otros | Árbol único en `config/onboarding.toml` |
| Un perfil por tenant | Un hotel puede necesitar HACCP y gobernanza de IA | `tenant → workspaces`, un perfil y un log por workspace |
| `kind_code` 7 = KeyCompromise, 8 = Erasure | Falta un tipo para atestación de dominio | 7 = `DomainAttestation`, 8 = `KeyCompromise`, 9 = `Erasure` (contrato permanente: aprobar antes de implementar) |
| El verificador necesita cuenta | Frena la adopción | Verificación pública sin cuenta, en cliente |
| Mercado HACCP loggers 1.270 M$ → 1.400 M$ | No verificado en esta revisión | No usarlo en material comercial sin fuente |

---

## 3. Potencial real y estrategia

### 3.1 Cuál es el activo

El repositorio es ante todo una **pasarela de gobernanza de agentes de IA**: política sobre tool-calls, kill switch, cola de revisión humana y recibos encadenados. Eso pesa más que la etiqueta "multi-industria". La criptografía base es sólida pero no rara: SCITT y los logs de transparencia la están estandarizando. La diferencia defendible está en **producto**: capturar fácil, explicar el veredicto a un no técnico, verificar sin cuenta y sin confiar en el proveedor.

### 3.2 Posicionamiento

"Capa de evidencia verificable": prueba **quién registró qué, cuándo y que no se alteró después**. No prueba que el hecho sea verdad. No certifica cumplimiento.

No conviene ser "otra app HACCP": hay oferta con precios publicados desde unas decenas de euros hasta varios cientos por local y mes [F7]. Ahí NexusZT aporta valor como sello y verificación debajo de esas apps, o ante compradores que sí sufren la disputa (aseguradoras, cadenas, restauración colectiva).

### 3.3 Escenarios, por condiciones y no por fechas

| Escenario | Requiere | Permite decir |
|---|---|---|
| Demo segura | R0, R1 | "Registro firmado y encadenado, aislado por cliente" |
| Piloto | + F1, F2, F3 | "Un tercero lo verifica sin nuestra cuenta" |
| Producción | + F4, F5 | "Ni nosotros podemos reescribir lo publicado sin que se detecte" |
| Plataforma multi-arquetipo | + F6 | "Nuevos sectores por configuración" |

No doy estimaciones de calendario: dependen del equipo y no tengo base. La v2.0 estimaba 2–3 trimestres para F0–F2; el trabajo de R0–R1 no estaba contado.

---

## 4. Evaluación de las ideas de cliente

**Criterios (juicio propio, a validar con entrevistas):** M = incentivo a manipular, V = tercero que verifica, P = presión normativa o contractual (1–5). E = encaje con lo construido hoy (1–5). Las 20 originales más 3 omitidas en la tabla v2.0 (21–23).

Arquetipos: **A1** registro manual · **A2** flujo de dispositivo · **A3** traza de decisiones por API · **A4** ancla de archivo · **A5** custodia multiparte · **A6** emisión y registro de credenciales.

| # | Idea | Arq. | M | V | P | E | Veredicto | Cambio frente a v2.0 |
|---|---|---|---|---|---|---|---|---|
| 1 | HACCP / cocinas | A1 | 4 | 4 | 5 | 3 | Segundo, integrado | Era primero |
| 2 | AI Act / gobernanza IA | A3 | 4 | 4 | 4 | 5 | **Primero** | Fecha dic-2027 |
| 3 | Datasets / model cards | A4 | 3 | 4 | 4 | 4 | Con el 2 | — |
| 4 | Salud / CDS | A3 | 5 | 4 | 5 | 2 | Solo con socio regulado | — |
| 5 | Ensayos clínicos | A1/A2 | 5 | 5 | 5 | 2 | Socio | — |
| 6 | Trading algorítmico | A3 | 5 | 4 | 5 | 3 | Tardío | Latencia y volumen |
| 7 | Cadena de frío | A2/A5 | 5 | 4 | 4 | 2 | Tras ingesta de dispositivo | — |
| 8 | Custodia legal / e-discovery | A4/A5 | 5 | 5 | 4 | 3 | Socio legal o QTSP | — |
| 9 | MRV carbono | A2 | 5 | 5 | 3 | 2 | Tardío | — |
| 10 | Energía verde | A2 | 4 | 4 | 3 | 2 | Tardío | — |
| 11 | Procedencia C2PA | A4 | 3 | 3 | 4 | 4 | API barata | Art. 50 ya aplica |
| 12 | Credenciales verificables | A6 | 4 | 4 | 3 | 2 | Solo como log de un emisor | — |
| 13 | Gig / nóminas | A1+contrafirma | 4 | 4 | 3 | 3 | Oportunista | Necesita doble firma |
| 14 | Vehicular / EDR | A2 | 5 | 4 | 4 | 1 | No ahora | — |
| 15 | IoT industrial | A2 | 4 | 3 | 3 | 2 | Socio hardware | — |
| 16 | Vino / lujo | A5 | 4 | 4 | 2 | 2 | Oportunista | — |
| 17 | Arte | A4/A5 | 4 | 4 | 2 | 2 | Oportunista | — |
| 18 | Periodismo | A4 | 4 | 3 | 2 | 4 | Piloto reputacional | — |
| 19 | E-sports | A3 | 3 | 2 | 1 | 3 | Descartar por ahora | — |
| 20 | Registros públicos | A4/A6 | 4 | 4 | 3 | 2 | Venta larga | — |
| 21 | **Acciones de agentes y pagos agénticos** | A3 | 5 | 4 | 3 | 5 | **Primero, junto al 2** | Solo en Anexo A |
| 22 | **Pasaporte digital de producto** | A4/A5 | 3 | 4 | 5 | 2 | Explorar: baterías 18-feb-2027 [F6] | Omitido en la tabla |
| 23 | **Deforestación (EUDR)** | A5 | 4 | 4 | 5 | 2 | Explorar: 30-dic-2026 y 30-jun-2027 [F6] | No estaba |

### 4.1 Ficha de cada idea

Formato: comprador → verificador · qué falta · riesgo principal.

1. **HACCP.** Cadenas, catering, aseguradoras → inspector, cliente B2B. Falta: modo tableta compartida, offline, correcciones firmadas, alertas de desviación. Riesgo: el dato tecleado puede ser falso desde origen.
2. **AI Act.** Proveedores y responsables de despliegue de alto riesgo → auditor. Falta: SDK de ingesta, exportador de evidencia, retención (art. 19: al menos seis meses). Riesgo: confundir integridad con conformidad.
3. **Datasets.** Proveedores de datos y equipos ML → comprador, auditor. Falta: CLI de manifiesto y sellado de hash. Riesgo: el hash no prueba licencia ni origen.
4. **Salud/CDS.** Fabricante de software clínico → auditor, regulador. Falta: validación de sistema, controles de firma. Riesgo: entrar en ámbito MDR.
5. **Ensayos.** Promotor o CRO → inspector. Falta: firma electrónica por persona, validación informática. Riesgo: ciclo de compra y coste de validación.
6. **Trading.** Firmas de trading → cumplimiento, supervisor. Falta: ingesta por lotes, reloj trazable, alto rendimiento. Riesgo: H13 lo descarta hoy.
7. **Frío.** Operadores logísticos → aseguradora, cliente. Falta: identidad de sensor, lotes, excursiones, traspasos. Riesgo: sensor manipulable.
8. **Custodia legal.** Despachos, peritos → tribunal. Falta: custodia, sello cualificado, LTV. Riesgo: admisibilidad no la da la criptografía.
9. **Carbono.** Desarrolladores de proyectos → registro, comprador. Falta: ingesta, metodología, atestadores múltiples. Riesgo: el doble conteo entre registros no lo resuelve un log privado.
10. **Energía.** Productores → comprador de atributos. Falta: integración con contadores. Riesgo: el registro oficial de garantías es otro.
11. **C2PA.** Plataformas de contenido → usuario. Falta: API de hash y lectura de manifiesto. Riesgo: competir como marcado; NexusZT solo ancla.
12. **Credenciales.** Emisores → empleador. Falta: emisión W3C VC, revocación. Riesgo: ecosistema ya poblado.
13. **Gig.** Plataformas, gestorías → trabajador, juzgado. Falta: contrafirma, disputa. Riesgo: datos laborales sensibles.
14. **EDR.** Fabricantes → aseguradora. Falta: hardware y homologación. Riesgo: fuera de alcance.
15. **IoT.** Integradores → auditor de planta. Falta: agente embebido, enrolamiento. Riesgo: volumen y latencia.
16. **Vino/lujo.** Bodegas, marcas → comprador. Falta: vínculo objeto-registro (etiqueta segura), transferencias. Riesgo: el log no autentica el objeto.
17. **Arte.** Galerías, subastas → comprador. Falta: igual que 16. Riesgo: volumen mínimo.
18. **Periodismo.** Redacciones → lector. Falta: sellado de archivo con metadatos mínimos. Riesgo: filtrar la fuente por metadatos o tiempos.
19. **E-sports.** Operadores → jugadores. Falta: aleatoriedad verificable. Riesgo: sin diferencial.
20. **Registros públicos.** Administraciones → ciudadanos. Falta: contratación pública, accesibilidad certificada. Riesgo: venta muy larga.
21. **Agentes.** Equipos que operan agentes → cliente, banco, comerciante. Falta: mandatos, SDK, recibos por acción expuestos como producto. Riesgo: estándares en formación; diseñar adaptadores.
22. **DPP.** Fabricantes → autoridad, reciclador. Falta: modelo de producto, resolución por identificador. Riesgo: el pasaporte exige más que un log.
23. **EUDR.** Importadores → autoridad, cliente. Falta: geolocalización, declaración de diligencia. Riesgo: NexusZT solo cubre la evidencia, no la diligencia.

### 4.2 Puerta de negocio antes de construir un vertical

10 entrevistas con compradores, 3 socios de diseño con compromiso escrito, 1 verificador real que acepte probar y disposición a pagar declarada. Sin eso, el perfil queda `draft`.

---

## 5. Agnosticismo real: seis arquetipos

La industria cambia vocabulario y esquemas (datos). El **arquetipo** cambia la forma de trabajar (código). Se construye una vez por arquetipo.

| Arquetipo | Capacidades nuevas | Widgets nuevos | Fase |
|---|---|---|---|
| A1 Registro manual | `capture.form`, `record.correct`, `schedule.task` | `seal.form`, `task.due`, `record.correct` | F1–F2 |
| A3 Traza por API | `ingest.api`, `apikey.manage`, `review.queue` | `integration.quickstart`, `ingest.health`, `review.inbox` | F2, F4 |
| A4 Ancla de archivo | `file.attest` | `file.drop`, `file.match` | F6 |
| A2 Dispositivo | `device.enroll`, `ingest.stream`, `alert.threshold` | `device.fleet`, `series.live`, `alert.list` | F6 |
| A5 Custodia | `custody.transfer`, `countersign`, `disclosure.selective` | `custody.timeline`, `transfer.inbox` | F6 |
| A6 Credenciales | `credential.issue`, `credential.revoke` | `issue.form`, `status.list` | F8, solo con socio |

Comunes a todos: `attestation.history`, `bundle.export`, `bundle.verify`, `admin.*`, `audit.export`.

**Reglas verificables**
1. Un perfil nuevo en un arquetipo disponible modifica solo `config/profiles/<id>/`. Prueba en CI: añadir un perfil de ejemplo y comprobar que el diff no toca `ui/` ni `crates/`.
2. Ninguna rama por industria o `profileId` en código.
3. El catálogo público solo muestra perfiles `active`; `beta` por invitación; `draft` oculto.
4. Máximo 2 verticales comercializados a la vez, aunque el catálogo tenga 23.

---

## 6. Arquitectura y repositorio

### 6.1 Dos planos separados

| Plano | Rutas | Quién |
|---|---|---|
| Operador de la instalación | `/admin/arbiter*`, `/admin/acp-hub*`, `/admin/overview`, `/admin/network`, `/admin/browsers`, `/admin/errors`, `/admin/acp/*`, `/metrics` | Solo credencial de operador; idealmente otro puerto en loopback. **Nunca** una sesión de tenant |
| Tenant | `/v1/*` | Sesión o API key, con tenant, workspace y rol |
| Público | `/health`, verificación estática, claves publicadas | Anónimo, con límites |

Las rutas de modelo (`/v1/chat/completions`, `/v1/mcp`) gastan dinero del operador: en multi-tenant exigen entitlement explícito y quedan denegadas por defecto.

**Denegar por defecto:** una tabla única `(método, ruta, plano, roles)`; el router se construye desde ella.

### 6.2 Jerarquía y datos

`Tenant → Workspace (perfil) → Log (clave) → Recibos → Checkpoints`

| Tabla | Campos clave | Restricciones |
|---|---|---|
| `tenants` | id, slug, name, region | `slug` único |
| `workspaces` | id, tenant_id, profile_id, profile_version, log_id | FK; `log_id` único |
| `memberships` | user_id, tenant_id, workspace_id?, role | PK compuesta; un usuario puede estar en varios tenants |
| `api_keys` | id, workspace_id, hash, scopes, expires_at, revoked_at | secreto mostrado una vez |
| `devices` | id, workspace_id, public_key, status | — |
| `receipts` | log_id, seq, leaf_hash, envelope, idempotency_key | `UNIQUE(log_id,seq)`, `UNIQUE(log_id,idempotency_key)` |
| `payloads` | receipt_id, ciphertext, salt, dek_id | borrable sin tocar `receipts` |
| `verifications` | tenant_id?, bundle_hash, verdict, at | sin contenido del bundle |

Todo método de almacén de dominio recibe un `WorkspaceCtx` obligatorio: no existe consulta sin tenant.

**Escritor:** transacción `BEGIN IMMEDIATE` por log más restricción única; el JSONL pasa a ser exportación. Alternativa mínima para R1: un único escritor (actor) por log y bloqueo de fichero entre procesos. El proxy ACP y el gateway no comparten log.

**Log ya corrupto:** no editarlo. Archivar el segmento, abrir log nuevo con un `AuditGap` que cite el último hash válido.

### 6.3 Sobre de atestación de dominio (dentro del payload)

```json
{"schemaId":"haccp.temperature.v1","schemaHash":"<sha256>","scope":"RECORDED_BY_SUBJECT",
 "actor":"<id seudónimo>","clientTime":"2026-12-22T08:30:00Z","deviceSeq":41,
 "corrects":null,"commitment":"<hmac>"}
```

Los datos van en `payloads`, fuera del árbol. El recibo guarda el compromiso. Una corrección es un recibo nuevo con `corrects`; nunca una edición.

### 6.4 Paquete de perfil

```
config/
  onboarding.toml
  profiles/haccp/
    profile.toml
    schemas/temperature.v1.toml
    locales/{es,ca,en}.toml
    compliance.toml
    fixtures/demo.json
```

```toml
id = "haccp"
version = 2
status = "active"            # draft | beta | active | retired
archetype = ["manual"]
primary_schema = "haccp.temperature.v1"
capabilities = ["capture.form","record.correct","attestation.history","bundle.export","bundle.verify"]
claim_key = "claim.recorded_by_subject"
retention_days = 1095        # valor inicial propuesto; confirmar por jurisdicción

[home]
operator = ["task.due","seal.form","history.table"]
owner    = ["kpi.counter","anchor.status","history.table","export.button"]
auditor  = ["history.table","audit.export","verify.upload"]

[[schema.fields]]
name = "milli_celsius"
type = "int"
required = true
min = -90000
max = 400000
ui = { control = "temperature", decimals = 1 }
alert = { when_stage = "storage", above = 4000 }
```

La persona teclea `3,5 °C`; el cliente convierte a `3500` con aritmética decimal sobre la cadena, sin floats. Los esquemas `stable` no cambian: se publica `v2`.

### 6.5 API del plano tenant

| Ruta | Función | Errores estables |
|---|---|---|
| `POST /v1/records` | validar, sellar (con `Idempotency-Key`) | `SCHEMA_*`, `NON_CANONICAL`, `DUPLICATE_KEY`, `QUOTA_EXCEEDED` |
| `POST /v1/records/batch` | ingesta A2/A3 | por elemento |
| `GET /v1/records`, `/{id}` | historial paginado | `NOT_FOUND` (también si es de otro tenant) |
| `GET /v1/records/{id}/bundle` | exportar | `NOT_ANCHORED_YET` |
| `POST /v1/verify/bundle` | veredicto (comodidad) | tipos de §7.6 |
| `GET /v1/workspaces`, `POST` | espacios | — |
| `POST /v1/invitations` | invitar con rol | `FORBIDDEN` |
| `POST /v1/apikeys` | claves de integración | — |

El recorrido de claves duplicadas usa `canonical_strict_str` sobre el cuerpo crudo.

### 6.6 Cambios de repositorio

| Elemento | Cambio |
|---|---|
| `nexus-gateway/src/policy.rs` | nuevo: tabla de rutas y planos |
| `nexus-gateway/src/records/` | nuevo: validación, sellado, historial, export |
| `nexus-gateway/src/onboarding/`, `workspace/` | nuevos |
| crate `nexus-verify` | verificación pura (firma, inclusión, checkpoint, TSA), sin I/O; base de CLI y WASM |
| `scripts/anchor/` | `make-bundle` real; `verify-bundle` comprueba firma |
| `ui/screens/`, `ui/public-verify/`, `ui/locales/` | nuevos |
| `ui/app.js` | retirar al completar la migración |

Las dependencias nuevas siguen exigiendo tu aprobación previa.

### 6.7 Interoperabilidad

Formato propio versionado (`nxb/1`) con firma, prueba, checkpoint y token. Checkpoints en formato `tlog-checkpoint` para poder usar witnesses C2SP. Exportación SCITT/COSE como adaptador (F8). Antes de congelar `nxb/1`, hacer un spike de compatibilidad.

---

## 7. UI/UX

### 7.1 Principios

Una tarea principal por pantalla; el usuario de cocina no ve jamás "Merkle"; el claim siempre visible; estados vacío, cargando, error, sin permiso y offline; color más texto.

### 7.2 Navegación

Barra: organización ▸ workspace (selector) · estado de evidencia · notificaciones · usuario. Lateral según rol: **Hoy · Registrar · Historial · Verificar · Exportar · Integraciones · Administración**. Las etiquetas salen del vocabulario del perfil; las entradas, de capacidades.

### 7.3 Registro y onboarding

| Paso | Contenido | Validación | Salida |
|---|---|---|---|
| 1 Cuenta | email, contraseña (≥10; recomendado 12+) | verificación de email antes de sellar | usuario |
| 2 Organización | nombre, país, idioma | slug único | tenant |
| 3 P1 "¿Qué necesitas demostrar?" | 6 tarjetas = arquetipos, con ejemplos | elegir 1 | arquetipo |
| 4 P2 "¿En qué sector?" | perfiles activos del arquetipo + "otro" | 1 | candidato |
| 5 P3 "¿Quién lo comprobará?" | inspector, auditor, cliente, aseguradora, tribunal | 1+ | vocabulario y export |
| 6 P4 "¿Cómo capturas?" | móvil, tableta compartida, API, sensores, archivos | 1+ | home y guías |
| 7 Vista previa | home real en kiosk, claim, qué NO prueba | confirmar o volver | workspace |
| 8 Primer éxito | registrar → ver veredicto → compartir enlace de prueba | — | activación |

**Selección determinista:** filtrar por arquetipo y sector; puntuar coincidencias de P3 y P4; empate: el usuario elige entre tarjetas; sin coincidencia: perfil `generic` más recogida de interés. El registrante es siempre Owner. Se puede omitir y cambiar después; cambiar perfil no altera recibos.

```toml
# config/onboarding.toml
[[rule]]
profile = "haccp"
archetype = "manual"
sector = "food_service"
score = { verifier = { inspector = 3, insurer = 1 }, capture = { shared_tablet = 2, phone = 1 } }
```

Prueba: tabla de al menos 24 combinaciones → perfil esperado, incluidas empate y `generic`.

### 7.4 Pantallas

| ID | Pantalla | Elementos esenciales | Aceptación |
|---|---|---|---|
| S0 | Acceso | email, contraseña, SSO después; sin "token heredado" en modo multi-tenant | error genérico, `Retry-After` visible |
| S1 | Onboarding | §7.3, barra de progreso, reanudable | completado sin ayuda por 4 de 5 usuarios |
| S2 | Hoy | tareas pendientes, desviaciones, último sellado, anclaje | lo urgente visible sin scroll en 360 px |
| S3 | Registrar | formulario desde esquema, teclado numérico, unidades, resumen antes de sellar | ≤3 toques para una temperatura habitual |
| S4 | Resultado | sellado / en cola / rechazado, con motivo | nunca "éxito" sin escritura durable |
| S5 | Historial | filtros esquema, fecha, autor, estado; corregir; exportar | p95 < 500 ms con 10 000 |
| S6 | Detalle | datos, autor, tiempos, alcance, cadena de correcciones, veredicto | cada estado con explicación |
| S7 | Compartir | bundle, enlace, QR, campos a redactar, caducidad | vista previa exacta de lo que sale |
| S8 | **Verificador público** | arrastrar archivo, verificación en el navegador, sin cuenta | ningún byte del bundle enviado al servidor |
| S9 | Admin | miembros, invitaciones, claves, perfil, retención | acciones sensibles con confirmación y registro |
| S10 | Integraciones | API keys, fragmentos copiables, evento de prueba, salud de ingesta | primer evento en < 10 min |
| S11 | Auditor | solo lectura, rango, paquete de evidencia | cero controles de escritura en el DOM y 403 en API |

### 7.5 Condiciones de campo

- **Tableta compartida:** dispositivo vinculado al workspace y PIN por persona; bloqueo automático; cada recibo atribuye a la persona, no a la tableta.
- **Manos húmedas o guantes:** objetivos táctiles ≥ 48 px, sin arrastre obligatorio.
- **Offline:** cola visible con contador; aviso si hay elementos sin enviar; la cola no se borra al cerrar sesión sin confirmación; iOS puede purgar almacenamiento, así que se avisa y se sincroniza pronto.
- El editor de layout es opcional y de escritorio; el valor por defecto del perfil debe bastar.

### 7.6 Veredictos (vocabulario único en UI, API y CLI)

| Código | Texto para el usuario |
|---|---|
| `VERIFIED` | Auténtico e íntegro; fecha respaldada por tercero |
| `VERIFIED_NOT_ANCHORED` | Firma correcta; la fecha aún no está respaldada externamente |
| `VERIFIED_WITHOUT_WITNESS` | Anclado, sin testigos independientes |
| `SIGNATURE_INVALID` | La firma no corresponde al contenido |
| `PROOF_INVALID` | El registro no pertenece al historial declarado |
| `CHECKPOINT_MISMATCH` | El historial no coincide con lo publicado |
| `TSA_TOKEN_INVALID` | El sello de tiempo no es válido |
| `UNKNOWN_ISSUER` | No podemos confirmar de quién es la clave |
| `PAYLOAD_ERASED` | Los datos se suprimieron; la existencia del registro sigue probada |

Una firma válida con clave embebida y no contrastada **no** basta para `VERIFIED`: la confianza de la clave viene de un directorio o ancla que el verificador elige.

### 7.7 Matriz de presets por industria

Todos comparten shell; cambia vocabulario, unidad principal y home.

| # | Registro se llama | Verificador | Home principal | Disponible |
|---|---|---|---|---|
| 1 | Control sanitario | Inspector | tareas, registrar, historial | F2 |
| 2 | Registro de decisión | Auditor | ingesta, revisión, historial | F4 |
| 3 | Versión de dataset | Comprador | soltar archivo, coincidencia | F6 |
| 4 | Traza clínica | Auditor clínico | ingesta, revisión | socio |
| 5 | Captura de estudio | Monitor | registrar, custodia | socio |
| 6 | Orden algorítmica | Cumplimiento | ingesta, series | F6+ |
| 7 | Lectura de frío | Aseguradora | flota, alertas | F6 |
| 8 | Evidencia | Perito | archivo, custodia | F6 |
| 9 | Medición MRV | Verificador de carbono | series, archivo | F6+ |
| 10 | Lectura de generación | Comprador | series | F6+ |
| 11 | Manifiesto de contenido | Público | archivo | F6 |
| 12 | Credencial | Empleador | emitir, estado | F8 |
| 13 | Parte de trabajo | Trabajador | registrar, contrafirma | F6 |
| 14 | Evento de vehículo | Aseguradora | flota | no planificado |
| 15 | Telemetría | Auditor de planta | flota, series | F6+ |
| 16 | Lote | Comprador | custodia | F6 |
| 17 | Certificado de obra | Casa de subastas | archivo, custodia | F6 |
| 18 | Prueba de publicación | Lector | archivo | F6 |
| 19 | Resultado | Jugador | ingesta | no planificado |
| 20 | Acta | Ciudadano | archivo | F6+ |
| 21 | Acción de agente | Cliente | ingesta, mandatos, revisión | F4 |
| 22 | Evento de producto | Autoridad | custodia | F6+ |
| 23 | Evidencia de origen | Autoridad | archivo, custodia | F6+ |

### 7.8 Accesibilidad, idiomas, rendimiento, telemetría

WCAG 2.2 AA; axe sin violaciones críticas ni serias; teclado completo. Idiomas es, ca, en desde F1 (vocabulario por idioma). Home interactivo < 2 s en móvil medio y red 4G; TFR escritorio < 1 s. Eventos: `onboarding_step`, `first_record`, `record_rejected{code}`, `queue_flush`, `verify{verdict}`, `export`. Sin contenido de payload ni datos personales.

---

## 8. Fases de ejecución

Orden: **R0 → R1 → F1 → F2 → F3 → F4 → F5 → F6 → F7 → F8**. Una fase se cierra con todos sus criterios, evidencia `comando → resultado`, CI verde y PR fusionado. No hay excepciones por calendario. Tamaño relativo: S, M, L.

### R0 — Cerrar la exposición (S) · *bloquea todo*

**Objetivo:** ninguna identidad alcanza nada no concedido.

| Tarea | Archivos |
|---|---|
| R0.1 Separar plano operador; sesiones de tenant → 403 | `lib.rs`, `policy.rs`, `middleware_auth.rs` |
| R0.2 Denegar por defecto; rol en sellado, chat y MCP | igual |
| R0.3 Registro cerrado por defecto (`allow_registration=false`), invitaciones | config, `routes/authn.rs` |
| R0.4 CORS con lista de orígenes; vacía por defecto | `lib.rs` |
| R0.5 IP de conexión real; `X-Forwarded-For` solo desde proxy de confianza; límite también por cuenta | `routes/authn.rs` |
| R0.6 Rechazo de claves duplicadas sobre cuerpo crudo | `routes/receipts.rs` |
| R0.7 `slug` único de tenant | migración |

**UI:** ocultar pantallas de operador a sesiones; mensaje de registro cerrado.
**Salida:** las pruebas H1, H2, H5, H7 pasan · prueba que enumera el router: 100 % de rutas con política · matriz rutas × 4 roles × 2 tenants con 0 accesos indebidos · preflight desde origen ajeno sin `allow-origin` · nota de seguridad y revisión de cualquier despliegue previo.
**KPI:** 0 rutas sin clasificar; 0 hallazgos P0 de acceso.

### R1 — Integridad y aislamiento del log (M)

**Tareas:** escritor serializado y entre procesos; `UNIQUE(log_id,seq)`; cabeza en memoria con recuperación al arrancar (elimina H13); log y clave por tenant (F1 los baja a workspace); `redaction` veraz y payload separado y cifrado; idempotencia; runbook de log corrupto; `kind_code 7` aprobado y usado por dominio (resuelve H6).
**Salida:** 10 000 sellados desde 32 hilos y 2 procesos, 0 fallos y cadena válida · prueba de corte a mitad de escritura recupera sin pérdida confirmada · p99 de sellado < 50 ms con 100 000 recibos (bench registrado) · payload no aparece en claro (búsqueda binaria en el almacén) · HACCP sella sus 3 esquemas.
**KPI:** 0 bifurcaciones; p99; 0 bytes de PII en claro.

### F1 — Workspaces, perfiles v2 y onboarding (M)

**Tareas:** `workspaces`, `memberships`, invitaciones; paquete de perfil con idiomas y `status`; `onboarding.toml`; S0, S1, S2, S9; renderers de los widgets usados por `haccp` y `ai-act`; el resto se retira del registro hasta implementarse (ningún widget anunciado sin renderer); retirada de `app.js`.
**Salida:** 24+ casos de onboarding correctos · perfil de ejemplo nuevo con diff vacío en `ui/` y `crates/` · 100 % de widgets registrados con renderer, contrato y a11y · 0 cadenas de industria fuera de `config/` · 5 usuarios, al menos 4 completan sin ayuda en < 5 min.
**KPI:** finalización de onboarding ≥ 80 %; TFR < 1 s.

### F2 — Registro real, ancla y bundle (L)

**Tareas:** `POST /v1/records` con validación tipada; formulario generado; correcciones; offline con clave de dispositivo; API keys y lote; conectar `AnchorAggregator` con una TSA; `make-bundle` sobre recibos reales; `verify-bundle` comprueba firma, inclusión, checkpoint y TSA; spike SCITT/C2SP; S3–S6, S10.
**Salida:** property test ≥ 10 000 payloads sin pánico ni redondeo · offline: 200 capturas, cortes repetidos, 0 pérdidas y 0 duplicados · elemento alterado en cola → `QUEUE_TAMPERED` · recibo real exportado y verificado en máquina limpia con los scripts · alterar cada campo del bundle produce su código · con TSA caída, `anchor_pending_total` sube y alerta.
**KPI:** ≥ 99,9 % de registros anclados en < 15 min (parámetro inicial); tiempo mediano de captura < 20 s.

### F3 — Verificador público (M)

**Tareas:** `nexus-verify` puro; WASM en navegador; S7, S8, S11; directorio de claves; redacción selectiva; vectores de conformidad (antes F3.5).
**Salida:** ≥ 30 vectores con veredicto idéntico en Rust, CLI y WASM · pestaña de red: 0 envíos del bundle · 5 personas no técnicas, ≥ 4 explican bien qué prueba y qué no · verificación < 5 s.
**KPI:** divergencias 0; comprensión ≥ 80 %.

### F4 — Pilotos (M) · dos verticales

**Tareas:** `ai-act` y agentes por SDK (A3) primero; HACCP con un socio; exportador de evidencia; tabla de mapeo revisada por un jurista; DPA y términos.
**Salida:** 3 organizaciones activas 4 semanas · ≥ 100 registros verificados en cada una · al menos 1 verificador externo real · 0 incidencias de aislamiento · disposición a pagar por escrito en 2 de 3.
**KPI:** activación < 1 día; % de registros verificados por terceros; retención semanal.
**Parada:** si nadie externo verifica, revisar la propuesta antes de F5.

### F5 — Confianza de producción (L)

**Tareas:** witnesses C2SP en operadores distintos; WORM con object lock en cuenta separada; PKI con revocación y tiempo atestado; claves en KMS/HSM; crypto-shredding y retención legal; LTV; backups y restauración; SLO; SBOM y firma de releases; obligaciones CRA; pentest externo.
**Salida:** quórum 2 de 3 verificado offline · split-view detectado en prueba · borrado por operador falla · restauración probada con RPO ≤ 15 min y RTO ≤ 4 h (objetivos iniciales) · pentest sin críticos ni altos abiertos.
**KPI:** disponibilidad 99,9 %; anclaje diario 100 %; 0 pérdida confirmada.

### F6 — Arquetipos A4, A5, A2 (L, uno cada vez)

**Orden:** A4 → A5 → A2, salvo que un socio pagador cambie el orden.
**Salida por arquetipo:** 1 socio, 1 perfil `active`, segundo perfil añadido solo con configuración, pruebas y a11y completas.
**KPI:** perfiles nuevos sin cambios de código ≥ 90 %.

### F7 — Comercial (M)

**Tareas:** planes por workspace con registros incluidos; verificadores gratis; libro de uso idempotente y conciliado; cuotas que nunca bloquean leer, verificar ni exportar; sandbox; exportación total al dar de baja.
**Salida:** 7 días con 0 divergencias uso-recibos · 3 clientes pagando · coste por 1 000 registros medido (TSA, almacenamiento, cómputo) con margen bruto positivo.
**KPI:** MRR, churn, margen, onboarding < 1 día.

### F8 — Interoperabilidad y largo plazo (L)

Exportación SCITT, socio QTSP, firma híbrida post-cuántica por checkpoint, móvil nativo y A6 solo con demanda. Salida: verificación por una implementación de terceros.

### Correspondencia con la v2.0

F0 → R0+R1 · F1/F2/F3 → igual, con más alcance · F4 → F2 (TSA) y F5 (WORM) · F5 → F4 · F6 → F3 (WASM), F8 (móvil) · F0.5 → R1/F5 · F1.5 → F3/F5 · F2.5 → F2/F6 · F3.5 → F3 · F4.5–4.7 → F5 · F7.5–7.6 → F7.

### Primeras 10 acciones

1. No exponer el gateway actual. 2. Añadir `audit_regression.rs`. 3. R0.1–R0.2. 4. R0.3–R0.5. 5. Escritor serializado. 6. Decidir `kind_code 7`. 7. Prueba que enumera el router en CI. 8. Corregir el estado §0 del blueprint. 9. Iniciar 10 entrevistas (en paralelo). 10. Spike SCITT/C2SP antes de fijar el bundle.

---

## 9. Medición y evidencia

| KPI | Fórmula | Fuente | Umbral |
|---|---|---|---|
| Aislamiento | accesos indebidos en matriz | CI | 0 |
| Integridad | logs que fallan recuperación | job diario | 0 |
| Sellado p99 | histograma del servidor | métricas | < 50 ms (R1); < 500 ms extremo a extremo |
| Cobertura de ancla | anclados en 15 min / total | métricas | ≥ 99,9 % |
| Activación | tenants con registro verificado en 24 h / creados | eventos | ≥ 60 % |
| Tiempo a primer valor | mediana alta → primer veredicto | eventos | < 15 min |
| Verificación externa | workspaces con verificación externa / activos | eventos | ≥ 50 % en pilotos |
| Rechazos | rechazados / intentos, por código | métricas | tendencia a la baja |
| Retención | workspaces con registros semana N / semana 1 | eventos | ≥ 70 % a 4 semanas |
| Coste unitario | coste mensual / miles de registros | contabilidad | medido antes de fijar precio |

Umbrales de producto: hipótesis iniciales; se recalibran tras F4.

Cada criterio se registra en `odd/tasks/blueprint-execution.md` como `criterio → comando → resultado → commit`. El ejecutor no es el único revisor de los criterios de seguridad.

---

## 10. Determinantes no tratados antes

1. **Valor probatorio:** la firma del servidor prueba lo que NexusZT recibió; para atribuir a una persona hacen falta identidad verificada y clave propia.
2. **Omisión:** un log prueba que lo registrado no cambió, no que se registró todo. Tareas programadas y huecos visibles lo mitigan.
3. **Datos falsos en origen:** alcance declarado en cada recibo.
4. **Quién custodia la clave:** si NexusZT firma por el cliente, "no necesitas confiar en nosotros" solo es cierto con anclaje externo y witnesses; ofrecer clave del cliente después.
5. **Salida del cliente:** exportación completa verificable aunque NexusZT desaparezca.
6. **RGPD:** responsable y encargado, DPA, residencia, subencargados, evaluación de impacto.
7. **Responsabilidad:** la Directiva de responsabilidad por productos cubre software (transposición 9-dic-2026) y el CRA exige notificar vulnerabilidades explotadas desde 11-sep-2026 [F6]. Confirmar con un abogado si aplican a tu forma de distribución.
8. **Abuso:** registro abierto permite almacenar contenido ilícito y consumir TSA y modelos; verificación de email, cuotas y canal de retirada.
9. **Metadatos:** horas y volumen revelan actividad; un log por workspace evita que un cliente infiera la de otro.
10. **Evolución de perfiles:** `profile_version` fijado en cada workspace; actualizar es una acción explícita con diff.
11. **Zona horaria:** almacenar UTC, mostrar local; turnos que cruzan medianoche y cambio de hora.
12. **Soporte sin ver datos:** acceso de soporte temporal, concedido por el cliente y registrado.

---

## 11. Riesgos y decisiones pendientes

| Riesgo | Señal | Respuesta |
|---|---|---|
| Fuga entre tenants | cualquier acceso cruzado | detener altas, incidente |
| Dispersión | > 2 verticales en desarrollo | congelar |
| Commodity por SCITT | ofertas compatibles | interoperar y competir en producto |
| Nadie verifica | F4 sin verificación externa | replantear comprador |
| Claim excesivo | "cumple", "certifica" en material | prueba de texto y revisión |
| Coste TSA | coste > margen | agregación por lotes |

**Decisiones que necesito de ti:** (1) ¿Vertical de entrada: agentes/AI Act como propongo, o HACCP? (2) ¿SaaS multi-tenant, autoalojado o ambos? Cambia R0, custodia y precios. (3) ¿Apruebas `kind_code 7`? (4) ¿Hay algún despliegue o dato real hoy? (5) ¿Tamaño del equipo?

---

## 12. Fuentes

Consultadas el 22-12-2026. Varias son secundarias; verificar el texto oficial antes de usarlas en material comercial o legal.

- [F1] Reglamento (UE) 2026/1744: https://simpleact.eu/digital-omnibus-ai-act · https://usercentrics.com/knowledge-hub/eu-ai-act-high-risk-delay-article-50-transparency-consent/
- [F2] IETF SCITT: https://datatracker.ietf.org/wg/scitt/
- [F3] C2SP: https://github.com/C2SP/C2SP/
- [F4] eIDAS consolidado: https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX%3A02014R0910-20241018
- [F5] EDPB 02/2025 v2: https://www.edpb.europa.eu/system/files/2026-07/edpb_guidelines_202502_blockchain_v2_en.pdf
- [F6] Calendario UE: https://www.nicfab.eu/en/posts/digital-deadlines-2026-2027/ · https://wisepim.com/reports/eu-product-compliance-tracker
- [F7] Precios HACCP: https://www.guideflow.com/blog/haccp-software · https://hackceleration.com/labs/best/haccp-software

---

## Anexo C — Especificación detallada v2.0 (vigente salvo donde §0–§12 la corrigen)

## NEXUSZT - BLUEPRINT DE PLATAFORMA DE ATESTACIÓN MULTI-INDUSTRIA

## BLUEPRINT NEXUSZT v2.0 — Plataforma de Atestación Multi‑Industria, Agnóstica al Nicho, con UI Adaptativa por Perfil

**Evaluación de las 20 ideas de cliente · Potencial real desde el código ya construido · Arquitectura repo/UI para cobertura multi‑industria desde una sola plataforma**

> **Mapa del documento y jerarquía de autoridad.** Este documento creció por capas; donde una sección duplica a otra, manda la fuente canónica de esta tabla:
>
> | Tema | Fuente canónica | Secciones que la referencian |
> |---|---|---|
> | Análisis de mercado y 20 ideas | §2 + Anexo A | Anexo B |
> | Fases F0-F7 (alcance, criterios, KPIs) | §5 | B3 (referencia) |
> | Sub-fases de producción (F0.5-F7.6) | Parte "Profundización en producción" §1-10 | §5 (extiende) |
> | Secuencia de ejecución | Profundización §11 | B8 |
> | Modelo de plataforma (tenancy, perfiles, roles) | B0-B2 | §4 |
> | UI de widgets (shell, grid, registry, contrato del registro) | Parte "DISEÑO PROFUNDO DE LA UI/UX" | §4.2 y B2.5 |
> | Matriz de riesgos | §7 | B6 (referencia) |
> | Contratos permanentes (kind_code, códigos de error) | B0.8 + B2.3 | - |
>
> Regla: si una referencia dice "contrato 1:1:1", se lee según la definición canónica (Parte UI §2.3): capacidad → ≥1 widget; widget → exactamente 1 capacidad + 1 test de contrato + 1 test de a11y.

---

### 0. Estado de implementación (actualizado 2026-12-22)

Única sección del documento que registra lo ya construido y verificado en el repositorio frente a lo que falta; el diseño del resto del documento no cambia con ella.

| Fase | Estado | Entregado | Evidencia |
|---|---|---|---|
| **F0 - Identidad y tenancy** | ✅ Completa (U1-U7; PRs #73, #74, #75) | Esquema authn con migraciones versionadas (`tenants`, `users`, `sessions`, `login_attempts`), contraseñas Argon2id (m=19456 KiB, t=2, p=1), sesiones opacas hasheadas (`nxs_`), rutas `register`/`login`/`logout`/`me` con rate limit (5 intentos / 15 min), `AuthContext` + matriz de roles por ruta, administración de usuarios del tenant, UI S1/S2/S7, middleware bearer que acepta sesión o token estático, `GET /v1/tenant/keys` | 72 tests de authn; bench de login p99 66 ms (KPI < 300 ms); gate completo verde |
| **F1 - Perfil y UI compuesta** | 🟡 V1-V4 completas (PR #76); V5-V7 pendientes | V1: capa de perfiles con validación de referencias cruzadas, perfiles `haccp` y `ai-act`, `GET /v1/profile`, catálogo y `PUT` de Owner. V2: 20 manifests de widgets, `ui/registry.json` generado y verificado en CI, consumido por el gateway con `include_str!`. V3a: motor de layout en servidor (resolver user > role > profile, códigos `LAYOUT_INVALID`/`WIDGET_NOT_ALLOWED`, cinco rutas `/v1/ui/layout`, tablas `user_layouts`/`role_layouts`). V3b: shell (nav por capacidades, command palette, notificaciones, error boundary por widget) y grid de 12 columnas con drag/resize por pointer y teclado. V4: home legacy montado como layout con `seal.form` y `history.table` reales y snapshot de DOM contra el baseline capturado antes de migrar | UI 108/108 tests; gateway 350 tests passed (2 ignored); clippy 0; `registry --check` OK con 20 widgets |
| **F2 - Atestación de dominio + offline** | ⬜ Pendiente | - | - |
| **F3 - Portal del verificador** | ⬜ Pendiente | - | - |
| **F4 - Anclaje de producción** | ⬜ Pendiente | - | - |
| **F5 - Vertical AI Act** | ⬜ Pendiente | - | - |
| **F6 - Movilidad y escala** | ⬜ Pendiente | - | - |
| **F7 - SaaS y GTM** | ⬜ Pendiente | - | - |

#### 0.1 F1: qué queda exactamente

- **V5 (M2/M3)** - migrar el resto de widgets del catálogo v1 y activar los perfiles; retirar el código de página viejo sólo con el snapshot verde.
- **V6** - wizard pasos 3-4: preguntas del catálogo, mapeo respuesta → perfil/rol, preview en modo kiosk con el layout real.
- **V7 (cierre de fase)** - tests `ui/tests/{contract,a11y,layout,grep}`, TFR < 1 s medido, capítulo del book y PR de cierre.

Las fases F2-F7 se ejecutan según §5 y la secuencia canónica de la Profundización §11, con sus criterios de salida y KPIs definidos allí.

---

### 1. Resumen ejecutivo de la evaluación

NexusZT ya tiene el activo técnico más difícil de replicar: un kernel de atestación criptográfica verificable por terceros sin secretos del productor (recibos Ed25519, Merkle RFC 9162, anclaje RFC 3161, verificación offline). Lo que falta no es capacidad criptográfica, sino **producto**: identidad multi‑tenant, perfiles de industria como datos, y una UI que se componga desde esos datos.

La evaluación de las 20 ideas confirma que **el mecanismo es horizontal, pero el comprador es vertical**. No existe “un cliente genérico”: existe un restaurante que registra temperaturas, una startup de IA que necesita logs del Art. 12, una aseguradora que audita siniestros y un inspector sanitario que verifica en segundos. Todos necesitan lo mismo por debajo (recibo firmado + inclusión + verificación neutral), pero necesitan **UIs, vocabularios y esquemas de payload distintos** por encima.

La conclusión estratégica es que **el enfoque correcto no es “un producto multi‑industria con una UI configurable”, sino “un kernel + un catálogo de IndustryProfiles como datos + una UI compuesta por capacidades”**. Esto ya está enunciado en el blueprint actual (B0.1–B0.2), pero no está llevado hasta sus últimas consecuencias en la ejecución. Este documento lo lleva.

El potencial real desde el punto actual es **alto pero condicionado a F0 (identidad/tenancy) y F1 (perfil como dato)**. Sin F0 no se puede vender a más de un cliente; sin F1 no se puede servir a más de una industria sin forks de código. Con F0–F2 ejecutadas correctamente, NexusZT puede atender simultáneamente HACCP, AI Act, cadena de frío, evidencia legal, MRV de carbono y credenciales verificables desde la misma instancia, con la misma UI base y componentes específicos activados por perfil.

---

### 2. Evaluación detallada de las 20 ideas de cliente

La evaluación usa cuatro criterios operativos (los mismos del documento semilla, pero con umbral cuantificado):

| Criterio | Pregunta | Umbral para “AHORA” |
|---|---|---|
| **C1. Incentivo a manipular** | ¿Existe un actor con incentivo económico o reputacional para alterar el registro? | Debe existir y ser identificable |
| **C2. Verificador sin confianza** | ¿Hay un tercero que necesita verificar sin acceder a la cuenta del productor? | Debe existir y tener dolor actual |
| **C3. Presión regulatoria/contractual** | ¿Hay una norma, contrato o litigio que obligue a demostrar integridad? | Debe existir y tener fecha cierta |
| **C4. Reutilización del kernel** | ¿Se construye con `nexus-acp` + gateway sin tocar el kernel ni añadir dependencias críticas? | ≥ 80% de reutilización |

#### 2.1 Matriz de veredicto actualizada

| # | Idea | C1 | C2 | C3 | C4 | Veredicto | Fase de entrada | Por qué |
|---|---|---|---|---|---|---|---|---|
| 1 | **HACCP / cocinas profesionales** | Alta (inspección, seguro, fraude de siniestros) | Inspector sanitario, aseguradora, cliente B2B | EU 852/2004, FDA Food Code, requisitos de aseguradoras | 95% (payloads de temperatura, limpieza, trazabilidad) | **AHORA — primer vertical** | Mercado de digital loggers HACCP: $1.27B (2025) → $1.4B (2026), CAGR 10.3%. El comprador es identificable: restaurantes, cadenas, aseguradoras gastronómicas. |
| 2 | **AI Act / gobernanza IA** | Alta (auditoría de conformidad, responsabilidad) | Auditor externo, regulador, cliente enterprise | EU AI Act Art. 12 (logging), Art. 13, Art. 17; calendario 2026 | 90% (trazas de decisiones como payloads) | **AHORA — horizontal** | Art. 12 exige registro automático de eventos durante toda la vida del sistema y capacidad de trazabilidad. Competidores (EuConform, NoireBox, eyreACT) ofrecen dashboards o evidencias en PDF; ninguno ofrece prueba criptográfica de no manipulación. |
| 3 | **Datasets / model cards MLOps** | Alta (procedencia de datos, copyright) | Comprador de dataset, auditor de modelo | AI Act Art. 53 (GPAI), contratos de data providers | 90% (manifiesto + hash + recibo) | **AHORA — fácil, anexo a F5** | Es un caso particular de AI Act: el dataset card atestado es un payload más. No requiere UI nueva si F1 funciona. |
| 4 | **Salud / CDS** | Alta | Auditor clínico, regulador | 21 CFR Part 11, MDR | 70% (claim médico prohibido por B0.6) | **NO SOLOS — socio** | El claim regulatorio es crítico. NexusZT no es SaMD ni organismo de certificación. Solo con un socio clínico que asuma la responsabilidad regulada. |
| 5 | **Ensayos clínicos / eSource** | Alta | Auditor FDA/EMA, sponsor | 21 CFR Part 11, ICH E6 | 85% | **SOCIO — después de F4** | Alto valor por registro, pero el comprador es pharma y exige validación de sistema. El kernel ya da integridad; falta el ecosistema de validación. |
| 6 | **Finanzas / trading algorítmico** | Alta | Auditor MiFID/SOX, regulador | MiFID II, SOX | 80% | **DESPUÉS — F6+** | Willingness‑to‑pay alto, pero el ciclo de venta es largo y la integración con sistemas de trading es específica. |
| 7 | **Cadena de frío farmacéutica/alimentaria** | Alta | Aseguradora, cliente B2B, autoridad | GDP, FDA 21 CFR 1.908 | 90% (sensor + recibo) | **SOCIO hardware — después de F2** | Es HACCP extendido. El sensor necesita firmar en origen; eso es hardware, no plataforma. |
| 8 | **Cadena de custodia legal / e‑discovery** | Alta | Tribunal, perito, contraparte | Reglas de evidencia, eIDAS | 80% | **SOCIO/DESPUÉS** | Guardtime KSI es el competidor histórico. El comprador legal compra “admisibilidad”, no “criptografía”. |
| 9 | **MRV de créditos de carbono** | Muy alta (doble conteo, créditos fantasma) | Comprador de créditos, auditor, registro (Verra/Gold Standard) | CSRD, Article 6, CORSIA | 85% | **DESPUÉS — F6+** | El problema es exactamente un log append‑only con inclusión. Pero el mercado es políticamente complejo y los registros (Verra, Gold Standard) ya integran dMRV. |
| 10 | **Certificados de energía verde** | Alta | Comprador de atributos, auditor | GO/REC, CSRD | 80% | **DESPUÉS** | Similar a carbono, pero con menos urgencia regulatoria. |
| 11 | **C2PA++ / procedencia de contenido** | Media | Plataforma, usuario final | AI Act Art. 50 (transparencia) | 90% (hash + recibo) | **FÁCIL — capa de anclaje** | C2PA define el formato del manifiesto; NexusZT puede ser la capa de anclaje verificable. No requiere UI de dominio. |
| 12 | **Credenciales verificables** | Media | Empleador, institución | W3C VC, eIDAS | 70% (espacio con players establecidos) | **DESPUÉS/SOCIO** | NexusZT puede ser el log detrás de un emisor de VC. El comprador es el emisor, no el titular. |
| 13 | **Gig / nóminas** | Media | Trabajador, plataforma, tribunal | Derecho laboral | 80% | **DESPUÉS** | Buen caso de uso, pero el comprador es una plataforma de gig con márgenes bajos. |
| 14 | **Vehicular / EDR** | Media | Aseguradora, autoridad | UN R155/R156, EDR | 70% | **DESPUÉS** | Requiere hardware y certificación automotive. |
| 15 | **IoT industrial** | Media | Auditor de planta, cliente | IEC 62443, contratos | 80% | **SOCIO hardware** | El sensor debe firmar en TPM/secure element. NexusZT es la capa de log, no el sensor. |
| 16 | **Vino / lujo** | Media | Comprador, casa de subastas | Regulación de origen | 85% | **DESPUÉS** | Bajo volumen, pero limpio. Buen piloto de marca. |
| 17 | **Arte / coleccionismo** | Media | Casa de subastas, comprador | Derecho civil | 85% | **DESPUÉS** | Similar a vino/lujo. |
| 18 | **Periodismo** | Media | Lector, plataforma, fuente | Libertad de prensa, GDPR | 85% | **FÁCIL — piloto** | Verificación sin exponer fuentes. Buen escaparate de neutralidad. |
| 19 | **E‑sports** | Baja | Jugador, plataforma | Ninguna crítica | 90% | **DESPUÉS** | “Provably fair” ya existe con otras técnicas. NexusZT no aporta ventaja diferencial. |
| 20 | **Registros públicos** | Media | Ciudadano, auditor | Open government | 80% | **SOCIO/DESPUÉS** | Guardtime es el referente. El comprador es administración pública, ciclo de venta muy largo. |

#### 2.2 Ranking operativo para ejecución

El ranking no es “qué idea es más grande”, sino **qué idea se puede cerrar con el código actual y un comprador identificable en el menor tiempo**.

1. **HACCP (F2/F3)** — mercado de $1.4B en 2026, comprador claro, regulación obligatoria, 95% de reutilización. Es el primer vertical porque valida el mecanismo completo: captura → payload validado → recibo → log → verificación por inspector.
2. **AI Act (F5)** — mandato legal con fecha (obligaciones de alto riesgo del **Anexo III aplazadas al 2 de diciembre de 2027**, **Anexo I al 2 de agosto de 2028**, y Art. 50 de transparencia aplicable desde el 2 de agosto de 2026 conforme al Reglamento (UE) 2026/1744), comprador horizontal (toda empresa que venda IA en la UE), y el kernel ya produce exactamente lo que el Art. 12 pide: logs automáticos, trazables e íntegros. La ventaja frente a EuConform/eyreACT es que NexusZT **prueba** que el log no fue alterado, no solo lo almacena.
3. **Datasets/model cards (F5, anexo)** — coste marginal casi cero si F1 está hecho. Se vende al mismo comprador de AI Act.
4. **C2PA++ (capa de anclaje)** — no necesita UI de dominio. Es un payload `hash + recibo`. Se puede ofrecer como API a plataformas de contenido sin construir vertical.
5. **Periodismo (piloto)** — bajo esfuerzo, alto valor reputacional de neutralidad. Útil para demostrar que la plataforma no está sesgada hacia ningún comprador.

**Carbono y ensayos clínicos** tienen mayor TAM pero requieren socios y ciclos largos. No deben consumir foco de ejecución antes de F4.

---

### 3. Evaluación del potencial real desde el código ya construido

#### 3.1 Lo que el código actual ya resuelve (y es difícil de replicar)

Según la línea base verificada (B1), NexusZT ya tiene:

- **Atestación**: recibos v1.1/v1.2 firmados Ed25519, JSON canónico estricto (floats y claves duplicadas rechazados, profundidad 128), Merkle log RFC 9162 con pruebas de inclusión y consistencia, recuperación con detección de truncado/reescritura contra checkpoint anclado.
- **Anclaje**: verificación RFC 3161 completa (CMS, cadena X.509, EKU, CRL/OCSP), `AnchorAggregator` con dedupe, rate limit, witness append‑only.
- **Verificación externa**: bundle autocontenido, ABI C con tabla de errores estable, wrapper Swift, cliente MCP.
- **Servicio**: gateway axum (~40 rutas), métricas Prometheus, tracing OTLP, hub ACP, cola de revisión humana, Control Center, sellado de atestaciones.
- **Custodia**: policy gate de tool‑calls, kill switch verificado formalmente, ledger de leases con fencing por generación.

Esto significa que **la parte criptográfica y de verificación ya está en producción**. Lo que falta es producto, no infraestructura.

#### 3.2 Brechas que este blueprint cierra

| Brecha | Impacto | Fase que la cierra |
|---|---|---|
| Identidad multi‑tenant (hoy un token bearer compartido) | Bloquea vender a más de un cliente | F0 |
| Perfiles de industria como datos | Bloquea servir a más de una industria sin forks | F1 |
| Esquemas de payload validados en gateway | Bloquea captura de dominio sin tocar el kernel | F2 |
| Portal del verificador | Bloquea el rol que da valor comercial | F3 |
| Witness WORM con object lock | Bloquea prueba ante terceros de que el operador no borra | F4 |
| Claves por tenant | Bloquea aislamiento criptográfico real | F0/F1 |
| Android/JNI | Bloquea verificación en campo | F6 |

#### 3.3 Potencial real: tres escenarios

**Escenario conservador (solo F0–F2).** NexusZT se convierte en una plataforma multi‑tenant que sirve HACCP y AI Act desde la misma instancia, con captura offline y verificación por inspector/auditor. Es vendible a restaurantes y startups de IA. Ingreso por atestación. Tiempo estimado: 2–3 trimestres con equipo pequeño.

**Escenario base (F0–F4).** Se añade witness WORM y anclaje de producción. NexusZT puede afirmar “el operador no puede borrar lo publicado” con prueba verificable. Esto es lo que desbloquea contratos con aseguradoras, cadenas y audits enterprise. Es el escenario que hace competitiva la plataforma frente a IBM Food Trust (base de datos privada) y frente a blockchains públicas (coste/throughput).

**Escenario ambicioso (F0–F6).** Se añade Android/JNI, benchmarks a 1M de recibos, exportación por tenant y retención configurable. NexusZT puede venderse a reguladores y grandes auditores. Requiere más equipo y un socio de canal.

**El potencial real hoy está en el escenario base.** F0–F4 son ejecutables con el código actual y dependencias mínimas (argon2 en F0, aprobación explícita). F5–F6 amplían TAM pero no son necesarias para validar el negocio.

---

### 4. Principio arquitectónico central: kernel agnóstico + IndustryProfile como dato + UI compuesta por capacidades

Este es el corazón del enfoque que pides. La arquitectura debe garantizar que **la misma plataforma, la misma UI base y el mismo kernel** sirvan a cualquier industria, y que lo específico de cada industria sea **configuración**, no código.

#### 4.1 Las tres capas

```
┌─────────────────────────────────────────────────────────────┐
│  CAPA 3 — UI COMPUESTA (ui/registry.js)                     │
│  Cada capacidad del enum cerrado → exactamente 1 componente │
│  y exactamente 1 test. El home se compone desde el perfil.  │
│  El vocabulario sustituye etiquetas. Cero strings de         │
│  industria en JS (test de grep lo prohíbe).                 │
├─────────────────────────────────────────────────────────────┤
│  CAPA 2 — INDUSTRY PROFILE (config/profiles/<id>.toml)      │
│  Datos, no código: vocabulario, preguntas del wizard,       │
│  capacidades habilitadas, home, payload_schemas,            │
│  compliance_map. Validado con deny_unknown_fields y         │
│  referencias cruzadas al cargar.                            │
├─────────────────────────────────────────────────────────────┤
│  CAPA 1 — KERNEL (nexus-acp, sin cambios por industria)     │
│  Recibos v1.2, Merkle RFC 9162, Anchor, VerifyPolicy,       │
│  verificación. El dominio viaja DENTRO del payload          │
│  (schemaId + campos). El recibo es el mismo para todas.     │
└─────────────────────────────────────────────────────────────┘
```

#### 4.2 El enum cerrado de capacidades

Este enum es la pieza que hace posible la UI agnóstica. Cada industria **solo puede habilitar capacidades que ya existen en el enum**. No se añade una capacidad nueva por industria; se compone desde las existentes.

**Enum v1 (cerrado por versión: ampliarlo es una decisión de producto explícita, no un hack; los contratos permanentes son los `kind_code` y los códigos de error del FFI, no este enum):**

| Capacidad | Componente UI | Qué hace |
|---|---|---|
| `attestation.seal` | `SealForm` | Formulario de captura y sellado |
| `attestation.history` | `HistoryTable` | Historial de recibos con filtros |
| `bundle.export` | `ExportPanel` | Exportar bundle verificable |
| `bundle.verify` | `VerifyPanel` | Verificar bundle (subida + veredicto) |
| `offline.capture` | `OfflineQueue` | Captura sin red + sincronización |
| `device.enroll` | `DeviceEnroll` | Registro de dispositivo — **v2**: fuera del enum v1 (sin widget en v1) |
| `admin.users` | `UserAdmin` | Gestión de usuarios del tenant |
| `admin.profile` | `ProfileAdmin` | Gestión del perfil de industria |
| `audit.export` | `AuditExport` | Exportación para auditor |
| `verify.portal` | `VerifierPortal` | Portal del verificador (F3) — **v2**: en v1 la verificación usa los widgets de `bundle.verify` + modo kiosk |
| `ui.meta` | `nav.quick`, `info.claim`, `help.panel` | Navegación, claim exacto y ayuda contextual (sin dominio) |

El contrato canónico del registro es el de la Parte “DISEÑO PROFUNDO DE LA UI/UX” §2.3: cada capacidad tiene **al menos un widget**, cada widget pertenece a **exactamente una capacidad** y tiene **exactamente un test de contrato y uno de accesibilidad**. La app falla al arrancar si falta un manifest, un componente o un test, o si un widget referencia una capacidad inexistente. Esto es el contrato del registro de F1.

#### 4.3 Cómo un perfil compone la UI

Un perfil HACCP declara:

```toml
id = "haccp"
version = 1
name = "HACCP / cocina profesional"

[vocabulary]
receipt = "sanitary record"
verifier = "health inspector"

[[questions]]
id = "what"
text = "What do you record?"
choices = ["temperature", "cleaning", "traceability"]

[[questions]]
id = "who_verifies"
text = "Who verifies your records?"
choices = ["inspector", "internal_auditor", "customer"]

[capabilities]
items = [
  "attestation.seal",
  "attestation.history",
  "bundle.export",
  "bundle.verify",
  "offline.capture",
]

[ui]
home = ["capture.quick", "seal.form", "history.table", "verify.upload"]
```

Un perfil AI Act declara las mismas capacidades pero con otro vocabulario, otras preguntas y otro home:

```toml
id = "ai-act"
version = 1
name = "EU AI Act / high-risk system"

[vocabulary]
receipt = "decision record"
verifier = "auditor"

[capabilities]
items = [
  "attestation.seal",
  "attestation.history",
  "bundle.export",
  "bundle.verify",
  "audit.export",
]

[ui]
home = ["seal.form", "history.table", "verify.upload", "export.button"]
```

**La UI no sabe qué es HACCP ni qué es AI Act.** Solo sabe qué capacidades están habilitadas y qué vocabulario usar. El mismo `SealForm` renderiza un campo `milli_celsius` para HACCP y un campo `model_decision_id` para AI Act, porque el formulario se genera desde `payload_schemas` del perfil.

#### 4.4 El wizard de registro como mecanismo de asignación de perfil

El wizard es la pieza que convierte “un usuario nuevo” en “un usuario con perfil y rol”. No es un formulario de marketing: es un **árbol de decisión** que determina qué perfil se activa.

**Flujo completo (4 pasos, activos desde F1):**

**Paso 1 — Identidad.** Email + contraseña con medidor de fortaleza. Validación en tiempo real. Si el usuario ya tiene cuenta, login. Sin JWT: sesión opaca hasheada en SQLite.

**Paso 2 — Organización.** Nombre del tenant. Se crea el tenant y el usuario como `Owner`. Clave de firma del tenant generada en este paso (o en background, con `kid` publicado).

**Paso 3 — Preguntas clave (el corazón de la adaptación).** Las preguntas vienen del catálogo de perfiles disponibles. El usuario responde:

- “¿Qué registras?” → temperatura / limpieza / trazabilidad / decisión de modelo / cadena de frío / evidencia legal / etc.
- “¿Quién verifica?” → inspector sanitario / auditor interno / cliente B2B / regulador / aseguradora.
- “¿Qué evidencia necesitas exportar?” → bundle individual / paquete de auditoría / credencial.

El sistema mapea la combinación de respuestas a **exactamente un perfil y un rol**. La tabla de mapeo es datos, no código: `[[questions]]` en cada perfil define qué respuestas activan ese perfil. Si dos perfiles comparten respuestas, hay una regla de prioridad explícita (perfil más específico gana; si hay empate, el usuario elige entre los candidatos mostrados con un preview de su home).

**Paso 4 — Confirmación con preview.** Se muestra al usuario **el home que va a ver**, el vocabulario que se usará y las capacidades habilitadas. Esto es crítico para la confianza: el usuario entiende qué está activando antes de confirmar. Si el preview no coincide con lo que esperaba, puede volver atrás y cambiar respuestas.

**Salida del wizard:** `tenant_id`, `user_id`, `role`, `profile_id`, `capabilities[]`, `vocabulary`, `home[]`. Con eso, la UI se renderiza sin ninguna condición hardcodeada de industria.

#### 4.5 Por qué esto es agnóstico de verdad (y no un disfraz)

Hay tres pruebas que garantizan que la agnosticidad es real, no aspiracional:

1. **Test de grep de strings de industria.** El CI falla si en `ui/*.js` aparece “HACCP”, “AI Act”, “temperature” o cualquier término de dominio fuera del vocabulario inyectado desde `/v1/profile`.
2. **Test de contrato 1:1:1.** Para cada capacidad del enum, existe exactamente un componente y un test. La app falla al arrancar si falta uno.
3. **Test de perfil sin UI nueva.** Añadir un perfil nuevo (por ejemplo, “cadena de frío”) que solo use capacidades existentes **no requiere ningún cambio en `ui/`**. Solo requiere un TOML y sus payload_schemas. Si un perfil nuevo requiere una capacidad que no existe, eso es una decisión de producto explícita (ampliar el enum), no un hack.

---

### 5. BLUEPRINT DE EJECUCIÓN — Fases, hitos, KPIs y criterios de salida

Cada fase se cierra solo cuando **todos** sus criterios de salida están marcados en `odd/tasks/blueprint-execution.md` con comando + resultado como evidencia. Sin eso, la fase siguiente no arranca.

---

#### F0 — Identidad y tenancy

**Hito:** “un usuario de otro tenant no ve nada”.

**Objetivo:** pasar de un token bearer compartido a una plataforma multi‑tenant aislada, sin romper el modo legacy.

**Alcance backend**

- `nexus-gateway/src/authn/`: tenants, users, memberships con rol, sesiones con hash SHA‑256 en reposo, migraciones SQLite versionadas sobre `tenants.sqlite3` (rusqlite 0.31 existente).
- Middleware de auth extendido: token legacy → tenant `default` / rol `Owner`; sesión → tenant + rol del usuario.
- Rutas: `POST /v1/auth/register`, `POST /v1/auth/login`, `POST /v1/auth/logout`, `GET /v1/me`, `GET|POST /admin/tenants`, `GET|POST /admin/tenants/{id}/users`, `PATCH /admin/tenants/{id}/users/{uid}` (rol).
- Rate limit de login: ventana fija en SQLite, por IP + email.
- Dependencia nueva propuesta: `argon2` para hashing de contraseñas. **Requiere aprobación explícita antes de añadir** (B7).

**Cambios UI/UX**

- **S1 Login:** email + contraseña, opción “usar token heredado”, errores explícitos (`INVALID_CREDENTIALS`, `RATE_LIMITED`, `SESSION_EXPIRED`), estados vacío/cargando/error. Sin texto de industria.
- **S2 Wizard de registro — Pasos 1–2:** Paso 1 identidad (email + contraseña con medidor de fortaleza: longitud, entropía, lista de contraseñas comunes), Paso 2 organización (nombre del tenant). Los Pasos 3–4 se muestran deshabilitados con mensaje “disponible en F1” para no romper el flujo.
- **S7 Admin de tenant:** lista de usuarios, cambio de rol, clave pública del tenant visible (`kid` + fingerprint). Solo visible para `Owner`.

**Criterios de salida (bloqueantes)**

- [ ] **Matriz completa de rutas protegidas × usuario de otro tenant → 403/404 en el 100%.** Test automatizado que recorre cada ruta con un token de tenant A y verifica que no accede a recursos de tenant B. 0 fugas.
- [ ] **Modo legacy:** la suite existente pasa sin modificaciones. El token bearer actual sigue funcionando como tenant `default` con rol `Owner`.
- [ ] **Token de sesión:** hasheado en reposo (grep del plaintext en `tenants.sqlite3` = 0), revocado en logout, expira por inactividad (configurable, default 24h). Tests de cada caso.
- [ ] **Matriz ruta × rol:** `Verifier` no escribe (403 en `POST /v1/acp/receipt`, `POST /admin/*`), `Auditor` solo lee y exporta (403 en escritura). 100% de rutas clasificadas.
- [ ] **Cada módulo de authn con tests de camino feliz y de error.** p99 de login < 300 ms medido en bench local.
- [ ] **Gate completo verde:** `xtask arch`, `cargo deny check bans sources licenses` (incluyendo argon2 aprobado), `clippy -D warnings`, `cargo test --workspace`, tests UI, docs‑sync 0/0.

**KPIs:** 0 fugas cross‑tenant · 100% de rutas clasificadas por rol · p99 login < 300 ms · ≥ 12 tests nuevos de authn.

---

#### F1 — Perfil de industria y UI compuesta

**Hito:** “HACCP se renderiza desde datos”.

**Objetivo:** la industria como dato, la UI como composición. Es la fase que convierte el kernel horizontal en plataforma multi‑industria.

**Alcance**

- `config/profiles/haccp.toml` y `config/profiles/ai-act.toml` con el esquema completo de B2.2: `vocabulary`, `questions`, `capabilities`, `ui.home`, `payload_schemas`, `compliance_map`.
- Loader y validador en `nexus-gateway/src/profile/` con `deny_unknown_fields` y referencias cruzadas: toda capacidad debe existir en el enum cerrado; todo `ui.*` debe ser un componente del registry; todo `kind_code` debe existir en `ReceiptKind`; todo `schemaId` en `compliance_map` debe existir en `payload_schemas`.
- `GET /v1/profile` (scoped al tenant, devuelve el perfil activo) y `PUT /admin/tenants/{id}/profile` (solo `Owner`, cambia el perfil del tenant).
- **UI:** `ui/registry.js` con el mapa `capacidad → módulo`. Migración de cada sección actual a componente con id de capacidad. Render del home desde `[ui] home` del perfil. Sustitución de vocabulario en todas las etiquetas visibles.
- **Activación de los Pasos 3–4 del wizard:** el árbol de preguntas se carga desde `/v1/profile/catalog` (todos los perfiles disponibles), el mapeo respuesta → perfil se evalúa, y el preview muestra el home resultante.

**Cambios UI/UX detallados**

- **S3 Home del productor (compuesto):** el home no es una página fija. Es una lista ordenada de componentes según `[ui] home`. Cada componente se monta con `createElement`/`textContent` (sin sinks HTML). Si una capacidad está en `home` pero no en `capabilities`, el validador del perfil lo rechaza al cargar (no se renderiza a medias).
- **S2 Wizard Pasos 3–4 activos:** Paso 3 muestra las preguntas del catálogo de perfiles. Cada opción tiene un `data-profile-id` oculto para el mapeo. Paso 4 muestra: nombre del perfil, vocabulario clave (ej. “receipt → sanitary record”), lista de capacidades habilitadas y un **preview en miniatura del home** (no interactivo, solo estructura). Botón “Confirmar y activar perfil”.
- **S7 Admin de tenant ampliado:** el `Owner` ve el perfil activo del tenant y puede cambiarlo a otro perfil del catálogo. El cambio de perfil **no borra recibos**; solo cambia la UI y el validador de payloads para nuevas atestaciones. Los recibos antiguos siguen siendo verificables (el `schemaId` viaja en el payload).
- **Vocabulario:** `{{receipt}}` se sustituye por `sanitary record` en HACCP y por `decision record` en AI Act. El test de grep prohíbe strings de dominio en JS.

**Criterios de salida**

- [ ] **Perfiles HACCP y AI Act cargan y renderizan el 100% de sus componentes listados.** Test de render por perfil.
- [ ] **Test de contrato 1:1:1** para el enum completo de capacidades: cada capacidad tiene exactamente un componente y exactamente un test. La app falla al arrancar si falta alguno (test de arranque con registry incompleto).
- [ ] **Cero strings de industria en `ui/*.js`** (test de grep). Todo texto visible viene de `/v1/profile` o del vocabulario.
- [ ] **Sin perfil (legacy), el home actual se renderiza idéntico** (snapshot de DOM comparado contra el baseline de F0).
- [ ] **Wizard:** elegir respuestas produce exactamente el perfil y rol esperados. Tabla caso → resultado con ≥ 8 combinaciones de respuestas, incluyendo casos de empate resueltos por prioridad.
- [ ] **Capítulo nuevo en `book/`** para la creación de perfiles; docs‑sync 0/0; gate completo verde.

**KPIs:** 2 perfiles completos · 100% de componentes cubiertos por test · 0 strings hardcodeados · time‑to‑first‑render del home < 1 s.

---

#### F2 — Atestación por dominio y captura offline

**Hito:** “una cocina sin red registra y sincroniza”.

**Objetivo:** payloads de dominio validados en el gateway y captura offline‑first.

**Alcance**

- Validación de esquemas en `POST /v1/acp/receipt`: `schemaId` obligatorio y existente en el perfil del tenant; campos tipados (`int | string | bool | enum`); longitud máxima de string; payload total ≤ 64 KB; sin campos desconocidos.
- Errores tipados con códigos estables (nunca renumerar): `SCHEMA_UNKNOWN`, `SCHEMA_FIELD_MISSING`, `SCHEMA_FIELD_TYPE`, `SCHEMA_FIELD_UNKNOWN`, `SCHEMA_TOO_LARGE`, `NON_CANONICAL`.
- Esquemas HACCP v1: `haccp.temperature.v1`, `haccp.cleaning.v1`, `haccp.traceability.v1`. Esquemas AI Act v1: `ai-act.decision.v1`, `ai-act.model-card.v1`.
- **UI S4 Captura:** formulario generado desde el esquema. Cada campo se renderiza según su tipo: `int` con unidad fija (`mC`), `string` con contador de longitud, `enum` con selector, `bool` con checkbox. Validación en vivo (campo requerido, tipo, longitud). El botón “Sellar” se deshabilita hasta que el payload es válido.
- **UI S5 Historial:** tabla con filtros por `schemaId`, rango de fechas y estado de verificación. Cada fila muestra el `receipt_id`, el `schemaId` y un badge de verificación (`VERIFIED` / `PENDING` / `FAILED`).
- **PWA:** service worker + cola local en IndexedDB. Captura offline: el formulario se guarda en la cola con un `idempotency_key` generado en cliente. Al recuperar red, se sincroniza en orden FIFO. El servidor firma al sincronizar; el cliente no necesita clave de dispositivo en v1 (v2: `device.enroll`).

**Criterios de salida**

- [ ] **Property test:** todo payload aleatorio o cumple esquema + canónico o se rechaza con un error tipado. Nunca pánico, nunca redondeo silencioso. ≥ 10,000 casos generados.
- [ ] **Floats, campos desconocidos y > 64 KB rechazados con sus códigos.** Un test por cada código de error.
- [ ] **Offline:** con la red cortada, la captura persiste en IndexedDB; al volver, se sincroniza en orden, sin duplicados (idempotencia: 2 intentos = 1 recibo). Una línea tamperizada de la cola produce error visible (`QUEUE_TAMPERED`) y no se envía.
- [ ] **El recibo sellado valida con `verify_receipt_strict`** y aparece en el log con prueba de inclusión (test end‑to‑end: captura → sellado → inclusión → verificación).
- [ ] **UI:** cada campo del esquema HACCP se renderiza y valida (test por tipo de campo: int, string, enum, bool).

**KPIs:** 100% de atestaciones validadas antes de firmar · 0 pérdidas de captura offline en el test de corte de red · sync idempotente (2 intentos = 1 recibo).

---

#### F3 — Portal del verificador

**Hito:** “el inspector verifica sin tocar la cuenta del productor”.

**Objetivo:** el rol que da valor comercial a todo. Sin este portal, NexusZT es un sellador; con él, es una plataforma de confianza.

**Alcance**

- **S8 Portal del verificador (Verifier/Auditor):** subir un bundle, obtener el veredicto legible con el mismo algoritmo que `verify-bundle.sh` (caminata RFC 9162 + chequeo de checkpoint + token TSA).
- **MVP servidor:** `POST /v1/verify/bundle` en el gateway, reutilizando la lógica del kernel. El servidor no necesita secretos del productor; el bundle es autocontenido.
- **v2:** verificación client‑side en WASM (`nexus-acp` a wasm32) para confianza cero total. Decisión de dependencia pendiente (B7).
- **Historial de verificaciones por usuario:** cada verificación se registra con `bundle_hash`, veredicto y timestamp. El `Verifier` ve su propio historial; el `Auditor` ve el del tenant.

**Cambios UI/UX**

- **S8 VerifierPortal:** zona de arrastre o selector de archivo para el bundle. Estados: `IDLE` → `UPLOADING` → `VERIFYING` → `VERIFIED` / `FAILED`.
- **Veredicto legible:** cada fallo muestra el tipo exacto (`ChainFork`, `ProofInvalid`, `CheckpointMismatch`, `TsaTokenInvalid`, `SignatureInvalid`) y un mensaje accionable. Nunca un “error” genérico.
- **Detalle expandible:** por cada recibo del bundle, mostrar `receipt_id`, `schemaId`, estado de firma, estado de inclusión y estado del token TSA.
- **Aislamiento:** el `Verifier` de otro tenant puede verificar un bundle del productor **sin acceso a su cuenta**. El bundle se sube, se verifica, y se descarta (o se guarda solo el veredicto y el hash, nunca el contenido completo si el tenant no lo autoriza).

**Criterios de salida**

- [ ] **Equivalencia UI↔CLI:** para N fixtures (válido, recibo tamperizado, proof tamperizada, root tamperizada, checkpoint tamperizado, token TSA inválido), el veredicto de la UI coincide exactamente con el del CLI. Test de equivalencia con ≥ 6 fixtures.
- [ ] **Aislamiento:** un `Verifier` de tenant A verifica un bundle de tenant B sin acceso a la cuenta del productor. Test de aislamiento.
- [ ] **El Verifier no puede sellar ni escribir** (matriz de roles de F0 verificada en el portal).
- [ ] **Resultado legible:** cada fallo muestra el tipo y mensaje. Test de UI por cada tipo de fallo.
- [ ] **Tiempo de verificación de un bundle típico < 5 s** (server‑side, medido en bench local).

**KPIs:** 100% de equivalencia UI↔CLI · 0 dependencias de la cuenta del productor en el path de verificación · tiempo medio de verificación < 60 s para el usuario (incluida la subida).

---

#### F4 — Anclaje de producción

**Hito:** “el operador no puede borrar lo publicado”.

**Objetivo:** cerrar la última milla de prueba ante terceros. Sin esto, NexusZT puede afirmar integridad, pero no puede afirmar que el operador no borró el log.

**Alcance**

- **Witness WORM** según `docs/security/anchor-witness.md`: SigV4 sobre reqwest, object lock en modo COMPLIANCE, retención en una cuenta separada. MinIO con object lock para tests.
- Config `[acp.anchor]` completa en producción: endpoint TSA, presupuesto de TSA, umbral de alerta de `anchor_pending_total`.
- Checkpoint diario anclado por log activo. Si un log no tiene checkpoint en 24h, alerta.

**Criterios de salida**

- [ ] **Test contra MinIO/S3 con object lock:** el intento de borrado por el operador **FALLA** (retención activa) y el registro se recupera intacto. Test de borrado + recuperación.
- [ ] **Con la TSA caída:** `anchor_pending_total` incrementa y la alerta de test dispara. Nunca un `Ok` silencioso. Caos tests existentes extendidos con el escenario “TSA no responde”.
- [ ] **Costo por checkpoint medido y documentado:** USD/checkpoint, proyección mensual por tenant. Documento en `book/` con la medición real de staging.
- [ ] **Checkpoint diario anclado durante 7 días consecutivos en staging.** Evidencia: log de anclajes + consulta al witness.

**KPIs:** 0 anclajes silenciosos · 100% de días con checkpoint anclado · alerta disparada en < 5 min.

---

#### F5 — Segundo vertical: AI Act

**Hito:** “un paquete de evidencia verificable por un auditor externo”.

**Objetivo:** validar el mecanismo con el vertical horizontal. HACCP valida el vertical “físico”; AI Act valida el vertical “digital”.

**Alcance**

- **Perfil AI Act completo:** registro de sistema de IA, captura de decisiones del modelo (el gateway de IA ya produce esas trazas), dataset/model cards atestadas.
- **Exportador de evidencia AI Act:** paquete con recibos + bundles + tabla de mapeo Art. 12/13/17 + instrucciones de verificación. Reutiliza `make-bundle.sh` / `verify-bundle.sh`.
- **Piloto con ≥ 1 organización real:** ≥ 100 atestaciones verificadas.

**Criterios de salida**

- [ ] **Tabla de mapeo campo‑a‑campo:** cada requisito mapeado (Art. 12 logging, Art. 13 transparencia, Art. 17 QMS) → kind de recibo → campo del payload. Documento en `book/`.
- [ ] **Un verificador externo valida el paquete con `openssl` + `sha256sum` SIN el repo.** Script de verificación autónomo incluido en el paquete.
- [ ] **Piloto:** 1 organización real con ≥ 100 atestaciones verificadas.
- [ ] **Documentación del claim exacto:** qué prueba y qué NO prueba, revisada contra B0.6 (nunca asumir claims regulados).

**KPIs:** cobertura del mapeo 100% de los requisitos acordados · 1 piloto activo · 0 claims regulatorios indebidos en el material.

---

#### F6 — Movilidad y escala

**Hito:** “el verificador usa el teléfono”.

**Alcance**

- **Android JNI:** crate `nexus-acp-ffi-jni` (dependencia `jni`, aprobación requerida en B7). Compilación para `aarch64-linux-android` en CI (check only en la primera iteración).
- **PWA instalable:** manifest + icons ya existen; service worker de F2 se extiende con cache de la shell.
- **Benchmarks a escala:** `recover_chains_anchored` y verificación de inclusión con 1M de recibos. Umbral en CI: p99 < 3 s.
- **Retención y exportación por tenant:** retención configurable, export con filtros.

**Criterios de salida**

- [ ] **Android compila y pasa tests en CI** (target `aarch64-linux-android`, check only).
- [ ] **p99 de `recover_chains_anchored` con 1M de recibos < 3 s** (bench reproducible, registrado en CI como umbral).
- [ ] **Exportación de un tenant verifica con el bundle externo** (test).
- [ ] **Retención:** un tenant con retención X no puede eliminar evidencia antes de X (test).

**KPIs:** Android en CI · p99 < 3 s a 1M · export verificado 100%.

---

#### F7 — SaaS, métricas y GTM

**Objetivo:** de plataforma a negocio. Arranca al completarse F5.

**Alcance:** medición de atestaciones por tenant, cuotas y facturación por atestación (contador auditable conciliado contra recibos), dashboard comercial, onboarding guiado, SLA documentado.

**Criterios de salida (para “primer cliente pagando”)**

- [ ] **Facturación por atestación medida** (contador auditable) y conciliada contra los recibos.
- [ ] **Onboarding completo** (registro → primera atestación verificada) en < 1 día.
- [ ] **3 tenants piloto**, ≥ 1,000 atestaciones/mes agregadas, churn de pilotos < 10%/mes.

**KPIs de negocio:** 10 pilotos · 1,000 atestaciones/mes · onboarding < 1 día · 3 verticales con comprador identificado.

---

### 6. Determinantes clave no mencionados en el blueprint original

Estos son los puntos que el documento actual no trata con suficiente profundidad y que son **determinantes** para que el enfoque multi‑industria funcione en la práctica.

#### 6.1 El problema del “perfil genérico” y la tentación del todo‑para‑todos

El mayor riesgo del enfoque agnóstico no es técnico: es de producto. Si el catálogo de perfiles crece sin control, NexusZT termina siendo **un producto para nadie**. La regla debe ser: **máximo 2 verticales activos con comprador identificado** (HACCP y AI Act en F2–F5). Un perfil nuevo solo se añade si tiene un comprador real y una fecha de piloto. El catálogo puede tener 20 perfiles “en borrador”, pero la UI solo expone los que están marcados como `status = "active"` en el perfil.

#### 6.2 Neutralidad de verificación y el riesgo de conflicto de interés

NexusZT se vende como “verificación neutral”. Pero si NexusZT también vende el sellado al productor y el portal al verificador, hay un conflicto estructural. La mitigación es **separación de confianza**: el verificador nunca necesita confiar en NexusZT para verificar; el bundle es autocontenido y la verificación puede hacerse offline con el CLI. El portal es una comodidad, no una autoridad. Esto debe quedar explícito en el material comercial (B0.6 extendido): “NexusZT no certifica; provee la evidencia para que tú certifiques”.

#### 6.3 GDPR y datos personales dentro de los recibos

Un recibo HACCP puede contener `sensor_id` y `lot`; un recibo AI Act puede contener `model_decision_id` y features del usuario. El payload viaja dentro del recibo y es inmutable. **Si un payload contiene datos personales, el derecho de supresión choca con la inmutabilidad.** La solución no es romper la inmutabilidad: es **minimización en el esquema** y **redacción antes de sellar**. El perfil debe declarar `pii_fields` para que el gateway rechace payloads con datos personales no declarados, y el exportador de bundle debe permitir redactar campos PII antes de compartir. Esto es un requisito de F2, no de F7.

#### 6.4 El coste del anclaje TSA y el modelo de precios

Cada checkpoint anclado cuesta una llamada a TSA. El `AnchorAggregator` ya deduplica por `(log_id, tree_size, root)`, pero con muchos tenants el coste escala. El modelo de precios debe reflejar esto: **facturación por atestación + coste de anclaje incluido hasta un umbral, y premium para tenants con checkpoints frecuentes**. El contador auditable de F7 debe separar “atestaciones” de “anclajes” para que el pricing sea transparente.

#### 6.5 El problema del bootstrap de la red de verificadores

El portal del verificador solo tiene valor si hay verificadores. Un restaurante puede sellar, pero si el inspector sanitario no tiene cuenta, no hay verificación. La estrategia de GTM debe incluir **verificadores gratuitos**: el `Verifier` y el `Auditor` no pagan; paga el productor. Esto reduce la fricción de adopción y acelera el efecto de red. El modelo de negocio es “el que necesita demostrar paga; el que verifica entra gratis”.

#### 6.6 La trampa del “schemaId” como contrato permanente

El blueprint dice correctamente que los `schemaId` y los `kind_code` no se renumeran. Pero hay un riesgo adicional: **un esquema mal diseñado en v1 se convierte en deuda permanente**. La regla debe ser: todo esquema pasa por revisión de dominio antes de marcarse como `stable`. Un esquema `draft` puede evolucionar; un esquema `stable` solo puede evolucionar con una versión nueva (`v2`). El gateway debe rechazar `schemaId` no registrados, y el perfil debe declarar el estado de cada esquema.

#### 6.7 La UI como contrato, no como artefacto visual

La UI de NexusZT no es una “app bonita”: es un **contrato de composición**. Cada componente tiene un `data-capability` y un `data-testid`. El test de contrato 1:1:1 no es opcional. Si un componente se rompe, el test lo detecta antes de que un cliente lo vea. Esto es lo que permite que la misma UI sirva a 20 industrias sin un equipo de diseño por vertical.

---

### 7. Matriz de riesgos actualizada

| Riesgo | Prob. | Impacto | Mitigación / regla |
|---|---|---|---|
| Auth/tenancy mal hecha filtra datos entre tenants | Media | Crítico | Matriz cross‑tenant como criterio de salida bloqueante de F0. Nunca pasar a F1 sin 0 fugas. |
| Claim regulatorio indebido (medicina, certificación) | Media | Crítico | B0.6 reforzado: “infraestructura de evidencia”, nunca “certificación”. Revisión legal del material antes de publicar. |
| Explosión de perfiles / scope creep | Alta | Alto | Máximo 2 verticales activos. Cada perfil nuevo requiere comprador identificado y fecha de piloto. Catálogo con `status = active/beta/draft`. |
| Conflicto de interés productor‑verificador | Media | Alto | Verificación offline con bundle autocontenido. El portal es comodidad, no autoridad. Material comercial explícito. |
| GDPR: PII en payloads inmutables | Media | Alto | `pii_fields` declarados en el esquema; gateway rechaza PII no declarada; exportador permite redacción. Requisito de F2. |
| Coste TSA se dispara con muchos tenants | Media | Alto | `AnchorAggregator` con dedupe; pricing por atestación + umbral de anclaje; contador auditable separado. |
| Witness sin object‑lock (no hay cuenta cloud) | Alta | Alto | F4 bloqueada hasta tener bucket con retención por otra cuenta. MinIO para tests. |
| Dependencia nueva rechazada por deny | Media | Medio | Decisión temprana: `argon2` en F0, `jni` en F6, `nexus-acp-wasm` en F3 v2. Todas con aprobación explícita antes de añadir. |
| Pérdida de neutralidad percibida | Media | Alto | Auto‑verificación: NexusZT demuestra sus propios logs con las mismas herramientas. Publicar el propio log de la plataforma. |
| UI hardcodeada por industria | Media | Alto | Test de grep de strings de industria en `ui/*.js`. Contrato 1:1:1. La app falla al arrancar si falta un componente. |

---

### 8. Conclusión: el potencial real y la secuencia correcta

El potencial de NexusZT no está en “elegir la industria correcta”. Está en **construir la capa de producto que permite que cualquier industria use el mismo kernel sin forks**. El código actual ya tiene el 80% de lo difícil (criptografía, verificación, anclaje). Lo que falta es el 20% que convierte infraestructura en plataforma: **identidad multi‑tenant (F0), perfil como dato (F1), validación de payload (F2), portal del verificador (F3) y anclaje de producción (F4)**.

La secuencia correcta es:

**F0 → F1 → F2 → F3 → F4** (base vendible, multi‑industria real, con HACCP como primer vertical y AI Act como segundo).

**F5** amplía el segundo vertical y valida el mecanismo horizontal. **F6** lleva la verificación al campo. **F7** convierte la plataforma en negocio.

El error a evitar es **empezar por F5 o F6** (verticales grandes o móvil) antes de tener F0–F3. Sin tenancy, perfiles y portal del verificador, NexusZT sigue siendo un excelente sellador de un solo cliente. Con F0–F3, es una plataforma que puede atender a un restaurante, una startup de IA, una aseguradora y un inspector sanitario **desde la misma instancia**, con la misma UI compuesta y el mismo kernel sin cambios por industria.

Eso es lo que hace que el enfoque sea verdaderamente agnóstico: **no es que NexusZT “soporte” 20 industrias; es que la arquitectura hace que soportar una industria nueva sea un archivo TOML, no un fork de código.**

## NEXUSZT — DISEÑO PROFUNDO DE LA UI/UX COMO DASHBOARD DE WIDGETS
### Continente fijo para todas las industrias · Contenido declarado por perfil · Motor de layout tipo Grafana

---

### 1. Principio rector: el continente es uno, el contenido es dato

La UI de NexusZT no es “una app por industria”. Es **un shell fijo** (topbar, navegación, canvas de grid, panel de configuración, command palette, centro de notificaciones) sobre el que se montan **widgets seleccionables y reubicables**. Lo que cambia por perfil/industria no es el shell ni el motor de layout: es **qué widgets están disponibles, con qué configuración arrancan, con qué vocabulario se etiquetan y a qué datos se enlazan**.

Esto se formaliza con una regla dura, verificable en CI:

> **Regla C0 (continente invariante):** ningún archivo bajo `ui/shell/`, `ui/grid/`, `ui/layout/` o `ui/registry/` puede contener un identificador de industria, un `schemaId` de dominio, ni una etiqueta visible de negocio. El test de grep de F1 se amplía a estos directorios. Si aparece “haccp”, “ai-act”, “temperature”, “inspector” o similar fuera de `config/profiles/`, el build falla.

La consecuencia arquitectónica es que **la UI no sabe qué es HACCP ni qué es AI Act**. Solo sabe:

- qué widgets existen en el registro,
- cuáles habilita el perfil activo del tenant,
- cuáles permite el rol del usuario,
- qué layout por defecto declara el perfil,
- qué vocabulario sustituye las etiquetas,
- qué bindings de datos declara cada widget y qué endpoints genéricos los resuelven.

---

### 2. Arquitectura de la UI en cuatro capas

```
┌──────────────────────────────────────────────────────────────────────┐
│ CAPA 4 — WIDGETS (ui/widgets/<widget-id>/)                           │
│ Cada widget: manifest.json + index.js + config-schema + tests.       │
│ Recibe ctx {config, vocab, data, actions, perms, theme, telemetry}.  │
│ No hace fetch directo. No conoce la industria. Renderiza estados.    │
├──────────────────────────────────────────────────────────────────────┤
│ CAPA 3 — REGISTRO (ui/registry/)                                     │
│ Mapa cerrado widgetId → manifest. Valida 1:1:1 con capacidad,        │
│ componente y test. Falla el arranque si falta cualquiera.            │
├──────────────────────────────────────────────────────────────────────┤
│ CAPA 2 — MOTOR DE LAYOUT (ui/grid/ + ui/layout/)                     │
│ Grid 12 columnas, drag/resize, persistencia por usuario/rol/perfil,  │
│ locks, breakpoints, modos view/edit/kiosk. Resolución de layout.     │
├──────────────────────────────────────────────────────────────────────┤
│ CAPA 1 — SHELL (ui/shell/)                                           │
│ Topbar, nav, command palette, notificaciones, profile switcher,      │
│ error boundaries, router. Idéntico para todas las industrias.        │
└──────────────────────────────────────────────────────────────────────┘
```

#### 2.1 Shell (capa 1) — fijo, nunca cambia por industria

Contiene exclusivamente infraestructura de aplicación:

- **Topbar:** logo, nombre del tenant, selector de perfil activo (solo si el tenant tiene más de uno), indicador de estado de anclaje (`anchor_pending_total` como badge con texto, nunca solo color), menú de usuario (logout, idioma, tema claro/oscuro).
- **Nav lateral:** se construye desde `[ui] nav` del perfil, pero **los ítems son capacidades del enum**, no páginas de industria. Cada ítem es `{capability, labelKey}`; `labelKey` se resuelve con vocabulario.
- **Canvas de grid:** contenedor del motor de layout.
- **Panel de configuración de widget:** se abre al seleccionar un widget en modo edición.
- **Command palette:** búsqueda de acciones por capacidad (`seal`, `verify`, `export`), filtrada por permisos.
- **Centro de notificaciones:** errores de sync offline, alertas de anclaje, resultados de verificación asíncronos.
- **Error boundary por widget:** un widget que falla se muestra como tarjeta de error con `data-testid="widget-error-<id>"` y botón “reintentar”; el resto del dashboard sigue operativo.

El shell **no renderiza datos de dominio**. Todo dato de dominio vive en un widget.

#### 2.2 Motor de layout (capa 2) — el “Grafana” de NexusZT

**Grid:**

- 12 columnas lógicas, fila base de 8 px, altura de widget en unidades de fila (`h`), ancho en columnas (`w`), posición `(x, y)`.
- Breakpoints: `desktop ≥ 1200px` (12 col), `tablet 768–1199px` (6 col), `mobile < 768px` (1 col, apilado).
- El layout se guarda **por clase de breakpoint**. En desktop se guarda la posición exacta; en tablet/mobile se guarda solo el orden (el ancho es 100%).
- Drag & resize con Pointer Events; accesible por teclado: `Tab` enfoca widget, `Alt+←/→/↑/↓` mueve, `Alt+Shift+←/→` redimensiona, `Enter` abre config, `Esc` cancela. Anuncios ARIA (`aria-live`) de la nueva posición.
- Colisiones: al soltar, el motor reflowea hacia abajo (empuje), nunca solapa. Undo/redo de layout (pila de 20 pasos).

**Resolución de layout (orden de precedencia):**

1. **Layout de usuario** (`user_layout` en SQLite, por `user_id` + `profile_id` + breakpoint).
2. **Layout de rol** (`role_layout`, declarado por el admin del tenant para `Operator`/`Verifier`/`Auditor`).
3. **Layout de perfil** (`[ui.layout]` en el TOML del perfil, el default de fábrica).

Si un widget del layout de usuario ya no está en `capabilities` del perfil activo (por cambio de perfil o downgrade), se **oculta con aviso** (“widget no disponible en este perfil”) y no se borra la entrada; si el usuario vuelve al perfil, reaparece.

**Locks y gobierno:**

- El `Owner` puede marcar widgets como `locked` (posición fija, no removible) y `required` (no se puede quitar). Ejemplo: en HACCP, el widget `seal.form` puede ser `required` para `Operator`.
- El `Owner` puede declarar `allowed_widgets` por rol: subconjunto de `capabilities`. Un widget no permitido no aparece en la galería ni se puede añadir por API (el gateway valida el layout guardado contra `allowed_widgets`).
- El layout guardado se valida en servidor al guardar: `widgetId ∈ registry`, `widgetId ∈ capabilities`, `widgetId ∈ allowed_widgets[role]`, `config` válido contra `configSchema`. Un layout inválido se rechaza con `LAYOUT_INVALID` y código de campo.

**Modos:**

- `view`: solo lectura, widgets interactúan con sus acciones.
- `edit`: drag/resize/config; barra de herramientas con “Añadir widget”, “Restaurar layout del perfil”, “Guardar”, “Cancelar”.
- `kiosk`: pantalla completa sin shell, para el inspector en campo o para el preview del wizard. Solo widgets `required` y sin controles de edición.

**Persistencia y portabilidad:**

- `GET /v1/ui/layout?profile_id=&breakpoint=` → layout resuelto + fuente (`user|role|profile`).
- `PUT /v1/ui/layout` → guarda layout de usuario (validado).
- `POST /v1/ui/layout/reset` → vuelve al layout de rol/perfil.
- `GET /v1/ui/layout/export` / `PUT /v1/ui/layout/import` → JSON versionado (`layoutVersion: 1`), para clonar layouts entre usuarios del mismo tenant. El import valida contra capabilities y allowed_widgets.

#### 2.3 Registro (capa 3) — contrato 1:1:1 ampliado

El registro es un mapa **cerrado** `widgetId → manifest`. Se carga al arrancar y se valida contra el catálogo de capacidades. Reglas:

- Cada `widgetId` pertenece a **exactamente una** capacidad del enum cerrado.
- Cada capacidad tiene **al menos un** widget (puede tener varios: p. ej. `attestation.history` tiene `history.table` y `history.timeline`).
- Cada widget tiene **exactamente un** test de contrato (render en 4 estados) y **exactamente un** test de accesibilidad.
- El arranque falla si: falta manifest, falta componente, falta test (verificado por el runner de tests), o el manifest referencia una capacidad inexistente.

**Manifest de widget (JSON, validado con `deny_unknown_fields`):**

```json
{
  "id": "history.table",
  "capability": "attestation.history",
  "titleKey": "widget.history.title",
  "category": "data",
  "defaultSize": { "w": 8, "h": 6 },
  "minSize": { "w": 4, "h": 3 },
  "roles": ["Owner", "Operator", "Verifier", "Auditor"],
  "data": [
    {
      "source": "receipts.list",
      "params": { "schemaId": "$profile.primarySchema", "limit": 50 },
      "refresh": "on-action"
    }
  ],
  "actions": ["receipt.open", "bundle.export"],
  "configSchema": {
    "type": "object",
    "properties": {
      "columns": { "type": "array", "items": { "type": "string" } },
      "pageSize": { "type": "integer", "minimum": 10, "maximum": 200 }
    },
    "additionalProperties": false
  },
  "states": ["empty", "loading", "error", "data"],
  "telemetry": ["render_ms", "data_ms", "action_click"]
}
```

#### 2.4 Widgets (capa 4) — contrato de render

Todo widget exporta una función pura de estado:

```js
// ui/widgets/history.table/index.js
export const manifest = { /* ... */ };

export function render(ctx) {
  // ctx = {
  //   config,        // config validada contra configSchema
  //   vocab,         // función t(key) con sustitución de vocabulario
  //   data,          // { "receipts.list": { status, items, error } }
  //   actions,       // { "bundle.export": (payload) => Promise }
  //   perms,         // { canSeal, canExport, canAdmin, role }
  //   theme,         // tokens de diseño (color, spacing, typography)
  //   telemetry,     // { emit(event, payload) }
  //   navigate,      // (route, params) => void
  // }
  // Devuelve un nodo DOM construido SOLO con createElement/textContent.
}
```

Reglas duras del contrato:

1. **Sin fetch directo.** El widget declara `data[]` en el manifest; el shell resuelve y entrega `ctx.data`. Esto permite cache, cancelación, reintentos, offline y telemetría uniformes.
2. **Sin strings de industria.** Todo texto visible usa `vocab(key)` o `ctx.data` (que ya viene con vocabulario aplicado donde corresponda). El test de grep lo verifica.
3. **Sin HTML sinks.** Solo `createElement`/`textContent`; el test de HTML sinks existente se mantiene y se aplica a `ui/widgets/`.
4. **Cuatro estados obligatorios:** `empty` (mensaje explícito + acción sugerida), `loading` (skeleton con `aria-busy`), `error` (tipo de error + reintentar), `data`. Un widget sin los cuatro estados no pasa el test de contrato.
5. **Color siempre con texto.** Badges de estado llevan icono + etiqueta textual; nunca solo color.
6. **Acciones declaradas.** Un widget solo puede invocar acciones listadas en su `actions[]`; el shell rechaza las demás y registra `ACTION_NOT_DECLARED`.
7. **Cancelación.** Si el widget se desmonta durante una carga, el shell cancela la petición (`AbortController`); el widget no debe asumir que `data` llegará.
8. **Tamaño mínimo respetado.** El motor no permite redimensionar por debajo de `minSize`; el widget debe ser usable en `minSize` (test de render a tamaño mínimo).

---

### 3. Catálogo de widgets v1 (cerrado, ampliable solo con decisión de producto)

El catálogo se mantiene **pequeño a propósito** (~20–24 widgets atómicos). La variedad por industria sale de **configuración y composición**, no de widgets nuevos. Un widget nuevo solo se acepta si: (a) ninguna combinación de config de los existentes lo cubre, (b) tiene comprador identificado, (c) entra con manifest + test de contrato + test a11y.

| Categoría | Widget ID | Capacidad | Qué hace (genérico) | Config típica |
|---|---|---|---|---|
| **Acción** | `seal.form` | `attestation.seal` | Formulario generado desde un `schemaId` | `schemaId`, `submitLabelKey`, `showAdvanced` |
| **Acción** | `capture.quick` | `attestation.seal` | Acceso rápido al esquema primario del perfil | `schemaId` (default `$profile.primarySchema`) |
| **Acción** | `verify.upload` | `bundle.verify` | Subida de bundle + veredicto | `accept`, `maxSizeMb`, `showDetails` |
| **Acción** | `export.button` | `bundle.export` | Exportar bundle de un recibo o rango | `scope` (`receipt|range`), `redactPii` |
| **Datos** | `history.table` | `attestation.history` | Tabla paginada de recibos | `columns`, `pageSize`, `schemaFilter` |
| **Datos** | `history.timeline` | `attestation.history` | Línea de tiempo de recibos | `groupBy` (`day|schema`), `limit` |
| **Datos** | `kpi.counter` | `attestation.history` | Contador de atestaciones en ventana | `window` (`24h|7d|30d`), `schemaId` |
| **Datos** | `verify.result` | `bundle.verify` | Veredicto detallado de una verificación | `bundleHash` |
| **Datos** | `anchor.status` | `attestation.history` | Estado de anclaje del log (`tree_size`, pendientes, último checkpoint) | `logId` |
| **Datos** | `audit.export` | `audit.export` | Exportación con filtros para auditor | `from`, `to`, `schemaIds`, `format` |
| **Datos** | `chart.series` | `attestation.history` | Serie temporal agregada (genérica, sin dominio) | `metric`, `bucket`, `window` |
| **Estado** | `offline.queue` | `offline.capture` | Cola offline: pendientes, errores, reintentar | `showTamperErrors` |
| **Estado** | `sync.status` | `offline.capture` | Estado de sincronización | `compact` |
| **Estado** | `profile.summary` | `admin.profile` | Perfil activo, capacidades, vocabulario | `readonly` |
| **Admin** | `admin.users` | `admin.users` | Lista de usuarios, roles | `allowRoleChange` |
| **Admin** | `admin.profile` | `admin.profile` | Cambiar perfil del tenant (Owner) | — |
| **Admin** | `tenant.keys` | `admin.users` | `kid` + fingerprint de la clave del tenant | — |
| **Nav** | `nav.quick` | `ui.meta` | Accesos rápidos a capacidades habilitadas | `items` (capability ids) |
| **Info** | `info.claim` | `ui.meta` | Texto de claim exacto (“qué prueba y qué no”) | `claimKey` |
| **Info** | `help.panel` | `ui.meta` | Ayuda contextual del perfil | `topicKey` |

**Regla anti‑explosión:** ningún widget puede tener en su código una rama `if (profileId === ...)`. Si un widget necesita comportarse distinto, se parametriza por `config` o se crea otro widget del mismo capability. El test de grep prohíbe `profileId` en `ui/widgets/`.

**Widgets compuestos:** `capture.quick`, `verify.upload` y `export.button` pueden declarar `composite: true` y componerse de widgets atómicos internamente, pero hacia el motor se comportan como un widget único (un manifest, un tamaño, un test).

---

### 4. Modelo de datos y bindings declarativos

#### 4.1 Endpoints genéricos (no por industria)

El gateway expone endpoints **genéricos** que los widgets consumen vía `data.source`. No existe `/v1/haccp/temperatures`; existe `/v1/receipts` con filtros por `schemaId`, rango y estado. El `schemaId` es un parámetro, no una ruta.

| `data.source` | Endpoint | Params | Devuelve |
|---|---|---|---|
| `receipts.list` | `GET /v1/receipts` | `schemaId?`, `from?`, `to?`, `status?`, `limit`, `cursor` | `{items, nextCursor, total}` |
| `receipts.get` | `GET /v1/receipts/{id}` | — | recibo + metadatos de inclusión |
| `receipts.stats` | `GET /v1/receipts/stats` | `metric`, `window`, `schemaId?`, `bucket` | serie agregada |
| `verify.bundle` | `POST /v1/verify/bundle` | body: bundle | veredicto tipado |
| `anchor.status` | `GET /v1/anchor/status` | `logId?` | `{treeSize, pending, lastCheckpointAt}` |
| `offline.queue` | local IndexedDB + `GET /v1/sync/status` | — | cola + estado |
| `profile.active` | `GET /v1/profile` | — | perfil activo del tenant |
| `profile.catalog` | `GET /v1/profile/catalog` | — | todos los perfiles disponibles (wizard de registro) |
| `users.list` | `GET /admin/tenants/{id}/users` | — | usuarios + roles |
| `tenant.keys` | `GET /v1/tenant/keys` | — | `kid`, fingerprint |

#### 4.2 Resolución de bindings en el shell

1. El shell lee `manifest.data[]` de cada widget montado.
2. Sustituye variables `$profile.*` (p. ej. `$profile.primarySchema`) con valores del perfil activo.
3. Deduplica peticiones idénticas entre widgets (misma `source` + mismos `params` → una sola llamada, compartida).
4. Cache en memoria con TTL por `refresh`: `on-mount` (TTL 0), `on-action` (invalidar tras acción), `interval` (TTL configurable, mínimo 30 s).
5. Entrega `ctx.data[source] = {status, items, error}`; el widget solo pinta.
6. Si un widget declara una `source` desconocida, el arranque falla (`DATA_SOURCE_UNKNOWN`).

#### 4.3 Acciones declarativas

Las acciones son comandos genéricos que el shell ejecuta y notifica:

| Acción | Efecto | Permiso |
|---|---|---|
| `receipt.open` | Navega al detalle del recibo | `attestation.history` |
| `receipt.seal` | Envía payload a `POST /v1/acp/receipt` | `attestation.seal` |
| `bundle.export` | Genera y descarga bundle | `bundle.export` |
| `bundle.verify` | Ejecuta verificación | `bundle.verify` |
| `layout.edit` | Entra en modo edición | `admin.profile` o usuario |
| `profile.change` | Cambia perfil del tenant | `admin.profile` (Owner) |

Tras una acción, el shell invalida las `data.source` marcadas `refresh: "on-action"` en los widgets afectados. Esto evita que un widget tenga que “avisar” a otro: la invalidación es declarativa.

---

### 5. Configuración de widgets y panel de edición

- **Config schema:** JSON Schema subset (`type`, `properties`, `required`, `enum`, `minimum`, `maximum`, `additionalProperties: false`). Validado en cliente (al editar) y en servidor (al guardar layout).
- **Panel de configuración:** se abre al seleccionar un widget en modo `edit`. Renderiza un formulario **generado desde `configSchema`** (mismos tipos que el formulario de captura de F2: string, int, bool, enum, array de string). El panel es genérico: no conoce el widget, solo su schema.
- **Preview en vivo:** al cambiar un valor de config, el widget se re‑renderiza con la nueva config antes de guardar (debounce 300 ms). Si la config es inválida, el botón “Aplicar” se deshabilita y se muestra el error de campo.
- **Reset:** “Restaurar valores del perfil” devuelve la config declarada en el TOML del perfil para ese widget.

---

### 6. Vocabulario, tema y accesibilidad

#### 6.1 Vocabulario

- El perfil declara `[vocabulary]` como mapa `clave → texto`. El shell expone `vocab(key)`; si la clave no existe, se usa el texto por defecto en inglés (`locales/en.json`) y se registra `VOCAB_MISSING` en telemetría (no rompe la UI, pero el test de CI falla si hay claves usadas no declaradas).
- Las claves de vocabulario son **genéricas**: `receipt`, `verifier`, `seal.action`, `history.title`. Nunca `haccp.temperature.label`. El texto específico de un campo viene de `payload_schemas[].fields[].labelKey` y se resuelve igual.
- El test de grep prohíbe strings visibles en `ui/**` que no pasen por `vocab()`; se permite un allowlist de textos de sistema ( “Guardar”, “Cancelar”, “Reintentar” ) en `locales/en.json`.

#### 6.2 Tema

- Tokens de diseño fijos: color (primario, superficie, texto, borde, éxito, aviso, error), spacing (escala 4 px), tipografía (escala 1.25), radios, sombras. Definidos en `ui/theme/tokens.css` (variables CSS) y consumidos por todos los widgets.
- El perfil **no cambia tokens de layout ni de spacing**. Puede declarar opcionalmente `[ui.theme] accent = "#..."` para un color de acento; el shell lo aplica como variable `--accent`. El resto es idéntico.
- Tema claro/oscuro por preferencia de usuario, persistido en `user_prefs` (SQLite), no por perfil.

#### 6.3 Accesibilidad (criterios bloqueantes)

- Navegación completa por teclado en el grid (mover, redimensionar, abrir config, añadir widget).
- `aria-live="polite"` para anuncios de cambio de posición y de resultados de verificación.
- Contraste AA en tokens; badges de estado siempre con texto.
- Foco visible en todos los controles; `:focus-visible` con outline de 2 px.
- Test automatizado: axe-core sobre el shell + cada widget en sus 4 estados; 0 violaciones críticas.

---

### 7. Seguridad y permisos en la UI

- **Gate por capacidad:** un widget solo se monta si su `capability ∈ capabilities` del perfil activo y `role ∈ manifest.roles`. Si no, no aparece en la galería y un `PUT /v1/ui/layout` que lo incluya se rechaza (`WIDGET_NOT_ALLOWED`).
- **Gate por acción:** el shell comprueba `perms` antes de invocar una acción; el gateway vuelve a comprobar el rol (defensa en profundidad, matriz de F0).
- **PII:** el widget declara `piiFields` en el manifest si muestra campos que pueden ser PII; el shell aplica redacción por defecto (`***`) salvo que `perms.canViewPii` sea true. El exportador de bundle usa la misma declaración para redactar antes de compartir.
- **Sin HTML dinámico:** `createElement`/`textContent` obligatorio; CSP `script-src 'self'`; sin `eval`; sin `innerHTML`. Test de HTML sinks ampliado a `ui/widgets/`.
- **Layout como superficie de ataque:** el layout importado se valida en servidor (widgets, capabilities, allowed_widgets, config schema) antes de persistir; un layout con `config` que exceda límites (p. ej. `pageSize > 200`) se rechaza con `LAYOUT_INVALID`.

---

### 8. Flujos UX detallados

#### 8.1 Wizard de registro — Paso 4 con preview real del dashboard

El preview del Paso 4 **no es una maqueta**: es el layout por defecto del perfil renderizado en modo `kiosk` con datos vacíos (estados `empty` explícitos). El usuario ve exactamente lo que verá tras confirmar: widgets, vocabulario, orden. Si cambia de respuesta en el Paso 3, el preview se re‑renderiza con el perfil candidato. Esto elimina la ambigüedad de “¿qué estoy activando?” y es un criterio de salida de F1.

#### 8.2 Añadir widget

Botón “+” en modo `edit` → galería filtrada por `capabilities ∩ allowed_widgets[role]`, agrupada por categoría, con buscador por `titleKey`. Cada tarjeta muestra nombre, categoría y tamaño por defecto. Al seleccionar, el widget se inserta en la primera posición libre del grid y se abre su panel de config. Arrastrar desde la galería al grid también funciona (Pointer Events).

#### 8.3 Modo edición

Barra superior con: “Añadir widget”, “Restaurar layout del perfil”, “Guardar”, “Cancelar”, contador de cambios. Los widgets muestran asa de arrastre y esquina de resize; los `locked` muestran candado y no se mueven; los `required` muestran candado y no se quitan. Salir con cambios sin guardar pide confirmación.

#### 8.4 Kiosk del inspector (F3)

El `Verifier`/`Auditor` entra en modo kiosk: shell mínimo, solo `verify.upload` + `verify.result` + `info.claim`. Sin edición. En móvil, apilado a una columna. Es el flujo “el inspector verifica sin tocar la cuenta del productor”.

#### 8.5 Offline (F2)

`offline.queue` y `sync.status` son widgets de estado, no de acción. La captura offline ocurre en `seal.form`: al no haber red, el submit encola en IndexedDB y el widget muestra “En cola (se enviará al recuperar conexión)” con `data-testid="seal-queued"`. Al volver la red, el shell dispara la sincronización y los widgets de estado se actualizan por invalidación `on-action`.

---

### 9. Estructura del repo y cambios concretos

```
ui/
  shell/
    app-shell.js          # topbar, nav, router, error boundaries
    command-palette.js
    notifications.js
    profile-switcher.js
  grid/
    grid-engine.js        # layout, reflow, colisiones
    drag-resize.js        # pointer + keyboard
    breakpoints.js
  layout/
    resolver.js           # user > role > profile
    persistence.js        # GET/PUT /v1/ui/layout
    validator.js          # valida contra registry/capabilities/allowed
  registry/
    index.js              # mapa cerrado widgetId → manifest
    validate.js           # 1:1:1, capacidades, fuentes de datos
  widgets/
    seal.form/
    capture.quick/
    verify.upload/
    export.button/
    history.table/
    history.timeline/
    kpi.counter/
    verify.result/
    anchor.status/
    audit.export/
    chart.series/
    offline.queue/
    sync.status/
    profile.summary/
    admin.users/
    admin.profile/
    tenant.keys/
    nav.quick/
    info.claim/
    help.panel/
  theme/
    tokens.css
  locales/
    en.json
  tests/
    contract/             # render 4 estados por widget
    a11y/                 # axe por widget
    layout/               # resolución, locks, import/export
    grep/                 # strings de industria prohibidos
```

**Cambios en gateway:**

- `GET/PUT /v1/ui/layout`, `POST /v1/ui/layout/reset`, `GET/PUT /v1/ui/layout/export|import`.
- `GET /v1/profile` ampliado con `[ui.layout]` y `[ui.nav]`.
- Tabla SQLite `user_layouts(user_id, profile_id, breakpoint, layout_json, updated_at)` y `role_layouts(tenant_id, role, layout_json)`.
- Validación de layout en servidor contra registry (el registry se publica como JSON estático generado en build: `ui/registry.json`, consumido por gateway y por UI).

---

### 10. Estrategia de testing (0 ambigüedad)

| Test | Qué valida | Umbral |
|---|---|---|
| **Contrato de widget** | Render en `empty/loading/error/data` con `createElement` only | 100% de widgets × 4 estados |
| **Contrato 1:1:1** | Cada capacidad → ≥1 widget; cada widget → 1 capability; test presente | Falla el arranque si falta |
| **Grep de industria** | 0 strings de dominio en `ui/**` fuera de `locales/en.json` allowlist | 0 coincidencias |
| **Grep de profileId** | 0 ramas por `profileId` en `ui/widgets/**` | 0 coincidencias |
| **Layout resolver** | Precedencia user > role > profile; ocultar widget no disponible; lock/required | Matriz completa |
| **Layout validator** | Rechaza widget fuera de capability/allowed/config inválida | 1 test por código de error |
| **Drag/resize teclado** | Mover, redimensionar, cancelar, anuncio ARIA | E2E por teclado |
| **A11y** | axe-core en shell + cada widget × 4 estados | 0 críticas |
| **Snapshot legacy** | Sin perfil, layout por defecto = home actual | 1 snapshot idéntico |
| **Preview wizard** | Respuestas → perfil → layout preview renderizado | ≥ 8 combinaciones |
| **PII redaction** | Widget con `piiFields` redacta sin `canViewPii` | 1 test por widget PII |
| **Rendimiento** | Time‑to‑first‑render del home; render p95 por widget; data p95 | TFR < 1 s; render < 100 ms; data < 500 ms |

---

### 11. Rendimiento y presupuestos

- **Lazy load por widget:** cada widget es un módulo ES cargado bajo demanda (`import()`); el shell carga solo los widgets del layout activo.
- **Virtualización:** `history.table` y `history.timeline` virtualizan filas si `items > 100`.
- **Dedupe de datos:** el shell comparte peticiones idénticas entre widgets (misma source+params).
- **Presupuestos en CI:** TFR del home < 1 s en desktop; render p95 por widget < 100 ms; data p95 < 500 ms; guardar layout < 200 ms. Se miden en bench local con datos sintéticos de 10k recibos.

---

### 12. Migración desde la UI actual y modo legacy

1. **F1-M1 (etapa de migración, no sub-fase de producción):** crear shell + grid + registry + `history.table` y `seal.form` como primeros widgets; montar el home actual como **layout legacy** (`profile = null` → layout por defecto equivalente al actual). Snapshot de DOM idéntico es criterio de salida.
2. **F1-M2:** migrar cada sección actual a widget con su capability; eliminar el código de página antigua solo cuando el snapshot legacy pasa con el nuevo shell.
3. **F1-M3:** activar `haccp.toml` y `ai-act.toml` con `[ui.layout]` propio; el preview del wizard usa el layout real.
4. **Compatibilidad:** las rutas actuales se mantienen; el router del shell mapea rutas legacy a layouts con un solo widget a pantalla completa. El contrato de rutas y métricas existente no se rompe.

---

### 13. Integración con las fases F0–F7 (criterios actualizados)

- **F0:** sin cambios de UI de widgets; S1/S2/S7 se implementan como widgets de auth/admin dentro del shell mínimo. Criterio añadido: el shell arranca con registry vacío y muestra `empty` explícito (no pantalla en blanco).
- **F1:** se convierte en **“F1 — Perfil, registry y shell de widgets”**. Criterios añadidos: contrato 1:1:1 ampliado a widgets; grep de industria y de `profileId`; snapshot legacy; preview del wizard renderizado con layout real; resolver de layout con precedencia y locks; a11y 0 críticas.
- **F2:** `seal.form` generado desde `payload_schemas`; `offline.queue` y `sync.status`; property test de payloads; test de cola tamperizada.
- **F3:** `verify.upload`, `verify.result`, kiosk del verificador; equivalencia UI↔CLI por fixtures.
- **F4:** `anchor.status` con `anchor_pending_total`; alerta visible en centro de notificaciones.
- **F5:** `audit.export`, `info.claim`; paquete AI Act exportable; preview del claim exacto.
- **F6:** grid responsive móvil; kiosk en Android/PWA; virtualización a 1M.
- **F7:** `kpi.counter`, `chart.series`, dashboard comercial; contador auditable visible por tenant.

---

### 14. Riesgos y anti‑patrones específicos de este enfoque

| Anti‑patrón | Por qué es fatal | Regla que lo prohíbe |
|---|---|---|
| Widget por industria (“haccp.temperature.card”) | Explosión del catálogo y forks encubiertos | Un widget solo si es genérico y configurable; grep de industria |
| Layout hardcodeado en JS | La UI deja de ser dato | Layout solo desde perfil/rol/usuario; grep de layout en `ui/shell` |
| Fetch dentro del widget | Rompe cache, offline, telemetría y permisos | `data[]` declarativo; test que prohíbe `fetch(` en `ui/widgets/` |
| Widget que asume tamaño grande | Rompe en móvil y en `minSize` | Test de render a `minSize`; `minSize` obligatorio en manifest |
| Config sin schema | Layout inválido persistido | `configSchema` obligatorio; validación cliente+servidor |
| Texto visible sin `vocab()` | Vuelve el hardcode de industria | Grep + allowlist de `locales/en.json` |
| Widget que falla tumba el dashboard | Mala UX y pérdida de confianza | Error boundary por widget + botón reintentar |
| Demasiados widgets en el catálogo | El usuario no encuentra nada | Límite ~24 atómicos; galería con categorías y buscador |

---

### 15. Conclusión

El enfoque de dashboard de widgets es la forma más limpia de cumplir la promesa “agnóstico al nicho” sin caer en un producto para nadie. El **continente** (shell + grid + layout + registry + tema + accesibilidad) se construye una vez y es idéntico para HACCP, AI Act, cadena de frío, evidencia legal o cualquier vertical futuro. El **contenido** (qué widgets, con qué config, con qué vocabulario, con qué datos) es un TOML de perfil y un layout persistido por usuario/rol.

Con esto, añadir una industria nueva deja de ser un fork de UI y pasa a ser: un `config/profiles/<id>.toml` con `payload_schemas`, `vocabulary`, `capabilities` y `[ui.layout]`, más sus esquemas. Si el perfil solo usa widgets existentes, **cero cambios en `ui/`**. Si necesita un widget nuevo, es una decisión de producto explícita con manifest, contrato y test, no un parche.

La secuencia sigue siendo F0 → F1 → F2 → F3 → F4, pero F1 ahora tiene un alcance más preciso y verificable: **shell de widgets + registry 1:1:1 + motor de layout con precedencia y locks + preview real en el wizard + snapshot legacy idéntico + grep de industria y de `profileId` + a11y 0 críticas**. Ese es el criterio de salida que convierte a NexusZT en una plataforma multi‑industria real desde una sola UI.

## NEXUSZT — PROFUNDIZACIÓN EN LAS IMPLEMENTACIONES QUE MARCAN LA DIFERENCIA EN PRODUCCIÓN
### Fases y sub‑fases no tratadas en esta sesión · Anclaje F4–F7 · Criterios verificables

---

### 0. Por qué estas y no otras

Lo tratado hasta ahora (F0–F4, UI de widgets, perfiles, verificación, anclaje básico) construye **la plataforma que funciona**. Lo que falta es lo que separa “funciona en staging” de **“un regulador, un juez o una aseguradora lo aceptan en producción durante años”**. Las nueve implementaciones siguientes son las que, si se omiten, hacen que el producto parezca completo pero falle exactamente en el momento en que el cliente lo pone a prueba real.

| # | Sub‑fase | Anclaje | Qué desbloquea | Esfuerzo | Impacto si falta |
|---|---|---|---|---|---|
| 1 | **F4.5 — Red de witnesses, gossip y detección de split‑view** | F4 | “El operador no puede borrar” pasa de afirmación a prueba con N‑de‑M independientes | Medio | Crítico: un solo witness es un punto único de confianza |
| 2 | **F1.5 — PKI de tenants, descubrimiento de claves y recuperación de compromiso** | F1/F3 | Verificación cross‑tenant sin cuenta del productor, y qué significa VERIFIED tras rotación/revocación | Medio | Crítico: la verificación externa se rompe en el primer cambio de clave |
| 3 | **F2.5 — Procedencia de dispositivo, confianza de reloj y frontera del claim** | F2 | Distinguir “registrado por X en T” de “verdad física”; anti‑replay y orden causal | Medio‑alto | Crítico: el claim se vuelve indefendible ante fraude de sensor |
| 4 | **F4.6 — Validación a largo plazo (LTV) y preservación de evidencia** | F4/F5 | Que un bundle siga verificando en 10–20 años aunque caduquen TSA, certs y algoritmos | Medio | Alto: evidencia legal caduca |
| 5 | **F0.5 — Aislamiento criptográfico en reposo, crypto‑shredding, legal hold vs GDPR** | F0/F2 | Resolver inmutabilidad ↔ derecho de supresión sin romper el log | Medio | Alto: bloquea clientes europeos |
| 6 | **F6.5 — Migración post‑cuántica híbrida** | F6/F7 | Sobrevivir al calendario NIST/NSA sin rehacer el log | Medio | Alto: deuda criptográfica irreversible |
| 7 | **F3.5 — Suite de conformidad y determinismo de verificación cross‑impl** | F3/F6 | Que Rust, CLI, WASM, Swift y Android den el mismo veredicto bit a bit | Bajo‑medio | Alto: un veredicto divergente destruye la neutralidad |
| 8 | **F4.7 — Operación de producción: SLOs, DR, self‑attestation, supply chain** | F4+ | Que la propia plataforma sea auditable y recuperable | Medio | Alto: el primer incidente sin runbook es terminal |
| 9 | **F7.5 — Metering, entitlements, billing y reconciliación auditable** | F7 | Cobrar por atestación sin que la factura sea “confía en nuestro Excel” | Medio | Alto: el negocio no escala con confianza |
| 10 | **F7.6 — Sandbox, demo tenants y migración de registros legacy** | F7 | Acortar onboarding y vender sin tocar producción del cliente | Bajo | Medio: alarga el ciclo de venta |

---

### 1. F4.5 — Red de witnesses, gossip y detección de split‑view

#### 1.1 El problema real

El blueprint actual dice “witness compartido append‑only con retención WORM”. Eso **no es suficiente**. Un witness único operado por NexusZT (o por una sola cuenta cloud) es exactamente el punto único de confianza que el producto promete eliminar. Si el operador del witness colude con el operador del log, puede servir dos vistas distintas (split‑view) y nadie lo detecta. La promesa “el operador no puede borrar lo publicado” solo se sostiene si **varios operadores independientes cosignan los checkpoints** y los verificadores exigen N‑de‑M.

#### 1.2 Diseño

**Modelo de cosignatura (signed note / checkpoint cosigning):**

- Cada checkpoint publicado es un **note firmado** por el log (`log_signature`) y, opcionalmente, por witnesses (`witness_signatures[]`).
- Un witness es un servicio independiente que solo acepta `append` de checkpoints con `tree_size` creciente y **rechaza** cualquier checkpoint que no extienda la última vista que tiene. Devuelve su propia firma sobre el note.
- El `AnchorAggregator` recolecta firmas de witnesses y publica el checkpoint **cosignado** en el witness WORM (S3 object lock) y en un endpoint público `GET /v1/checkpoint/latest?log_id=`.
- **Política N‑de‑M por tenant:** el perfil/tenant declara `witness_policy = { n: 2, m: 3, operators: ["w1","w2","w3"] }`. Un bundle que no alcance N firmas de witnesses distintos se marca `WITNESS_QUORUM_NOT_MET` y el verificador puede rechazarlo si su `VerifyPolicy` lo exige.

**Gossip entre witnesses:**

- Los witnesses intercambian periódicamente `(tree_size, root)` con los demás (`gossip_interval`, default 60 s).
- Si un witness ve un checkpoint del log con `tree_size` menor o igual al que ya tiene pero `root` distinto → **split‑view detectado** → alerta `SPLIT_VIEW_DETECTED` con evidencia (ambos roots firmados) y congelación de aceptación de nuevos checkpoints hasta resolución.
- Si un witness ve un checkpoint con `tree_size` mayor pero que no incluye la consistency proof desde su vista → **fork detectado** → `CHAIN_FORK_DETECTED`.
- El gossip es **out‑of‑band** respecto al log: los witnesses no confían en el log para saber qué deben ver; se lo dicen entre ellos.

**Diversidad de operadores:**

- Regla de producto: los M witnesses deben ser **operadores distintos** (cuentas cloud distintas, o mejor, organizaciones distintas). El registro de witnesses (`config/witnesses.toml`) declara `operator_id`; el gateway rechaza una política N‑de‑M si dos witnesses comparten `operator_id`.
- Modo degradado: si caen witnesses y no se alcanza N, el log sigue sellando recibos (no se bloquea la captura), pero el checkpoint se marca `quorum_pending` y `anchor_pending_total` refleja el estado; el verificador ve `WITNESS_QUORUM_PENDING` (no `VERIFIED` pleno).

**Verificación:**

- `verify_receipt_strict` y `verify-bundle.sh` aceptan un flag `--require-witness n` y validan las firmas de witnesses contra una lista de claves públicas de witnesses (`witness_keys.json`, parte del bundle o del trust store del verificador).
- El veredicto distingue: `VERIFIED` (incluye quórum), `VERIFIED_WITHOUT_WITNESS` (firma y anclaje OK, sin quórum), `WITNESS_QUORUM_PENDING`, `SPLIT_VIEW_DETECTED`, `WITNESS_SIGNATURE_INVALID`.

#### 1.3 Cambios repo/API/UI

- Crate `nexus-witness` (o módulo en `nexus-acp`): servidor de witness con `POST /v1/witness/append`, `GET /v1/witness/latest`, gossip loop, almacenamiento append‑only.
- `nexus-gateway`: `GET/PUT /admin/tenants/{id}/witness-policy`; `GET /v1/checkpoint/latest`; métricas `witness_quorum_met`, `witness_gossip_lag_seconds`, `split_view_detected_total`.
- UI: widget `anchor.status` ampliado con `witness_quorum: 2/3` y texto explícito; widget `verify.result` muestra `VERIFIED_WITHOUT_WITNESS` con advertencia visible (no solo color).
- CLI: `verify-bundle.sh --require-witness 2 --witness-keys witness_keys.json`.

#### 1.4 Criterios de salida

- [ ] Dos witnesses en cuentas separadas (MinIO/S3) cosignan un checkpoint y el bundle verifica con `--require-witness 2`.
- [ ] Test de split‑view: un witness malicioso sirve un root distinto al de otro → `SPLIT_VIEW_DETECTED` en < 2 intervalos de gossip, con evidencia de ambos roots firmados.
- [ ] Test de fork: checkpoint que no extiende la vista previa → `CHAIN_FORK_DETECTED` y rechazo.
- [ ] Política N‑de‑M con dos witnesses del mismo `operator_id` → rechazo al guardar (`WITNESS_OPERATOR_DUPLICATE`).
- [ ] Con 1 de 3 witnesses caído, el quórum 2/3 se mantiene y el bundle verifica; con 2 caídos, `WITNESS_QUORUM_PENDING` y alerta.
- [ ] `verify-bundle.sh` y el portal UI dan el mismo veredicto para los 5 casos.

**KPIs:** 0 checkpoints publicados sin quórum cuando la política lo exige · detección de split‑view < 2 min · 100% de bundles con quórum verificables offline.

---

### 2. F1.5 — PKI de tenants, descubrimiento de claves y recuperación de compromiso

#### 2.1 El problema real

“El verificador nunca necesita secretos del productor” (B0.5) es cierto para **verificar**, pero el verificador **sí necesita la clave pública correcta del productor en el momento de la firma**. Hoy el blueprint dice “`kid` publicado, rotación con solapamiento” sin definir dónde se publica, cómo se descubre sin cuenta, y —lo más crítico— **qué significa `VERIFIED` cuando la clave fue revocada después de firmar**.

#### 2.2 Diseño

**Directorio de claves por tenant (público, sin auth):**

- `GET /.well-known/nexuszt/tenants/{tenant_id}/keys` → JWKS‑like: `[{kid, alg, public_key, status, valid_from, valid_to, revoked_at?}]`.
- El bundle incluye siempre el `tenant_id` y el `kid` usado; el verificador resuelve la clave desde el bundle (clave embebida) **o** desde el directorio (clave publicada). El bundle embebe la clave pública para verificación offline; el directorio sirve para validar que esa clave era la vigente en `valid_from..valid_to`.
- **Trust anchor del verificador:** el verificador confía en el directorio (HTTPS + pin opcional de fingerprint) o en una copia exportada (`tenant_keys.json`) incluida en el paquete de evidencia.

**Semántica de revocación (crítica y no tratada):**

- Una clave revocada **no invalida** los recibos firmados antes de `revoked_at`. El veredicto es `VERIFIED_AT_SIGNING_TIME` (válido) si `signed_at < revoked_at` y la firma verifica; `SIGNED_WITH_REVOKED_KEY` si `signed_at ≥ revoked_at` o si no hay evidencia de tiempo anterior a la revocación.
- Esto exige que **el tiempo de firma sea atestado** (token TSA o checkpoint con `tree_size` que incluya el recibo). Si no hay tiempo atestado, el veredicto es `TIME_UNATTESTED` y el verificador decide según su política.
- La revocación se publica en el directorio y en el witness (append‑only). No se borra la clave; se marca `revoked_at`.

**Compromiso de clave — runbook:**

1. Detección → `Owner` o alerta automática.
2. `POST /admin/tenants/{id}/keys/revoke` con `kid` y `reason`; se publica en directorio y witness.
3. Rotación inmediata: nueva clave, `kid` nuevo, solapamiento de 24 h para recibos en vuelo.
4. **Re‑anclaje:** los recibos firmados con la clave comprometida **no se re‑firman** (rompería la inmutabilidad); se emite un **recibo de compromiso** (`ReceiptKind::KeyCompromise`, kind propuesto 7: hoy el registro llega a 6 y añadir es un cambio de contrato permanente, nunca una renumeración) que declara el rango temporal afectado, y los verificadores aplican política: “recibos en `[compromised_from, revoked_at)` requieren corroboración adicional” (p. ej. quórum de witnesses o segunda firma de dispositivo).
5. Comunicación: el centro de notificaciones y el directorio exponen el estado.

**Custodia de claves:**

- v1: clave por tenant en KMS/HSM (interfaz `Signer` con backend `file` para dev y `kms`/`hsm` para prod). La clave privada nunca sale del KMS; el gateway pide firmas.
- v2: clave por dispositivo con `device.enroll` (ver F2.5).

#### 2.3 Cambios repo/API/UI

- `nexus-gateway/src/pki/`: directorio de claves, revocación, `ReceiptKind::KeyCompromise`.
- `GET /.well-known/nexuszt/tenants/{id}/keys` (público, cacheable, ETag).
- `POST /admin/tenants/{id}/keys/rotate`, `/revoke`.
- UI: widget `tenant.keys` muestra `kid`, estado, `valid_from/to`, `revoked_at`; widget `verify.result` muestra `VERIFIED_AT_SIGNING_TIME` / `TIME_UNATTESTED` / `SIGNED_WITH_REVOKED_KEY` con texto y enlace al directorio.
- `verify-bundle.sh --key-directory <url|file>`.

#### 2.4 Criterios de salida

- [ ] Un verificador sin cuenta resuelve la clave desde el bundle y valida contra el directorio; test de clave vigente, rotada y revocada.
- [ ] Recibo firmado antes de `revoked_at` con tiempo atestado → `VERIFIED_AT_SIGNING_TIME`; sin tiempo atestado → `TIME_UNATTESTED`.
- [ ] Recibo firmado después de `revoked_at` → `SIGNED_WITH_REVOKED_KEY`.
- [ ] Rotación con solapamiento: recibos en vuelo durante la ventana verifican con clave antigua o nueva según `kid`.
- [ ] Runbook de compromiso ejecutado en test: revocación publicada en directorio y witness en < 60 s; recibo de compromiso emitido.
- [ ] Clave privada nunca aparece en logs ni en respuestas (grep + test de KMS mock).

**KPIs:** 0 verificaciones que dependan de la cuenta del productor · descubrimiento de clave < 200 ms · revocación propagada < 60 s.

---

### 3. F2.5 — Procedencia de dispositivo, confianza de reloj y frontera del claim

#### 3.1 El problema real

NexusZT atestigua **que un registro fue hecho por alguien en un momento**, no **que el hecho sea verdad**. Un restaurante puede teclear `-18 °C` sin que el sensor lo haya medido. Un atacante puede reenviar un payload antiguo (replay) o falsificar el reloj. Si esto no se aborda, el claim comercial se vuelve indefendible ante una aseguradora o un juez, y viola B0.6 (no asumir claims regulados).

#### 3.2 Diseño

**Frontera del claim (explícita en API, UI y export):**

- Todo recibo declara `attestation_scope`:
  - `RECORDED_BY_SUBJECT` (el usuario declaró el dato),
  - `RECORDED_BY_DEVICE` (un dispositivo firmó el dato),
  - `CORROBORATED` (dispositivo + usuario + witness quórum),
  - `IMPORTED` (importado de un sistema previo: declara `source_time` y `imported_at`; el veredicto siempre muestra `IMPORTED_TIME_UNATTESTED` - lo usa F7.6).
- El export y la UI muestran el scope **siempre**; el claim textual (“qué prueba y qué no”) se genera desde el scope, no desde marketing. Esto cierra el riesgo de “claim regulatorio indebido”.

**Enrolamiento de dispositivo con atestación:**

- `device.enroll`: el dispositivo genera clave en TPM/secure element (Android Keystore, Secure Enclave, TPM 2.0) y presenta una **attestation** (certificado de clave + cadena a fabricante). El gateway valida la cadena contra raíces de confianza de fabricantes (`device_trust_roots.toml`) y emite un `device_id` vinculado a `tenant_id`.
- El `sensor_id` del payload se vincula al `device_id`; un payload con `sensor_id` no enrolado → `SENSOR_NOT_ENROLLED` (si el perfil lo exige).
- La clave de dispositivo firma el payload; el gateway re‑firma el recibo (doble firma: dispositivo + tenant) o solo valida la firma del dispositivo según `VerifyPolicy`.

**Confianza de reloj (no tratada antes):**

- El reloj del dispositivo **no es confiable**. El recibo lleva `client_time` (declarado) y `server_time` (asignado por gateway) y `monotonic_seq` por dispositivo.
- El gateway rechaza `client_time` con skew > `max_clock_skew` (default 5 min) salvo modo offline, donde se marca `TIME_CLIENT_ONLY` y se reconcilia con el `server_time` de sincronización; el veredicto muestra `TIME_CLIENT_ONLY` si no hay tiempo atestado.
- Anti‑replay: `(device_id, monotonic_seq)` único; un seq repetido o menor → `REPLAY_DETECTED`. La cola offline preserva orden causal (`seq` asignado en captura).
- Orden causal offline: la cola IndexedDB asigna `seq` creciente por dispositivo; al sincronizar, el servidor valida monotonicidad; si hay hueco, `SEQ_GAP_DETECTED` y el recibo se marca para revisión.

#### 3.3 Cambios repo/API/UI

- `nexus-gateway/src/device/`: enrolamiento, validación de attestation, `device_id`, `sensor_id` binding.
- Payload canónico ampliado con `attestation_scope`, `device_id?`, `client_time`, `server_time`, `monotonic_seq`.
- UI: `seal.form` muestra `attestation_scope` previsto antes de sellar; `verify.result` muestra scope + tiempos; `device.enroll` widget; `offline.queue` muestra `seq` y detecta huecos.
- Export: `info.claim` se genera desde `attestation_scope`; el paquete incluye la cadena de attestation del dispositivo.

#### 3.4 Criterios de salida

- [ ] Payload con `sensor_id` no enrolado en perfil que lo exige → `SENSOR_NOT_ENROLLED`.
- [ ] Attestation de dispositivo con cadena inválida → `DEVICE_ATTESTATION_INVALID`.
- [ ] Replay de `(device_id, monotonic_seq)` → `REPLAY_DETECTED`; hueco → `SEQ_GAP_DETECTED`.
- [ ] Skew > umbral online → rechazo `CLOCK_SKEW_EXCEEDED`; offline → `TIME_CLIENT_ONLY` visible en veredicto.
- [ ] El claim textual del export cambia según `attestation_scope` (test de 3 scopes).
- [ ] Test E2E: dispositivo enrolado (mock TPM) captura, sincroniza, verifica con scope `CORROBORATED`.

**KPIs:** 100% de recibos con `attestation_scope` explícito · 0 replays aceptados · 0 claims de “verdad física” en material generado.

---

### 4. F4.6 — Validación a largo plazo (LTV) y preservación de evidencia

#### 4.1 El problema real

Los tokens TSA caducan, los certificados caducan, los algoritmos se debilitan. Un bundle verificado hoy puede **no verificar en 2035** si el verificador no tiene la cadena de certificados archivada, el token TSA original, y un sello de tiempo de archivo posterior que demuestre que el token era válido cuando se emitió. Esto es exactamente lo que resuelve LTV en firma electrónica (PAdES‑LTV / CAdES‑LTV), y no está en el blueprint.

#### 4.2 Diseño

**Paquete de evidencia LTV:**

- El bundle incluye: recibo(s), prueba(s) de inclusión, checkpoint cosignado, token TSA original, **cadena de certificados completa del TSA**, **respuestas OCSP/CRL en el momento de la emisión** (snapshot), y **archive timestamp** (nuevo token TSA sobre el hash del paquete completo).
- **Re‑sellado periódico:** un job (`ltv_refresh`) re‑sella el paquete cada `ltv_interval` (default 12 meses) con un nuevo archive timestamp, formando una cadena de sellos. El verificador valida la cadena: cada sello demuestra que el anterior existía antes de su tiempo.
- **Agilidad de algoritmo/hash:** el formato de bundle declara `hash_alg` y `sig_alg`; el verificador acepta los algoritmos de una lista versionada (`VerifyPolicy.trusted_algs`). Cuando SHA‑256 o Ed25519 se deprecan, se añade SHA‑3/ML‑DSA y el re‑sellado migra. Los bundles antiguos siguen verificando con la política histórica (`verify_policy_version` embebida).

**Verificación histórica:**

- `verify-bundle.sh --as-of 2031-01-01` valida con la política vigente en esa fecha; el veredicto declara `POLICY_VERSION_USED`.
- Si un certificado estaba vigente en `genTime` pero caducó después, el veredicto es válido porque el archive timestamp demuestra que el token existía antes de la caducidad.

#### 4.3 Cambios repo/API/UI

- `nexus-acp`: `ArchiveTimestamp`, `LtvPackage`, `verify_with_ltv`.
- Job `ltv_refresh` en gateway (cron); métrica `ltv_refresh_failures_total`.
- UI: `verify.result` muestra `LTV: OK | EXPIRED_CHAIN | MISSING_ARCHIVE_TS`; `anchor.status` muestra último archive timestamp.
- Export AI Act/legal: paquete LTV + instrucciones autónomas (`openssl` + script).

#### 4.4 Criterios de salida

- [ ] Bundle con cadena de certificados caducada pero archive timestamp válido → `VERIFIED_LTV`.
- [ ] Bundle sin archive timestamp y con cadena caducada → `LTV_CHAIN_EXPIRED`.
- [ ] `--as-of` con política histórica da veredicto determinista (test con 2 versiones de política).
- [ ] Re‑sellado de un paquete 12 veces simuladas (tiempo acelerado) produce cadena verificable.
- [ ] Verificación offline con solo `openssl` + `sha256sum` + script incluido (sin repo) → OK.

**KPIs:** 100% de paquetes exportados con LTV completo · 0 verificaciones que dependan de un TSA online · re‑sellado con 0 fallos en 12 ciclos.

---

### 5. F0.5 — Aislamiento criptográfico en reposo, crypto‑shredding y legal hold vs GDPR

#### 5.1 El problema real

El payload es inmutable, pero puede contener PII. El derecho de supresión (GDPR Art. 17) choca con la inmutabilidad. La solución no es borrar el recibo (rompe el log): es **cifrar el payload con una clave por tenant/sujeto y destruir la clave** (crypto‑shredding), dejando el recibo y su prueba de inclusión intactos pero el payload ilegible. Además, un auditor puede necesitar **legal hold** que impida el shredding. Nada de esto está diseñado.

#### 5.2 Diseño

**Envelope encryption:**

- Clave maestra por tenant (KEK) en KMS; clave de datos (DEK) por tenant (o por sujeto si el perfil lo declara) cifra el payload antes de sellar; el recibo lleva `payload_ciphertext` + `dek_id` (no la DEK).
- El hash del payload canónico se calcula **sobre el plaintext** antes de cifrar y se incluye en el recibo; así la prueba de integridad sigue siendo verificable por quien tenga la DEK (el productor, el auditor autorizado).
- Verificación: el verificador sin DEK puede verificar firma, inclusión y tiempos, pero no leer el payload → veredicto `VERIFIED_PAYLOAD_ENCRYPTED`. Con DEK (vía bundle autorizado o redacción) → `VERIFIED_PAYLOAD_READABLE`.

**Crypto‑shredding como supresión:**

- `DELETE /v1/tenants/{id}/subjects/{subject_id}/payloads` destruye la DEK del sujeto (KMS `destroy`), dejando recibos y pruebas de inclusión. Se emite un **recibo de supresión** (`ReceiptKind::Erasure`, kind propuesto 8) que declara qué se destruyó y cuándo, sin revelar el contenido.
- El verificador ve `PAYLOAD_ERASED` (no error); la integridad del log permanece.

**Legal hold:**

- `POST /admin/tenants/{id}/legal-hold` con `subject_id`/rango bloquea el shredding (`LEGAL_HOLD_ACTIVE`); solo un rol `Auditor`/`Owner` con doble confirmación puede levantarlo, y el levantamiento queda en el log.

**Redacción verificable (selective disclosure):**

- Para compartir un bundle sin PII, el exportador genera un **bundle redactado** con las hojas PII sustituidas por su hash y una prueba de que el hash corresponde al campo original (Merkle de payload), de modo que el verificador confirma integridad sin ver el dato.

#### 5.3 Criterios de salida

- [ ] Payload cifrado en reposo; grep de plaintext PII en DB y en S3 = 0.
- [ ] Crypto‑shredding: tras destruir DEK, el recibo sigue verificando como `PAYLOAD_ERASED`; el contenido es irrecuperable (test con KMS mock).
- [ ] Legal hold bloquea shredding; levantamiento con doble confirmación queda registrado.
- [ ] Bundle redactado verifica integridad sin revelar PII (test de selective disclosure).
- [ ] `VERIFIED_PAYLOAD_ENCRYPTED` vs `VERIFIED_PAYLOAD_READABLE` según DEK disponible.

**KPIs:** 0 PII en claro en reposo · 100% de supresiones con recibo de erasure · 0 shreddings bajo legal hold.

---

### 6. F6.5 — Migración post‑cuántica híbrida

#### 6.1 El problema real

El blueprint menciona “migración a ML‑DSA vía `VerifyPolicy` (los slots ya existen)”, pero no define **cómo** se migra sin romper la verificación histórica ni el log. Un log firmado hoy con Ed25519 será verificable por un cuántico en 2035 si no hay plan. La migración debe ser **híbrida y por versión de recibo**, no un big‑bang.

#### 6.2 Diseño

- **Frontera de la firma PQ: el checkpoint, no cada recibo.** Un recibo individual NO lleva firma ML-DSA (52.7x de tamaño por firma): el recibo se prueba por inclusión en el Merkle y la firma PQ vive en el checkpoint (`CheckpointV2` con `SignatureSlot` por algoritmo, ya implementado en `nexus-acp::verify_policy`) y en los archive timestamps. Un recibo queda protegido post-cuánticamente si su checkpoint lo está.
- **Ventana de doble firma del checkpoint:** durante la transición cada checkpoint lleva slots Ed25519 y ML-DSA-65 (`DoubleSigner` del gateway); la `VerifyPolicy` del tenant fija `trusted_algs` y `min_signatures` (p. ej. `require_both` para alto valor). Fuera de ventana, solo ML-DSA.
- **Verificación histórica:** `VerifyPolicy` versionada; un checkpoint solo Ed25519 sigue verificando con la política histórica aunque el tenant ya esté en PQ. El veredicto declara `SIG_ALG_LEGACY`.
- **Test vectors** Ed25519+ML-DSA compartidos con F3.5.
- **Hash agility:** `hash_alg` declarado en el bundle/checkpoint; migración SHA-256 → SHA-3 con la misma ventana y política versionada.

#### 6.3 Criterios de salida

- [ ] Checkpoint híbrido verifica con `require_both` y con `require_any` según política.
- [ ] Checkpoint solo Ed25519 verifica tras la transición con `SIG_ALG_LEGACY`.
- [ ] Test vectors cross‑impl (Rust/CLI/WASM) para híbrido.
- [ ] Política de deprecación documentada con fechas y veredicto esperado por versión.

**KPIs:** 0 recibos históricos invalidados por la transición · 100% de nuevos recibos con firma PQ al final de la ventana.

---

### 7. F3.5 — Suite de conformidad y determinismo de verificación cross‑impl

#### 7.1 El problema real

Hoy hay Rust (`nexus-acp`), CLI (`verify-bundle.sh`), FFI C, Swift, MCP y (F3 v2) WASM. Si dos implementaciones dan veredictos distintos para el mismo bundle, **la neutralidad se cae**. No hay suite de conformidad ni spec versionada de verificación.

#### 7.2 Diseño

- **Spec de verificación versionada** (`docs/spec/verify-v1.md`) con el algoritmo paso a paso, códigos de error estables y orden de comprobaciones.
- **Test vectors** (`conformance/vectors/`): bundle + veredicto esperado + política, versionados. Cada vector cubre un código de error.
- **Runner de conformidad** (`conformance/run.sh`) que ejecuta cada implementación sobre cada vector y compara salida normalizada (JSON con `verdict`, `error_code`, `policy_version`).
- **CI matrix:** Rust, CLI, FFI (vía C harness), Swift (macOS runner), WASM (Node), Android (F6). Un vector que diverge bloquea el merge.
- **Compatibilidad hacia atrás:** la spec v1 no cambia; cambios → v2 con runner que acepta ambas.

#### 7.3 Criterios de salida

- [ ] ≥ 30 test vectors cubriendo todos los códigos de error de la tabla FFI.
- [ ] Matrix CI verde para Rust/CLI/FFI/Swift/WASM sobre todos los vectors.
- [ ] Cualquier divergencia produce fallo de CI con diff de veredicto.
- [ ] Spec v1 publicada y referenciada desde el portal del verificador.

**KPIs:** 100% de vectors con veredicto idéntico en todas las implementaciones · 0 divergencias en release.

---

### 8. F4.7 — Operación de producción: SLOs, DR, self‑attestation y supply chain

#### 8.1 Diseño (cuatro bloques)

**SLOs y error budgets:**

- SLOs por servicio: gateway disponibilidad 99.9%, sellado p99 < 500 ms, verificación p99 < 5 s, anclaje diario 100%, sync offline p99 < 60 s tras reconexión.
- Error budget consumido → congelación de features; alertas por burn rate (multi‑ventana).
- Runbooks por alerta en `ops/runbooks/`.

**DR y multi‑región:**

- RPO/RTO definidos por tenant (`data_residency` pinning EU/US). Réplica del log y del witness en región secundaria; restore test trimestral con verificación de `recover_chains_anchored` sobre la réplica.
- Backups cifrados con KEK separada; test de restore completo (no solo backup).

**Self‑attestation (neutralidad demostrable):**

- NexusZT publica **su propio log** de operaciones críticas (cambios de política, revocaciones, deploys, accesos de admin) con las mismas herramientas; cualquiera puede verificarlo. Es la prueba de que la plataforma no se auto‑exime.
- Widget `info.claim` enlaza al log público de la plataforma.

**Supply chain:**

- Builds reproducibles, SBOM por release, firmas de artefactos (Sigstore/cosign), SLSA nivel 2–3, `cargo deny` + auditoría de dependencias en CI, releases con provenance verificable.

#### 8.2 Criterios de salida

- [ ] SLOs definidos por servicio con dashboards y alertas de burn rate.
- [ ] Test de restore completo desde backup en región secundaria con verificación de cadena (trimestral, evidencia registrada).
- [ ] Log público de la plataforma verificable por CLI externo.
- [ ] SBOM + firma de release verificables; build reproducible (hash igual en dos runners).
- [ ] Runbook ejecutado en simulacro de incidente (TSA caída + witness caído) con tiempo de respuesta medido.

**KPIs:** 99.9% disponibilidad · RTO < 1 h · 100% releases con SBOM+firma · 0 incidentes sin runbook.

---

### 9. F7.5 — Metering, entitlements, billing y reconciliación auditable

#### 9.1 El problema real

“Facturación por atestación medida (contador auditable) y conciliada contra los recibos” se menciona, pero no hay arquitectura. Sin meter idempotente y reconciliación, la factura es “confía en nuestro Excel” — exactamente lo que el producto promete eliminar.

#### 9.2 Diseño

- **Usage ledger append‑only:** cada evento de uso (`seal`, `anchor`, `verify`, `export`) se escribe como entrada inmutable con `event_id`, `tenant_id`, `receipt_id?`, `ts`, `unit`, `qty`. Idempotente por `event_id` (reintentos no duplican).
- **Reconciliación:** job diario compara `usage_ledger` contra recibos sellados (`COUNT(receipts)` por tenant/día) y contra anclajes; divergencia → `BILLING_RECONCILIATION_MISMATCH` y alerta. El cliente puede exportar su ledger y verificarlo con las mismas herramientas.
- **Entitlements:** `tenant_plan` con cuotas (`max_seals_month`, `max_anchors_month`, `max_storage_gb`, `witness_quorum`). Enforcement en gateway con cache de entitlement (TTL 60 s) y rechazo `QUOTA_EXCEEDED` con detalle; degradación grácil (no bloquear lectura/verificación).
- **Facturación:** export CSV/JSON por periodo con `event_id` enlazables a recibos; conciliación auditable por el cliente.
- **Precio:** por atestación + anclaje incluido hasta umbral + premium de quórum; separar contadores (§6.4).

#### 9.3 Criterios de salida

- [ ] Reintento de evento de uso no duplica (idempotencia por `event_id`).
- [ ] Reconciliación diaria: 0 divergencias en 7 días de staging; divergencia inyectada dispara alerta.
- [ ] `QUOTA_EXCEEDED` con detalle y sin bloquear verificación/lectura.
- [ ] Export de factura enlaza cada línea a `receipt_id` y verifica con CLI.
- [ ] Contador separado de atestaciones vs anclajes.

**KPIs:** 0 discrepancias factura↔recibos · 100% de eventos idempotentes · enforcement < 5 ms p99.

---

### 10. F7.6 — Sandbox, demo tenants y migración de registros legacy

#### 10.1 Diseño

- **Sandbox aislado:** tenant `sandbox` con datos efímeros (TTL 7 días), sin coste, con perfiles activos y fixtures; útil para ventas e integradores. Nunca comparte witness ni TSA de producción (TSA mock).
- **Demo guiada:** `seed` por perfil que crea recibos de ejemplo y un bundle verificable; el prospecto verifica con el CLI en su máquina en < 5 min (time‑to‑verify).
- **Migración legacy:** importador que acepta CSV/ERP/paper escaneado y crea recibos con `attestation_scope = IMPORTED` y `source_time` declarado, **sin backdating engañoso**: el recibo declara `imported_at` y `source_time`, y el veredicto muestra `IMPORTED_TIME_UNATTESTED`. El claim nunca sugiere que el dato existía antes de la importación.

#### 10.2 Criterios de salida

- [ ] Sandbox con TTL y limpieza automática; 0 cruce con producción.
- [ ] Demo: prospecto verifica bundle en < 5 min sin repo.
- [ ] Import legacy: recibos `IMPORTED` verificables y claim correcto (test de no‑backdating).
- [ ] Onboarding completo registro→primera atestación verificada < 1 día (medido con 3 usuarios reales).

**KPIs:** time‑to‑verify demo < 5 min · 0 claims de backdating · onboarding < 1 día.

---

### 11. Secuencia recomendada y “mínimo bar de producción”

**Orden de ejecución revisado:**

```
F0 → F0.5 → F1 → F1.5 → F2 → F2.5 → F3 → F3.5 → F4 → F4.5 → F4.6 → F4.7 → F5 → F6 → F6.5 → F7 → F7.5 → F7.6
```

**Mínimo bar para decir “producción” (no negociable):**

1. F0.5 (PII/crypto‑shredding) — sin esto no hay cliente europeo.
2. F1.5 (PKI/revocación) — sin esto la verificación cross‑tenant se rompe en la primera rotación.
3. F2.5 (scope/reloj/dispositivo) — sin esto el claim es indefendible.
4. F3.5 (conformidad cross‑impl) — sin esto la neutralidad es fe.
5. F4.5 (witness N‑de‑M) — sin esto “no se puede borrar” es una sola firma.
6. F4.6 (LTV) — sin esto la evidencia caduca.
7. F4.7 (SLOs/DR/self‑attestation/supply chain) — sin esto el primer incidente es terminal.

**F6.5 (PQ), F7.5 (billing) y F7.6 (sandbox)** son necesarias para escalar negocio y sobrevivir al calendario criptográfico, pero pueden solaparse con F5–F6.

---

### 12. Conclusión

Las fases F0–F4 tratadas en esta sesión construyen **la plataforma multi‑industria que funciona**. Las nueve implementaciones de este documento construyen **la plataforma que se puede defender en producción durante años**. La diferencia no es cosmética: sin witness N‑de‑M no hay prueba de no borrado; sin PKI/revocación la verificación externa se rompe en la primera rotación; sin frontera del claim el producto promete lo que no puede probar; sin LTV la evidencia caduca; sin crypto‑shredding no hay GDPR; sin conformidad cross‑impl no hay neutralidad; sin self‑attestation no hay credibilidad; sin metering auditable no hay negocio de confianza.

El orden correcto es **endurecer el núcleo (F0.5–F4.7) antes de ampliar el catálogo de verticales (F5+)**. Un vertical nuevo sobre una base sin estos cimientos multiplica el riesgo en cada cliente; sobre una base endurecida, es un TOML y un layout.

---

Versión 2.0 - 2026-12-22. Documento operativo: fases, hitos, KPIs, criterios de salida y detalle UI/UX (UI de widgets, sub-fases de producción y anexos).
El Anexo A (al final) conserva el análisis de mercado original; el Anexo B integra la evaluación de las 20 ideas.

### B0. Principios rectores (no negociables)

1. **El kernel es agnóstico; la industria es DATO, no fork de código.** El kernel (`nexus-acp`: recibos, Merkle RFC 9162, Anchor, VerifyPolicy, verificación) no cambia por industria. Lo que cambia por industria es el `IndustryProfile`, el esquema del payload, el vocabulario y la composición de la UI.
2. **El eje del registro es `(industria, rol)`, no industria.** Un restaurante que registra, un inspector que verifica y una aseguradora que audita necesitan tres UIs distintas del mismo vertical.
3. **Ningún cambio de formato de recibo por industria.** El dominio viaja DENTRO del payload (`schemaId` + campos); el recibo v1.2 sigue siendo el mismo para todas.
4. **Canónico: enteros, strings, bool y null solamente.** Temperaturas en milésimas de grado, dinero en centavos, fechas RFC 3339. Un float es un rechazo tipado, nunca un redondeo silencioso.
5. **El verificador nunca necesita secretos del productor.** Toda evidencia se exporta como bundle verificable offline (CLI, FFI, o WASM) sin acceso a la cuenta del productor.
6. **Nunca asumir claims regulados.** NexusZT es infraestructura de evidencia: no es dispositivo médico (SaMD), no es organismo de certificación, no es notario. El decisor regulado es siempre el cliente.
7. **Toda capacidad nueva entra con el gate completo**: `xtask arch`, `cargo deny check bans sources licenses`, `clippy -D warnings`, `cargo test --workspace`, tests UI, docs-sync. Una dependencia nueva requiere aprobación explícita ANTES de agregarse.
8. **Contratos permanentes se piensan dos veces.** La tabla de códigos del FFI nunca se renumera; el enum de `ReceiptKind` es permanente. Preferir `schemaId` en el payload antes que un kind nuevo.

### B1. Línea base verificada (lo que ya existe y se reusa)

- **Atestación**: recibos v1.1/v1.2 firmados Ed25519, JSON canónico estricto (floats y claves duplicadas rechazados, profundidad máxima 128), Merkle log RFC 9162 con pruebas de inclusión y consistencia, recuperación de cadena con detección de truncado/reescritura contra checkpoint anclado (`recover_chains_anchored`).
- **Anclaje**: verificación RFC 3161 completa (firma CMS, cadena X.509, EKU timeStamping, validez a genTime, CRL/OCSP), transporte HTTP real, `TsaAnchor`, `FileCheckpointAnchor`, `AnchorAggregator` (dedupe por `(log_id, tree_size, root)`, rate limit, truncación rechazada, witness append-only), contador `anchor_pending_total`.
- **Verificación externa**: bundle autocontenido con prueba de inclusión verificable sin el resto de los recibos; ABI C con tabla de errores estable (`nexus-acp-ffi`); wrapper Swift; cliente MCP.
- **Servicio**: gateway axum (~40 rutas), métricas Prometheus, tracing OTLP opt-in (`NEXUS_ZT_OTLP_ENDPOINT`), hub ACP, cola de revisión humana, Control Center, sellado de atestaciones (`POST /v1/acp/receipt`, kinds 1-6).
- **Custodia y control**: policy gate de tool-calls, kill switch verificado formalmente, postura E/I/A/K, ledger de leases con fencing por generación, clave de firma por instalación.
- **Brechas conocidas (este blueprint las cierra)**: identidad y multi-tenancy (hoy UN token bearer compartido), perfiles de industria, esquemas de payload, portal del verificador, witness WORM, claves por tenant, Android/JNI.

### B2. Modelo de la plataforma

#### B2.1 Tenancy, identidad y roles

- Jerarquía: `Tenant (organización)` → `Users` (con rol por tenant) → `Devices` (opcional) → `Logs` (`log_id`, una por réplica/dispositivo) → `Checkpoints anclados`.
- Roles (enum cerrado v1): `Owner` (administra tenant, claves, facturación), `Operator` (captura y sella), `Verifier` (verifica bundles, solo lectura), `Auditor` (solo lectura + exportación, para regulador/inspector externo).
- Sesiones: tokens opacos aleatorios, almacenados hasheados (SHA-256) en SQLite; logout revoca; expiración por inactividad. Sin JWT (no hace falta dependencia).
- **Compatibilidad**: el token bearer actual sigue funcionando como tenant `default` con rol Owner (modo legacy), con los mismos tests que hoy.

#### B2.2 IndustryProfile (datos, no código)

Archivo TOML por industria en `config/profiles/<id>.toml`, validado con `deny_unknown_fields` y referencias cruzadas comprobadas al cargar:

```toml
id = "haccp"
version = 1
name = "HACCP / cocina profesional"

[vocabulary]                      # sustitución de etiquetas en la UI (default: inglés)
receipt   = "sanitary record"
verifier  = "health inspector"

[[questions]]                     # árbol de decisión del registro; las ramas eligen perfil y rol
id = "what"
text = "What do you record?"
choices = ["temperature", "cleaning", "traceability"]

[[questions]]
id = "who_verifies"
text = "Who verifies your records?"
choices = ["inspector", "internal_auditor", "customer"]

[capabilities]                    # enum CERRADO de capacidades de producto
items = ["attestation.seal", "attestation.history", "bundle.export", "bundle.verify", "offline.capture", "device.enroll"]

[ui]
home = ["capture.quick", "seal.form", "history.table", "verify.upload"]

[[payload_schemas]]
id = "haccp.temperature.v1"
kind_code = 2                     # Observation
fields = [
  { name = "milli_celsius", type = "int", required = true, unit = "mC" },
  { name = "sensor_id",     type = "string", required = true, max_len = 64 },
  { name = "lot",           type = "string", required = false, max_len = 64 },
  { name = "stage",         type = "enum", values = ["storage", "cooking", "chilling"] },
]

[[compliance_map]]
rule = "EU 852/2004 Annex II"
kind_code = 2
fields = ["milli_celsius", "stage"]
```

Reglas de validación del perfil: `id` único; toda capacidad listada debe existir en el enum cerrado; todo `ui.*` debe ser un componente del registry de la UI; todo `kind_code` debe existir en el registro de `ReceiptKind`; todo `schemaId` referenciado en `compliance_map` debe existir.

#### B2.3 Registro de esquemas de payload

- Validación en el gateway ANTES de sellar: `schemaId` obligatorio y existente en el perfil del tenant; campos tipados (`int | string | bool | enum`); longitud máxima de string; payload total ≤ 64 KB; sin campos desconocidos.
- Errores tipados con códigos estables (mismo principio que la tabla del FFI: nunca renumerar): `SCHEMA_UNKNOWN`, `SCHEMA_FIELD_MISSING`, `SCHEMA_FIELD_TYPE`, `SCHEMA_FIELD_UNKNOWN`, `SCHEMA_TOO_LARGE`, `NON_CANONICAL`.
- El kernel no valida el dominio: recibe el payload ya canónico. La validación de dominio es del gateway (capa de producto).

#### B2.4 Claves, confianza y anclaje

- Clave de firma por tenant (mínimo v1; por dispositivo en una versión posterior), `kid` publicado, rotación con solapamiento, migración a ML-DSA vía `VerifyPolicy` (los slots ya existen).
- Cada tenant tiene su política `VerifyPolicy` y su conjunto de raíces TSA de confianza.
- Anclaje: por tenant y por log, con el agregador como punto único de llamadas TSA (dedupe global por root), witness compartido append-only con retención WORM (pendiente: bucket con object lock en cuenta separada).

#### B2.5 UI compuesta por capacidades

- `ui/registry.js`: mapa `widgetId → manifest`. Contrato canónico (Parte UI §2.3): cada capacidad tiene al menos un widget; cada widget pertenece a exactamente una capacidad y tiene exactamente un test de contrato (4 estados) y uno de accesibilidad. La app falla al arrancar si falta un manifest, un componente o un test.
- El home se compone desde `[ui] home` del perfil; el vocabulario sustituye etiquetas; ningún texto de industria está hardcodeado en JS (test de grep lo prohíbe).
- Se mantienen los invariantes actuales de la UI: solo `createElement`/`textContent` (el test de HTML sinks sigue), estados vacíos explícitos, color siempre acompañado de texto, contrato de rutas y métricas extendido (nunca roto).

### B3. Fases, hitos y criterios de salida

Cada fase se considera **CERRADA solo cuando todos sus criterios de salida están marcados con evidencia registrada** (comando + resultado) en `odd/tasks/blueprint-execution.md`. Una fase no puede saltarse por tiempo ni por conveniencia.

> **Nota de coherencia:** los bloques F0-F7 de esta sección están superados por §5 (misma fuente, más detalle: UI por fase, KPIs y criterios extra) y por las sub-fases de la Parte "Profundización". Se conservan como referencia; ante cualquier diferencia manda §5.

#### F0 - Identidad y tenancy (hito: "un usuario de otro tenant no ve nada")

**Objetivo**: pasar de una instalación con token compartido a una plataforma multiusuario aislada.

**Alcance backend**
- `nexus-gateway/src/authn/`: tenants, users, memberships con rol, sesiones (hash en reposo), migraciones SQLite versionadas sobre `tenants.sqlite3` (rusqlite 0.31 existente).
- Middleware de auth extendido: token legacy → tenant `default`/Owner; sesión → tenant+rol del usuario.
- Rutas: `POST /v1/auth/register|login|logout`, `GET /v1/me`, `GET|POST /admin/tenants`, `/admin/tenants/{id}/users`, `PATCH /admin/tenants/{id}/users/{uid}` (rol).
- Rate limit de login (ventana fija en SQLite).
- Dependencia nueva propuesta (requiere aprobación): `argon2` para hashing de contraseñas.

**Cambios UI/UX**
- S1 Login: usuario/contraseña + opción "usar token heredado"; errores explícitos; estados vacío/cargando/error.
- S2 Wizard de registro (4 pasos): Paso 1 identidad (email+contraseña con medidor de fortaleza), Paso 2 organización (nombre), Paso 3 **preguntas clave** (las del perfil: qué registra, ante quién verifica; con preview del preset), Paso 4 confirmación con resumen del perfil y rol elegidos. En F0 solo Pasos 1-2; 3-4 se activan en F1.
- S7 Admin de tenant: lista de usuarios, cambio de rol, clave pública del tenant visible.

**Criterios de salida (mínimos para pasar a F1)**
- [ ] Matriz completa de rutas protegidas × usuario de otro tenant → 403/404 en el 100%; 0 fugas (test automatizado, no manual).
- [ ] Modo legacy: la suite existente pasa sin modificaciones.
- [ ] Token de sesión: hasheado en reposo (grep del plaintext en la DB = 0), revocado en logout, expira por inactividad (tests).
- [ ] Matriz ruta × rol (Verifier no escribe, Auditor solo lee) con 403 donde corresponda.
- [ ] Cada módulo de authn con tests de camino feliz y de error; p99 de login < 300 ms medido en bench local.
- [ ] Gate completo verde (arch, deny incl. la dependencia aprobada, clippy 0, workspace tests 0, UI tests 0, docs-sync 0/0).

**KPIs**: 0 fugas cross-tenant · 100% de rutas clasificadas por rol · p99 login < 300 ms · ≥ 12 tests nuevos de authn.

#### F1 - Perfil de industria y UI compuesta (hito: "HACCP se renderiza desde datos")

**Objetivo**: la industria como dato, la UI como composición.

**Alcance**
- `config/profiles/{haccp,ai-act}.toml` con el esquema de B2.2; loader y validador en `nexus-gateway/src/profile/`.
- `GET /v1/profile` (scoped al tenant) y `PUT /admin/tenants/{id}/profile`.
- UI: `ui/registry.js`, migración de cada sección actual a componente con id de capacidad, render del home desde el perfil, sustitución de vocabulario.
- Activación de los Pasos 3-4 del wizard de registro.

**Criterios de salida**
- [ ] Perfiles HACCP y AI Act cargan y renderizan el 100% de sus componentes listados.
- [ ] Test de contrato 1:1:1 (capacidad ↔ componente ↔ test) para el enum completo; la app falla si falta alguno.
- [ ] Cero strings de industria en `ui/*.js` (test de grep); todo texto viene de `/v1/profile`.
- [ ] Sin perfil (legacy), el home actual se renderiza idéntico (snapshot).
- [ ] Wizard: elegir respuestas produce exactamente el perfil y rol esperados (tabla caso → resultado).
- [ ] Capítulo nuevo en `book/` para la creación de perfiles; docs-sync 0/0; gate completo verde.

**KPIs**: 2 perfiles completos · 100% de componentes cubiertos por test · 0 strings hardcodeados · time-to-first-render del home < 1 s.

#### F2 - Atestación por dominio y captura offline (hito: "una cocina sin red registra y sincroniza")

**Objetivo**: payloads de dominio validados y captura offline-first.

**Alcance**
- Validación de esquemas en `POST /v1/acp/receipt` con los errores tipados de B2.3; esquemas HACCP y AI Act v1.
- UI S4 Captura: formulario generado desde el esquema (campos, unidades fijas, validación en vivo); S3 Home del productor; S5 Historial con filtros.
- PWA: service worker + cola local (IndexedDB) para captura offline; sincronización idempotente al recuperar red (MVP: se encola el payload y el servidor firma al sincronizar; v2: clave de dispositivo con `device.enroll`).

**Criterios de salida**
- [ ] Property test: todo payload aleatorio o cumple esquema+canónico o se rechaza con un error tipado (nunca pánico, nunca redondeo).
- [ ] Floats, campos desconocidos y > 64 KB rechazados con sus códigos (tests por cada código).
- [ ] Offline: con la red cortada la captura persiste; al volver, se sincroniza en orden, sin duplicados (idempotencia), y una línea tamperizada del queue produce error visible (test).
- [ ] El recibo sellado valida con `verify_receipt_strict` y aparece en el log con prueba de inclusión (test end-to-end).
- [ ] UI: cada campo del esquema HACCP se renderiza y valida (test por tipo de campo).

**KPIs**: 100% de atestaciones validadas antes de firmar · 0 pérdidas de captura offline en el test de corte de red · sync idempotente (2 intentos = 1 recibo).

#### F3 - Portal del verificador (hito: "el inspector verifica sin tocar la cuenta del productor")

**Objetivo**: el rol que da valor comercial a todo: verificar sin confiar.

**Alcance**
- S8 Portal del verificador (Verifier/Auditor): subir un bundle, obtener el veredicto legible con el mismo algoritmo que `verify-bundle.sh` (caminata RFC 9162 + chequeo de checkpoint + token TSA).
- MVP servidor: `POST /v1/verify/bundle` en el gateway (reusa la lógica del kernel). v2: verificación client-side en WASM (`nexus-acp` a wasm32) para confianza cero total.
- Historial de verificaciones por usuario.

**Criterios de salida**
- [ ] Equivalencia: para N fixtures (válido, recibo tamperizado, proof tamperizada, root tamperizada), el veredicto de la UI coincide exactamente con el del CLI (test de equivalencia).
- [ ] Un Verifier de otro tenant verifica un bundle del productor sin acceso a su cuenta (test de aislamiento).
- [ ] El Verifier no puede sellar ni escribir (matriz de roles).
- [ ] Resultado legible: cada fallo muestra el tipo (ChainFork con su mensaje, proof inválida, token inválido) y nunca un "error" genérico.
- [ ] Tiempo de verificación de un bundle típico < 5 s (server-side).

**KPIs**: 100% de equivalencia UI↔CLI · 0 dependencias de la cuenta del productor en el path de verificación · tiempo medio de verificación < 60 s para el usuario (incluida la subida).

#### F4 - Anclaje de producción (hito: "el operador no puede borrar lo publicado")

**Objetivo**: cerrar la última milla de prueba ante terceros.

**Alcance**
- Witness WORM según `docs/security/anchor-witness.md` (SigV4 sobre reqwest, object lock COMPLIANCE, retención por otra cuenta); MinIO con object lock para tests.
- Config `[acp.anchor]` completa en producción; presupuesto de TSA; alerta de `anchor_pending_total`.
- Checkpoint diario anclado por log activo.

**Criterios de salida**
- [ ] Test contra MinIO/S3 con object lock: el intento de borrado por el operador FALLA (retención activa) y el registro se recupera intacto.
- [ ] Con la TSA caída: `anchor_pending_total` incrementa y la alerta de test dispara; nunca un Ok silencioso (caos tests existentes extendidos).
- [ ] Costo por checkpoint medido y documentado (USD/checkpoint, proyección mensual por tenant).
- [ ] Checkpoint diario anclado durante 7 días consecutivos en el entorno de staging.

**KPIs**: 0 anclajes silenciosos · 100% de días con checkpoint anclado · alerta disparada en < 5 min.

#### F5 - Segundo vertical: AI Act (hito: "un paquete de evidencia verificable por un auditor externo")

**Objetivo**: validar el mecanismo con el vertical horizontal.

**Alcance**
- Perfil AI Act completo: registro de sistema de IA, captura de decisiones del modelo (el gateway de IA ya produce esas trazas), dataset/model cards atestadas.
- Exportador de evidencia AI Act: paquete con recibos + bundles + tabla de mapeo Art. 12/13/17 + instrucciones de verificación (reusa `make-bundle.sh`/`verify-bundle.sh`).
- Piloto con ≥ 1 organización real.

**Criterios de salida**
- [ ] Tabla de mapeo campo-a-campo: cada requisito mapeado (Art. 12 logging, Art. 13 transparencia, Art. 17 QMS) → kind de recibo → campo del payload.
- [ ] Un verificador externo valida el paquete con openssl + sha256sum SIN el repo (script de verificación autónomo incluido).
- [ ] Piloto: 1 organización real con ≥ 100 atestaciones verificadas.
- [ ] Documentación del claim exacto (qué prueba y qué NO prueba) revisada contra el principio B0.6.

**KPIs**: cobertura del mapeo 100% de los requisitos acordados · 1 piloto activo · 0 claims regulatorios indebidos en el material.

#### F6 - Movilidad y escala (hito: "el verificador usa el teléfono")

**Objetivo**: llevar la verificación donde sucede el trabajo.

**Alcance**
- Android JNI (crate `nexus-acp-ffi` módulo android o crate nueva `nexus-acp-ffi-jni`, depende de `jni` - aprobación requerida).
- PWA instalable (manifest + icons ya existen).
- Benchmarks a escala: `recover_chains_anchored` y verificación de inclusión con 1M de recibos; umbral en CI.
- Retención y exportación por tenant (retención configurable, export con filtros).

**Criterios de salida**
- [ ] Android: compila y pasa tests en CI (target aarch64-linux-android, check only).
- [ ] p99 de `recover_chains_anchored` con 1M de recibos < 3 s (bench reproducible, registrado en CI como umbral).
- [ ] Exportación de un tenant verifica con el bundle externo (test).
- [ ] Retención: un tenant con retención X no puede eliminar evidencia antes de X (test).

**KPIs**: Android en CI · p99 < 3 s a 1M · export verificado 100%.

#### F7 - SaaS, métricas y GTM (continuo desde F5)

**Objetivo**: de plataforma a negocio.

**Alcance**: medición de atestaciones por tenant, cuotas y facturación por atestación, dashboard comercial, onboarding guiado, SLA documentado.

**Criterios de salida (para "primer cliente pagando")**
- [ ] Facturación por atestación medida (contador auditable) y conciliada contra los recibos.
- [ ] Onboarding completo (registro → primera atestación verificada) en < 1 día.
- [ ] 3 tenants piloto, ≥ 1,000 atestaciones/mes agregadas, churn de pilotos < 10%/mes.

**KPIs de negocio**: 10 pilotos · 1,000 atestaciones/mes · onboarding < 1 día · 3 verticales con comprador identificado.

### B4. Matriz de validación (0 ambigüedad)

| Qué | Cómo se mide | Umbral |
|---|---|---|
| Aislamiento por tenant | Matriz rutas × tenants en tests | 0 fugas |
| Autorización por rol | Matriz ruta × rol | 100% clasificada |
| Validación de payload | Property test + un test por código de error | 0 pánicos, 0 floats |
| Canónico | `canonical_strict` round-trip | 100% |
| Cadena | `recover_chains_anchored` truncación/reescritura | ChainFork en ambos casos |
| Bundle externo | Verificación sin repo ni cuenta | VERIFIED / fallos por tipo |
| Anclaje | Borrado del operador | Falla siempre (object lock) |
| Anclajes silenciosos | `anchor_pending_total` | 0 |
| Rendimiento | Bench 1M recibos, p99 | < 3 s |
| Mutación (kernel) | `cargo mutants -p nexus-acp` nocturno | ≥ 97% caught |
| Calidad de código | Gate completo por fase | Todo verde |
| Producto | Atestaciones verificadas / verificadores únicos | Por fase (B3) |

### B5. Tablero de KPIs consolidado

- **Técnicos**: gate completo verde en cada PR · mutación del kernel ≥ 97% · p99 verificación 1M < 3 s · 0 fugas cross-tenant · 0 anclajes silenciosos · 100% de payloads validados.
- **Producto**: time-to-first-attestation < 15 min · time-to-verify < 60 s · % bundles verificados con éxito · verificadores únicos semanales.
- **Negocio**: pilotos firmados · atestaciones/mes · MRR (por atestación) · churn de pilotos · verticales con comprador.

### B6. Riesgos maestros y reglas de decisión

La matriz canónica es la de §7 («Matriz de riesgos actualizada»): incluye todas las filas de esta sección (fugas cross-tenant, claim regulatorio, coste TSA, witness sin object-lock, explosión de perfiles, neutralidad, dependencia nueva, GDPR) más el conflicto de interés productor/verificador y la UI hardcodeada.

### B7. Decisiones de dependencias pendientes de aprobación

1. **`argon2`** (F0): hashing de contraseñas. Sin alternativa razonable en el stack actual. Requiere aprobación + `cargo deny`.
2. **`jni`** (F6): puente Android. Solo si F6 se ejecuta.
3. **`nexus-acp-wasm`** (F3 v2): verificación client-side; sigue el precedente de `nexus-context-wasm` (crate nuevo delgadito, no toca el kernel).

Recursos pendientes (no son dependencias de Cargo, pero bloquean fases igual): bucket con object-lock en una cuenta cloud separada (F4; MinIO para tests) y backend KMS/HSM para custodia de claves (F1.5; v1 puede ser archivo cifrado en dev).

Ninguna se agrega sin aprobación explícita; todas pasan por el gate de dependencias.

### B8. Orden de ejecución y definición de "fase cerrada"

Orden: la secuencia canónica es la de la Parte "Profundización" §11: `F0 → F0.5 → F1 → F1.5 → F2 → F2.5 → F3 → F3.5 → F4 → F4.5 → F4.6 → F4.7 → F5 → F6 → F6.5 → F7 → F7.5 → F7.6` (F4 y F6 pueden solaparse con F5 si hay equipo; F7 arranca al completarse F5).

Una fase está cerrada si y solo si: (a) todos sus criterios de salida están marcados en `odd/tasks/blueprint-execution.md` con comando+resultado como evidencia; (b) el gate completo está verde en el PR de cierre; (c) los KPIs de la fase están medidos y registrados; (d) el PR de cierre está mergeado. Sin (a)-(d) la fase siguiente no arranca.

### B9. Plan de ejecución de las fases iniciales (F0 y F1)

#### B9.0 Precondiciones (antes de la primera línea de código)

1. **Aprobación de `argon2`** (B7) - bloqueante de F0. Propuesta: `argon2` con Argon2id, `m=19456 KiB, t=2, p=1` (guía OWASP), salt aleatorio de 16 B por usuario, hash codificado PHC en la DB.
2. Crear `odd/tasks/blueprint-execution.md` (una sección por fase, un checkbox por criterio, evidencia en línea: `comando → resultado`).
3. Baseline limpio: `cargo test --workspace --locked` y `node --test tests/ui` verdes ANTES de tocar nada; main en el último merge.
4. Una rama por unidad de trabajo (B9.1/B9.2) y un PR de cierre por fase (regla B8).
5. Decisiones de producto a cerrar el día 1 (una línea cada una): token de sesión via `Authorization: Bearer <sesión>` (mismo header que el token legacy, prefijo `nxs_` para distinguirlos) vs cookie httpOnly; ubicación de `tenants.sqlite3` (default: state dir de `nexus-acp` con override `[authn] database`); harness de DOM para tests de UI (hoy `tests/ui` corre en Node sin DOM: hace falta `jsdom` o equivalente como devDependency - decisión a reportar antes de agregarla).
6. Criterios adicionales de la Parte UI §13 que se incorporan a F0/F1: el shell arranca con registry vacío y muestra `empty` explícito (F0); grep de `profileId`, a11y 0 críticas y preview del wizard con layout real (F1).

#### B9.1 F0 - unidades entregables (en orden, cada una con su PR)

| Unidad | Archivos (nuevos o tocados) | Contenido | Criterio que satisface |
|---|---|---|---|
| **F0-U1** Esquema y migraciones | `crates/nexus-gateway/src/authn/{mod,store,migrations}.rs` | Tablas `tenants(id, name, created_at)`, `users(id, tenant_id, email, password_hash, role, created_at, disabled)`, `sessions(id, user_id, token_hash, created_at, last_seen_at, expires_at, revoked_at)`, `login_attempts(ip, email, window_start, count)`; migraciones versionadas por `PRAGMA user_version` sobre `tenants.sqlite3` (rusqlite 0.31 existente); índice único `(tenant_id, email)` | Base de F0 |
| **F0-U2** Contraseñas y sesiones | `authn/password.rs`, `authn/session.rs` | Argon2id (parámetros de B9.0) con test de vector fijo; token de sesión = 32 B aleatorios base64url con prefijo `nxs_`, guardado SOLO como SHA-256 hex; expiración por inactividad (default 24 h, configurable); revocación en logout | "Token de sesión hasheado en reposo… expira por inactividad" |
| **F0-U3** Rutas de auth | `routes/auth.rs`, `lib.rs` | `POST /v1/auth/register` (crea tenant + Owner), `POST /v1/auth/login` (rate limit por IP+email, ventana fija), `POST /v1/auth/logout`, `GET /v1/me`; errores tipados `INVALID_CREDENTIALS`, `RATE_LIMITED`, `SESSION_EXPIRED`; sin JWT | Frontend S1/S2 los usa |
| **F0-U4** Middleware y matriz de roles | `middleware_auth.rs`, `authn/context.rs` | `AuthContext { tenant_id, user_id, role }`; token legacy → tenant `default`/Owner (compatibilidad exacta); sesión → tenant+rol; tabla de política por ruta (qué roles permiten cada ruta) y enforcement 403; el test de contrato de rutas existente se extiende para exigir que TODA ruta esté clasificada | "Matriz completa de rutas × otro tenant → 0 fugas", "matriz ruta × rol" |
| **F0-U5** Admin de tenants | `routes/admin.rs` (extensión) | `GET|POST /admin/tenants`, `GET|POST /admin/tenants/{id}/users`, `PATCH /admin/tenants/{id}/users/{uid}` (rol); solo Owner; `GET /v1/tenant/keys` (kid + fingerprint) | S7 |
| **F0-U6** UI S1/S2/S7 | `ui/index.html`, `ui/app.js`, `ui/api.js` | Login con opción "usar token heredado"; wizard pasos 1-2 (medidor de fortaleza, nombre de tenant), pasos 3-4 deshabilitados "disponible en F1"; admin de usuarios/roles/clave pública para Owner | S1/S2/S7 con estados vacío/cargando/error |
| **F0-U7** Cierre de fase | `odd/tasks/blueprint-execution.md`, book | Bench de login (p99 < 300 ms); ≥ 12 tests de authn; gate completo; PR de cierre | Todos los criterios de F0 |

#### B9.2 F1 - unidades entregables

| Unidad | Archivos | Contenido | Criterio |
|---|---|---|---|
| **F1-V1** Perfil como dato | `config/profiles/{haccp,ai-act}.toml`, `crates/nexus-gateway/src/profile/{mod,schema,loader}.rs` | Tipos con `deny_unknown_fields`; validación de referencias cruzadas (capacidad ∈ enum, widget ∈ registry, kind_code ∈ ReceiptKind, schemaId ∈ payload_schemas); `GET /v1/profile`, `GET /v1/profile/catalog`, `PUT /admin/tenants/{id}/profile` (Owner) | Perfiles cargan; validación rechaza referencias rotas |
| **F1-V2** Registry de widgets | `ui/widgets/*/manifest.json`, `scripts/ui/build-registry.mjs`, `ui/registry.json` (generado, verificado en CI como `render-diagrams --check`) | Manifests validados (id único, capability existente, data.source existente, configSchema, states, roles); generación determinista del registry JSON consumido por gateway (`include_str!`) y UI | Contrato del registro (Parte UI §2.3) |
| **F1-V3** Shell + motor de layout | `ui/shell/*`, `ui/grid/*`, `ui/layout/*`, gateway `routes/ui_layout.rs` | Shell (topbar, nav por capacidades, command palette, notificaciones, error boundary por widget); grid 12 col con drag/resize pointer + teclado; resolver user > role > profile; `GET/PUT /v1/ui/layout`, `POST /reset`, `GET/PUT /export|import` con validación en servidor (`LAYOUT_INVALID`, `WIDGET_NOT_ALLOWED`); tablas `user_layouts`, `role_layouts` | Resolver con precedencia, locks/required, validator 1 test por código |
| **F1-V4** Migración M1 | extracción de secciones actuales de `ui/app.js` a `ui/widgets/seal.form` y `ui/widgets/history.table` | Montar el home actual como layout legacy (`profile = null`); snapshot de DOM idéntico contra el baseline de F0 | "Sin perfil, el home actual se renderiza idéntico" |
| **F1-V5** Migración M2/M3 | resto de widgets del catálogo v1, `config/profiles` activos | Migrar cada sección; activar perfiles; eliminar código de página vieja solo con el snapshot verde | 100% de componentes cubiertos |
| **F1-V6** Wizard 3-4 | `ui/app.js` (wizard) | Preguntas del catálogo, mapeo respuesta → perfil/rol (tabla ≥ 8 combinaciones incl. empates), preview en modo kiosk con el layout real, confirmación | "Elegir respuestas produce exactamente el perfil y rol esperados" |
| **F1-V7** Cierre de fase | tests `ui/tests/{contract,a11y,layout,grep}`, `book/src/` capítulo, gate | Tests de contrato por widget (4 estados), a11y (axe, 0 críticas), grep de industria y de `profileId`, TFR < 1 s medido, capítulo del book, PR de cierre | Todos los criterios de F1 |

#### B9.3 Protocolo de evidencia y medición

- Cada checkbox de F0/F1 se marca SOLO con una línea de evidencia: `criterio → comando → resultado` (p. ej. `matriz cross-tenant → cargo test -p nexus-gateway --test tenant_isolation → 0 fugas / 214 rutas`).
- Gate de cierre por fase (idéntico a B0.7): `xtask arch`, `cargo deny check bans sources licenses`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked`, `node --test tests/ui`, `bash scripts/docs/check-docs-sync.sh --all`.
- Mediciones puntuales: login p99 (bench local, ≥ 1.000 iteraciones); TFR del home (harness de navegador o jsdom, decisión B9.0.5); tamaño de `tenants.sqlite3` tras 1.000 sesiones (sanity).

#### B9.4 Riesgos de ejecución específicos de F0/F1

| Riesgo | Regla |
|---|---|
| Fijación de sesión / token en localStorage | Si se usa cookie: httpOnly + SameSite + CSRF token. Si header: nunca loguear el token; rotación en login |
| Migración de la DB sin backup | Migraciones idempotentes + test de migración desde la versión previa; la DB es reemplazable pero el log de recibos NO |
| `registry.json` desincronizado con manifiestos | Generación determinista + check en CI (precedente: render-diagrams --check) |
| Snapshot legacy imposible de comparar | Fijar el harness de DOM ANTES de M1 (B9.0.5); el snapshot es criterio bloqueante |
| El perfil HACCP exige un widget inexistente | El validador rechaza el perfil al cargar; ampliar el enum es decisión de producto |
| Authn mezclada con la lógica de negocio | `authn/` sin dependencias de `routes/`; el contexto entra por extensión de `AppState`/middleware |

#### B9.5 Qué NO hace F0/F1 (frontera explícita)

Nada de witness/WORM (F4), esquemas de payload de dominio y offline (F2), portal del verificador (F3), claves por dispositivo (F6), crypto-shredding/PII cifrada (F0.5), sub-fases de producción. F0/F1 construyen la base multi-tenant y la UI compuesta; el resto se apoya sobre ellas.

### Anexo B - Las 20 ideas: veredicto, fase y vertical

| # | Idea | Encaje | Veredicto | Fase/vertical |
|---|---|---|---|---|
| 1 | HACCP / cocinas | 5/5 | AHORA (primer vertical) | F2/F3 |
| 2 | AI Act / gobernanza IA | 5/5 | AHORA (horizontal) | F5 |
| 3 | Datasets/modelos MLOps | 5/5 | FÁCIL | F5 |
| 4 | Salud / CDS | 2/5 | NO SOLOS (claim médico) | Socio |
| 5 | Ensayos clínicos | 4/5 | SOCIO | Después |
| 6 | Finanzas / trading | 4/5 | DESPUÉS | Después |
| 7 | Cadena de frío | 4/5 | SOCIO hardware | Después |
| 8 | Custodia legal | 4/5 | SOCIO/DESPUÉS | Después |
| 9 | Carbono MRV | 4/5 | DESPUÉS | Después |
| 10 | Energía verde | 4/5 | DESPUÉS | Después |
| 11 | C2PA++ | 4/5 | FÁCIL (capa de anclaje) | Después |
| 12 | Credenciales verificables | 4/5 | DESPUÉS/SOCIO | Después |
| 13 | Gig / nóminas | 3/5 | DESPUÉS | Después |
| 14 | Vehicular / EDR | 3/5 | DESPUÉS | Después |
| 15 | IoT industrial | 4/5 | SOCIO hardware | Después |
| 16 | Vino / lujo | 3/5 | DESPUÉS | Después |
| 17 | Arte | 3/5 | DESPUÉS | Después |
| 18 | Periodismo | 4/5 | FÁCIL (piloto) | Después |
| 19 | E-sports | 2/5 | DESPUÉS | Después |
| 20 | Registros públicos | 3/5 | SOCIO/DESPUÉS | Después |

La evaluación completa de cada idea (comprador, quién verifica, esfuerzo, riesgos) está integrada en §2 y en el Anexo A.

---

## ANEXO A - Documento semilla (análisis de mercado original)

Buen ejercicio - NexusZT es infrastructure de ATTESTACIÓN genérica (recibos firmados, log Merkle append-only, prueba de inclusión, verificación de terceros, policy engine), así que cualquier dominio con **alto riesgo + incentivo a la manipulación + presión regulatoria** es un cliente potencial. Lista por franjas:

### Franja A - máxima sinergia con lo ya construido

1. **Cumplimiento HACCP / cocinas profesionales (B2B)** - el gemelo gastronómico de SAZN: app de restaurante que registra temperaturas de cámara/cocción, limpieza y trazabilidad con recibos firmados que una inspección sanitaria puede verificar en segundos. Reusa toda la pila safety + receipt. Mercado: obligatorio por ley en la UE/US.
2. **Gobernanza de IA / AI Act (UE)** - un cliente que produzca trazas verificables de decisiones de sistemas de alto riesgo (logging, record-keeping, transparencia del Art. 12/13). NexusZT sería el "notary" de decisiones de modelos. SAZN mismo es el primer caso; un SDK/exportador genérico sería producto horizontal.
3. **Atestación de datasets y modelos (MLOps)** - el corpus de SAZN es el ejemplo perfecto: un dataset firmado con manifiesto semver + hash + procedencia. Aplica a cualquier data provider que venda o publique datasets.

### Franja B - regulado, alto valor por registro

4. **Salud / soporte clínico** - trazas firmadas de cálculos de dosis y decisiones de CDS (clase de dispositivo regulada, 21 CFR Part 11). Recetas con vallas altas pero contratos enormes.
5. **Ensayos clínicos / pharma** - integridad de eSource y eCRF: cada captura firmada e inalterable (el estándar de la industria ya exige audit trails; nexus lo hace verificable por el auditor sin confiar).
6. Historically **finanzas / trading algorítmico** - atestación de las decisiones y órdenes de algoritmos para auditoría regulatoria (MiFID II, SOX). Alto willingness-to-pay.
7. **Cadena de frío / supply chain farmacéutica y alimentaria** - lecturas de sensores firmadas en origen, prueba de inclusión contra el log: "esta vacuna estuvo entre 2-8 °C y nadie tocó el registro". Se combina con serialización de producto.
8. **Cadena de custodia legal / e-discovery** - evidencia digital con hash firmado y registro inalterable: admisibilidad en juicio.

### Franja C - nichos emergentes con problemas reales

9. **MRV de créditos de carbono** - la procedencia de un crédito (medición, reporte, verificación) es hoy opaca y fraudulenta por diseño; atestaciones firmadas por sensor/auditor con inclusión Merkle es exactamente el problema.
10. **Certificados de energía verde / telemetría de contadores** - atestación de producción renovable para atributos de energía.
11. **Marca registrada de contenido / C2PA++** - procedencia firmada de imágenes y texto generado por IA (autenticidad, no detección).
12. **Credenciales verificables** (educación, licencias, edad) - espacio con players establecidos (W3C VC), pero NexusZT puede ser la capa de log/anclaje detrás.
13. **Evidencia de trabajo / gig y nóminas** - horas y entregas firmadas por ambas partes: disputas resueltas con prueba criptográfica.
14. **Vehicular / conducción autónoma** - cajas negras de decisiones con EDR firmado (la regulación ya exige registrar eventos; hacerlo verificable es el paso siguiente).
15. **Telemetría industrial / IoT** - sensores firmados con claves en TPM/secure element; auditoría de planta sin confiar en el PLC.

### Franja D - laterales al producto actual

16. **Vino, whisky y lujo** - certificados de procedencia antifalsificación.
17. **Arte y coleccionismo** - certificado de autenticidad con cadena de custodia.
18. **Periodismo** - evidencia de procedencia para piezas publicadas (verificación de terceros sin exponer la fuente).
19. **E-sports / juegos** - resultados y aleatoriedad "provably fair" atestados.
20. **Registros públicos / administración** - registros tamper-evident de decisiones administrativas (open government).

**Criterios para elegir el próximo cliente**: (a) ¿hay un incentivo real a manipular el registro? (b) ¿hay un tercero que necesita VERIFICAR sin confiar en el productor? (c) ¿existe presión regulatoria o contractual? (d) ¿lo puede construir un equipo chico reusando `sazn-receipt`/`sazn-nexus`?

Con esos criterios, mi ranking: **1 (HACCP) > 2 (AI Act) > 3 (datasets) > 9 (carbono) > 5 (ensayos clínicos)**. Los tres primeros reusan casi todo lo que ya existe y tienen comprador identificable; carbono es el de mayor necesidad de mercado pero más política y menos técnica.

1. Agroalimentario y HORECA

Variantes

- HACCP digital para cocinas (registros de temperatura, limpieza, trazabilidad lote→plato).
- Trazabilidad de origen: productor → distribuidor → restaurante → consumidor final (UE Reg. 178/2002 y 2019/515 ya la exigen; hoy se hace con papel y ERP sin firma verificable).
- Certificación de producto (denominaciones de origen, ecológico, halal/kosher) con verificación sin confiar en el certificador.
- Inspección sanitaria: el inspector verifica el log firmado del restaurante en minutos en vez de muestrear papel.

Competidores hoy: IBM Food Trust, TE-FOOD, AgriDigital, Trace One, Sourcemap, Trustwell, FreshByte, Sensitech (cadena de frío), Zebra/SAP (ERP con GS1 EPCIS). La mayoría son bases de datos privadas - el diferenciador de NexusZT es la VERIFICACIÓN por terceros sin confiar en el productor.

Lo necesitan sin saberlo: cooperativas pequeñas que exportan a la UE y descubren en una aduana que su trazabilidad es insuficiente; restaurantes que pierden una inspección por un registro mal llevado; aseguradoras gastronómicas que pagan fraudes de siniestros de comida.

2. Gobernanza de IA / AI Act

Variantes

- Trazas verificables de sistemas de alto riesgo (Art. 12 logging, Art. 13 transparencia, Art. 17 QMS).
- Dataset/model cards atestados (Art. 53 GPAI: resumen de datos de entrenamiento, política de copyright).
- Evaluaciones de conformidad con evidencia: un auditor tercero verifica el registro sin acceso a los pesos.
- Registro de incidentes de agentes autónomos (accountability).

Competidores: Credo AI, Holistic AI, IBM watsonx.governance, ModelOp, Fiddler, WhyLabs, Arthur. Todos son dashboards de políticas sobre datos propios - ninguno ofrece prueba criptográfica de que el registro no se manipuló. Ahí NexusZT es único.

Lo necesitan sin saberlo: toda startup de IA que venda a Europa de cara a las obligaciones de alto riesgo del **Anexo III (2 de diciembre de 2027)** y **Anexo I (2 de agosto de 2028)** del AI Act (con Art. 50 ya en vigor desde el 2 de agosto de 2026); publishers que entrenan modelos y no tienen prueba de procedencia del dataset; deployers de agentes que no pueden demostrar qué hizo el agente.

3. Economía de agentes (el nicho emergente más caliente)

Variantes

- Recibos firmados de acciones de agentes: pagos, compras, llamadas a APIs, decisiones.
- Mandatos: "este agente puede gastar ≤ X en nombre de Y hasta Z" con prueba verificable de que no se excedió.
- Disputas agente↔comerciante: quién hizo qué, cuándo, con qué autoridad.
- Interoperabilidad: un log neutral entre plataformas de agentes.

Competidores: Coinbase x402, Google AP2 (Agent Payments Protocol), Stripe ACP, Visa Intelligent Commerce, Mastercard Agent Pay, Skyfire. Todos definen MENSAJES de pago; ninguno define un LOG ANCLADO verificable por terceros - NexusZT puede ser el "notario" que complementa a cualquiera de ellos.

Lo necesitan sin saberlo: plataformas de agentes que no pueden probar ante un banco o un cliente qué hizo su agente; comerciantes que reciben órdenes de agentes y no tienen evidencia de mandato.

4. Salud y ciencias de la vida

Variantes: CDS con cálculo de dosis atestado; dispositivos médicos (registros de calibración y mantenimiento); ensayos clínicos (eSource/eCRF firmado, 21 CFR Part 11); farmacia (cadena de frío + serialización); telemedicina (consentimientos versionados); investigación académica reproducible (peer review con datos atestados).

Competidores: Veeva, Medable, TriNetX, Epic/Cerner (registros), Datasite; en timestamping qualified: D-Trust, Bundesdruckerei, DigiCert (eIDAS QTS). Los registros médicos son propietarios - la verificación externa es el hueco.

Lo necesitan sin saberlo: hospitales que deben demostrar integridad de historiales ante inspecciones; biobancos; revistas académicas que no pueden verificar la procedencia de un dataset de un paper.

5. Finanzas y seguros

Variantes: atestación de decisiones de trading algorítmico; auditoría continua (SOX/MiFID); evidencia de siniestros con cadena de custodia; scoring con evidencia (consumidor puede verificar qué datos entraron); AML/KYC: prueba de verificación sin exponer documentos (zero-knowledge-ish).

Competidores: Big 4 (auditoría manual), RegTechs, Chainalysis (blockchain analytics), Verisk (seguros). El ángulo: la auditoría hoy es muestreo humano; un log firmado auto-auditado la cambia.

Lo necesitan sin saberlo: aseguradoras con fraude de evidencia; bancos con reporting regulatorio que hoy es "confía en nuestro Excel".

6. Energía, carbono y clima

Variantes: certificados de energía verde (GO/REC con atribución verificable); MRV de créditos de carbono; telemetría de contadores firmada; reportes de emisiones (CSRD en la UE es obligatoria) con evidencia por activo; atribución de generación/consumo en PPA.

Competidores: Energy Web, Granular Energy, FlexiDAO, Verra/Gold Standard (registros opacos), Sylvera, Pachama (escándalos de verificación), Isometric, Watershed/Sweep (software de reporte). El problema actual: doble conteo y créditos fantasma - exactamente un problema de log append-only con inclusión.

Lo necesitan sin saberlo: empresas obligadas por CSRD que no pueden probar la cadena de sus datos de emisiones; productores de energía que venden atributos sin prueba.

7. Cadena de suministro y manufactura

Variantes: cadena de frío farmacéutica/alimentaria; minerales de conflicto (EU Conflict Minerals Reg); pasaporte digital de producto (ESPR - regulación europea de 2026+ obliga DPP en textiles/baterías); certificación de proveedores (ISO 27001/9001 con evidencia auto-auditada); mantenimiento de flotas (registros de aeronaves: FAA Part 43/MEL hoy en papel firmado).

Competidores: Minespider, Circularise, RMI, Tracr (De Beers), IBM Food Trust, SAP Business Network; DPP: Protokol, Circularise, Spherity.

Lo necesitan sin saberlo: PYMEs exportadoras que enfrentan el Digital Product Passport sin sistema; talleres aeronáuticos con registros de mantenimiento manuales.

8. Sector público, legal y evidencia

Variantes: registro tamper-evident de decisiones administrativas; cadena de custodia e-discovery; votación con auditoría de riesgo (RLA - risk-limiting audit); tierras y registros de propiedad; presupuestos participativos verificables.

Competidores: Relativity, Everlaw, OpenText (e-discovery sin prueba criptográfica); Guardtime KSI (Estonia - el único estado con esto en producción real); VotingWorks (auditorías locales). Guardtime es el competidor histórico a batir en este nicho.

Lo necesitan sin saberlo: tribunal con evidencia digital sin cadena de custodia formal; municipios que deben publicar actas verificables.

9. Media, arte y credenciales

Variantes: procedencia de contenido generado por IA (C2PA++), periodismo con verificación sin exponer fuentes, certificados de autenticidad de arte/vino/lujo, credenciales verificables (títulos, licencias, edad), museos y archivos digitales.

Competidores: C2PA/CAI (coalición Adobe-Microsoft-BBC), Truepic, Numbers Protocol, W3C VC ecosystem (Microsoft Entra Verified ID, Indicio), OpenTimestamps, DocuSeal/DocuSign (firma, no atestación).

Lo necesitan sin saberlo: galerías y casas de subastas (fraude de procedencia), universidades (diplomas falsificables), plataformas de contenido (etiquetar IA sin detección).

10. Verticales de menor volumen pero limpios

- Automotriz/drones: EDR firmado, logs de vuelo atestados.
- Gaming/e-sports: provably-fair atestado.
- Telecom: registros de llamadas con integridad.
- Educación: exámenes y credenciales.
- Química/farmacéutica I+D: cuadernos de laboratorio electrónicos firmados (ELN con 21 CFR Part 11).
- Notarías digitales: la notaría como servicio de atestación (competidor natural o cliente).
- Investigación de mercado: paneles con datos atestados.

Meta-observación estratégica

Lo que NexusZT tiene y casi nadie combina: append-only + firmado + prueba de inclusión + verificación neutral de terceros sin acceso a secretos. Los competidores caen en tres grupos:

1. Bases de datos privadas de "trazabilidad" (IBM Food Trust, Veeva, Credo AI, Relativity): confías en el operador - NexusZT hace la propiedad del log verificable.
2. Estándares de mensajes de agentes/pagos (x402, AP2, ACP, C2PA): definen el formato del recibo, no el anclaje - NexusZT puede ser su capa de anclaje neutral.
3. Blockchains públicas (Energy Web, retail supply chains): resuelven la inmutabilidad pero pagan throughput, coste y volatilidad; NexusZT ofrece el mismo "no se puede reescribir" sin la cadena.

El nicho donde el cliente NECESITA esto sin saberlo hoy: cualquiera que deba demostrar algo ante un regulador, un juez o un cliente sin que el que lo demostró controle la evidencia. Eso es un patrón que atraviesa comida, salud, finanzas, energía y agentes - y es exactamente la tesis de SAZN: no "confía en nosotros", sino "verificalo vos".

Voy a revisar qué soporte MCP tiene ya el repositorio y cómo está el protocolo hoy, para evaluarlo sobre datos.

Tiene potencial alto, pero **no como un servidor por cada industria y rol**. Con 23 sectores y 4 roles serían hasta 92 variantes que mantener. Recomiendo un solo servidor en Rust que genere sus herramientas según el perfil, el rol y los permisos del cliente.

## De dónde partes

Tu `/v1/mcp` está escrito a mano, anuncia el protocolo `2025-03-26` y ofrece tres herramientas internas (compresión, lista de agentes y estado del gateway). Ninguna registra ni verifica evidencia, y cae dentro del problema de acceso que encontré: cualquier sesión de tenant puede llamarlo.

La revisión estable actual de MCP es la 2026-07-28, que elimina las sesiones del protocolo. El SDK oficial de Rust, `rmcp`, ya la implementa. Migraría a él en lugar de ampliar el código actual (es una dependencia nueva que tendrías que aprobar).

## Dónde está el valor

| Opción | Qué es | Potencial | Cuándo |
|---|---|---|---|
| **Verificador MCP** | Cualquier asistente comprueba un bundle | Alto, riesgo bajo | Junto con el verificador público |
| **Registro MCP** | Los agentes sellan decisiones y consultan historial | Alto | Con el registro real (F2) |
| **Proxy con recibos** | NexusZT se interpone ante servidores MCP de terceros, aplica política y sella cada llamada | **El más alto** | Pilotos de agentes |
| Conectores sectoriales | Sensores, ERP, trazabilidad | Medio, caro | Solo con cliente que pague |
| Un servidor por industria | Mismo núcleo repetido | Bajo | No lo haría |

El proxy es lo más diferencial porque sirve a cualquier sector sin programar contenido sectorial y aprovecha tu control de políticas. Tu proxy ACP ya arranca servidores MCP, pero no he comprobado que sus llamadas pasen por la política ni que generen recibos.

## Cómo especializar sin multiplicar código

- **Herramientas por forma de trabajo:** `record_create`, `record_search`, `bundle_export` y `bundle_verify` son comunes. `custody_transfer` o `file_attest` se añaden según el arquetipo.
- **Industria como datos:** los esquemas, el vocabulario y las reglas salen del paquete de perfil. Las habilidades sectoriales encajan en la extensión Skills, que todavía está en beta.
- **Rol como permiso:** un auditor no ve herramientas de escritura, y el servidor vuelve a comprobarlo en cada llamada.
- **Un punto de acceso por espacio de trabajo:** `/mcp/{workspace}`, para que el agente reciba pocas herramientas y nunca mezcle clientes.
- **Interfaz dentro del asistente:** MCP Apps, ya estable, permite mostrar el veredicto o un formulario en los clientes compatibles.

## Lo que puede salir mal

- **Un sello no convierte en verdad lo que dice un agente.** Esos registros deben marcarse como `RECORDED_BY_AGENT`.
- **La aprobación humana no debe darse por probada porque el agente la comunique.** Para acciones de riesgo, la persona aprueba en NexusZT con su propia sesión.
- **Inyección de instrucciones:** el historial devuelve textos escritos por terceros y el agente podría obedecerlos.
- **No sustituye a la UI.** El personal de una cocina usará una pantalla, no un agente.

## Plan propuesto

| Paso | Entrega | Criterio para avanzar |
|---|---|---|
| M0 | Cerrar el acceso a `/v1/mcp` (dentro de R0) | 0 llamadas sin permiso |
| M1 | `nexus-mcp` con `rmcp` y verificación | Mismo veredicto que la CLI en todos los casos; probado en 2 clientes MCP |
| M2 | Registro e historial con permisos | 0 cruces entre tenants; reintentos sin duplicados |
| M3 | Proxy con recibos | 100 % de llamadas permitidas y denegadas con recibo; sobrecarga p95 < 50 ms (objetivo inicial) |
| M4 | Paquetes sectoriales | Un sector nuevo sin cambiar código |

**Antes de M3** validaría la demanda: 3 equipos que operen agentes dispuestos a poner el proxy en su flujo. Si no aparecen, me quedaría en M1 y M2 como vía de integración.

Si te convence, lo incorporo al BLUEPRINT como una línea de trabajo MCP con sus fases y KPIs.