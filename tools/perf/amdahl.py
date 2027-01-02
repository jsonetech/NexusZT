#!/usr/bin/env python3
"""Amdahl's Law analyzer for collapsed flamegraph stacks (stdlib only).

Usage:
  python tools/perf/amdahl.py audit/flame.folded --top 25 --json audit/amdahl.json
  python tools/perf/amdahl.py audit/flame.folded --plan plan.json
"""
from __future__ import annotations

import argparse
import json
import sys
from collections import Counter
from pathlib import Path


def load(path: str) -> tuple[Counter[str], Counter[str], int]:
    self_t: Counter[str] = Counter()
    incl_t: Counter[str] = Counter()
    total = 0
    for line in Path(path).read_text(encoding="utf-8", errors="replace").splitlines():
        line = line.strip()
        if not line:
            continue
        stack, sep, count_str = line.rpartition(" ")
        if not sep:
            continue
        try:
            n = int(count_str)
        except ValueError:
            continue
        frames = stack.split(";")
        total += n
        self_t[frames[-1]] += n
        for frame in set(frames):
            incl_t[frame] += n
    return self_t, incl_t, total


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("folded")
    ap.add_argument("--top", type=int, default=25)
    ap.add_argument("--json")
    ap.add_argument("--plan", help="JSON mapping {func: speedup}")
    a = ap.parse_args()

    self_t, incl_t, total = load(a.folded)
    if total == 0:
        sys.exit("folded file is empty")

    rows = []
    print(f"{'function (self)':<58} {'%self':>7} {'ceiling 1/(1-p)':>16}")
    for func, n in self_t.most_common(a.top):
        p = n / total
        ceil = (1.0 / (1.0 - p)) if p < 1.0 else float("inf")
        print(f"{func[:58]:<58} {p * 100:6.2f}% {ceil:15.2f}x")
        rows.append(
            {
                "func": func,
                "self_pct": p,
                "ceiling": ceil if p < 1.0 else None,
                "inclusive_pct": incl_t[func] / total,
            }
        )

    if a.plan:
        plan = json.loads(Path(a.plan).read_text(encoding="utf-8"))
        covered = sum(self_t.get(f, 0) / total for f in plan)
        denom = (1.0 - covered) + sum((self_t.get(f, 0) / total) / s for f, s in plan.items())
        print(
            f"\nComposite scenario: coverage={covered * 100:.1f}%  "
            f"global speedup={1.0 / denom:.2f}x (generalized Amdahl)"
        )

    if a.json:
        Path(a.json).parent.mkdir(parents=True, exist_ok=True)
        Path(a.json).write_text(json.dumps(rows, indent=2), encoding="utf-8")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
