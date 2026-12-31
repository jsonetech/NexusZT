# Fase 6 — Implicit Invariant Audit Report

**Workspace:** `C:\Users\sonet\Documents\GitHub\NexusZT`
**Task:** "Fase 6: Optimización e invariantes formales" — find implicit invariants (assumptions that must hold but aren't explicitly tested) and convert them into formal property-based tests or find counterexamples.
**Method:** Read the five named source modules and the four named existing test suites; flag every invariant from the task list as covered / not covered / partially covered by those tests. No files were modified.

## Scope audited

| Module | File | Key symbols |
|---|---|---|
| Receipt canonicalization | `crates/nexus-acp/src/receipt.rs` | `canonical_strict` L369, `canonical_strict_str` L381, `check_no_duplicate_keys` L387, `MAX_CANONICAL_DEPTH` L481, `ReceiptError` L290, `SignedReceipt` L333, `verify_receipt_strict` L1051, `sign_with_spi` L966, `compute_kid` L358 |
| Merkle log | `crates/nexus-acp/src/merkle.rs` | `merkle_root` L66, `leaf_hash_bytes` L44, `inclusion_proof` L84, `verify_inclusion` L109, `consistency_proof` L145, `verify_consistency` L166 |
| Crypto-agility policy | `crates/nexus-acp/src/verify_policy.rs` | `AlgorithmId` L25, `VerifyPolicy` L179, `verify_with_mode` L251, `verify_enforced` L271, `policy_hash` L192, `verify_cache_key` L204 |
| Anchor / hub (SafeFileResolver) | `crates/nexus-acp/src/anchor.rs`, `crates/nexus-acp/src/hub.rs` | `verify_tsa_token_rfc3161` L56, `anchor_with_failover` L84, `write_atomically` L912, `check_command` L1009 |
| Constant-time compare | `crates/nx-crypto-ct/src/lib.rs` | `ct_eq` L14 |

**Existing test suites checked** (exactly as named in the task):
- `crates/nexus-acp/tests/canonical_properties.rs` (proptest, 10 000 cases)
- `crates/nexus-acp/tests/canonical_fuzz.rs` (proptest + adversarial inputs)
- `crates/nexus-acp/tests/agility_invariants.rs`
- `crates/nx-crypto-ct/tests/ct_timing.rs` (all `#[ignore]`, run manually)

Supplementary spot-checks: `crates/nexus-acp/tests/hub_files.rs`, `crates/nexus-acp/tests/proofs.rs`, and the in-crate `#[cfg(test)]` modules of receipt.rs, merkle.rs, verify_policy.rs, anchor.rs, nx-crypto-ct/src/lib.rs.

## Critical finding up front

`SafeFileResolver` **does not exist in this codebase**. A workspace-wide search for `safe_resolver`, `SafeFileResolver`, and `SymlinkPolicy` in `*.rs` returns no matches, and `crates/nexus-acp/src/` contains no `safe_resolver.rs`. The name appears only in `docs/spec/NexusZT Eval — Roadmap de ejecución para agente de código.md` (L488) as part of the external `serde-saphyr` crate under consideration for adoption. Consequently **all five path-safety invariants for the anchor/hub boundary are unimplemented and untested** — and `hub_files.rs:584` (`a_symlinked_acp_json_is_written_through_and_stays_a_link`) demonstrates the current code **follows** symlinks rather than rejecting them, directly contradicting the "symlinks rejected" invariant.

## 1. Table of implicit invariants

Severity key: **high** = security/reliability boundary (forgery, traversal, side-channel, checkpoint acceptance); **medium** = audit-trail consistency; **low** = pinning/docs.

| # | Invariant | Source file:line | Covered by existing test? | Severity |
|---|---|---|---|---|
| R1 | Floats forbidden in canonical receipts (`ReceiptError::FloatForbidden`) | receipt.rs:292, :369 (`canonical_strict`), :487 (`sort_and_check_value_at`) | Yes — `canonical_properties.rs:49` (`floats_are_rejected_at_any_depth`); `canonical_fuzz.rs` excludes floats by generator | High |
| R2 | Duplicate JSON object keys rejected | receipt.rs:295, :387 (`check_no_duplicate_keys` scans raw text) | Yes — `canonical_properties.rs:35`, `:75`; `canonical_fuzz.rs` error-match arms | High |
| R3 | Nesting depth ≤ `MAX_CANONICAL_DEPTH` (128); refusal, never stack overflow | receipt.rs:481, :487 | Yes — `canonical_properties.rs:138`; `canonical_fuzz.rs:98`, `:154` | High |
| R4 | Determinism: same input → same canonical bytes | receipt.rs:369 (BTreeMap sort) | Yes — `canonical_properties.rs:60`; `canonical_fuzz.rs:122` | High |
| R5 | Round-trip: parse → `canonical_strict` → parse == original (integer-only JSON by design; floats cannot round-trip) | receipt.rs:369–372 | Partial — `canonical_properties.rs:68`, `canonical_fuzz.rs:60` cover integer-only JSON only; the `canonical_strict_str` raw-text path round-trip is not tested | Medium |
| R6 | `SignedReceipt.payload_sha256 == sha256(canonical_strict(receipt))` | receipt.rs:336, :992 (`sign_with_spi`), :1051 (`verify_receipt_strict`) | **No** | High |
| R7 | `kid == SHA-256(pubkey)[0..8]` matches both receipt field and embedded public key | receipt.rs:358 (`compute_kid`), :1128 (`verify_receipt_strict`) | **No** | High |
| R8 | Domain separation: signed/verified bytes = `RECEIPT_DOMAIN || canonical_strict(receipt)`, version-dispatched | receipt.rs:25, :571 (`domain_separated_bytes`), :966 (`sign_with_spi`) | **No** | High |
| R9 | `policyVerdict == "ask"` ⇒ `decidedBy ∈ {human, protocol}` | receipt.rs:1103 | **No** | Medium |
| R10 | v1.2 posture shape: tiers ∈ 0..=3, non-empty `platform`, boolean `degraded`/`host_is_nested`, object `probe_evidence`, non-empty `agentVersion` | receipt.rs:995 (`verify_posture_shape`) | **No** | Medium |
| R11 | `ReceiptKind` wire codes are a permanent contract (never reused; unknown code → typed reject) | receipt.rs:78 (`code`), :101 (`from_code`) | Yes, but in receipt.rs's own unit test (`receipt_kind_codes_are_a_permanent_contract`, L1669), not in the four named suites | Medium |
| M1 | Inclusion proof verifies against the correct root | merkle.rs:109 (`verify_inclusion`, `r == *root`) | Yes — merkle.rs unit test L336; `agility_invariants.rs:47` | High |
| M2 | Wrong root rejected | merkle.rs:135 | Yes — merkle.rs L359–366 (tampered root/leaf/proof); `agility_invariants.rs:49–53` | High |
| M3 | Out-of-range `seq` → `inclusion_proof` returns `None`; `verify_inclusion` returns `false` | merkle.rs:84–90, :116 | Yes — merkle.rs L369 (`inclusion_proof(&leaves, 8).is_none()`), L420 (out-of-range before walk) | High |
| M4 | Wrong leaf / single tampered proof element rejected | merkle.rs:109 | Yes — merkle.rs L357–366, L460–481 | High |
| M5 | Extra trailing proof element after the tree is exhausted is refused | merkle.rs:123 (`if sn == 0 return false`) | Yes — merkle.rs L449–454 | Medium |
| M6 | Empty tree root == `SHA-256()`; consistency: `old ≤ new`, equal size ⇒ empty proof + equal root | merkle.rs:68, :145, :166–177 | Yes — merkle.rs L328, L373, L437 | Low |
| P1 | Unknown algorithm code rejected (typed reject, never guessed) | verify_policy.rs:49 (`from_code`), :271 (`verify_enforced`, `V1.unknown_algorithm`) | Yes — `agility_invariants.rs:57`; unit test L391 | High |
| P2 | `min_signatures` enforced (`trusted < min_signatures` → `V1.insufficient_signatures`) | verify_policy.rs:284–289 | Yes — `agility_invariants.rs:130`; unit test L382 | High |
| P3 | Non-empty `trusted_algs` required (`trusted == 0` → `V1.no_trusted_algorithm`) | verify_policy.rs:284 | Yes — unit test L360–366 | High |
| P4 | `Observe` accepts everything; `shadow` == `Enforce` decision and rule | verify_policy.rs:263–269 | Yes — unit test L322 (`observe_shadow_equals_enforce_decision`) | Medium |
| P5 | Policy is data: serde round-trip preserves `VerifyPolicy` | verify_policy.rs:179 | Yes — `agility_invariants.rs:67`; unit test L408 | Medium |
| P6 | `policy_hash` deterministic for equal policies (feeds cache keys) | verify_policy.rs:192 | **No** — only a self-comparison at unit test L415–417 | Low |
| P7 | Signing message = domain || tree_size || root; signatures not part of signed message | verify_policy.rs:107 | Yes — unit test L454 (`signing_message_covers_domain_tree_size_and_root`) | Low |
| H1 | Absolute paths rejected by file resolver | **No implementation** — `SafeFileResolver` absent (docs spec only) | **No** | High |
| H2 | Symlinks rejected by file resolver | hub.rs:912 (`write_atomically` calls `fs::canonicalize` → **follows** symlinks) | **No** — `hub_files.rs:584` tests symlink is written **through**, contradicting the invariant | High |
| H3 | Hidden files rejected (dotfiles) | **No implementation** | **No** | Medium |
| H4 | Canonical root enforced (no path escapes the root) | **No implementation** | **No** | High |
| H5 | No cycles (symlink loops detected) | **No implementation** | **No** | High |
| H6 | TSA failover never falls back to local clock; returns `Pending` when all providers fail | anchor.rs:84 (`anchor_with_failover`) | Yes — anchor.rs L146–181 (`tsa_failover_and_pending_semantics`) | High |
| H7 | TSA 5-point verification (granted status, messageImprint == root, cert validity, revocation, signature) | anchor.rs:56 (`verify_tsa_token_rfc3161`) | **No** | High |
| C1 | `ct_eq`: length mismatch → `false` without comparing bytes (length is public metadata) | nx-crypto-ct/src/lib.rs:15–17 | Yes — `ct_timing.rs:99`; lib.rs unit test L62–65 | Medium |
| C2 | `ct_eq`: equal-length inputs compare every byte; no early exit on first differing byte | nx-crypto-ct/src/lib.rs:19–22 | Partial — lib.rs unit test L64–65 (first/last byte detected); `ct_timing.rs` timing tests are `#[ignore]`d and noisy | High |
| C3 | `ct_eq`: empty slices equal | nx-crypto-ct/src/lib.rs:66 | Yes — lib.rs unit test L66 | Low |

## 2. Counterexample candidates

Inputs that **should break each invariant if implemented wrongly** (i.e. a correct implementation rejects/fails these; a buggy one accepts):

**Receipt (receipt.rs)**
- `{"amount": 1.0}` or `{"nested": [{"amount": 1e-7}]}` → must be `ReceiptError::FloatForbidden`. A buggy implementation using `n.is_finite()` or checking only the top level would accept.
- Raw text `{"k": 1, "k": 2}` → must be `ReceiptError::DuplicateKey("k")`, including when the duplicate lives inside a nested object (`{"wrapper": {"k": 1, "k": 2}, ...}`).
- Nesting 129+ levels (`[[[...]]]` 130 deep) → must be `ReceiptError::NestingTooDeep { limit: 128 }`, never a stack overflow or silent lenient fallback.
- Two JSON values equal except for key insertion order, e.g. `{"b": 2, "a": 1}` vs `{"a": 1, "b": 2}` → must produce **byte-identical** canonical output.
- A `SignedReceipt` whose `payload_sha256` is flipped by one bit → `verify_receipt_strict` must fail ("payload SHA-256 mismatch").
- A `SignedReceipt` whose `kid` is recomputed from a different pubkey than `public_key_hex` → kid mismatch.
- `policyVerdict: "ask"` with `decidedBy: "policy"` → must fail ("policyVerdict=ask must have decidedBy in {human, protocol}").
- v1.2 posture receipt with `e_tier: 4` or missing `platform` → must fail `verify_posture_shape`.

**Merkle (merkle.rs)**
- `inclusion_proof(leaves, seq)` with `seq == tree_size` (or any `seq >= tree_size`) → must return `None`; `verify_inclusion` with such `seq` must return `false` even when the path walk would rebuild a supplied root (merkle.rs L420–426 pins this).
- Proof for leaf `i` verified against a root with one byte flipped → must return `false`.
- Valid proof with one extra random element appended → must return `false` (trailing element after exhaustion).
- `consistency_proof(leaves, old=2, new=1)` → `None`; `consistency_proof(leaves[..1], 1, 2)` → `None`.

**verify_policy (verify_policy.rs)**
- Signature slot with `alg: 42` (or any code 4..=2^32−1) → `verify_with_mode` Enforce must reject with `V1.unknown_algorithm`, even alongside a valid Ed25519 slot.
- `trusted_algs: []` with any signatures → reject with `V1.no_trusted_algorithm`.
- `min_signatures: 3` with only 2 trusted slots → reject with `V1.insufficient_signatures`.
- `Observe` mode on an input that `Enforce` rejects → decision `Accept` with `shadow` equal to the Enforce reject (shadow must not lie).
- Two `VerifyPolicy` values that are equal except for JSON key order → identical `policy_hash()`.

**Anchor / hub — SafeFileResolver (absent; these are the strongest counterexamples because the code currently accepts them)**
- Path `/etc/shadow` or `C:\Windows\system32\config\SAM` → must be rejected as absolute; `hub.rs` `check_command`/`write_atomically` currently accept absolute paths.
- Symlinked `acp.json` pointing outside the state dir → must be rejected; `hub.rs:912` `write_atomically` **follows** the symlink and `hub_files.rs:584` asserts the target is modified.
- Hidden file `.secret.yml` → must be rejected.
- Path `../outside-root/evil.yml` resolving outside the canonical root → must be rejected.
- Symlink cycle `a -> b -> a` → must be rejected (cycle detection), not loop or stack overflow.

**ct_eq (nx-crypto-ct/src/lib.rs)**
- `ct_eq(&[1,2,3], &[1,2,3,4])` → `false` (length mismatch, no byte compare).
- `ct_eq(&[1,2,3], &[1,2,4])` → `false` (last byte differs; a short-circuiting implementation still returns the right boolean but leaks timing — only detectable via timing, not unit assertions).
- Timing counterexample: equal-length arrays differing at byte 0 vs byte `len-1` must take indistinguishable time; a measurable difference indicates an early-exit/short-circuit bug.

## 3. Recommended new property-based tests

For each: test name, property to check, input-generation strategy.

### Receipt

**T-R1 `receipt_canonical_strict_str_round_trip`**
- Property: For any generated raw JSON string, `canonical_strict_str(raw)` either returns an error (`DuplicateKey`, `FloatForbidden`, `Json`, `NestingTooDeep`) or, on success, `serde_json::from_slice(&bytes)?` parses back to a `Value` equal to `serde_json::from_str(raw)?`, and re-canonicalizing is idempotent (`canonical_strict(&back) == Ok(bytes)`).
- Strategy: proptest `Value` (integers, booleans, null, short strings, arrays, objects up to depth 6, **including floats at random depth**) rendered with random key order and whitespace; plus raw-string mutations (duplicate keys, BOM, leading zeros). This covers R1, R2, R3, R4, R5.

**T-R2 `receipt_float_at_any_depth_is_rejected`**
- Property: Any `Value` containing a number where `n.is_f64()` at any nesting depth → `canonical_strict` returns `FloatForbidden`; never panics.
- Strategy: recursive `Value` generator with `any::<f64>()` leaves (including `1.0`, `0.0`, `-0.0`, `1e300`, `1e-300`) at random depths 0..=130. Depth >128 expects `NestingTooDeep` before or together with float check.

**T-R3 `receipt_kid_and_payload_sha_consistency`**
- Property: For a generated `SignedReceipt`, recomputing `sha256_hex(canonical_strict(&receipt))` equals `payload_sha256`, and `compute_kid(decode_hex(public_key_hex))` equals `kid`; any one-bit flip in either field makes `verify_receipt_strict` fail.
- Strategy: generate a valid `SignedReceipt` via `sign_with_spi` with an ephemeral `ReceiptSigner`, then mutate one field at a time (payload_sha256 byte, kid char, public_key_hex byte, alg). Covers R6, R7.

**T-R4 `receipt_domain_separation`**
- Property: `domain_separated_bytes(receipt)` starts with the domain matching `receipt["v"]` (`RECEIPT_DOMAIN` for "1.1", `RECEIPT_DOMAIN_V1_2` for "1.2"), and an unsupported version → error. Signing and verifying use identical concatenation order (domain first, then canonical bytes).
- Strategy: generate v1.1 and v1.2 receipts; flip version string to "1.3"/"2.0"/missing → expect `VerificationFailed`. Covers R8.

**T-R5 `receipt_ask_decided_by_coherence`**
- Property: Any `SignedReceipt` with `policyVerdict == "ask"` and `decidedBy` not in {human, protocol} → `verify_receipt_strict` fails; posture receipts fail `verify_posture_shape` for out-of-range tiers.
- Strategy: mutate generated v1.2 receipts (policyVerdict/decidedBy combos; `e_tier` = 4; empty platform). Covers R9, R10.

### Merkle

**T-M1 `merkle_inclusion_wrong_root_always_rejected`**
- Property: For a random tree (1..=64 leaves) and random valid index, `verify_inclusion(leaf, seq, size, valid_proof, root')` is `false` for every `root' != true_root` (sample 16 random roots per case).
- Strategy: proptest tree size + leaf bytes + random root bytes; derive proof via `inclusion_proof`. Covers M1, M2.

**T-M2 `merkle_out_of_range_and_trailing_proof_refused`**
- Property: `seq >= tree_size` ⇒ `inclusion_proof` is `None` and `verify_inclusion` is `false`; appending one random extra element to a valid proof makes `verify_inclusion` `false`.
- Strategy: proptest size/index (include boundary `seq == size`, `seq == size + 5`, `usize::MAX` as u64 where applicable) and proof mutation. Covers M3, M5.

**T-M3 `merkle_single_tampered_element_rejected`**
- Property: For every proof element index, flipping one bit in that element makes verification `false`; no subset of the path still satisfies verification.
- Strategy: proptest small trees (1..=8 leaves), all seqs, all proof indices. (Already unit-tested at merkle.rs L460–481; lift to proptest.) Covers M4.

### verify_policy

**T-P1 `verify_policy_unknown_alg_rejected`**
- Property: Any `SignatureSlot` with `alg` code outside {0,1,2,3} ⇒ `verify_with_mode(..., Enforce)` rejects with `V1.unknown_algorithm`, regardless of other slots.
- Strategy: proptest `alg in 4..=10000u32` mixed with trusted/untrusted slots. Covers P1.

**T-P2 `verify_policy_min_signatures_boundary`**
- Property: Let `trusted` = count of slots whose `alg` is in `trusted_algs`. Verdict is `Accept` iff `!trusted_algs.is_empty() && trusted >= min_signatures` (Enforce mode), and in Observe mode decision is always `Accept` with `shadow` equal to that Enforce result.
- Strategy: proptest subsets of `AlgorithmId` for `trusted_algs`, `min_signatures in 0..=5`, random slots (trusted/untrusted/unknown-alg). Covers P2, P3, P4.

**T-P3 `verify_policy_policy_hash_deterministic`**
- Property: Two `VerifyPolicy` values that are `==` produce equal `policy_hash()`; serde round-trip preserves `policy_hash()`. Different policies (different `min_signatures` or `trusted_algs`) produce different hashes with overwhelming probability (test inequality, not collision resistance).
- Strategy: proptest `VerifyPolicy`; serialize/deserialize; compare hashes before/after and across independent computations. Covers P5, P6.

### Anchor / hub (SafeFileResolver does not exist yet)

**T-H1..T-H5 `safe_resolver_*`** — prerequisite: implement `SafeFileResolver` (it is absent; see §4 priority 1). Then:
- `safe_resolver_rejects_absolute_paths`: property — any path starting with `/` or a drive letter (`C:\...`) or UNC `\\server\share` → `Err`. Strategy: proptest path strings including absolute, drive-letter, UNC, relative.
- `safe_resolver_rejects_symlinks`: property — a path whose resolution passes through a symlink → `Err`; non-symlink regular files under root → `Ok`. Strategy: generate directory trees in scratch with symlinks; resolve relative paths.
- `safe_resolver_rejects_hidden_files`: property — any path component starting with `.` (e.g. `.secret.yml`, `dir/.hidden`) → `Err`.
- `safe_resolver_enforces_canonical_root`: property — any resolved path outside the canonical root (`..` escapes, absolute, symlink target outside root) → `Err`.
- `safe_resolver_rejects_cycles`: property — symlink loops (`a -> b`, `b -> a`, self-loop) → `Err`, no hang/overflow.
- Covers H1–H5.

**T-H6 `anchor_tsa_five_point_checks`**
- Property: For an `AnchorResponse`, flipping exactly one of `status_granted`, `message_imprint != root`, `cert_valid_now`, `cert_not_revoked`, `signature_valid` → `verify_tsa_token_rfc3161` returns `Err` with the corresponding static reason; all five true → `Ok`.
- Strategy: proptest over the five boolean fields plus imprint match. Covers H7.

### nx-crypto-ct

**T-C1 `ct_eq_every_byte_matters`**
- Property: For equal-length random `a` and `b := a` with one random byte flipped at index `i`, `ct_eq(a, b) == false` for every `i`; and `ct_eq(a, a) == true`.
- Strategy: proptest `Vec<u8>` (lengths 0..=256), flip index `i`. Covers C2.

**T-C2 `ct_eq_length_is_public`**
- Property: `ct_eq(a, b) == false` whenever `a.len() != b.len()`, even when the shorter is a prefix of the longer; empty vs empty → `true`.
- Strategy: proptest pairs of different lengths, including `a` = prefix of `b`. Covers C1, C3.

**T-C3 `ct_eq_no_early_exit` (timing, keep `#[ignore]`, run on idle CI box)**
- Property: median time for mismatch at byte 0 vs mismatch at last byte ratio within [0.5, 2.0] (same as existing `ct_timing.rs` but parameterized over lengths 8..=1024 and byte values).
- Strategy: deterministic input pairs; measure with `Instant` over 100k iterations. This formalizes the existing ignored timing tests as a proptest-compatible harness. Covers C2.

## 4. Prioritized list: which invariants to formalize first

| Priority | Invariant(s) | Why first | Required work |
|---|---|---|---|
| **P0** | H1–H5 (SafeFileResolver path safety: absolute paths, symlinks, hidden files, canonical root, cycles) | Highest severity; the invariant **does not exist in code at all**, and current behavior actively contradicts it (`write_atomically` follows symlinks; `hub_files.rs` asserts symlink-through behavior). Path traversal on the receipt/state directory is a direct forgery/tampering vector for the audit trail. | Implement `SafeFileResolver` in `crates/nexus-acp/src/safe_resolver.rs`, then add T-H1..T-H5 property tests. Existing `hub_files.rs:584` will need revisiting (it currently asserts the wrong behavior). |
| **P1** | R6, R7, R8 (payload SHA-256, kid binding, domain separation in signing/verification) | High severity; these are the cryptographic binding of a signed receipt. `verify_receipt_strict` only checks "the key it carries", so a forged receipt with an attacker's key passes — the tests must pin `verify_receipt_trusted` usage and the kid/hash binding. | Add T-R3, T-R4, T-R5 property tests. No source change needed (tests only). |
| **P1** | R1–R5 via the raw-text path (`canonical_strict_str`) | High severity; floats/duplicates/depth at the **string** entry point (`canonical_strict_str`, used for network input) have less coverage than the `Value` entry point. Cross-language canonical determinism depends on floats being rejected before serialization. | Add T-R1, T-R2 (tests only). |
| **P2** | M1–M5 (merkle inclusion proof properties) | High severity but already well-covered by in-crate unit tests; proptest versions add fuzz value and catch regressions in `verify_inclusion`/`audit_path`. | Add T-M1..T-M3 (tests only). |
| **P2** | P1–P4 (verify_policy: unknown alg, min_signatures, trusted_alg required, observe/shadow) | High severity but well-covered; lift to proptest boundary testing (P2, P3). | Add T-P1, T-P2 (tests only). |
| **P3** | C2 (ct_eq all-bytes-compared / no early exit) | High severity (side channel) but a pure unit property; existing timing tests are `#[ignore]`d and noisy. Formalize as a deterministic property (T-C1) plus an ignored timing harness (T-C3). | Tests only; no source change. |
| **P3** | H6, H7 (TSA failover / 5-point token verification) | High severity for anchor integrity; failover is unit-tested, the 5-point checks are not. | Add T-H6 (tests only). |
| **P4** | P6, P7 (policy_hash determinism, signing message contents) | Low severity; mostly pinning. | Add T-P3 (tests only). |
| **P4** | C1, C3, R11, M6 | Low/medium; mostly already covered. | Extend existing tests if desired. |

## 5. Coverage summary

Of the 35 invariants inventoried:
- **Covered (yes):** R1, R2, R3, R4, M1, M2, M3, M4, M5, M6, P1, P2, P3, P4, P5, P7, H6, C1, C3, R11 — 19 invariants have at least one existing test (in-crate unit tests or the four named suites).
- **Not covered (no):** R6, R7, R8, R9, R10, P6, H1, H2, H3, H4, H5, H7, C2 — 13 invariants have no test at all. H1–H5 are additionally **unimplemented** (`SafeFileResolver` absent).
- **Partial:** R5 (integer-only round-trip only), C2 (first/last-byte unit test + ignored timing tests only).

Evidence: all line references point at `crates/nexus-acp/src/receipt.rs`, `crates/nexus-acp/src/merkle.rs`, `crates/nexus-acp/src/verify_policy.rs`, `crates/nexus-acp/src/anchor.rs`, `crates/nexus-acp/src/hub.rs`, `crates/nx-crypto-ct/src/lib.rs`, `crates/nexus-acp/tests/canonical_properties.rs`, `crates/nexus-acp/tests/canonical_fuzz.rs`, `crates/nexus-acp/tests/agility_invariants.rs`, `crates/nx-crypto-ct/tests/ct_timing.rs`, read during this audit. No source files were modified.