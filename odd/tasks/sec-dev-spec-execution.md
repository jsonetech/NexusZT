# SEC-DEV-SPEC execution (docs/security/SEC-DEV-SPEC00.md)

## Objective

Execute the attached SEC-DEV-SPEC front by front with real tests, measurements
and gate evidence, following C -> D -> B0 -> A1 -> A2 -> A3 -> B1 -> B2 -> A4 ->
B3 -> B4 -> A5, plus the F-plan where unblocked.

## Problem

Part of the baseline was already done (the Anchor/Merkle primitives and the
`render-diagrams.sh --check` step in CI). C (Clippy tck_runner), D (SVG
bidirectional gaps), B0 (ReceiptStore semantics), A (real TSA parsing) and F1
(VerifyPolicy) were open.

## Scope

`xtask`, `scripts/docs/render-diagrams.sh`, `.github/workflows/ci.yml`,
`docs/diagrams` manifest, `crates/nexus-acp` (verify_policy), `crates/nexus-gateway`
(tsa, anchor), `crates/nexus-crypto` (ml_dsa), `crates/nexus-core` (config).

## Constraints

- Never skip the three gates: `cargo run -p xtask -- arch`, `cargo deny check bans
  sources licenses`, `cargo clippy --workspace --all-targets -- -D warnings`.
- `nexus-acp` keeps exactly its five dependencies (bon was accepted later as an explicit sixth, see the integrables below).
- Report any new dependency BEFORE adding it.
- If a decision depends on unread code, stop and ask for that reading.

## Checklist

- [x] C2.1 list every dead_code item (from the `tck_runner` `#[path]` embed).
- [x] C2.2 decide C1-b vs C1-c: chose C1-c (the test links the real library).
- [x] C2.3 implement, remove the three `#[allow(dead_code)]`.
- [x] C2.4 gate: workspace clippy 0, `xtask arch` 0, `cargo test --workspace` 0.
- [x] C2.5 drop the "pre-existing failure" note from AGENTS.md.
- [x] D1 confirm the `--check` step in ci.yml (docs-sync job, lines 240-242).
- [x] D2.1 orphan manifest entries fail; D2.2 orphan SVGs fail; D2.3 orphan book
      mirrors fail; D2.4 the manifest records the Graphviz version.
- [x] D3 test: moving `tiers-model.dot` away -> 3 failures, restored -> 0.
- [x] B0 ReceiptStore semantics report (writers, recovery scope, durability,
      torn lines) with file:line evidence.
- [x] B1 Anchor Aggregator: dedupe by (log_id, tree_size, root), rate limit,
      ordered failover, append-only witness (9 tests, clippy 0).
- [x] B2 invariant tests: covered by the B1 tests -
      `a_smaller_tree_size_is_refused_as_truncation`,
      `a_retry_after_success_costs_no_extra_anchor_call`,
      `three_replicas_of_one_root_share_a_single_token`. A shared real witness
      with object lock and the chaos cases stay under B3/B4.
- [x] A1 TSA stack decision: RustCrypto `der` + `spki` + `x509-cert` + `cms`
      (`cargo deny` gate green before code).
- [x] A2 TSA provider: parsing, CMS signature, X.509 chain, critical
      timeStamping EKU, validity at genTime, fresh-CRL checks, OCSP
      verification and the HTTP transport (19 tsa tests; the live public-TSA
      smoke is an ignored test).
- [x] A3 `[acp.anchor]` config, `anchor_pending_total` counter registered and
      incremented on fail-closed publications, alert documented.
- [x] A4 external-auditor package: scripts/anchor/make-bundle.sh and
      verify-bundle.sh (receipt + inclusion proof + checkpoint + RFC 3161
      token, openssl/sha256sum only, no repo or key; tampering is detected).
- [x] A5 documentation for front A (book receipt-integrity, anchor-witness).
- [x] B3 witness deployment guide (docs/security/anchor-witness.md: object
      lock, separate account, SigV4 decision) with the append-only invariant;
      B4 chaos tests (5: witness failure, TSA outage, replica regression,
      rate limit, witness growth).
- [x] F0/F1 VerifyPolicy module in nexus-acp: closed AlgorithmId,
      CheckpointV2 + SignatureSlot, policy-as-data with canonical hash and
      vk: cache keys, pure `verify_with_mode`, the shadow-equals-enforce
      invariant and the post-quantum policy test (8 tests).
- [x] F2 ML-DSA-65: aws-lc-rs 1.20, MlDsaSigner + verify_ml_dsa_65,
      DoubleSigner putting Ed25519 + ML-DSA-65 slots on each checkpoint.
- [x] F4 MTC leaf + landmark store (4 tests); F5 landmark distribution
      (/v1/landmarks/* routes, 6 tests); F6 CBOM + CI gates
      (gen-cbom/diff-cbom, baseline, CI step); F7 long-term invariants
      (agility_invariants.rs, 4 tests).
- Integrables after the SPEC (awesome-rust evaluation): cargo-mutants reaches
  97/97 caught on merkle.rs and now runs nightly in CI; nextest runs the
  workspace in 39.7 s (761 tests); cbindgen drift check in docs-sync;
  criterion bench for merkle_root/verify_inclusion/verify_with_mode; bon
  builders on ReceiptBuildInput/ReceiptV12BuildInput (the accepted sixth
  dependency). cargo-crap was evaluated and not adopted: llvm-cov LCOV
  coverage does not associate with its function table on Windows.

## Verification evidence

- C: `tck_runner` links the real `xtask` library (7 tests pass); workspace
  clippy exit 0; `xtask arch` exit 0; `cargo test --workspace` exit 0.
- Nexus-core README-sample test made CRLF-tolerant (the Windows checkout has
  CRLF; CI checkouts have LF).
- D: bidirectional `--check` verified (manifest entry without `.dot`, orphan
  SVG and orphan mirror each fail); manifest header records `dot -V` 16.1.2;
  the same Graphviz version reproduces byte-identical SVGs.
- B0: `append_line_durably` has no lock (single `write_all` + `sync_data`, no
  directory fsync); `recover_chains` validates per session across the whole
  file and only skips unparseable lines; `recover_chains_anchored` refuses a
  log with any torn line.
- B1: gateway anchor tests 13 passed, clippy 0.
- A1: `cargo check` 0, `cargo deny check bans sources licenses` ok.
- A2: 10 tsa tests pass against an OpenSSL-generated token (verified with
  `openssl ts -verify`); fixtures are marked `-text` so a Windows checkout
  cannot change the bytes the token stamped.
- A3: config tests 35 passed; the counter is registered in AppState.
- F1: 8 verify_policy tests pass, clippy 0.
- F2: 4 ml_dsa tests pass, double_signer tests pass, clippy 0.
- Delivery: PR #33 (merge a8244f1) and PR #34 (merge dce9350), then #35-#70 up
  to the integrables PR #70 (merge 9394a66).
- Mutation testing: merkle.rs 97 mutants, 97 caught (score 100%) after the
  bounded-loop rewrite; the job is scheduled in nightly-acp.yml.
- nextest: 761 tests run, 761 passed, 2 skipped, 39.7 s.
