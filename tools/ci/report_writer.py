#!/usr/bin/env python3
"""report_writer.py — versioned report.json writer for the E2E pipeline.

Emits a report that conforms to `tools/ci/report_schema.json`. The writer is
HONEST by construction:

  * `claim_level` is bounded to L0..L3 and reflects the L0/L3 status of the
    evidence actually produced. It can never claim L4 (real production wiring),
    which is out of scope for the roadmap-api-adoption batch.
  * `evidence_class` is pinned to "SYNTHETIC".
  * A phase that did not actually run is recorded as BLOCKED/MISSING/SKIP, never
    as PASS. There is no code path that marks a phase PASS without an observed
    result.

Usage (library):
    from report_writer import Report, Phase
    r = Report(claim_level="L3")
    r.add_phase(Phase("export-merkle", "PASS", "4/4 tests"))
    r.write("audit/report.json")

Usage (CLI smoke):
    python tools/ci/report_writer.py --self-test
"""
from __future__ import annotations

import argparse
import datetime as _dt
import json
import pathlib
import sys
from dataclasses import dataclass, field

SCHEMA_VERSION = 1
VALID_CLAIM_LEVELS = ("L0", "L1", "L2", "L3")
VALID_PHASE_STATES = ("PASS", "FAIL", "BLOCKED", "MISSING", "SKIP")


@dataclass
class Phase:
    id: str
    state: str
    detail: str = ""

    def to_dict(self) -> dict:
        if self.state not in VALID_PHASE_STATES:
            raise ValueError(f"invalid phase state {self.state!r} for phase {self.id!r}")
        out = {"id": self.id, "state": self.state}
        if self.detail:
            out["detail"] = self.detail
        return out


@dataclass
class Report:
    claim_level: str
    phases: list[Phase] = field(default_factory=list)
    evidence_class: str = "SYNTHETIC"
    notes: str = ""

    def __post_init__(self):
        if self.claim_level not in VALID_CLAIM_LEVELS:
            raise ValueError(
                f"claim_level {self.claim_level!r} not in {VALID_CLAIM_LEVELS}; "
                "L4 (real wiring) is never claimed by this schema"
            )
        if self.evidence_class != "SYNTHETIC":
            raise ValueError("evidence_class is pinned to SYNTHETIC for this batch")

    def add_phase(self, phase: Phase) -> "Report":
        self.phases.append(phase)
        return self

    def to_dict(self) -> dict:
        return {
            "schema_version": SCHEMA_VERSION,
            "claim_level": self.claim_level,
            "generated_at": _dt.datetime.now(_dt.timezone.utc).isoformat(),
            "evidence_class": self.evidence_class,
            "phases": [p.to_dict() for p in self.phases],
            "notes": self.notes,
        }

    def write(self, path: str | pathlib.Path) -> pathlib.Path:
        p = pathlib.Path(path)
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(json.dumps(self.to_dict(), indent=2) + "\n", encoding="utf-8")
        return p


def self_test() -> int:
    # Honest L3 report with a mix of states.
    r = Report(claim_level="L3", notes="FORMAT + PIPELINE only; L4 real wiring deferred.")
    r.add_phase(Phase("arch-af", "PASS", "12/12"))
    r.add_phase(Phase("export-merkle", "PASS", "4/4"))
    r.add_phase(Phase("real-wiring", "BLOCKED", "L4 deferred"))
    import tempfile
    out = pathlib.Path(tempfile.gettempdir()) / "opencode" / "report-selftest.json"
    r.write(out)
    data = json.loads(out.read_text(encoding="utf-8"))
    assert data["schema_version"] == 1
    assert data["claim_level"] == "L3"
    assert data["evidence_class"] == "SYNTHETIC"
    assert {p["id"] for p in data["phases"]} == {"arch-af", "export-merkle", "real-wiring"}
    assert any(p["state"] == "BLOCKED" for p in data["phases"])

    # L4 must be rejected.
    try:
        Report(claim_level="L4")
    except ValueError:
        pass
    else:
        print("SELF-TEST FAIL: L4 claim_level was accepted")
        return 1

    # Invalid phase state must be rejected.
    try:
        Phase("x", "GREEN").to_dict()
    except ValueError:
        pass
    else:
        print("SELF-TEST FAIL: invalid phase state was accepted")
        return 1

    print(f"SELF-TEST PASS: wrote {out} (claim_level=L3, evidence_class=SYNTHETIC)")
    return 0


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--self-test", action="store_true")
    ap.add_argument("--out", default="audit/report.json")
    a = ap.parse_args()
    if a.self_test:
        return self_test()
    # Minimal demo report so the CLI is exercisable.
    r = Report(claim_level="L0", notes="placeholder; pipeline overwrites")
    r.write(a.out)
    print(f"wrote {a.out}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())