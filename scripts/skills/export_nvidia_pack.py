#!/usr/bin/env python3
"""Export the curated NVIDIA governance/security skill subset with a SHA-256 provenance manifest."""
from __future__ import annotations

import argparse
import hashlib
import json
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
GLOBAL_SKILLS = Path.home() / ".gemini" / "config" / "skills"
DEST_DIR = ROOT / "skills" / "nvidia-curated"
MANIFEST_PATH = ROOT / "skills" / "manifest.json"
CURATED = [
    "skill-card-generator",
    "nemoclaw-user-guide",
    "nvat-corim-attestation",
]


def dir_digest_lf(folder: Path) -> str:
    h = hashlib.sha256()
    files = sorted(
        (p for p in folder.rglob("*") if p.is_file()),
        key=lambda p: p.relative_to(folder).as_posix(),
    )
    for p in files:
        rel = p.relative_to(folder).as_posix().encode("utf-8")
        data = p.read_bytes().replace(b"\r\n", b"\n")
        h.update(len(rel).to_bytes(8, "big"))
        h.update(rel)
        h.update(len(data).to_bytes(8, "big"))
        h.update(data)
    return h.hexdigest()


def export_pack() -> int:
    DEST_DIR.mkdir(parents=True, exist_ok=True)
    entries = []
    for name in CURATED:
        src = GLOBAL_SKILLS / name
        if not src.is_dir():
            print(f"SKIP (not installed locally): {name}")
            continue
        dst = DEST_DIR / name
        if dst.exists():
            shutil.rmtree(dst)
        shutil.copytree(src, dst)
        skill_md = dst / "SKILL.md"
        entries.append(
            {
                "name": name,
                "source": "nvidia-local-skills",
                "path": dst.relative_to(ROOT).as_posix(),
                "skill_md_present": skill_md.is_file(),
                "skill_card_present": (dst / "skill-card.md").is_file(),
                "sha256": dir_digest_lf(dst),
            }
        )
    manifest = {"schema": "nexuszt.skill-pack.v1", "skills": entries}
    MANIFEST_PATH.parent.mkdir(parents=True, exist_ok=True)
    MANIFEST_PATH.write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
    print(f"Exported {len(entries)} curated skills -> {MANIFEST_PATH.relative_to(ROOT)}")
    return 0


def verify_pack() -> int:
    if not MANIFEST_PATH.is_file():
        print("FAIL: missing skills/manifest.json", file=sys.stderr)
        return 1
    manifest = json.loads(MANIFEST_PATH.read_text(encoding="utf-8"))
    for entry in manifest.get("skills", []):
        folder = ROOT / entry["path"]
        if not folder.is_dir():
            print(f"FAIL: missing directory {entry['path']}", file=sys.stderr)
            return 1
        got = dir_digest_lf(folder)
        if got != entry["sha256"]:
            print(
                f"FAIL: sha256 mismatch for {entry['name']}: got {got}, want {entry['sha256']}",
                file=sys.stderr,
            )
            return 1
    print(f"OK: verified {len(manifest.get('skills', []))} curated skills")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--verify", action="store_true")
    args = parser.parse_args()
    return verify_pack() if args.verify else export_pack()


if __name__ == "__main__":
    raise SystemExit(main())
