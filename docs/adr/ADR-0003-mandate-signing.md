# ADR-0003: Firma de mandatos — WebAuthn del originador → DoubleSigner → evidencia

- Estado: Propuesto [D] · Fecha: 2027-01-02 · Depende: ADR-0001, ADR-0002
- Crate: nx-mandate (núcleo puro) + nexus-mandate-sign (bin HTTP)

## Contexto
NIST tenet 6 exige mandatos FIRMADOS por el originador; tenet 5 exige escalada
con contexto y diseño contra fatiga de consentimiento; tenet 10 exige evidencia
inmutable custodiada independientemente. A0 verifica mandatos pero nadie los
emite. El humano es el cuello de botella: debe legislar ex-ante, no ejecutar.

## Decisión
### D1 · Doble prueba, roles distintos
- WebAuthn assertion (ES256/EdDSA del autenticador): prueba de PRESENCIA +
  INTENTO del humano. NO firma el mandato directamente.
- DoubleSigner del servicio (Ed25519 + ML-DSA-65, envelope v2 de ADR-0002):
  firma los bytes canónicos del mandato. Es la firma que A0 verifica.
- El vínculo es el CHALLENGE: `challenge = H(domain‖rp_id‖nonce‖expires‖mandate_bytes)`.
  Sin ese binding, la prueba humana sería reutilizable para cualquier mandato.

### D2 · Separación de planos (3 invariantes estructurales)
| Gate | Invariante |
|------|-----------|
| G9  | `deps(nx-effects) ∌ nx-mandate` — **el ejecutor no puede acuñar autoridad** |
| G10 | nx-mandate no contiene ejecución de efectos (`EffectTarget`, `fn execute(`) |
| G11 | nx-mandate core no contiene cripto WebAuthn (va por puerto `AssertionCrypto`) |

### D3 · Emisión en dos fases con pre-commit en el log
1. seal `mandate_authorized` (contiene mandate_hash) — fsync
2. DoubleSigner.sign
3. seal `mandate_created` (contiene sig_hash + human_proof) — fsync
Si (1) falla ⇒ NUNCA se produce firma. Si (3) falla ⇒ existe firma pero el
registro derivado del log NO la marca ACTIVE ⇒ A0 la rechaza (GAP-1).

### D4 · GAP-1 detectado y corregido
A0 (entregable anterior) verificaba firma + deadline pero NO revocación.
Corrección aditiva: puerto `MandateRegistry` con `Active|Revoked|Unknown`;
**Unknown ⇒ DENY**. Implementación de referencia = proyección del journal
(mismo patrón que `Ledger::replay`), sin nueva fuente de verdad.

### D5 · Irreversible requiere cuórum humano
`irreversible_preapproved = true` solo se acepta con referencia a una ceremonia
ADR-0001 cerrada con ≥2 originadores humanos DISTINTOS. Un humano no puede
pre-aprobar solo lo irreversible. [D] política, calibrable.

### D6 · Anti rubber-stamp (Art. 14(4) AI Act)
- `shown_context_hash`: hash del diff/consecuencias efectivamente mostrados.
- `min_decision_ms` para alta consecuencia (heurística, NO prueba de lectura).
- Presupuesto de atención por originador; al agotarse ⇒ denegar ceremonia,
  JAMÁS auto-aprobar.
- Challenge de un solo uso: se consume en CADA intento, exitoso o no.

## Alternativas rechazadas
1. Que el humano firme el mandato con su clave P-256 y A0 verifique WebAuthn:
   A0 tendría que parsear clientDataJSON/authenticatorData → núcleo no auditable.
2. Que el servicio firme sin prueba humana: viola tenet 6, no hay no-repudio.
3. Mandatos sin binding de challenge: prueba humana reutilizable = fail-open.

## Gates M1..M16 (bloquean release) — ver tests
## Preguntas abiertas [H]
- attestation allowlist de AAGUID para enterprise: ¿política o config?
- signCount=0 en ambos lados (autenticadores sin contador): se acepta y marca;
  ¿exigir contador para alta consecuencia?
- rotación de credenciales del originador: solapamiento y receipts.
