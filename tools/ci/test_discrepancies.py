#!/usr/bin/env python3
"""Regression test for the two CI-pipeline spec discrepancies.

It verifies against the authoritative source spec (docs/spec/NexusZT Enfoque API
y Adopción.md):
  1. The declarative phase list defines 14 phases, not 15 as claimed in the
     reporting prose (spec L12486, L12488, L12539, L12555).
  2. pipeline.py::run_phase checks `needs` (BLOCKED) before `requires_files`
     (MISSING) and `requires_tools` (SKIP), so kani/loom are BLOCKED while
     invariants-core is not PASS, and SKIP only once dependencies pass.

Stdlib only. Run: python tools/ci/test_discrepancies.py
"""
from __future__ import annotations

from dataclasses import replace
import importlib
import re
import sys
import tempfile
from pathlib import Path
from types import SimpleNamespace

ROOT = Path(__file__).resolve().parents[2]
SPEC = ROOT / "docs" / "spec" / "NexusZT Enfoque API y Adopción.md"

EXPECTED_IDS = (
    "arch-af", "contracts", "invariants-core", "invariants-mandate",
    "export-merkle", "adapters", "e2e-doubles", "kani", "loom",
    "oracle", "d2wire", "synthetic", "verify-seven", "real-wiring",
)


def python_blocks(text: str) -> list[str]:
    blocks: list[str] = []
    lines = text.splitlines()
    i = 0
    while i < len(lines):
        if lines[i].startswith("```python"):
            j = i + 1
            while j < len(lines) and not lines[j].startswith("```"):
                j += 1
            blocks.append("\n".join(lines[i + 1:j]))
            i = j + 1
        else:
            i += 1
    return blocks


def main() -> int:
    if not SPEC.is_file():
        print("SKIP: source spec not present at", SPEC)
        return 0

    text = SPEC.read_text(encoding="utf-8-sig")
    blocks = python_blocks(text)
    phases_src = next((b for b in blocks if "PHASES: list[Phase]" in b), None)
    pipeline_src = next((b for b in blocks if "def run_phase(" in b), None)
    if phases_src is None or pipeline_src is None:
        print("FAIL: could not extract phases.py / pipeline.py from spec")
        return 1

    # 1. Authoritative phase count = 14 declared Phase(...) calls.
    calls = re.findall(r'^\s*Phase\("([^"]+)"', phases_src, re.M)
    assert len(calls) == 14, f"expected 14 Phase calls, got {len(calls)}: {calls}"
    assert tuple(calls) == EXPECTED_IDS, f"phase IDs changed: {calls}"

    with tempfile.TemporaryDirectory() as td:
        tmp = Path(td)
        (tmp / "phases.py").write_text(phases_src, encoding="utf-8")
        (tmp / "pipeline.py").write_text(pipeline_src, encoding="utf-8")
        sys.path.insert(0, str(tmp))
        try:
            phases = importlib.import_module("phases")
            pipeline = importlib.import_module("pipeline")
        finally:
            sys.path.remove(str(tmp))

        assert len(phases.PHASES) == 14
        assert len(phases.BY_ID) == 14
        assert phases.BY_ID["kani"].needs == ["invariants-core"]
        assert phases.BY_ID["loom"].needs == ["invariants-core"]
        assert phases.BY_ID["kani"].optional and phases.BY_ID["loom"].optional

        pipeline.ROOT = tmp
        pipeline.OUT = tmp / "audit" / "ci"
        pipeline.OUT.mkdir(parents=True, exist_ok=True)
        pipeline.have = lambda _tool: False  # cargo-kani and cargo absent
        proof = tmp / "crates" / "nx-effects" / "tests" / "kani_proofs.rs"
        proof.parent.mkdir(parents=True, exist_ok=True)
        proof.write_text("", encoding="utf-8")
        opts = SimpleNamespace(allow_deferred=False)

        # 2. BLOCKED (needs) takes precedence over MISSING and SKIP.
        st = pipeline.run_phase(
            phases.BY_ID["kani"], {"root": str(tmp), "zt": str(tmp), "seed": "", "py": sys.executable},
            {"invariants-core": {"state": phases.MISSING}}, opts,
        )
        assert st == phases.BLOCKED, f"kani with unmet needs must be BLOCKED, got {st}"
        st = pipeline.run_phase(
            phases.BY_ID["loom"], {"root": str(tmp), "zt": str(tmp), "seed": "", "py": sys.executable},
            {"invariants-core": {"state": phases.BLOCKED}}, opts,
        )
        assert st == phases.BLOCKED, f"loom with unmet needs must be BLOCKED, got {st}"

        # 3. SKIP occurs only after needs PASS and required files exist,
        #    when the toolchain is absent.
        kani_with_files = replace(phases.BY_ID["kani"], requires_files=[str(proof)])
        st = pipeline.run_phase(
            kani_with_files, {"root": str(tmp), "zt": str(tmp), "seed": "", "py": sys.executable},
            {"invariants-core": {"state": phases.PASS}}, opts,
        )
        assert st == phases.SKIP, f"kani with PASS needs and missing cargo-kani must be SKIP, got {st}"

    print("REGRESSION PASS: 14 declared phases; needs->BLOCKED precedes requires_tools->SKIP")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
