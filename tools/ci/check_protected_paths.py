#!/usr/bin/env python3
"""check_protected_paths.py — diff gate for protected paths and test-weakening edits.

Two independent checks, both stdlib-only:

1. PROTECTED PATHS. A fixed set of gate/policy paths (mirroring `.github/CODEOWNERS`)
   must not be touched by a change labeled as a fix. Fix-labeled diffs that touch a
   protected path are rejected: those paths encode kill criteria and must change only
   through a reviewed feature/refactor, never smuggled inside a "fix".

2. TEST-WEAKENING EDITS. A diff that adds `#[ignore]`, `xfail`, `--skip-*`,
   `should_panic`, or deletes more tests than it adds (deletion ratio > 0.2 in a fix
   context) is rejected. Tests are never removed or disabled to make a gate green.

The gate reads a unified diff (stdin or --diff FILE) and an optional commit/PR label
(--label fix|feature|refactor|docs|chore|ci|test, or inferred from the first commit
subject when --label is omitted and a git repo is available).

Self-test: `python tools/ci/check_protected_paths.py --self-test` runs a synthetic
violating diff and a clean diff through the same logic and asserts the verdicts.

Usage:
    git diff --unified=0 base...head | python tools/ci/check_protected_paths.py --label fix
    python tools/ci/check_protected_paths.py --self-test
Exit: 0 when the diff is acceptable; nonzero on any violation.
"""
from __future__ import annotations

import argparse
import re
import sys
from dataclasses import dataclass, field

# ---------------------------------------------------------------------------
# Protected paths (must mirror .github/CODEOWNERS)
# ---------------------------------------------------------------------------

PROTECTED_PREFIXES = (
    "tests/",
    "crates/",          # narrowed below to */tests/ and */benches/ only
    "xtask/",
    "tools/ci/",
    "tools/e2e/",
)

# Glob-style protected patterns. A path is protected if it matches any of these.
PROTECTED_GLOBS = (
    r"^tests/",
    r"^crates/[^/]+/tests/",
    r"^crates/[^/]+/benches/",
    r"^xtask/",
    r"^tools/ci/",
    r"^tools/e2e/",
    r"\.golden$",
    r"^crates/nexus-gateway/tests/fixtures/",
    r"^deny\.toml$",
    r"^Cargo\.lock$",
)

# Test-weakening tokens that must never be ADDED by a fix.
FORBIDDEN_ADDITIONS = (
    r"#\[ignore",
    r"\bxfail\b",
    r"--skip-",
    r"#\[should_panic",
)

# Ratio of deleted-to-added test lines above which a fix is rejected.
DELETION_RATIO_LIMIT = 0.2

# A "test line" is one that looks like a test definition or assertion.
TEST_LINE_RE = re.compile(r"#\[(test|ignore|should_panic)|\b(fn|def|test_)\b|assert|proptest!|@Test|@pytest")


def is_protected(path: str) -> bool:
    return any(re.match(g, path) for g in PROTECTED_GLOBS)


@dataclass
class DiffStats:
    added_tests: int = 0
    deleted_tests: int = 0
    forbidden_added: list[str] = field(default_factory=list)
    protected_touched: list[str] = field(default_factory=list)


def parse_diff(diff_text: str) -> DiffStats:
    stats = DiffStats()
    current_file = None
    for line in diff_text.splitlines():
        if line.startswith("+++ "):
            # +++ b/path/to/file  (or /dev/null)
            p = line[4:].strip()
            if p.startswith("b/"):
                p = p[2:]
            current_file = None if p == "/dev/null" else p
            continue
        if line.startswith("--- "):
            continue
        if line.startswith("diff --git "):
            current_file = None
            continue
        if line.startswith("@@"):
            continue
        if current_file is None:
            continue
        if is_protected(current_file):
            if current_file not in stats.protected_touched:
                stats.protected_touched.append(current_file)
        if line.startswith("+") and not line.startswith("+++"):
            body = line[1:]
            if TEST_LINE_RE.search(body):
                stats.added_tests += 1
            for pat in FORBIDDEN_ADDITIONS:
                if re.search(pat, body):
                    stats.forbidden_added.append(f"{current_file}: {body.strip()[:80]}")
        elif line.startswith("-") and not line.startswith("---"):
            body = line[1:]
            if TEST_LINE_RE.search(body):
                stats.deleted_tests += 1
    return stats


