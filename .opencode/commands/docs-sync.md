---
description: Refresh AGENTS.md from repository evidence and report documentation drift. Does not simulate IBM Bob /init.
agent: docs-architect
---

Refresh the AI-readable project context for this repository.

Scope: $ARGUMENTS

Steps:

1. Re-read the executable sources of truth: `Cargo.toml`, `justfile`, `.github/workflows/*.yml`, `rust-toolchain.toml`, `scripts/**`, `book/book.toml`, and the existing `AGENTS.md`.
2. Update `AGENTS.md` only where the repository actually changed: commands, gates, generated artifacts, prerequisites, and architecture boundaries. Keep it compact and high-signal.
3. Do not invent sections, coverage, or completion. If a source is unreadable, say so.
4. Report drift between `AGENTS.md` and the executable sources with exact paths and line references.
5. List the user-facing docs that now look stale (`README.md`, `CONTRIBUTING.md`, `docs/**`, `book/**`) and why, without editing them in this command.

Return: the `AGENTS.md` diff summary, drift findings, and the stale-docs list.
