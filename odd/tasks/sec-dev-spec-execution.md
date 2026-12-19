# SEC-DEV-SPEC execution (docs/security/SEC-DEV-SPEC00.md)

Objective: execute the attached SEC-DEV-SPEC front by front with real tests,
measurements and gate evidence, following the spec's recommended order
C -> D -> B0 -> A1 -> A2 -> A3 -> B1 -> B2 -> A4 -> B3 -> B4 -> A5, plus the
F-plan (crypto agility) where it is unblocked.

Problem: part of the spec's baseline is already done (Anchor/Merkle primitives,
render-diagrams --check in CI), but several fronts are still open: the Clippy
xtask/tck_runner failure (C), SVG bidirectional check gaps (D), ReceiptStore
multi-writer semantics (B0), real TSA token parsing (A), and the VerifyPolicy
module (F1 design). Nothing is claimed done without a gate result.

Scope: xtask, scripts/docs/render-diagrams.sh, .github/workflows/ci.yml,
docs/diagrams manifest, crates/nexus-acp (verify_policy module), and reading
nexus-acp receipts/lease for B0. Fronts A (TSA ASN.1/CMS stack) and the rest of
B (aggregator, witness) are planned in this document but only started after
their dependency decision is approved.

Constraints from the spec:
- Never skip: `cargo run -p xtask -- arch`, `cargo deny check bans sources
  licenses`, `cargo clippy --workspace --all-targets -- -D warnings`.
- nexus-acp keeps exactly its 5 dependencies (gate).
- Any new dependency is reported BEFORE being added.
- If a decision depends on code not read, stop and ask for that reading.

## Checklist

- [x] C2.1 List every dead_code item with file:line (clippy output, no guessing)
- [x] C2.2 Decide C1-b vs C1-c and report the cost
- [x] C2.3 Implement the decision; remove the 3 allows in tck.rs if possible
- [x] C2.4 Gate: clippy --workspace exit 0 + xtask arch + cargo test --workspace
      (all three green)
- [x] C2.5 Remove the "pre-existing failure" note from AGENTS.md
- [x] D1 Confirm the --check step location in ci.yml and the current gaps
- [x] D2.1 Orphan manifest entry (deleted .dot) must fail
- [x] D2.2 Orphan SVG without .dot must fail
- [x] D2.3 Orphan book mirror must fail
- [x] D2.4 Document the Graphviz render version in the manifest
- [x] D3 Test: delete a .dot -> check FAILS; restore -> check passes
- [x] B0 Semantics report: ReceiptStore multi-writer, recover/load scope,
      append durability, skipped_lines (4 questions with file:line)
- [x] B1 Anchor aggregator (dedupe by (log_id, tree_size, root), rate limit,
      ordered failover, append-only witness) - 9 tests pass, clippy 0
- [x] A1 TSA stack decision (A1-b chosen) with cargo deny evidence
- [ ] A2 TSA token provider in nexus-gateway/src/tsa/
      (parsing slice done and tested; signature/chain/revocation pending)
- [ ] A3 [acp.anchor] config + anchor_pending_total metric
- [ ] A4 External verifier package (auditor verifies without repo/key)
- [ ] A5 Docs (docs-sync 0/0)
- [ ] F1 verify_policy.rs in nexus-acp (VerifyMode, VerifyVerdict, shadow)
- [ ] F2 ML-DSA-65 double signature (blocked on aws-lc-rs 1.20 approval)

## Verification evidence

- C2.1: `cargo clippy -p xtask --all-targets` listed ~45 dead_code items, all
  caused by xtask/tests/tck_runner.rs embedding src/lib.rs via `#[path]`.
- C2.2/C2.3: chose C1-c. Removed the `#[path] mod xtask;` embed from
  tck_runner.rs (all items it uses are pub), removed the 3 pre-existing
  `#[allow(dead_code)]` at xtask/src/tck.rs:108/169/179. Also removed the
  redundant `use nx_runtime;` at crates/nexus-sentinel/src/main.rs:17.
  `cargo test -p xtask --test tck_runner` -> 7 passed;
  `cargo clippy --workspace --all-targets --locked -- -D warnings` -> exit 0.
- C2.4: `cargo run -p xtask -- arch` -> exit 0; `cargo test --workspace
  --locked` -> exit 0 (all suites ok). One failure surfaced on the way:
  config::tests::the_shipped_configs_and_the_readme_sample_are_valid_configs
  (nexus-core), caused by the CRLF checkout: the test split the README on a
  literal "```toml\n". Fixed the test to be line-ending agnostic (trim the
  leading line ending); `cargo test -p nexus-core --lib` -> 35 passed.
- D1: --check step at .github/workflows/ci.yml:240-242 (docs-sync job).
- D2/D3: render-diagrams.sh --check now fails on orphan manifest entries,
  orphan SVGs and orphan book mirrors; verified by moving tiers-model.dot
  away -> exit 1 with exactly 3 failures; restored -> exit 0. Manifest header
  records `dot -V` (Graphviz 16.1.2); re-render produced byte-identical SVGs.
- B0: append_line_durably (receipt.rs:1053-1090) has no lock, one write_all +
  sync_data, no directory fsync; recover_chains (:1201-1254) scans one file per
  log, validates per sessionId; skipped_lines only records unparseable lines
  and recover_chains_anchored rejects them.
- B1: crates/nexus-gateway/src/anchor/aggregator.rs; `cargo test -p
  nexus-gateway --lib anchor` -> 9 passed; clippy -p nexus-gateway -> exit 0.
- A1: chose A1-b (RustCrypto: der 0.7 + spki 0.7 + x509-cert 0.2 + cms 0.2);
  `cargo deny check bans sources licenses` -> bans ok, licenses ok, sources ok.
- A2 (slice): crates/nexus-gateway/src/tsa/{mod,tst}.rs with tests/fixtures/tsa
  generated by OpenSSL 3.5.9 (verified with `openssl ts -verify` -> OK);
  `cargo test -p nexus-gateway --lib tsa` -> 5 passed.
