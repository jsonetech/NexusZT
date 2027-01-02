#!/usr/bin/env bash
# Reduction regression gate: run before and after every reduction PR.
set -euo pipefail
STAMP="${1:-$(git rev-parse --short HEAD)}"
OUT="audit/gate_${STAMP}"
mkdir -p "$OUT"

# 1. Contract hashes
sha256sum api/*.yaml config/*.example.* > "$OUT/contract.sha256" 2>/dev/null || true

# 2. Architecture gates
cargo run --locked -p xtask -- arch | tee "$OUT/arch.log"
cargo run --locked -p xtask --bin arch_af | tee "$OUT/arch_af.log"

# 3. Core invariant & E2E suites
cargo test --locked -p nx-effects | tee "$OUT/nx_effects.log"
cargo test --locked -p nx-mandate | tee "$OUT/nx_mandate.log"
cargo test --locked -p nx-evidence-export | tee "$OUT/nx_evidence_export.log"
cargo test --locked -p nx-e2e --test e2e_mandate | tee "$OUT/e2e_mandate.log"

# 4. Negative controls
python3 tools/ci/negative_controls.py | tee "$OUT/negative_controls.log"

echo "GATE ${STAMP}: PASS"
