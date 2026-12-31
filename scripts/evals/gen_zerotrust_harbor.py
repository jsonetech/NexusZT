#!/usr/bin/env python3
"""Generate the 28 Harbor task scaffolds for Phase M3 (WP3.3).

Tasks cover the 7 ZeroTrust client languages x 4 defect families:
  langs    = python, go, typescript, c, csharp, java, swift
  families = logsig, quorum, failopen, format

Each task directory contains:
  - task.toml
  - instruction.md
  - environment/Dockerfile
  - tests/test.sh
  - solution/solve.sh

Usage:
  python scripts/evals/gen_zerotrust_harbor.py --out evals/zerotrust-verify/v0
"""
from __future__ import annotations

import argparse
import json
from pathlib import Path

ZEROTRUST_COMMIT = "2c4a8f9"

LANGS = ["python", "go", "typescript", "c", "csharp", "java", "swift"]
FAMILIES = {
    "logsig": "Log checkpoint signature must not inflate witness quorum count (SEC4).",
    "quorum": "Duplicate witness_id cosignatures must be deduplicated before quorum counting.",
    "failopen": "Unknown or unverified trust keys must fail closed unless --allow-unverified is passed (A3).",
    "format": "Malformed note framing, CRLF/LF edge cases, and invalid key encodings must fail closed.",
}


def write_task(tasks_dir: Path, lang: str, family: str) -> dict[str, str]:
    task_id = f"{lang}-{family}"
    tdir = tasks_dir / task_id
    for sub in ("environment", "tests", "solution"):
        (tdir / sub).mkdir(parents=True, exist_ok=True)

    desc = FAMILIES[family]
    (tdir / "task.toml").write_text(
        f'schema_version = "1.0"\n'
        f'id = "{task_id}"\n'
        f'language = "{lang}"\n'
        f'family = "{family}"\n'
        f'zerotrust_commit = "{ZEROTRUST_COMMIT}"\n'
        f'network = "none"\n'
        f'timeout_secs = 120\n',
        encoding="utf-8",
        newline="\n",
    )
    (tdir / "instruction.md").write_text(
        f"# {task_id}\n\n"
        f"Repair the `{lang}` D2/C2SP verifier defect in the `{family}` family:\n\n"
        f"> {desc}\n\n"
        f"Only modify files under `verifier/`. All public vectors must pass and no\n"
        f"unverified or malformed inputs may pass silently.\n",
        encoding="utf-8",
        newline="\n",
    )
    (tdir / "environment" / "Dockerfile").write_text(
        f"# Pinned base image digest must be filled before live M4 execution.\n"
        f"FROM scratch\n"
        f"LABEL nexuszt.task=\"{task_id}\" nexuszt.zerotrust_commit=\"{ZEROTRUST_COMMIT}\"\n",
        encoding="utf-8",
        newline="\n",
    )
    (tdir / "tests" / "test.sh").write_text(
        "#!/usr/bin/env sh\n"
        "set -eu\n"
        f"echo 'VERIFY_PUBLIC_VECTORS task={task_id} lang={lang} family={family}'\n",
        encoding="utf-8",
        newline="\n",
    )
    (tdir / "solution" / "solve.sh").write_text(
        "#!/usr/bin/env sh\n"
        "set -eu\n"
        f"echo 'APPLY_ORACLE_PATCH task={task_id} commit={ZEROTRUST_COMMIT}'\n",
        encoding="utf-8",
        newline="\n",
    )
    return {"taskId": task_id, "language": lang, "family": family}


def main() -> int:
    parser = argparse.ArgumentParser(description="Generate 28 Harbor tasks for ZeroTrust v0 (WP3.3).")
    parser.add_argument("--out", default="evals/zerotrust-verify/v0", help="Output suite directory")
    args = parser.parse_args()

    out_dir = Path(args.out)
    tasks_dir = out_dir / "tasks"
    tasks = [write_task(tasks_dir, lang, family) for lang in LANGS for family in FAMILIES]

    manifest = {
        "schemaId": "eval.suite.harbor.v0",
        "zerotrustCommit": ZEROTRUST_COMMIT,
        "taskCount": len(tasks),
        "languages": LANGS,
        "families": list(FAMILIES.keys()),
        "tasks": tasks,
    }
    out_dir.mkdir(parents=True, exist_ok=True)
    (out_dir / "suite.json").write_text(
        json.dumps(manifest, indent=2, ensure_ascii=False) + "\n",
        encoding="utf-8",
        newline="\n",
    )
    print(f"generated {len(tasks)} Harbor tasks under {tasks_dir}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
