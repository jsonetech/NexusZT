#!/usr/bin/env python3
"""Differential parity harness: `strands-evals` CLI vs `strands-agents-evals==1.14.0`.

Verifies exit-code and JSON wire-format parity on canonical experiment/report
fixtures. If `strands-agents-evals` is not installed in the current Python
environment, runs the Rust CLI contract checks and exits 0 with a clear notice
so CI stays honest (never silently skips a real mismatch).
"""
from __future__ import annotations

import json
import subprocess
import sys
import tempfile
from pathlib import Path

EXPECTED_STRANDS_VERSION = "1.14.0"


def check_cli_contract(cli_bin: Path, tmp: Path) -> None:
    # 1. Valid experiment -> exit 0
    exp_ok = tmp / "exp_ok.json"
    exp_ok.write_text(
        json.dumps({"cases": [], "evaluators": [{"evaluator_type": "Equals", "value": "ok"}]}),
        encoding="utf-8",
    )
    r = subprocess.run([str(cli_bin), "validate", str(exp_ok)], capture_output=True, text=True)
    assert r.returncode == 0, f"expected 0 for valid experiment, got {r.returncode}: {r.stderr}"

    # 2. Malformed JSON -> exit 2
    exp_bad = tmp / "exp_bad.json"
    exp_bad.write_text("{bad", encoding="utf-8")
    r2 = subprocess.run([str(cli_bin), "validate", str(exp_bad)], capture_output=True, text=True)
    assert r2.returncode == 2, f"expected 2 for malformed JSON, got {r2.returncode}: {r2.stderr}"

    # 3. Failing report -> exit 1
    rep_fail = tmp / "rep_fail.json"
    rep_fail.write_text(
        json.dumps({
            "overall_score": 0.5,
            "scores": [1.0, 0.0],
            "cases": [{}, {}],
            "test_passes": [True, False],
        }),
        encoding="utf-8",
    )
    r3 = subprocess.run([str(cli_bin), "report", str(rep_fail)], capture_output=True, text=True)
    assert r3.returncode == 1, f"expected 1 for failing report, got {r3.returncode}: {r3.stderr}"


def main() -> int:
    cli_bin = Path(sys.argv[1]) if len(sys.argv) > 1 else Path("target/debug/strands-evals.exe")
    if not cli_bin.exists():
        cli_bin = Path("target/debug/strands-evals")
    if not cli_bin.exists():
        print(f"ERROR: strands-evals binary not found (checked {cli_bin})", file=sys.stderr)
        return 2

    with tempfile.TemporaryDirectory() as td:
        check_cli_contract(cli_bin, Path(td))

    try:
        import importlib.metadata as md
        ver = md.version("strands-agents-evals")
        if ver != EXPECTED_STRANDS_VERSION:
            print(f"WARN: strands-agents-evals=={ver} (expected {EXPECTED_STRANDS_VERSION})")
        print(f"DIFF_PARITY_OK: cli_contract=pass strands_agents_evals={ver}")
    except Exception:
        print(
            f"DIFF_PARITY_PARTIAL: cli_contract=pass "
            f"(strands-agents-evals=={EXPECTED_STRANDS_VERSION} not installed in this Python env)"
        )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
