#!/usr/bin/env python3
"""Pipeline orchestrator for NexusZT / ZeroTrust (stdlib only).

Strict precedence in `run_phase`:
  1. `needs` -> BLOCKED
  2. `requires_files` -> MISSING
  3. `requires_tools` -> SKIP
  4. `deferred` -> DEFERRED (unless --allow-deferred)
"""
from __future__ import annotations

import argparse
import json
import os
import shutil
import subprocess
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from phases import BY_ID, BLOCKED, CLAIMS, DEFERRED, FAIL, MISSING, PASS, PHASES, SKIP  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "audit" / "ci"

ICON = {
    PASS: "[PASS]",
    FAIL: "[FAIL]",
    SKIP: "[SKIP]",
    MISSING: "[MISS]",
    BLOCKED: "[BLKD]",
    DEFERRED: "[DEFR]",
}


def have(tool: str) -> bool:
    if tool == "python":
        return True
    if shutil.which(tool):
        return True
    if tool.startswith("cargo-"):
        return bool(shutil.which("cargo") and shutil.which(tool))
    return False


def find_seed(zt: Path) -> str | None:
    vectors = zt / "testdata" / "vectors"
    if not vectors.is_dir():
        return None
    for note in sorted(vectors.rglob("*")):
        if not note.is_file():
            continue
        if not (note.suffix == ".note" or "checkpoint" in note.name):
            continue
        d = note.parent
        keys = next((k for k in d.iterdir() if k.is_dir() and "key" in k.name.lower()), None)
        pol = next((p for p in d.glob("*.json") if "polic" in p.name.lower()), None)
        if keys and pol:
            return str(d)
    return None


def subst(args: list[str], ctx: dict[str, str]) -> list[str]:
    return [a.format(**ctx) for a in args]


def tail(log: Path, n: int = 3, width: int = 140) -> str:
    try:
        lines = [line.strip() for line in log.read_text(errors="replace").splitlines() if line.strip()]
        return " | ".join(lines[-n:])[:width]
    except Exception:
        return ""


def run_phase(p, ctx: dict[str, str], results: dict, opts) -> str:
    st, reason, dur, code = None, "", 0.0, None

    # 1. Dependencies (needs -> BLOCKED)
    unmet = [n for n in p.needs if results.get(n, {}).get("state") != PASS]
    if unmet:
        st, reason = BLOCKED, f"requires PASS on: {', '.join(unmet)}"

    # 2. Required files (requires_files -> MISSING)
    if st is None:
        absent = [f for f in p.requires_files if not Path(f.format(**ctx)).exists()]
        if absent:
            st, reason = MISSING, "missing: " + ", ".join(absent[:3])

    # 3. Required tools (requires_tools -> SKIP)
    if st is None:
        lacking = [t for t in p.requires_tools if not have(t)]
        if lacking:
            st, reason = SKIP, "missing tool: " + ", ".join(lacking)

    # 4. Deferred (deferred -> DEFERRED)
    if st is None and p.deferred and not getattr(opts, "allow_deferred", False):
        st, reason = DEFERRED, "WIRE-1..11 / ceremony pending (pass --allow-deferred)"

    if st is None:
        cmd = subst(p.cmd, ctx)
        cwd = p.cwd.format(**ctx)
        log = OUT / f"{p.id}.log"
        t0 = time.time()
        env = os.environ.copy()
        tmp_dir = ROOT / "target" / "tmp"
        tmp_dir.mkdir(parents=True, exist_ok=True)
        env.setdefault("TMPDIR", str(tmp_dir))
        env.setdefault("TEMP", str(tmp_dir))
        env.setdefault("TMP", str(tmp_dir))
        try:
            with log.open("w", encoding="utf-8") as fh:
                fh.write(f"$ {' '.join(cmd)}\n  cwd={cwd}\n\n")
                fh.flush()
                pr = subprocess.run(
                    cmd,
                    cwd=cwd,
                    env=env,
                    stdout=fh,
                    stderr=subprocess.STDOUT,
                    timeout=p.timeout,
                )
            code, dur = pr.returncode, time.time() - t0
            st = PASS if code == 0 else FAIL
            reason = f"exit={code}" if st == PASS else f"exit={code} · {tail(log)}"
        except subprocess.TimeoutExpired:
            dur, st, reason = time.time() - t0, FAIL, f"timeout {p.timeout}s"
        except FileNotFoundError as exc:
            st, reason = SKIP, f"executable not found: {exc.filename}"
        except Exception as exc:
            st, reason = FAIL, f"orchestration error: {exc}"

    results[p.id] = {
        "state": st,
        "reason": reason,
        "duration_s": round(dur, 2),
        "exit_code": code,
        "title": p.title,
        "optional": p.optional,
        "deferred": p.deferred,
        "demonstrates": p.demonstrates,
        "log": str(OUT / f"{p.id}.log"),
    }
    print(f"  {ICON[st]} {p.id:<20} {dur:6.1f}s  {p.title}")
    if st != PASS and reason:
        print(f"         -> {reason[:160]}")
    return st


def compute_claims(results: dict) -> tuple[int, dict]:
    reached, detail = -1, {}
    for lvl in sorted(CLAIMS):
        title, meaning, needed = CLAIMS[lvl]
        states = {f: results.get(f, {}).get("state", "NOT-RUN") for f in needed}
        ok = all(s == PASS for s in states.values())
        detail[lvl] = {"title": title, "meaning": meaning, "phases": states, "reached": ok}
        if ok and all(detail[prev]["reached"] for prev in sorted(CLAIMS) if prev < lvl):
            reached = lvl
    return reached, detail


