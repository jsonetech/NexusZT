# NexusZT Evidence Format v1 (`nexuszt-evidence/1`)

**Status:** proposal — design only, no tests run  
**Based on:** commit `3865bef` (main)  
**Authoritative implementation:** `crates/nexus-acp` (canonical serialization, signing, Merkle tree), `crates/nexus-verify` (verification, verdict, TSA, policy), `crates/nexus-gateway` (bundle export, anchor).

## 1. Purpose

A self-contained, verifiable evidence bundle for one entry in the NexusZT receipt log. A verifier who chooses its own trust roots can confirm, offline and without the NexusZT repository:

1. The receipt was signed by a recognized key (signature check).
2. The receipt is anchored at a known position in the Merkle tree (chain + inclusion).
3. The tree root matches the published checkpoint (checkpoint check).
4. Optionally, the checkpoint was timestamped by a TSA chosen by the verifier (TSA check).
5. Optionally, the checkpoint carries a witness quorum chosen by the verifier (witness check).

No part of the bundle requires trusting NexusZT's keys, its TSA, or its operators. Trust is explicit and configurable through a verifier-supplied **policy** file.

---

## 2. Canonical serialization

Every receipt is serialized to a canonical byte string before signing or hashing. The canonical form is deterministic so any implementation in any language produces identical bytes.

### 2.1 Rules

- Objects are serialized as `key` `:` `value` pairs ordered by key byte order (UTF-8), with a single space after `:`.
- Arrays are serialized in element order.
- Strings are JSON-escaped: `"` → `\"`, `\` → `\\`, control characters U+0000..U+001F as `\u00XX` (lowercase hex), non-ASCII characters verbatim as UTF-8 bytes.
- Numbers are integers only: `i64` or `u64`. No floats, no `bigint`.
- Booleans are `true`/`false`.
- Null is `null`.
- Maximum nesting depth is 128 (`MAX_CANONICAL_DEPTH`); deeper structures fail serialization.
- Duplicate keys: only detected in raw text input; the canonical serializer itself emits each key once.

### 2.2 Example

Input object:
```json
{"kind": 7, "payloadSha256": "deadbeef..."}
```

Canonical bytes:
```
kind:7 payloadSha256:"deadbeef..."
```

Key order: `kind` < `payloadSha256` in UTF-8 byte order.

---

## 3. Signing domain

A receipt is signed over `domain || canonical_strict(receipt)` where `domain` is a versioned prefix:

| Version | Domain (ASCII) | Domain hex |
|---------|----------------|------------|
| v1.1 | `nexus-acp/receipt/v1.1\0` | `6e657875732d6163702f726563656970742f76312e3100` |
| v1.2 | `nexus-acp/receipt/v1.2\0` | `6e657875732d6163702f726563656970742f76312e3200` |

- Algorithm: Ed25519.
- Signature: lowercase hex of the 64-byte Ed25519 signature.
- Public key: lowercase hex of the 32-byte Ed25519 public key.
- `kid`: lowercase hex of the first 8 bytes of `SHA-256(publicKey)`.
- `payloadSha256`: lowercase hex of `SHA-256(canonical_strict(receipt))`.

### 3.1 Example

Receipt canonical bytes (line breaks shown for readability only; actual bytes are contiguous):

```
domain: 6e657875732d6163702f726563656970742f76312e3200
canon:  kind:7 payloadSha256:"a1b2c3d4..."
signed: domain || canon
sig:    <lowercase hex of Ed25519(signed)>
kid:    b600306cfa76723f   (example; derived from the public key)
```

---

## 4. Merkle tree

The receipt log is a binary Merkle tree over canonical receipt hashes.

### 4.1 Hashes

- Leaf hash of receipt `r` at position `i`: `SHA-256(0x00 || leaf_index_bytes(i) || canonical(r))`
- Empty tree root: `SHA-256("")` = `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`
- Internal node: `SHA-256(0x01 || left || right)`

### 4.2 Shape

For `n > 1` leaves, split at `k` = largest power of two strictly less than `n`:
- Left subtree: first `k` leaves (perfect tree)
- Right subtree: remaining `n - k` leaves (recursive)

For `n = 1`, the root is the single leaf hash.

### 4.3 Inclusion proof

An inclusion proof for leaf index `i` of a tree of size `n` is a list of sibling hashes, bottom to top, following RFC 9162 §2.1.3.1 PATH semantics:

- At each level, if `i` is even (left child), the sibling is the right child; if `i` is odd (right child), the sibling is the left child.
- `i` is updated to `i / 2` (integer division) at each level.
- Verification recomputes the root from the leaf hash and the sibling path; it must equal the published root.

### 4.4 Example: 3 leaves

```
        root = H(0x01 || left_root || right_root)
       /                              \
 left_root = H(0x01 || leaf0 || leaf1)   right_root = leaf2
