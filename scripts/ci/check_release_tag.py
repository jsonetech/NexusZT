#!/usr/bin/env python3
"""Fail unless a release tag (``vX.Y.Z``) matches every workspace crate version.

Usage: scripts/ci/check_release_tag.py v0.1.0

Run from anywhere inside the repository; needs ``cargo`` on PATH. It reads the
manifests only (``cargo metadata --no-deps``), so it works without network
access and before any dependency has been built.
"""

from __future__ import annotations

import json
import re
import subprocess
import sys

TAG_PATTERN = re.compile(r"v(?P<version>\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?)")


def workspace_versions() -> dict[str, str]:
    """Return ``{crate name: version}`` for every workspace member."""
    output = subprocess.run(
        ["cargo", "metadata", "--no-deps", "--format-version", "1", "--locked"],
        check=True,
        capture_output=True,
        text=True,
    ).stdout
    return {pkg["name"]: pkg["version"] for pkg in json.loads(output)["packages"]}


def main(argv: list[str]) -> int:
    if len(argv) != 2:
        print(f"usage: {argv[0]} vX.Y.Z", file=sys.stderr)
        return 2

    tag = argv[1]
    match = TAG_PATTERN.fullmatch(tag)
    if match is None:
        print(
            f"error: {tag!r} is not a release tag of the form vX.Y.Z", file=sys.stderr
        )
        return 1
    expected = match["version"]

    versions = workspace_versions()
    by_version: dict[str, list[str]] = {}
    for name, version in sorted(versions.items()):
        if version != expected:
            by_version.setdefault(version, []).append(name)
    if by_version:
        print(
            f"error: tag {tag} does not match the workspace version:", file=sys.stderr
        )
        for version, names in sorted(by_version.items()):
            print(
                f"  {len(names)} crate(s) are at {version}: {', '.join(names)}",
                file=sys.stderr,
            )
        print(
            f'Set `[workspace.package] version = "{expected}"` (and commit) before tagging.',
            file=sys.stderr,
        )
        return 1

    print(f"ok: tag {tag} matches all {len(versions)} workspace crates ({expected})")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
