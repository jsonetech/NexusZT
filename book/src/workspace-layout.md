# Workspace Layout

This document describes the physical organization of the `nexus-zt-rust` workspace.

## Root

| Path | Purpose |
|------|---------|
| `Cargo.toml` | Workspace manifest; 28 members: `crates/*`, `libs/nx-receipt-format`, `xtask` |
| `Cargo.lock` | Locked dependency versions |
| `rust-toolchain.toml` | Pinned Rust toolchain |
| `deny.toml` | cargo-deny configuration (advisories, bans, licenses, sources) |
| `justfile` | Common task shortcuts |
| `README.md` | Project overview |
| `AGENTS.md` | AI-readable project context (commands, gates, boundaries) |
| `CONTRIBUTING.md` | Contributor workflow and PR documentation checklist |
| `.opencode/` | OpenCode agents and commands (`docs-architect`, `docs-sync`, `docs-update`) |
| `mise.toml` | Tool versions (rust, cargo, cargo-deny, mdbook, cross) + tasks |
| `hk.pkl` | Parallel lint/fix configuration |
| `pitchfork.toml` | Local development daemons |
| `communique.toml` | AI-generated release notes configuration |
| `fnox.toml` | Encrypted/remote secret manager configuration |
| `.worktrunk/config.toml` | Parallel git worktree management |
| `.gabarit/jigs/` | Coding-agent jigs (verify-acp-vectors, xtask-arch, cargo-deny, workspace-tests) |

## `crates/`

| Crate | Purpose |
|-------|---------|
| `atelier-adapters` | I/O adapters behind traits (SQLite/filesystem, AI gateway, WASM `localStorage`, Tauri platform) |
| `atelier-core` | Pure product domain: catalog, styles, tokens, compatibility, bundles, licenses, exporters, Paged Media builder |
| `atelier-server` | Axum HTTP router library mounted by `nexus-gateway` |
| `atelier-ui` | Leptos UI: SSR, hydration, WASM client, Tauri webview |
| `nexus-acp` | ACP policy + evidence chain (receipts, canonical_strict, Ed25519) |
| `nexus-acp-wire` | PolicyGate + stdio proxy + agent |
| `nexus-acp-nexus` | Receipt store + lease/fencing + signing key |
| `nexus-agent` | Agent SDK + BudgetGuardView |
| `nexus-auth` | Authentication |
| `nexus-browser` | Browser automation |
| `nexus-context` | Context management |
| `nexus-context-wasm` | Context WASM bindings |
| `nexus-core` | Core types + config |
| `nexus-crypto` | Cryptography |
| `nexus-durable` | Durable runtime |
| `nexus-gateway` | Network/dashboard gateway |
| `nexus-network` | Network stack |
| `nexus-providers` | Providers |
| `nexus-secrets` | Secret providers |
| `nexus-sentinel` | **ACP/enforcement binary** (P2-09: no network/secrets link) |
| `nx-assurance` | Tiers E/I/A/K, kill switch, quorum, measurement (**#![no_std]**) |
| `nx-crypto-ct` | Constant-time crypto (**#![no_std]**) |
| `nx-platform` | OS-specific E/I/A/K adapters |
| `nx-runtime` | probe_runtime_posture, reconcile_posture, fail-closed actuators |
| `nx-signer-service` | K2 custody service (IPC + ACL) |
| `upa-core` | Pure UPA-2027 domain: phases, artifacts, quality gates, roles, `PROJECT_STATE`, gate evaluation |

## `libs/`

| Crate | Purpose |
|-------|---------|
| `nx-receipt-format` | Receipt schema (Posture, SessionEnd, PostureRef, PredecessorRef) |

## `xtask/`

Architecture purity assertions (no_std, acyclic, binary-linkage, BINSEC eligibility, crate isolation) and the real Rust TCK runner.

## `book/`

Enterprise documentation built with mdBook (see `book/book.toml` and `book/src/SUMMARY.md`; build with `just docs-build`, check with `just docs-check`).

## `docs/`

Specifications (`NEW-DEV-SPEC-00.md`, `ARCHITECTURE.md`, `OLD-DEV-SPEC-01/02/03.md` marked obsolete), architecture decision records (`docs/adr/`), and Graphviz diagrams (`docs/diagrams/`).

## `odd/`

ODD (Organic Driven Development) task tracking (`odd/tasks/dev-spec-00-completion.md`).

## User-Owned (NOT touched)

* `.codegraph/` — CodeGraph index
* `tmp/` — Temporary artifacts
* `docs/NVIDIA API Trial Terms of Service.pdf` — User-provided PDF
