# ADR 0002: Rust Application Stack for Atelier (Leptos, Axum, Tauri)

- Status: Accepted
- Date: 2026-12-16

## Context
Atelier ships as a web dashboard, a desktop application, and server-side logic in a
Rust-first workspace. Choosing separate languages per surface would duplicate the
domain model and its validation in every shell.

## Decision
1. **UI**: Leptos, using server-side rendering (SSR) with hydration; the client
   bundle compiles to WASM.
2. **Server**: Axum, exposed as the `atelier-server` router library and mounted by
   `nexus-gateway`.
3. **Desktop**: a Tauri shell in `apps/nexus-desktop` (a separate Cargo workspace)
   that reuses the same UI and domain crates.
4. **Shared rules**: all business rules stay in the pure `upa-core` and
   `atelier-core` crates so every shell applies identical logic.

## Consequences
- One language and one domain model across web, desktop, and server; no
  reimplementation of validation per platform.
- The build matrix includes the `wasm32` target for the UI and the native target
  for server and desktop.
- SSR requires UI code to be renderable on the server: browser-only APIs must be
  gated behind WASM/hydration paths.
- Leptos, Axum, and Tauri upgrades are coordinated workspace-wide changes.
- The desktop app keeps its own `Cargo.lock`, so root `--workspace` commands do not
  cover it.

## Alternatives
- **React/TypeScript SPA plus a Rust API**: rejected because it splits the domain
  model across two languages and duplicates validation.
- **Server-rendered templates without WASM hydration**: rejected because the
  dashboard and studio need rich client interaction.
- **Electron desktop shell**: rejected as a heavier runtime that would not reuse
  the Rust UI stack.
