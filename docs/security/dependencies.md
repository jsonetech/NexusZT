# Dependencies: policy and known advisories

How the third-party crates of this workspace are kept in check, and what is known to be wrong
with them today. The rules live in [`deny.toml`](../../deny.toml); this page holds the reasons.

State recorded on 2026-12-12 against the RustSec advisory database at commit `9af89d8`
(2026-12-11) and the `Cargo.lock` of this repository.

## What is enforced

| Where | Rule | When |
|---|---|---|
| `ci.yml`, job `deny` | `cargo deny check bans sources`: every dependency used by two or more crates is declared once in `[workspace.dependencies]` and inherited with `workspace = true`; every entry there is used; everything comes from crates.io (no git dependencies, no other registry). | Every push and pull request. Part of the release gate. |
| `audit.yml` | `cargo deny check advisories` for the workspace and for `apps/nexus-desktop` (its own workspace and lock file). | Daily, and on every change to a `Cargo.toml`, `Cargo.lock` or `deny.toml`. |
| `.github/dependabot.yml` | One weekly pull request per ecosystem (cargo, the desktop shell's cargo, GitHub Actions) with the minor and patch updates; major versions come separately. | Weekly. |

Advisories are not part of `ci.yml` on purpose: a new advisory is published without any change in
this repository, and it must not stop an unrelated fix from being released. The daily run reports
it instead, and a pull request that changes the dependencies fails if it leaves a vulnerable
crate in.

`licenses` is checked against an allow-list: `[licenses] allow` in `deny.toml` names the accepted
SPDX expressions (MIT, Apache-2.0, BSD, ISC, MPL-2.0, Unicode, Zlib, CC0-1.0, Unlicense and a few
others), and a crate under any other licence is rejected by `cargo deny check licenses`. The
workflows run `bans sources` and `advisories`, so run the licence check locally when changing
dependencies. The `[bans.workspace-dependencies]` rules (`duplicates`, `unused`) are warnings:
they report drift in the shared-dependency policy but do not fail the build.

Run the checks locally:

```bash
cargo install cargo-deny --locked      # CI uses 0.22.2
cargo deny check bans sources
cargo deny check advisories
```

## Advisories

### Fixed

* **RUSTSEC-2024-0437** (CVE-2025-53605), `protobuf` 2.28.0: a crash through unbounded recursion
  when parsing protobuf input. It came in through `prometheus` 0.13.4, whose default `protobuf`
  feature adds the protobuf wire format. Nothing in this workspace uses that format (`/metrics`
  and the lab exporter use the text encoder), so `prometheus` is declared with
  `default-features = false` and the `protobuf` package is gone from `Cargo.lock`.

### Ignored, until 2027-03-31

Both ignores carry an expiry. After it, `audit.yml` fails again, which is the cue to look at them
once more.

* **RUSTSEC-2026-0620**, `curve25519-dalek` 4.1.3 (AVX-512 backend produces wrong results).
  Reached through `x25519-dalek` 2.0.1 from `gotatun`, the WireGuard code. This build only
  validates `[network.*]` configuration and refuses to start with one (§8 of
  `docs/deployment/self-hosted.md`), so that code never runs. The bug also needs a nightly
  compiler for 4.x, `rust-toolchain.toml` pins stable, and the x-only multiplication
  `x25519-dalek` uses is not affected. `ed25519-dalek` 3.0.0, which signs the ACP receipts, is
  already on the patched `curve25519-dalek` 5.1.0. Ends when `gotatun` moves to 5.x.
* **RUSTSEC-2026-0459**, `libsqlite3-sys` 0.28.0, which bundles SQLite 3.45.1 (a database opened
  together with a `-wal` file of another page size can return uninitialised memory). Exposure
  needs someone who can write a database file or its `-wal` next to it. The databases the gateway
  opens are the response cache, the session store, the durable store and the ACP correlation
  store. By default they live under `~/.nexus-zt` (a systemd install points them at
  `/var/lib/nexus-zt`, §4 of `docs/deployment/self-hosted.md`), in the service account's own
  directory. The fix is `rusqlite` 0.41 (SQLite 3.54). A build links one
  `libsqlite3-sys`, and `agentscope-durable-sqlite` 0.3.0 uses `rusqlite` 0.31 as well, so first
  find out whether a release of it accepts 0.41; if not, the alternative is a patched
  `libsqlite3-sys` or building against a system SQLite 3.54 or newer.

### Unmaintained, not enforced

`unmaintained` and `unsound` only fail the check for crates the workspace depends on directly.
These come in through other crates and are listed here instead of being ignored one by one:

| Crate | Advisory | Pulled in by |
|---|---|---|
| `chrono` 0.4.46 (0.4.45 in the desktop lock) | RUSTSEC-2026-0543 | `build-time`, `log4rs`, `serde_with` |
| `humantime` 2.4.0 | RUSTSEC-2026-0542 | `log4rs` |
| `number_prefix` 0.4.0 | RUSTSEC-2025-0119 | `indicatif` (from `tokenizers`) |
| `paste` 1.0.15 | RUSTSEC-2024-0436 | `tokenizers` |
| `unsafe-libyaml` 0.2.11 | RUSTSEC-2024-0449 | `serde_yaml` |
| `zbus_names`, `zvariant`, `zvariant_derive` | RUSTSEC-2026-0370 to 0372 | `zbus`, from the Secret Service backend of the `keyring` crate (`nexus-auth`) |

`log4rs`, `humantime` and `build-time` arrive through `shadowsocks-rust` (which this build only
validates), and `chrono` also through `serde_with` (`agent-client-protocol-schema`).
`tokenizers`, with `indicatif`, `number_prefix` and `paste`, belongs to the optional `tokenizers`
feature of `nexus-context`, which nothing in the workspace enables: it is in `Cargo.lock` (which
lists optional dependencies) but not in a default build.

## Not done

* **`serde_yaml`.** `nexus-context` depends on `serde_yaml` 0.9.34, published as
  `0.9.34+deprecated` by an author who has stopped maintaining it. No advisory names it today
  (the one on file, RUSTSEC-2018-0005, is fixed in 0.8.4), but it sits on top of `unsafe-libyaml`
  above. It only decides whether a block of text is YAML before it is converted. The RustSec
  database recommends the forks `serde_norway` and `serde_yaml_ng`; do not use `serde_yml`
  (RUSTSEC-2025-0068, unsound, archived). The swap is not mechanical here: `nexus-context` is
  compiled to the `ui/wasm/nexus_context_wasm.wasm` that the dashboard embeds, which has to be
  rebuilt and re-tested with it. And the parser is on the hot path of a known weakness:
  `FormatArbiter::arbitrate` runs `detect_format` (`serde_json`, then `serde_yaml` over the whole
  input) before `max_input_bytes` is checked, so the limit does not bound its cost. With the
  committed wasm, 120 KB of `{"a":` repeated takes about 3.6 s and 140 KB of `[{a: ` about 13.8 s.
  Reject oversized input before detecting, and replace the parser in the same change.
* **`cargo-deny` has not been run on this configuration**: the files were checked against the
  cargo-deny 0.22.2 documentation and source, and the advisory results above come from reading
  the RustSec database directly. The first run of `audit.yml` and the `deny` job is the real test.

## Adding or changing a dependency

* Declare it in `[workspace.dependencies]` of the root `Cargo.toml` as soon as a second crate
  needs it, and inherit it with `name.workspace = true` (extra `features` can be added per crate).
  `bans.workspace-dependencies` warns about a duplicate or an unused entry there (it does not
  fail the build).
* Keep `Cargo.lock` committed and build with `--locked`, as CI does.
* A new advisory ignore needs a `reason` and an `expiry`, and a paragraph in this file.