def evaluate(stats: DiffStats, label: str) -> list[str]:
    """Return a list of violation strings; empty means the diff is acceptable."""
    violations: list[str] = []
    is_fix = label.strip().lower() == "fix"

    if is_fix and stats.protected_touched:
        violations.append(
            "fix-labeled diff touches protected path(s): " + ", ".join(stats.protected_touched)
        )

    if stats.forbidden_added:
        violations.append(
            "diff adds test-weakening token(s): " + "; ".join(stats.forbidden_added[:5])
        )

    if is_fix and stats.deleted_tests > 0:
        denom = max(stats.added_tests, 1)
        ratio = stats.deleted_tests / denom
        if ratio > DELETION_RATIO_LIMIT:
            violations.append(
                f"fix-labeled diff deletes tests (deleted={stats.deleted_tests} "
                f"added={stats.added_tests} ratio={ratio:.2f} > {DELETION_RATIO_LIMIT})"
            )
    return violations


def infer_label(diff_text: str) -> str:
    """Best-effort label from a leading commit-subject line, else 'feature'."""
    for line in diff_text.splitlines():
        if line.startswith(("fix(", "fix:")):
            return "fix"
        if line.startswith(("feat(", "feat:")):
            return "feature"
        if line.startswith(("refactor(", "refactor:")):
            return "refactor"
        if line.startswith(("docs(", "docs:")):
            return "docs"
        if line.startswith(("chore(", "chore:")):
            return "chore"
        if line.startswith(("ci(", "ci:")):
            return "ci"
        if line.startswith(("test(", "test:")):
            return "test"
    return "feature"


def check(diff_text: str, label: str | None) -> list[str]:
    if label is None:
        label = infer_label(diff_text)
    stats = parse_diff(diff_text)
    return evaluate(stats, label)


# ---------------------------------------------------------------------------
# Self-test
# ---------------------------------------------------------------------------

VIOLATING_DIFF = """\
fix(merkle): weaken a test to make the gate green
--- a/crates/nx-evidence-export/tests/merkle_props.rs
+++ b/crates/nx-evidence-export/tests/merkle_props.rs
@@ -1,4 +1,3 @@
-use nx_evidence_export::merkle::*;
-#[test]
-fn three_leaves_not_pairwise() {
+#[ignore]
+fn three_leaves_not_pairwise() {
--- a/deny.toml
+++ b/deny.toml
@@ -1,2 +1,2 @@
-[bans]
-licenses = ["AGPL-3.0"]
+[bans]
"""

CLEAN_DIFF = """\
feat(evidence): add a new property test
--- a/crates/nx-evidence-export/tests/merkle_props.rs
+++ b/crates/nx-evidence-export/tests/merkle_props.rs
@@ -1,1 +1,4 @@
+#[test]
+fn new_property_holds() {
+    assert_eq!(split(4), 4);
+}
"""


def self_test() -> int:
    v = check(VIOLATING_DIFF, "fix")
    if not v:
        print("SELF-TEST FAIL: violating diff was NOT flagged")
        for line in VIOLATING_DIFF.splitlines():
            print("  |", line)
        return 1
    print("SELF-TEST OK: violating diff flagged with:")
    for x in v:
        print("   -", x)

    c = check(CLEAN_DIFF, "feature")
    if c:
        print("SELF-TEST FAIL: clean diff was flagged:")
        for x in c:
            print("   -", x)
        return 1
    print("SELF-TEST OK: clean diff passed")
    print("SELF-TEST PASS")
    return 0


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--diff", help="path to a unified diff (default: stdin)")
    ap.add_argument("--label", help="change label: fix|feature|refactor|docs|chore|ci|test")
    ap.add_argument("--self-test", action="store_true", help="run the built-in self-test and exit")
    a = ap.parse_args()

    if a.self_test:
        return self_test()

    if a.diff:
        with open(a.diff, "r", encoding="utf-8", errors="replace") as f:
            diff_text = f.read()
    else:
        diff_text = sys.stdin.read()

    if not diff_text.strip():
        print("check_protected_paths: empty diff; nothing to check")
        return 0

    violations = check(diff_text, a.label)
    if violations:
        print("PROTECTED-PATH / TEST-WEAKENING GATE: FAIL")
        for v in violations:
            print("  -", v)
        return 1
    print("PROTECTED-PATH / TEST-WEAKENING GATE: PASS")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())