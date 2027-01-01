# Third-Party Notices — NEXUS-ZT

`NEXUS-ZT` is licensed under the **Apache License, Version 2.0** (`LICENSE-APACHE`).
All third-party Rust dependencies are verified against the allow-list in `deny.toml`
via `cargo deny check licenses`.

## Notable Non-MIT/Apache-2.0 Transitive Dependencies

| Crate | License | Notes |
|---|---|---|
| `r-efi` | `MIT OR Apache-2.0 OR LGPL-2.1-or-later` | Elected under `MIT` / `Apache-2.0` (not `LGPL-2.1-or-later`). |

All resolved crates in `Cargo.lock` are under purely permissive licenses (`MIT`, `Apache-2.0`, `BSD`, `ISC`, `Zlib`, `CC0-1.0`, `Unlicense`, `Unicode-3.0`, `0BSD`, `CDLA-Permissive-2.0`).

## Adapted / Derived Source Material

| Source | License | Target | Notes |
|---|---|---|---|
| `strands-agents/evals` (v1.14.0) | `Apache-2.0` | `crates/strands-evals/src/prompt.rs` | Prompt templates (`judge_output_template`, `helpfulness/` v0) and `compose_test_prompt` layout adapted faithfully for wire compatibility. |
| `Autumn-27/AI-Infra-Guard` | `MIT` | `crates/nexus-ai-infra-guard/data/` | AI infrastructure service fingerprint and vulnerability YAML rule definitions (`data/fingerprints/`, `data/vuln/`); full license text preserved in `crates/nexus-ai-infra-guard/data/LICENSE-MIT.txt`. |
| `deepseek-ai/deepseek-harness` (`@c66d0951`) | `MIT` | `crates/nexus-harness-core/`, `ui/harness/` | Architectural design of Cordis effect-scoped plugins, append-only session projections, `(kind, id)` conversation assembly, typed slot authorization (`SlotCore`), and invertible split-tree docking (`DockEngine`), reimplemented cleanly in pure Rust and vanilla JS. |

## Removed Copyleft / Non-Standard Dependencies

The following previously referenced crates were removed from `Cargo.toml` and
`deny.toml` because they were unused in runtime paths:

- `stygian-browser` (`AGPL-3.0-only OR LicenseRef-Commercial`) — removed from `nexus-browser`.
- `shadowsocks-rust` / transitive `tun` (`WTFPL`) — removed from `nexus-network`.
- `gotatun` (`MPL-2.0`, also eliminated ignored `RUSTSEC-2026-0620`) — removed from `nexus-network`.

To inspect the full resolved license inventory at any time:

```sh
cargo deny check licenses
cargo deny list --layout crate
```
