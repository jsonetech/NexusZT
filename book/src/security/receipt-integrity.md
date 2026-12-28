# Receipt Integrity

## Evidence Chain

Receipts are hash-chained per session:
* `seq` — monotonically increasing sequence number
* `prevHash` — hash of the previous receipt (GENESIS for first)
* `payload_sha256` — SHA-256 of receipt payload
* Ed25519 signature over canonical bytes

Verified on startup via `recover_chains()`. Restored via `load_last_chains()`.

## Canonical Serialization

All receipts use `canonical_strict`:
* Duplicate key rejection
* Float rejection at any depth
* Control character rejection
* Domain separation (v1.1 / v1.2)

## Signature Verification

* `verify_receipt_strict` — full signature verification
* `verify_receipt_trusted` — closes self-signed gap
* Empty signatures rejected; forged signatures rejected

## Predecessor Ref (G2)

`PredecessorRef { sessionId, lastSeq, terminalHash }`:
* Produced on respawn/restore from recovered chain state
* Validated by `validate_restore_predecessors` before chain continuation
* Missing/mismatch/stray → `ChainFork` error, fail closed

## Session Close + Anchor (G3)

* `SessionEnd` receipt with `anchor: Option<String>`
* Anchor from `anchor_with_failover` (TSA RFC3161 / Merkle)
* `Pending` when all providers fail (never unsigned local clock)
* Truncate/replay after close detected by anchor mismatch (`verify_close_anchor`)
* Anchored checkpoint verification: `recover_chains_anchored(&Checkpoint { tree_size, root })` fails closed on truncation or rewrite (`ChainFork`)
* `Anchor` port (`spi::Anchor`): publishes checkpoints externally; implementations must fail closed or alert, never degrade silently to operator-only
* Production `Anchor` implementations live in `nexus-gateway` (`TsaAnchor`, `FileCheckpointAnchor`), never in `nexus-acp-nexus` (Sentinel links it)

## Merkle Log (RFC 9162)

`merkle` in `nexus-acp`:
* Leaf: `SHA-256(0x00 || canonical_strict(record))`; node: `SHA-256(0x01 || left || right)`
* `merkle_root` over leaf hashes (empty tree = SHA-256 of the empty string)
* `inclusion_proof` / `verify_inclusion` (RFC 9162 §2.1.3): prove one receipt is in a tree of a given size without handing over the log
* `consistency_proof` / `verify_consistency` (§2.1.4): prove a newer tree extends an older one
* Tested against the known Certificate Transparency tree heads for the eight-leaf corpus
* `mtc_leaf`: Merkle Tree Certificate landmarks (a signed tree head a client already trusts) with `verify_leaf_in_landmark`, `verify_landmark_consistency` and `require_fresh`

## Crypto Agility

`verify_policy` in `nexus-acp`:
* `AlgorithmId` is a closed enum (Ed25519, ML-DSA-44/65/87); an unknown code is a typed reject, never a guess
* `CheckpointV2` carries one `SignatureSlot` per algorithm, and its signing message excludes the signatures, so adding a slot never invalidates an existing one
* `VerifyPolicy { version, trusted_algs, min_signatures }` is data (TOML/JSON), not code: the 2035 migration is a configuration change
* `verify_with_mode` is pure: `Observe` accepts and records what `Enforce` would decide, and a test guarantees the shadow never disagrees with the enforced verdict
* ML-DSA-65 signing lives in `nexus-crypto::ml_dsa`; the gateway `DoubleSigner` puts the Ed25519 and ML-DSA-65 slots on checkpoints and (when configured via `NEXUS_ZT_ED25519_SEED` / `NEXUS_ZT_ML_DSA_SEED`, fail-closed at startup) on `SignedReceipt.signature_slots`
* In the pure WASM-compatible verifier (`nexus-verify`), `CHECK_RECEIPT_SIGNATURE` stays `Ok` when Ed25519 verifies strictly, and an additive `pq_signature` check reports `NotChecked` (`MlDsaUnavailable`) when an ML-DSA slot is present

## Anchor Observability

