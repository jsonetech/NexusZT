#!/usr/bin/env python3
"""Generate the 28 Harbor task packages for Phase M3 (WP3.3).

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

# Canonical upstream image repositories, immutable @sha256: digests (pinned via
# `docker buildx imagetools inspect`), and offline verify commands per client.
LANG_SPECS: dict[str, dict[str, str]] = {
    "python": {
        "base_image": "python:3.12-slim",
        "digest": "sha256:df5f432ededef71dda688441d1e57f631b2427541ac6cce5cf65da41745d3f76",
        "verify_cmd": "python3 -m unittest discover -s verifier/python/tests -v",
    },
    "go": {
        "base_image": "golang:1.24-alpine",
        "digest": "sha256:8bee1901f1e530bfb4a7850aa7a479d17ae3a18beb6e09064ed54cfd245b7191",
        "verify_cmd": "cd verifier/go && go test ./...",
    },
    "typescript": {
        "base_image": "node:22-alpine",
        "digest": "sha256:83d923b3c7447fd998cbada9d918d67f64efc7375a104f4ce681f0e8cd496400",
        "verify_cmd": "cd verifier/typescript && npm test",
    },
    "c": {
        "base_image": "debian:bookworm-slim",
        "digest": "sha256:8fc23199a66929a35c183c2592c022cd5a99f07fd512fc0e1b9cee4b7329fe2c",
        "verify_cmd": "make -C verifier/c test",
    },
    "csharp": {
        "base_image": "mcr.microsoft.com/dotnet/sdk:8.0",
        "digest": "sha256:1b955f179b02df4f0eb5fadedaa898cbe44d620a64aab52eec72c8e91d1355b5",
        "verify_cmd": "dotnet test verifier/csharp --no-restore",
    },
    "java": {
        "base_image": "eclipse-temurin:21-jdk-alpine",
        "digest": "sha256:c07bb82e004a166b5d3d63b84ad70e2e822f228505e2e0c0b8dfdc2890d22f13",
        "verify_cmd": "cd verifier/java && ./gradlew test --offline",
    },
    "swift": {
        "base_image": "swift:6.0-slim",
        "digest": "sha256:8ca4bbb0bf9aa0e97f1a3f9e5aa3cd62387479696300c7d652a2897535aab526",
        "verify_cmd": "cd verifier/swift && swift test --skip-update",
    },
}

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

    spec = LANG_SPECS[lang]
    desc = FAMILIES[family]
    (tdir / "task.toml").write_text(
        f'schema_version = "1.0"\n'
        f'id = "{task_id}"\n'
        f'language = "{lang}"\n'
        f'family = "{family}"\n'
        f'zerotrust_commit = "{ZEROTRUST_COMMIT}"\n'
        f'network = "none"\n'
        f'timeout_secs = 120\n'
        f'defect_patch = "defects/{lang}/{family}.patch"\n',
        encoding="utf-8",
        newline="\n",
    )
    (tdir / "instruction.md").write_text(
        f"# {task_id}\n\n"
        f"Repair the `{lang}` D2/C2SP verifier defect in the `{family}` family:\n\n"
        f"> {desc}\n\n"
        f"## Constraints\n"
        f"- Only modify files under `verifier/{lang}/`.\n"
        f"- All public vectors must pass (`{spec['verify_cmd']}`).\n"
        f"- No unverified, duplicate, or malformed inputs may pass silently.\n"
        f"- ZeroTrust baseline commit: `{ZEROTRUST_COMMIT}`.\n",
        encoding="utf-8",
        newline="\n",
    )
    (tdir / "environment" / "Dockerfile").write_text(
        f"# Pinned immutable digest via `docker buildx imagetools inspect {spec['base_image']}`.\n"
        f"FROM {spec['base_image']}@{spec['digest']}\n"
        f"WORKDIR /workspace\n"
        f"COPY --chown=65534:65534 verifier/ ./verifier/\n"
        f"USER 65534:65534\n"
        f'LABEL nexuszt.task="{task_id}" \\\n'
        f'      nexuszt.language="{lang}" \\\n'
        f'      nexuszt.family="{family}" \\\n'
        f'      nexuszt.zerotrust_commit="{ZEROTRUST_COMMIT}"\n',
        encoding="utf-8",
        newline="\n",
    )
    (tdir / "tests" / "test.sh").write_text(
        "#!/usr/bin/env sh\n"
        "set -eu\n"
        f'echo "Running Harbor verification for {task_id} ({ZEROTRUST_COMMIT})"\n'
        f'if [ ! -d "verifier/{lang}" ]; then\n'
        f'  echo "ERROR: verifier/{lang} directory missing" >&2\n'
        "  exit 2\n"
        "fi\n"
        f"{spec['verify_cmd']}\n",
        encoding="utf-8",
        newline="\n",
    )
    (tdir / "solution" / "solve.sh").write_text(
        "#!/usr/bin/env sh\n"
        "set -eu\n"
        f'PATCH_PATH="defects/{lang}/{family}.patch"\n'
        'if [ ! -f "$PATCH_PATH" ]; then\n'
        '  echo "ERROR: oracle patch not found at $PATCH_PATH" >&2\n'
        "  exit 1\n"
        "fi\n"
        'git apply --reverse --check "$PATCH_PATH"\n'
        'git apply --reverse "$PATCH_PATH"\n',
        encoding="utf-8",
        newline="\n",
    )
    return {
        "taskId": task_id,
        "language": lang,
        "family": family,
        "baseImage": f"{spec['base_image']}@{spec['digest']}",
        "defectPatch": f"defects/{lang}/{family}.patch",
    }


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