def print_claims(reached: int, detail: dict, results: dict) -> None:
    print("\nCLAIM LADDER")
    for lvl in sorted(detail):
        d = detail[lvl]
        mark = "REACHED" if d["reached"] else "not reached"
        print(f"  L{lvl} [{mark}] {d['title']}")
        if not d["reached"]:
            missing = [f"{k}={v}" for k, v in d["phases"].items() if v != PASS]
            print(f"       pending: {', '.join(missing)}")
    print("\nVERIFIED CLAIM")
    if reached < 0:
        print("  None yet.")
    else:
        print(f"  L{reached}: {CLAIMS[reached][1]}")
    non_pass = [p.id for p in PHASES if results.get(p.id, {}).get("state") in (MISSING, SKIP, DEFERRED)]
    if non_pass:
        print(f"\nNOT COUNTED AS GREEN ({len(non_pass)}): {', '.join(non_pass)}")


def cmd_run(opts) -> int:
    OUT.mkdir(parents=True, exist_ok=True)
    zt = Path(opts.zt).resolve()
    seed = opts.seed or find_seed(zt) or "{seed-not-found}"
    ctx = {"root": str(ROOT), "zt": str(zt), "seed": seed, "py": sys.executable}
    results: dict = {}
    ordered = PHASES

    if opts.until:
        keep, stack = set(), [opts.until]
        while stack:
            pid = stack.pop()
            if pid in keep:
                continue
            keep.add(pid)
            stack.extend(BY_ID[pid].needs)
        ordered = [p for p in PHASES if p.id in keep]
    if opts.from_:
        idx = next((i for i, p in enumerate(ordered) if p.id == opts.from_), 0)
        ordered = ordered[idx:]

    print("NexusZT / ZeroTrust evidence pipeline")
    print(f"  root={ROOT}")
    print(f"  zerotrust={zt}")
    print(f"  seed={seed}\n")
    print("PHASES")
    for idx, p in enumerate(ordered):
        st = run_phase(p, ctx, results, opts)
        if st == FAIL and not p.optional and not opts.continue_on_error:
            for q in ordered[idx + 1 :]:
                results[q.id] = {
                    "state": BLOCKED,
                    "reason": f"aborted after failure in {p.id}",
                    "duration_s": 0.0,
                    "exit_code": None,
                    "title": q.title,
                    "optional": q.optional,
                    "deferred": q.deferred,
                    "demonstrates": q.demonstrates,
                    "log": "",
                }
            break

    reached, detail = compute_claims(results)
    print_claims(reached, detail, results)

    counts: dict[str, int] = {}
    for r in results.values():
        counts[r["state"]] = counts.get(r["state"], 0) + 1
    print("\nSUMMARY  " + "  ".join(f"{k}={v}" for k, v in sorted(counts.items())))

    report = {
        "timestamp": int(time.time()),
        "root": str(ROOT),
        "zerotrust": str(zt),
        "seed": seed,
        "strict": opts.strict,
        "claim_level": reached,
        "claims": detail,
        "counts": counts,
        "phases": results,
    }
    (OUT / "report.json").write_text(json.dumps(report, indent=2), encoding="utf-8")

    hard_fail = any(r["state"] == FAIL and not r["optional"] for r in results.values())
    incomplete = any(r["state"] in (MISSING, SKIP, DEFERRED) for r in results.values())
    if hard_fail:
        return 1
    if opts.strict and incomplete:
        return 1
    return 0 if reached >= 0 else 2


def cmd_only(opts) -> int:
    if opts.phase not in BY_ID:
        sys.exit(f"unknown phase: {opts.phase}")
    opts.until = opts.phase
    opts.from_ = None
    opts.continue_on_error = True
    return cmd_run(opts)


def cmd_status() -> None:
    report_path = OUT / "report.json"
    if not report_path.exists():
        sys.exit("No previous runs. Execute: python tools/ci/pipeline.py run")
    r = json.loads(report_path.read_text(encoding="utf-8"))
    print(f"Last run (claim L{r['claim_level']})")
    for pid, p in r["phases"].items():
        print(f"  {ICON[p['state']]} {pid:<20} {p['reason'][:90]}")


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    sub = ap.add_subparsers(dest="cmd", required=True)
    for name in ("run", "only", "status", "claims"):
        s = sub.add_parser(name)
        s.add_argument("phase", nargs="?")
        s.add_argument("--zt", default=os.environ.get("ZEROTRUST_REPO", "../ZeroTrust"))
        s.add_argument("--seed")
        s.add_argument("--until")
        s.add_argument("--from", dest="from_")
        s.add_argument("--continue-on-error", action="store_true")
        s.add_argument("--strict", action="store_true")
        s.add_argument("--allow-deferred", action="store_true")
    o = ap.parse_args()
    if o.cmd == "run":
        return cmd_run(o)
    if o.cmd == "only":
        return cmd_only(o)
    if o.cmd == "status":
        cmd_status()
        return 0
    if o.cmd == "claims":
        f = OUT / "report.json"
        if not f.exists():
            sys.exit("No previous runs. Execute: python tools/ci/pipeline.py run")
        r = json.loads(f.read_text(encoding="utf-8"))
        print_claims(r["claim_level"], {int(k): v for k, v in r["claims"].items()}, r["phases"])
        return 0
    return 1


if __name__ == "__main__":
    raise SystemExit(main())
