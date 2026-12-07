# NEXUS-ZT Gateway v5.0 — Self-Hosted Deployment

This guide covers running the `nexus-gateway` binary in the **self-hosted**
profile: no AWS account, no Lambda, no SAM. The gateway is a single Rust binary
backed by a local TOML config, an optional Basil secret broker socket, and a
self-hosted SQLite durable store.

All secrets are supplied at runtime through environment variables (referenced as
`${ENV_VAR}` in `config/nexus-zt-v5.toml`) and, when present, the Basil broker.
No real secret is ever stored in a tracked file.

## 1. Prerequisites

- **Rust toolchain** (the workspace is built with cargo 1.100.1; edition 2021).
- **Build dependencies** for the portable `aws-lc-rs` crypto provider: a C
  toolchain (MSVC on Windows, `build-essential` on Debian/Ubuntu).
- **Optional — FIPS**: enabling the `fips` feature of `nexus-crypto` additionally
  requires `cmake` plus a C/C++ toolchain. The default build is portable and does
  **not** require FIPS.
- **Optional — Basil secret broker**: if `config.secrets.broker_socket` is set,
  run the local `basil-core` broker and point the socket path at it. Without a
  broker the gateway falls back to an in-memory static provider for local runs.
- **Service user** (Linux): a dedicated unprivileged `nexus-zt` user.

## 2. Build

```bash
# From the repository root.
cargo build --release -p nexus-gateway
# Artifact: target/release/nexus-gateway(.exe)
```

## 3. Configure

1. Copy the config and environment templates to their deployment locations.

   **Linux (systemd):**
   ```bash
   sudo mkdir -p /opt/nexus-zt-v5 /etc/nexus-zt /var/lib/nexus-zt
   sudo cp -r target/release/nexus-gateway /opt/nexus-zt-v5/target/release/
   sudo cp -r config /opt/nexus-zt-v5/config
   sudo cp scripts/deploy/nexus-zt.env.template /etc/nexus-zt/nexus-zt.env
   sudo chmod 0600 /etc/nexus-zt/nexus-zt.env
   ```

   **Windows (SCM):**
   ```powershell
   # Place the binary tree under C:\nexus-zt-v5 (target\release\nexus-gateway.exe + config\).
   Copy-Item -Recurse config C:\nexus-zt-v5\config
   Copy-Item scripts\deploy\nexus-zt.env.template C:\nexus-zt-v5\nexus-zt.env
   ```

2. Fill in the environment file with real values **on the host only**. The
   required variable is `NEXUS_ZT_TOKEN` (the bearer token). Optional variables
   cover the model provider (`NVIDIA_API_KEY`, `NEXUS_ZT_MODEL_ID`) and the
   network stack (`WG_*`, `SS_*`). See `scripts/deploy/nexus-zt.env.template`.

3. The gateway selects its config from `NEXUS_ZT_CONFIG`
   (default `config/nexus-zt.toml`). The systemd unit and the Windows install
   script set this to the v5 config path automatically.

## 4. Run under systemd (Linux)

```bash
sudo cp scripts/deploy/nexus-zt-v5.service /etc/systemd/system/
# Edit WorkingDirectory / ExecStart / EnvironmentFile / ReadWritePaths to
# match the host layout created above.
sudo systemctl daemon-reload
sudo systemctl enable --now nexus-zt-v5
journalctl -u nexus-zt-v5 -f
```

The unit runs as the `nexus-zt` user with hardening
(`NoNewPrivileges`, `ProtectSystem=strict`, `PrivateTmp`, empty capability set).
Only the data directory (`ReadWritePaths=/var/lib/nexus-zt`) is writable, which
is where the auth session DB and durable SQLite store should live (point the
TOML `~` paths at `/var/lib/nexus-zt`).

Optional log rotation for file-based logging (journald needs none):
```bash
sudo cp scripts/deploy/nexus-zt-v5.logrotate /etc/logrotate.d/nexus-zt-v5
```

## 5. Run as a Windows service

The binary exposes a Windows service entry point,
`nexus_gateway::service::run`, compiled only on Windows
(`#[cfg(windows)]`). It registers an SCM control handler, reports `Running`,
starts the same gateway on a Tokio runtime, and shuts down gracefully on `Stop`.

> **Integration note:** `service::run` is the SCM dispatcher entry. To launch
> the service, the binary's `main` must dispatch to `service::run()` when
> started by the Service Control Manager (a `#[cfg(windows)]` branch in
> `main.rs`). Until that branch is wired, use the console binary directly for
> local runs; the module and scripts below are ready for that one-line wiring.

Register, start, and manage the service (elevated PowerShell):

```powershell
# Register + configure environment + start.
.\scripts\deploy\install-windows-service.ps1 -InstallDir C:\nexus-zt-v5 -Start

# Inspect.
Get-Service nexus-zt-v5
sc.exe query nexus-zt-v5

# Remove.
.\scripts\deploy\uninstall-windows-service.ps1
```

The install script writes `NEXUS_ZT_CONFIG` and the parsed environment file into
the service's registry `Environment` multi-string, so secrets are not embedded
in the command line. Failure recovery is set to restart after 5s (three times).

## 6. Health and readiness checks

All endpoints require `Authorization: Bearer <NEXUS_ZT_TOKEN>`.

- **Liveness** — `GET /health` → `200` with `{"status":"ok","version":"5.0.0"}`.
- **Readiness** — `GET /ready` → `200` when ready, `503` when a required
  subsystem (crypto provider or durable backend) is absent. The body reports
  per-subsystem state (`crypto`, `durable`, `secrets`, `agent`).

```bash
curl -fsS -H "Authorization: Bearer $NEXUS_ZT_TOKEN" http://127.0.0.1:3002/health
curl -fsS -H "Authorization: Bearer $NEXUS_ZT_TOKEN" http://127.0.0.1:3002/ready
```

The default bind address is `127.0.0.1:3002` (set in `config/nexus-zt-v5.toml`).
A missing token, or an empty configured token, yields `401`.

## 7. Teardown

**Linux:**
```bash
sudo systemctl disable --now nexus-zt-v5
sudo rm /etc/systemd/system/nexus-zt-v5.service
sudo systemctl daemon-reload
# Optionally remove data and the service user.
sudo rm -rf /var/lib/nexus-zt /etc/nexus-zt
```

**Windows:**
```powershell
.\scripts\deploy\uninstall-windows-service.ps1
Remove-Item -Recurse -Force C:\nexus-zt-v5
```

## 8. Notes and limitations

- The self-hosted profile ships with no live model: if `NEXUS_ZT_MODEL_ID` is
  unset or the model/broker is unreachable, `/v1/chat/completions` returns a
  typed `5xx` rather than crashing.
- TLS trust anchors are not yet wired for outbound provider calls; configure a
  reachable model endpoint and trust store before production use.
- Keep the environment file mode `0600` and never commit it.