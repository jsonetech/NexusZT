#!/usr/bin/env python3
"""Generate 28 real unified-diff defect patches against ZeroTrust 2c4a8f9.

Each patch introduces one targeted defect in the verifier so Harbor M3/M4
oracle runs (`git apply --reverse`) restore the clean 2c4a8f9 baseline.

Usage:
  python scripts/evals/gen_zerotrust_defects.py \
    --zerotrust C:/Users/sonet/Documents/GitHub/ZeroTrust \
    --out evals/zerotrust-verify/v0/defects
"""
from __future__ import annotations

import argparse
import difflib
from pathlib import Path

# (lang, family) -> (relative_file_path, exact_old_substring, defective_new_substring)
DEFECT_SPECS: dict[tuple[str, str], tuple[str, str, str]] = {
    # Python
    ("python", "logsig"): (
        "python/src/d2note/quorum.py",
        "        and not log_signature_verified",
        "        and False  # injected logsig defect",
    ),
    ("python", "quorum"): (
        "python/src/d2note/quorum.py",
        "    if cosigs >= 2 and verified >= 2:",
        "    if cosigs >= 2 and verified >= 1:  # injected quorum defect",
    ),
    ("python", "failopen"): (
        "python/src/d2note/quorum.py",
        "    if cosigs >= 2 and verified == 0 and keys_provided:",
        "    if False and cosigs >= 2 and verified == 0 and keys_provided:  # injected failopen defect",
    ),
    ("python", "format"): (
        "python/src/d2note/quorum.py",
        "    if leaf_index >= tree_size:",
        "    if leaf_index > tree_size:  # injected format defect",
    ),
    # Go
    ("go", "logsig"): (
        "internal/d2note/verify.go",
        "\tif policy != nil && policy.LogVkeyForOrigin(note.Origin) != nil && !logSignatureVerified {",
        "\tif false && policy != nil && policy.LogVkeyForOrigin(note.Origin) != nil && !logSignatureVerified { // injected logsig defect",
    ),
    ("go", "quorum"): (
        "internal/d2note/verify.go",
        "\tif cosigs >= 2 && verified >= 2 {",
        "\tif cosigs >= 2 && verified >= 1 { // injected quorum defect",
    ),
    ("go", "failopen"): (
        "internal/d2note/verify.go",
        "\tif cosigs >= 2 && verified == 0 && keysProvided {",
        "\tif false && cosigs >= 2 && verified == 0 && keysProvided { // injected failopen defect",
    ),
    ("go", "format"): (
        "internal/d2note/verify.go",
        "\tif leafIndex >= treeSize {",
        "\tif leafIndex > treeSize { // injected format defect",
    ),
    # TypeScript
    ("typescript", "logsig"): (
        "typescript/src/d2note/verify.ts",
        "  if (policy && policy.logVkeyForOrigin(note.origin) && !logSignatureVerified) {",
        "  if (false && policy && policy.logVkeyForOrigin(note.origin) && !logSignatureVerified) { // injected logsig defect",
    ),
    ("typescript", "quorum"): (
        "typescript/src/d2note/verify.ts",
        "  if (cosigs >= 2 && verified >= 2) {",
        "  if (cosigs >= 2 && verified >= 1) { // injected quorum defect",
    ),
    ("typescript", "failopen"): (
        "typescript/src/d2note/verify.ts",
        "  if (cosigs >= 2 && verified === 0 && keysProvided) {",
        "  if (false && cosigs >= 2 && verified === 0 && keysProvided) { // injected failopen defect",
    ),
    ("typescript", "format"): (
        "typescript/src/d2note/verify.ts",
        "  if (leafIndex >= treeSize) {",
        "  if (leafIndex > treeSize) { // injected format defect",
    ),
    # C
    ("c", "logsig"): (
        "c/src/quorum.c",
        "    if (policy && d2note_policy_log_for_origin(policy, note->origin) != NULL && !log_signature_verified) {",
        "    if (0 && policy && d2note_policy_log_for_origin(policy, note->origin) != NULL && !log_signature_verified) { /* injected logsig defect */",
    ),
    ("c", "quorum"): (
        "c/src/quorum.c",
        "    if (cosigs >= 2 && verified >= 2) {",
        "    if (cosigs >= 2 && verified >= 1) { /* injected quorum defect */",
    ),
    ("c", "failopen"): (
        "c/src/quorum.c",
        "    if (cosigs >= 2 && verified == 0 && keys_provided) {",
        "    if (0 && cosigs >= 2 && verified == 0 && keys_provided) { /* injected failopen defect */",
    ),
    ("c", "format"): (
        "c/src/quorum.c",
        "        return D2NOTE_EXIT_FORMAT;",
        "        return D2NOTE_EXIT_OK; /* injected format defect */",
    ),
    # C#
    ("csharp", "logsig"): (
        "csharp/src/Quorum.cs",
        "        if (policy is not null && policy.LogVkeyForOrigin(note.Origin) is not null && !logSignatureVerified)",
        "        if (false && policy is not null && policy.LogVkeyForOrigin(note.Origin) is not null && !logSignatureVerified) // injected logsig defect",
    ),
    ("csharp", "quorum"): (
        "csharp/src/Quorum.cs",
        "        if (cosigs >= 2 && verified >= 2)",
        "        if (cosigs >= 2 && verified >= 1) // injected quorum defect",
    ),
    ("csharp", "failopen"): (
        "csharp/src/Quorum.cs",
        "        if (cosigs >= 2 && verified == 0 && keysProvided)",
        "        if (false && cosigs >= 2 && verified == 0 && keysProvided) // injected failopen defect",
    ),
    ("csharp", "format"): (
        "csharp/src/Quorum.cs",
        "        if (leafIndex >= treeSize)",
        "        if (leafIndex > treeSize) // injected format defect",
    ),
    # Java
    ("java", "logsig"): (
        "java/src/main/java/com/jsonetech/d2note/Quorum.java",
        "        if (policy != null && policy.logVkeyForOrigin(note.origin) != null && !logSignatureVerified) {",
        "        if (false && policy != null && policy.logVkeyForOrigin(note.origin) != null && !logSignatureVerified) { // injected logsig defect",
    ),
    ("java", "quorum"): (
        "java/src/main/java/com/jsonetech/d2note/Quorum.java",
        "        if (cosigs >= 2 && verified >= 2) {",
        "        if (cosigs >= 2 && verified >= 1) { // injected quorum defect",
    ),
    ("java", "failopen"): (
        "java/src/main/java/com/jsonetech/d2note/Quorum.java",
        "        if (cosigs >= 2 && verified == 0 && keysProvided) {",
        "        if (false && cosigs >= 2 && verified == 0 && keysProvided) { // injected failopen defect",
    ),
    ("java", "format"): (
        "java/src/main/java/com/jsonetech/d2note/Quorum.java",
        "        if (leafIndex.compareTo(treeSize) >= 0) {",
        "        if (leafIndex.compareTo(treeSize) > 0) { // injected format defect",
    ),
    # Swift
    ("swift", "logsig"): (
        "swift/Sources/D2Note/Quorum.swift",
        "        if let policy, policy.logVkeyForOrigin(note.origin) != nil, !logSignatureVerified {",
        "        if false, let policy, policy.logVkeyForOrigin(note.origin) != nil, !logSignatureVerified { // injected logsig defect",
    ),
    ("swift", "quorum"): (
        "swift/Sources/D2Note/Quorum.swift",
        "        if cosigs >= 2 && verified >= 2 {",
        "        if cosigs >= 2 && verified >= 1 { // injected quorum defect",
    ),
    ("swift", "failopen"): (
        "swift/Sources/D2Note/Quorum.swift",
        "        if cosigs >= 2 && verified == 0 && keysProvided {",
        "        if false && cosigs >= 2 && verified == 0 && keysProvided { // injected failopen defect",
    ),
    ("swift", "format"): (
        "swift/Sources/D2Note/Quorum.swift",
        "            return exitFormat",
        "            return exitOk // injected format defect",
    ),
}


