#!/usr/bin/env python3
"""Environment diagnostic for NexusZT / ZeroTrust pipeline (stdlib only)."""
from __future__ import annotations

import argparse
import json
import shutil
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from phases import PHASES  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
HEAVY = {"cargo-kani"}


def ver(cmd: list[str]) -> str | None:
    try:
        p = subprocess.run(cmd, capture_output=True, text=True, timeout=20)
        text = (p.stdout or p.stderr).strip()
        return text.splitlines()[0][:70] if p.returncode == 0 and text else None
    except Exception:
        return None


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--zt", default="../ZeroTrust")
    a = ap.parse_args()
    zt = Path(a.zt).resolve()

    tools = {
        "cargo": ["cargo", "--version"],
        "rustc": ["rustc", "--version"],
        "go": ["go", "version"],
        "python": [sys.executable, "--version"],
        "node": ["node", "--version"],
        "java": ["java", "-version"],
        "dotnet": ["dotnet", "--version"],
        "gcc": ["gcc", "--version"],
        "swift": ["swift", "--version"],
        "just": ["just", "--version"],
        "cargo-kani": ["cargo", "kani", "--version"],
        "cargo-llvm-cov": ["cargo", "llvm-cov", "--version"],
        "cargo-mutants": ["cargo", "mutants", "--version"],
        "tokei": ["tokei", "--version"],
    }

    print("TOOLCHAIN")
    present: dict[str, str | None] = {}
    for name, cmd in tools.items():
        v = ver(cmd) if shutil.which(cmd[0]) else None
        present[name] = v
        mark = "[OK]" if v else "[--]"
        note = "" if v else (" (heavy: manual install)" if name in HEAVY else "")
        print(f"  {mark} {name:<16} {v or 'MISSING'}{note}")

    print("\nREPOS")
    for label, path, marker in [("NexusZT", ROOT, "Cargo.toml"), ("ZeroTrust", zt, "go.mod")]:
        ok = (path / marker).exists()
        print(f"  {'[OK]' if ok else '[XX]'} {label:<10} {path} ({marker} {'ok' if ok else 'missing'})")

    print("\nPHASES READY TODAY")
    ready, blocked = [], []
    ctx = {"root": str(ROOT), "zt": str(zt), "seed": "", "py": sys.executable}
    for p in PHASES:
        no_file = [f for f in p.requires_files if not Path(f.format(**ctx)).exists()]
        no_tool = [t for t in p.requires_tools if not present.get(t)]
        if no_file:
            blocked.append((p.id, "missing file: " + ", ".join(Path(x).name for x in no_file[:2])))
        elif no_tool:
            blocked.append((p.id, "missing tool: " + ", ".join(no_tool)))
        else:
            ready.append(p.id)
    for pid in ready:
        print(f"  [OK] {pid}")
    for pid, why in blocked:
        print(f"  [--] {pid:<20} {why}")

    print(f"\nSUMMARY: {len(ready)}/{len(PHASES)} phases ready today.")
    (ROOT / "audit").mkdir(exist_ok=True)
    (ROOT / "audit" / "doctor.json").write_text(
        json.dumps({"tools": present, "ready": ready, "blocked": dict(blocked)}, indent=2),
        encoding="utf-8",
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
