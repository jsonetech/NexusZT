# ADR 0007: Atelier/UPA Crate Decomposition and Dependency Rules

- Status: Accepted
- Date: 2026-12-16

## Context
Atelier and UPA need clean boundaries between pure rules, I/O, the HTTP surface,
and the UI so that domain logic can be tested without a network or database and
reused by the server, the WASM client, and the Tauri shell.

## Decision
Create five library crates in the root workspace:

| Crate | Responsibility | Internal dependencies |
|-------|----------------|-----------------------|
| `upa-core` | Pure UPA domain: `P00`..`P15`, `ART-01`..`ART-28`, `QG-00`..`QG-15`, RA/RS/RC/RG, modes, `PROJECT_STATE`, gate-evaluation types | none |
| `atelier-core` | Pure product domain: catalog, styles, tokens, compatibility, bundles, licenses, studio projects, growth aggregation, QR, exporters, Paged Media builder | none |
| `atelier-adapters` | I/O adapters behind traits: SQLite/filesystem, AI gateway, WASM `localStorage`, Tauri platform | `upa-core`, `atelier-core` |
| `atelier-server` | Axum HTTP router library mounted by `nexus-gateway` | `upa-core`, `atelier-core`, `atelier-adapters` |
| `atelier-ui` | Leptos UI for SSR/hydration/WASM and the Tauri webview | none yet |

Dependency rules:
1. Dependencies point inward: core crates never depend on adapters, server, or UI.
2. Core crates perform no I/O: no filesystem, network, environment, or clock
   access; time and identifiers are passed in.
3. Adapters implement ports and contain no domain rules.
4. The server composes domain use cases with adapters; it exposes no binary.
5. The UI reaches persistence only through the server HTTP API or Tauri commands.
6. A new dependency in a core crate requires an ADR update.
7. Pure serialization is allowed in core crates: `serde` (derive) is an
   approved dependency of `atelier-core`; it performs no I/O.

## Consequences
- Domain logic is unit-testable without mocks for infrastructure.
- The WASM client can reuse core crates without pulling in native I/O.
- More crates mean more manifests, but each boundary is enforced by review and
  the workspace architecture gate (acyclicity and isolation).
- `atelier-ui` starts with no internal path dependencies; shared types must be
  added only when they are WASM-safe.

## Alternatives
- **One `atelier` crate**: rejected because domain rules would couple to I/O and
  the UI, making tests and WASM builds heavier.
- **Two crates (core + app)**: rejected because the server, adapters, and UI have
  different trust and platform boundaries.
- **Domain types duplicated per shell**: rejected because validation would drift.
