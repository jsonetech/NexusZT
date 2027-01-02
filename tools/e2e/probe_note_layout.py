#!/usr/bin/env python3
"""Calibrates the D2 checkpoint note layout via the WI-11 cryptographic oracle.

Never guesses a layout and never hand-sets `verified: true`. Runs the
ZeroTrust oracle on its committed seed plus `verify-d2` on the same seed,
records the REAL observed exit codes in `probe_evidence`, and writes the
layout artifact only when both observations are exit 0. R5 / kill criterion 6.

Usage: python tools/e2e/probe_note_layout.py --repo ../ZeroTrust --out audit/d2_layout.json
"""
import argparse
import json
import pathlib
import subprocess
import sys


def run(cmd, cwd):
    p = subprocess.run(cmd, cwd=cwd, capture_output=True, text=True, encoding="utf-8", errors="replace")
    return p.returncode, p.stdout, p.stderr


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--repo", default="../ZeroTrust")
    ap.add_argument("--seed", default="tools/wi11/seed")
    ap.add_argument("--out", default="audit/d2_layout.json")
    a = ap.parse_args()

    repo = pathlib.Path(a.repo).resolve()
    out = pathlib.Path(a.out).resolve()
    out.parent.mkdir(parents=True, exist_ok=True)

    oracle_out = out.parent / "_oracle_layout.json"
    rc_oracle, so_oracle, se_oracle = run(
        ["go", "run", "./tools/wi11", "--seed", a.seed, "--out", str(oracle_out)], repo
    )
    if rc_oracle != 0 or "ORACLE PASS:" not in so_oracle:
        sys.exit(f"PROBE FAIL: WI-11 oracle exit={rc_oracle}. {so_oracle} {se_oracle}. No layout written.")

    seed_dir = repo / a.seed
    rc_verify, so_verify, se_verify = run(
        [
            "go", "run", "./cmd/verify-d2",
            "--note", str(seed_dir / "seed.note"),
            "--witness-keys", str(seed_dir / "witness-keys"),
            "--policy", str(seed_dir / "policy.json"),
            "--json",
        ],
        repo,
    )
    if rc_verify != 0:
        sys.exit(f"PROBE FAIL: verify-d2 seed exit={rc_verify}. {so_verify} {se_verify}. No layout written.")

    try:
        verdict = json.loads(so_verify)
    except json.JSONDecodeError as e:
        sys.exit(f"PROBE FAIL: verify-d2 produced invalid JSON: {e}")
    if verdict.get("exit_code") != 0 or verdict.get("ok") is not True:
        sys.exit(f"PROBE FAIL: verify-d2 verdict not OK: {verdict}")

    layout = json.loads(oracle_out.read_text(encoding="utf-8"))
    if not layout.get("verified"):
        sys.exit("PROBE FAIL: oracle layout has verified=false. No layout written.")

    observed = f"oracle_exit={rc_oracle} go_exit={rc_verify} {so_oracle.strip()}"
    layout["evidence"] = observed
    layout["verified"] = True
    out.write_text(json.dumps(layout, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")

    # Keep the Rust-oriented probe artifact in sync with the oracle layout.
    probe = dict(layout)
    probe["probe_evidence"] = observed
    (out.parent / "note_layout.probe.json").write_text(
        json.dumps(probe, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
    )
    print(f"PROBE PASS: oracle_exit={rc_oracle} go_exit={rc_verify} verified=true -> {out}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