def main() -> int:
    parser = argparse.ArgumentParser(description="Generate 28 real unified-diff defect patches.")
    parser.add_argument("--zerotrust", required=True, help="Path to ZeroTrust checkout at 2c4a8f9")
    parser.add_argument("--out", default="evals/zerotrust-verify/v0/defects", help="Output directory")
    args = parser.parse_args()

    zt_root = Path(args.zerotrust)
    out_root = Path(args.out)

    for (lang, family), (rel_path, old_line, new_line) in DEFECT_SPECS.items():
        src = zt_root / rel_path
        text = src.read_text(encoding="utf-8")
        count = text.count(old_line)
        if count != 1:
            raise RuntimeError(f"{lang}-{family}: expected exactly 1 match in {rel_path}, found {count}")
        patched = text.replace(old_line, new_line, 1)

        diff = "".join(
            difflib.unified_diff(
                text.splitlines(keepends=True),
                patched.splitlines(keepends=True),
                fromfile=f"a/{rel_path}",
                tofile=f"b/{rel_path}",
                n=3,
            )
        )
        patch_path = out_root / lang / f"{family}.patch"
        patch_path.parent.mkdir(parents=True, exist_ok=True)
        patch_path.write_text(diff, encoding="utf-8", newline="\n")

    print(f"generated {len(DEFECT_SPECS)} real unified-diff patches under {out_root}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
