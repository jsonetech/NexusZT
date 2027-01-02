#!/usr/bin/env python3
"""verify_seven.py - I5/E2E-09: all 7 verifier clients must exit 0 on the SAME bundle.

D2 hardening: `len(clients) == 7` is asserted and the reported count is derived
solely from observed results, never hardcoded. Evidence is SYNTHETIC (format +
pipeline) and never implies production wiring (C2).
"""
import argparse
import json
import pathlib
import subprocess
import sys


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--bundle", required=True)
    ap.add_argument("--clients", required=True)
    ap.add_argument("--repo", default="../ZeroTrust")
    ap.add_argument("--report", required=True)
    ap.add_argument("--timeout", type=int, default=180)
    a = ap.parse_args()

    b = pathlib.Path(a.bundle).resolve()
    clients_path = pathlib.Path(a.clients).resolve()
    clients = json.loads(clients_path.read_text(encoding="utf-8"))
    assert len(clients) == 7, f"D2: clients.json must define exactly 7 clients, got {len(clients)}"

    report_file = b / "export_report.json"
    schema = json.loads(report_file.read_text(encoding="utf-8")) if report_file.exists() else {}
    keys = next(
        (d for d in b.iterdir() if d.is_dir() and "key" in d.name.lower()),
        None,
    )
    pol = next((p for p in b.glob("*.json") if "polic" in p.name.lower()), None)
    if not (keys and pol):
        sys.exit("bundle incomplete: missing keys directory or policy.json")

    results = {}
    for lang, tmpl in clients.items():
        repo = str(pathlib.Path(a.repo).resolve())
        cmd = tmpl.format(repo=repo, bundle=b, keys=keys, policy=pol)
        try:
            p = subprocess.run(
                cmd,
                shell=True,
                capture_output=True,
                timeout=a.timeout,
                text=True,
                encoding="utf-8",
                errors="replace",
            )
            results[lang] = {"exit": p.returncode, "stderr": p.stderr[-400:]}
        except subprocess.TimeoutExpired:
            results[lang] = {"exit": "TIMEOUT"}
        except Exception as e:
            results[lang] = {"exit": "ERROR", "detail": str(e)}

    observed = len(results)
    assert observed == len(clients), f"D2: observed {observed} results, expected {len(clients)}"
    ok_count = sum(1 for v in results.values() if v["exit"] == 0)
    out = {
        "bundle": str(b),
        "evidence_class": "SYNTHETIC",
        "claim": "FORMAT+PIPELINE only; real wiring (L4) is deferred",
        "clients_defined": len(clients),
        "clients_observed": observed,
        "passed": ok_count,
        "schema": schema,
        "results": results,
    }
    report_path = pathlib.Path(a.report)
    report_path.parent.mkdir(parents=True, exist_ok=True)
    report_path.write_text(json.dumps(out, indent=2), encoding="utf-8")

    for k, v in results.items():
        print(f"  {k:<12} exit={v['exit']}")
    if ok_count != len(clients):
        print(f"FAIL {ok_count}/{len(clients)}. No verifiable evidence claimed.")
        return 1
    print(f"PASS {ok_count}/{len(clients)} (SYNTHETIC; format + pipeline only).")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