```

Inclusion proof for leaf 0: `[leaf1]`  
Inclusion proof for leaf 2: `[]` (single right subtree at top level; no siblings on the path)

---

## 5. Bundle format

A bundle is a directory or single JSON file containing:

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `receipt` | object | yes | The signed receipt (canonical serializable). |
| `leafIndex` | u64 | yes | Position of the receipt in the Merkle tree. |
| `treeSize` | u64 | yes | Total number of leaves in the tree. |
| `root` | string (hex) | yes | Merkle root hash, lowercase hex. |
| `inclusionProof` | array of hex strings | yes | Sibling hashes bottom to top. |
| `expectedPrevHash` | string (hex) | no | Previous checkpoint root, if chained. |
| `tsaToken` | string (base64) | no | TSA timestamp token over `root.bin`. |
| `tsaRoots` | array of hex strings | no | Trusted TSA root certificates (DER, hex). |
| `keyDirectory` | array | no | Trusted signing keys (kid + public key). |
| `payload` | object | no | The original payload, for convenience. |
| `redaction` | object | no | Redaction proof, if the payload was redacted. |

### 5.1 Example bundle (single JSON)

```json
{
  "receipt": {
    "kind": 7,
    "payloadSha256": "a1b2c3d4e5f6...",
    "signature": "abcdef...",
    "kid": "b600306cfa76723f",
    "publicKeyHex": "197f6b...",
    "alg": "Ed25519"
  },
  "leafIndex": 3,
  "treeSize": 8,
  "root": "deadbeef...",
  "inclusionProof": [
    "11223344...",
    "55667788..."
  ],
  "tsaToken": "base64encodedtsr...",
  "tsaRoots": [
    "aabbccdd..."
  ]
}
```

### 5.2 Directory form

When exported as a directory (see `nexus-bundle export`):

```
checkpoint.json        {"tree_size":N,"root":"hex","leaf_index":N}
receipt.canonical.json exact canonical bytes of the receipt (no trailing newline)
receipt.leaf.canonical.json canonical bytes of the leaf entry
receipt.envelope.json  signed envelope JSON
inclusion-proof.txt    proof hashes, one per line
root.bin               raw 32-byte Merkle root
token-1.tsr            optional TSA timestamp token
roots.pem              optional trusted TSA roots (PEM)
signer.pem             optional TSA signer certificate (untrusted)
```

---

## 6. Verdict

Verification returns a structured verdict with levels:

| Field | Type | Meaning |
|-------|------|---------|
| `valid` | bool | `true` when all applicable checks pass (backward compatible). |
| `level` | string | `INVALID` / `COHERENT` / `ISSUER_TRUSTED` (D0). |
| `timestamped` | bool | `true` when a TSA token verified against a policy root. |
| `witnessed` | bool | `true` when a verifier-chosen witness quorum validated. |
| `checks[]` | array | One result per check with id, status, code, detail. |
| `proves[]` | strings | Human-readable claims the bundle supports. |
| `doesNotProve[]` | strings | Claims the bundle does NOT support. |

### 6.1 Levels

| Level | Meaning |
|-------|---------|
| `INVALID` | Any check failed (bad signature, broken chain, bad proof, bad imprint, broken CMS signature). |
| `COHERENT` | Signature + chain + inclusion + checkpoint all pass, but issuer is not in the verifier's policy. |
| `ISSUER_TRUSTED` | COHERENT plus the signing key issuer is in `policy.issuers`. |

### 6.2 Timestamp and witness independence

`timestamped` and `witnessed` are independent booleans:
- `timestamped = true` requires a valid TSA token whose chain anchors to a `policy.tsaRoots` root.
- `witnessed = true` requires a verifier-chosen witness quorum (min `policy.require.witnessQuorum` distinct operators).
- A bundle can be `ISSUER_TRUSTED` without being `timestamped` or `witnessed`.
- `level` is `INVALID` if any core check fails, regardless of `timestamped`/`witnessed`.

### 6.3 Example verdict (JSON)

```json
{
  "valid": true,
  "level": "ISSUER_TRUSTED",
  "timestamped": true,
  "witnessed": false,
  "checks": [
    {"id": "receipt_signature", "status": "ok", "code": null, "detail": null},
    {"id": "chain_prev_hash", "status": "ok", "code": null, "detail": null},
    {"id": "merkle_inclusion", "status": "ok", "code": null, "detail": null},
    {"id": "checkpoint_root", "status": "ok", "code": null, "detail": null},
    {"id": "tsa_token", "status": "ok", "code": null, "detail": null},
    {"id": "key_directory", "status": "ok", "code": null, "detail": null},
    {"id": "payload_redaction", "status": "not_present", "code": null, "detail": null}
  ],
  "proves": ["receipt signed by trusted issuer", "timestamped by trusted TSA"],
  "doesNotProve": ["witness quorum", "payload content correctness"]
}
```

---

## 7. Policy format (verifier-chosen trust)

A policy file is JSON:

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `policyVersion` | u64 | yes | Must be `1`. |
| `issuers` | array | yes | Trusted signing-key issuers: `{kid, publicKey}`. |
| `tsaRoots` | array | yes | Trusted TSA roots: hex DER of root certificates. |
| `witnesses` | array | no | Witnesses: `{name, operator, vkey}`. |
| `require` | object | no | `{issuer: bool, timestamp: bool, witnessQuorum: u64}`. |

### 7.1 Example policy

```json
{
  "policyVersion": 1,
  "issuers": [
    {"kid": "b600306cfa76723f", "publicKey": "197f6b..."}
  ],
  "tsaRoots": [
    "aabbccdd..."
  ],
  "witnesses": [
    {"name": "Witness Alpha", "operator": "Org A", "vkey": "ed25519hex..."},
    {"name": "Witness Beta", "operator": "Org B", "vkey": "ed25519hex..."},
    {"name": "Witness Gamma", "operator": "Org C", "vkey": "ed25519hex..."}
  ],
  "require": {
    "issuer": true,
    "timestamp": true,
    "witnessQuorum": 2
  }
}
```

### 7.2 Evaluation

- `bundle.keyDirectory` and `bundle.tsaRoots` are **declared information only** — never trusted. Trust comes exclusively from `policy.issuers` and `policy.tsaRoots`.
- `unknown_issuer` is reported as a check code but keeps the level at `COHERENT` (not `INVALID`).
- TSA root untrusted ⇒ `timestamped = false` (not `INVALID`).
- Broken CMS/TTS signature or imprint mismatch ⇒ `INVALID`.
- No token when `require.timestamp = true` ⇒ no `TIMESTAMPED` and nonzero exit.

---

## 8. Conformance corpus

Vectors live in `crates/nexus-verify/tests/vectors/conformance.json`, format `nexusz-verify-conformance/1`.

Each vector: name, bundle, optional policy, expected checks (7 core IDs + optional witness_quorum), expected level, expected timestamped/witnessed, expected exit code.

Regeneration: `cargo test -p nexus-verify --test regen_vectors -- --ignored` (SEED=0x42, CHAIN=8, INDEX=4).

### 8.1 Vector coverage

- 38 base vectors (conformance suite).
- Extended vectors (D1): duplicate keys, max depth 128/129 boundary, Unicode/escaping, trees of 1/2/3/7/8 leaves, boundary indices, unknown algorithm, attacker-signed bundle, attacker TSA, altered token signature with correct imprint, missing token when required.

---

## 9. Second independent verifier (external acceptance criterion)

**Not satisfied locally.** A second verifier implemented in a different language (e.g. Python, Go, or JavaScript) must independently parse the canonical bytes, recompute the Merkle root, verify the Ed25519 signature, and validate the TSA token against the policy roots. This is an external acceptance criterion requiring a separate implementation and is outside the scope of this repository's Rust code.

---

## 10. Backward compatibility

- Legacy `verify_bundle` (no policy) behavior is unchanged: 7 core checks, `valid` only.
- New D0/D1 path (`verify_bundle_with_policy`) adds levels, `timestamped`, `witnessed`, and policy evaluation.
- `nexus-verify` CLI retains `--bundle`, `--keys`, `--json`; adds `--policy <file>`.
