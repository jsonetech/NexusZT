#!/usr/bin/env bash
# E2E-09 SYNTHETIC pipeline: own PKI + real ZeroTrust verifier clients.
# C2: proves FORMAT + PIPELINE only, never real wiring (L4 deferred).
set -euo pipefail
ZT="${ZEROTRUST_REPO:-../ZeroTrust}"
PY="${PYTHON:-python}"
mkdir -p audit

echo "── F1 · core properties (RFC 9162 C1 + A0 doubles E2E-01..09)"
cargo test -p nx-evidence-export -p nx-e2e --locked

echo "── F2 · WI-11 oracle layout probe (fail-closed, observed exit codes)"
"$PY" tools/e2e/probe_note_layout.py --repo "$ZT" --out audit/d2_layout.json

echo "── F3 · synthetic A0 journal (canonical Rust/Go bytes)"
cargo run -p nx-evidence-export --example emit_journal --locked -- audit/journal.jsonl

echo "── F4 · Go unit + vet checks (d2wire, oracle, ceremony)"
(cd "$ZT" && go test ./... && go vet ./...)

echo "── F5 · generate synthetic PKI bundle with our own keys"
(cd "$ZT" && go run ./tools/wi11/synthetic \
  --layout ../NexusZT/audit/d2_layout.json \
  --seed tools/wi11/seed \
  --journal ../NexusZT/audit/journal.jsonl \
  --out ../NexusZT/audit/synthetic_bundle)

echo "── F6 · verify-d2 across all 7 clients (exit 0 required in ALL)"
BUNDLE="${E2E_BUNDLE:-audit/synthetic_bundle}"
"$PY" tools/e2e/verify_seven.py --bundle "$BUNDLE" \
  --clients tools/e2e/clients.json --repo "$ZT" \
  --report audit/e2e09.json
echo "E2E-09 SYNTHETIC: PASS (FORMAT + PIPELINE only; L4 real wiring is deferred)."