`anchor_pending_total` (counter, registered in the gateway's Prometheus registry) counts anchor publications that failed closed because no TSA produced a valid token. Any increase means checkpoints are not reaching the witness, so the attestation has dropped to operator-only. Recommended alert:

```yaml
- alert: AnchorPending
  expr: increase(anchor_pending_total[5m]) > 0
  for: 5m
  labels: { severity: page }
  annotations:
    summary: "ACP checkpoints are not being anchored"
    description: "anchor_pending_total increased: the TSA failed closed for at least one checkpoint."
```

The `[acp.anchor]` configuration section types the anchor settings: `enabled`, `providers` (TSA URLs tried in order), `roots_file` (trusted TSA roots), `timeout_secs`, `checkpoint_interval_secs` and `require_anchor` (default `true`: fail closed instead of degrading).

## TSA Token Verification

`nexus-gateway` parses real DER `TimeStampResp` tokens and checks them before trusting a timestamp:

* **CMS signature** over the signed attributes, with `messageDigest` matched against the encapsulated `TSTInfo` and `contentType` pinned to `id-ct-TSTInfo`
* **X.509 chain** from the signer to a caller-supplied trusted root, verifying every certificate signature
* **Critical `id-kp-timeStamping` EKU**, mandated by RFC 3161/5280 for TSA certificates
* **Validity at `genTime`**, not at the local clock: a token is judged by the time it attests
* **Revocation**: a fresh CRL when the token carries one, and OCSP responses parsed and checked (responder signature against the issuer or an issuer-authorized certificate, `CertID` issuer hashes, serial match, freshness at `genTime`). Without revocation evidence the result is `NotChecked`, never `Good`.

## External Evidence Bundle

`scripts/anchor/make-bundle.sh` writes a self-contained evidence bundle: one receipt, its Merkle inclusion proof, the checkpoint (`tree_size`, root and leaf index), the root bytes, an RFC 3161 token over the root, the trusted roots and the signer certificate, plus optionally a D2 C2SP checkpoint note (`checkpoint.note`) and witness keys (`witness-keys/*.hex`). `scripts/anchor/verify-bundle.sh` needs nothing but `openssl`, `sha256sum` and `xxd` - no repository and no private key: it recomputes the leaf from the receipt, walks the proof (RFC 9162 §2.1.3) back to the checkpoint root without the other receipts, verifies the TSA token covers that root, and then verifies the D2 checkpoint note if present: opaque origin `nexus-zt.log/<hex>`, canonical body lines, blank separator, em-dash U+2014 signature lines, `key_id = SHA-256(name||0x0A||type||pubkey)[:4]`, signature types 0x01 (log) / 0x04 (Ed25519 cosignature) / 0x06 (ML-DSA-44 cosignature), per-log checkpoint key (`LogVkey`) distinct from the receipt key, legacy `nexus-zt.tlog/v1/` reader (parses, not witnessed), and 2-of-3 distinct-operator witness quorum with split-view detection that fails closed. A tampered receipt, proof or root fails with the same divergence `recover_chains_anchored` reports as a `ChainFork`.

S8 (the public verifier screen) verifies the same bundle **locally in the browser** with `ui/wasm/nexus_verify_wasm.wasm`, built from `crates/nexus-verify-wasm` around the pure `nexus-verify` crate: no account and no POST of the bundle (the only request is the static GET of the WASM module). Key directories and selective-redaction descriptors travel in the same bundle JSON, and the seven-check Verdict JSON is byte-identical to the Rust library and CLI across the conformance vectors. If the module cannot be loaded, S8 fails closed with a written message instead of falling back to a server call.

## D2 C2SP Checkpoint Notes (`checkpoint.note`)

A D2 checkpoint note is a human-readable, offline-verifiable text file that binds a checkpoint root to a witness quorum. It implements BLUEPRINT v3.0 sections 2 and 8. The pure module lives in `crates/nexus-verify/src/checkpoint_note.rs` (27 lib tests + 8 quorum tests); the gateway adapter lives in `crates/nexus-gateway/src/anchor/checkpoint_note.rs`.

### Format

```
nexus-zt.log/<64 hex>
<tree_size>
<root_b64>

— <origin> <base64(68 bytes)>
— <witness_id> <base64(64 bytes)>
```

| Element | Specification |
|---------|---------------|
| Origin | `nexus-zt.log/` + exactly 64 lowercase hex characters (`[0-9a-f]`). Distinct from the receipt signing key. |
| Body line 2 | `tree_size` — decimal u64, no leading zeros except `0`. |
| Body line 3 | `root_b64` — RFC 4648 base64 with `=` padding, decodes to 32 raw bytes. Must match `root.bin` byte for byte. |
| Separator | One blank line before any signature lines. Required when at least one signature follows. |
| Signature line | `— <witness_id> <base64_payload>`, prefix is em-dash U+2014 + ASCII space. |

### Signature payload classification (by decoded length)

| Length | Type | Structure | Verified offline? |
|--------|------|-----------|-------------------|
| 68 bytes | 0x01 Log signature | `key_id[0:4] || signature[4:68]` | No — validates `witness_id == origin` only; per-log checkpoint key not distributed as a witness key |
| 64 bytes | 0x04 Ed25519 cosignature | `signature[0:64]` (pure) | Yes — against the canonical body with `witness-keys/<witness_id>.hex` |
| 2432 bytes | 0x06 ML-DSA-44 cosignature (FIPS 204) | `key_id[0:4] || timestamp[8] || signature[2420]` | Yes with external PQC verifier (e.g. ZeroTrust Go 1.27 `crypto/mldsa`); `MlDsa44Unavailable` in pure WASM |

### key_id derivation

```
key_id = SHA-256(name || 0x0A || type || public_key)[0:4]
```

- `name`: ASCII `witness_id` or `origin`.
- `0x0A`: literal newline byte separator.
- `type`: `0x01` (log), `0x04` (Ed25519 cosignature), `0x06` (ML-DSA-44 cosignature).
- `public_key`: 32 bytes for Ed25519, 1312 bytes for ML-DSA-44.

### Quorum rules

- `cosignatures >= 2`: at least 2 cosignatures present.
- `verified >= 2`: at least 2 cosignatures (`0x04` Ed25519 or verified `0x06` ML-DSA-44) verified cryptographically.
- Witness IDs must be distinct; duplicates count once.
- Log signatures (`0x01`) do not count toward `verified`; unverified `0x06` slots report `MlDsa44Unavailable` when no ML-DSA-44 verifier is attached.
- Split-view detection: if any verified cosignature binds to a canonical body different from the note's declared body, the check fails closed.

### Legacy format

`nexus-zt.tlog/v1/<log_id>` parses but is **not witnessed** (`LegacyNotWitnessed`). Legacy lines use `-- ` prefix and bare 64-byte signatures, no blank separator.

### Modernización legacy → D2 (`nexus-bundle modernize`)

`nexus-bundle modernize` vuelve a publicar una nota de checkpoint pre-D2 (origen
`nexus-zt.tlog/v1/<id>`) como una nota de checkpoint D2 firmada
(`nexus-zt.log/<opaco hex>`) a través de un quórum de testigos con operadores
distintos, y registra el mapeo origen-viejo → origen-nuevo en el almacén
operativo (`<state dir>/gateway-ops.sqlite3`). Véase la fase F5.

#### Gramática de `--witness SPEC`

`--witness` se repite y cada especificación tiene la forma:

```
witness_id@operator_id@endpoint@seed
```

donde `seed` son 64 caracteres hexadecimales (la semilla Ed25519 de 32 bytes)
o `file:PATH` a un archivo que contiene la semilla hexadecimal (forma de
montaje secreto, como la convención `*_FILE` que usa el arranque del gateway).
Se requieren al menos dos especificaciones con identificadores de operador
distintos (quórum D2); los operadores repetidos fallan cerrado.

#### Colisión del nombre de bandera `--witness`

El nombre de bandera `--witness` tiene dos significados distintos según el
subcomando, y son mecanismos diferentes que no se confunden entre sí:

* `nexus-bundle export --witness PATH`: ruta al archivo JSONL de testigos del
  agregador (un camino de archivo, opcional).
* `nexus-bundle modernize --witness SPEC`: especificación de un cosignador
  testigo (`witness_id@operator_id@endpoint@seed`), repetible y obligatoria
  al menos dos veces.

#### Idempotencia

Una nota por origen legacy por ejecución. Al volver a ejecutar para un origen
ya modernizado, el comando imprime el mapeo registrado (origen viejo → origen
nuevo, `legacy_note_sha256`, `migrated_at_ms`) y no escribe nada; sale con
código de salida 0.

#### Archivos de salida

En `--out DIR` se escriben:

* `checkpoint.note` — la nota de checkpoint D2, con fin de línea LF y formato
  estándar (origen opaco, tres líneas de cuerpo, separador en blanco y líneas
  `— `).
* `modernization-provenance.json` — registro pequeño para que un auditor tracee
  el origen modernizado hasta la nota legacy sin abrir el almacén operativo.

#### Entrada CRLF

La nota legacy se lee como bytes verbatim, sin normalización de saltos de
línea: el parser estricto rechaza CRLF y falla cerrado con `ParseFailure`.
No se normaliza nada, porque los bytes legacy son evidencia a prueba de
manipulación (su SHA-256 se registra como proveniencia). Una entrada CRLF no
crea el directorio de salida.

#### TSA

Fuera de alcance: `nexus-bundle modernize` no toca el TSA RFC 3161.

## See Also

* [Evidence Chain](../diagrams/receipt-evidence-chain.md)
* [Fencing & Lease](../diagrams/fencing-lease.md)
