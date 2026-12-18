---
description: Update user-facing documentation for a code change, review, or onboarding request.
agent: docs-architect
---

Update the human-readable documentation for: $ARGUMENTS

Steps:

1. Read `AGENTS.md` for project context and identify the affected Markdown sources under `README.md`, `CONTRIBUTING.md`, `docs/**`, and `book/**`.
2. Verify the change against actual code, configuration, tests, and authoritative specs. Do not describe behavior that is not implemented; label deferred or historical material explicitly.
3. Update only the affected pages, keeping `book/src/SUMMARY.md` navigation consistent when pages are added, merged, or removed.
4. Remove obsolete content instead of layering a correction on top of it.
5. Keep every code block runnable and every internal link or image path valid relative to its page.
6. Do not edit generated `book/book/` HTML; rebuild it after source changes.
7. Do not edit application code.

Return: changed files, per-file summary, removed obsolete material, unresolved inaccuracies, and the verification you ran.
