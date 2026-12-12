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
- **Optional — FIPS**: building with `--features fips`
  (`cargo build --release -p nexus-gateway --features fips`) additionally
  requires `cmake` plus a C/C++ toolchain. The default build is portable and does
  **not** require FIPS, and the shipped configs set `crypto.fips_enabled = false`.
  Setting it to `true` on a build without the feature makes the gateway refuse to
  start (it never silently falls back to a non-FIPS provider).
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
   only required variable is `NEXUS_ZT_TOKEN` (the bearer token); the gateway
   refuses to start while it is empty. Optional variables, commented out in the
   template, cover the model provider (`NVIDIA_API_KEY`, `NEXUS_ZT_MODEL_ID`),
   the network stack (`WG_*`, `SS_*`, only read once the matching
   `[network.*]` section is uncommented in the config) and
   `NEXUS_ZT_LOG_FILE` (append the JSON logs to a file instead of stdout; the
   Windows installer sets it, see §5). See
   `scripts/deploy/nexus-zt.env.template`.

   Environment files are read verbatim (no `${...}` expansion), so write plain
   `NAME=value` lines. In the TOML config, `${NAME}` is required and
   `${NAME:-default}` falls back to `default` when `NAME` is unset or empty.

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

The binary has a Windows service entry point, `nexus_gateway::service::run`
(compiled only on Windows). `main` tries it first: when the Service Control
Manager (SCM) started the process, the gateway runs as a service; when you start
the binary from a console, it runs as an ordinary program.

As a service it builds the same gateway as the console binary (upstream
provider, session store and response cache included) and behaves like this:

- It reports *start pending* while the configuration is loaded and the listener
  is bound, and *running* only once the gateway is listening. The gateway has 60
  seconds to become ready.
- If the gateway cannot start (unreadable configuration, an empty
  `NEXUS_ZT_TOKEN`, a port that is already in use), crashes, or ends without
  being asked to, the service stops **with a failure** (service-specific exit
  code 1). `sc.exe query nexus-zt-v5` then shows it as stopped instead of
  running, the recovery actions below apply, and the reason is in the log file.
- On `Stop` it shuts the gateway down gracefully (30 seconds allowed).
- A service has no console, so its logs go to the file named by
  `NEXUS_ZT_LOG_FILE` (JSON lines, appended; missing directories are created).
  The install script sets it to `<InstallDir>\logs\nexus-zt.log` unless you pass
  `-LogFile` or set the variable in the environment file.

Register, start, and manage the service (elevated PowerShell):

```powershell
# Register + configure environment + start.
.\scripts\deploy\install-windows-service.ps1 -InstallDir C:\nexus-zt-v5 -Start

# Inspect.
Get-Service nexus-zt-v5
sc.exe query nexus-zt-v5
Get-Content -Tail 50 C:\nexus-zt-v5\logs\nexus-zt.log

# Remove.
.\scripts\deploy\uninstall-windows-service.ps1
```

The install script writes `NEXUS_ZT_CONFIG`, `NEXUS_ZT_LOG_FILE` and the parsed
environment file into the service's registry `Environment` multi-string, so
secrets are not embedded in the command line. Failure recovery is set to restart
after 5s (three times), and applies both when the process dies and when the
service stops itself with a failure code (`sc.exe failureflag`).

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
- Each user has a token allowance (`[budget]` in `config/nexus-zt-v5.toml`:
  1,000,000 tokens per 24 hours by default, estimated at about four characters
  per token, prompt and reply together). A user over the limit gets `429` with
  a `Retry-After` header; requests that fail and replies served from the
  response cache are not charged. Usage lives in memory and starts from zero
  after a restart.
- **Who "the user" is.** The gateway has one shared bearer token
  (`NEXUS_ZT_TOKEN`), so everybody who holds it is the same principal. The `user`
  / `user_id` of a request (`default` when absent or blank) is a name the caller
  picks and is **not authenticated**. It decides which per-user allowance a
  request is charged to, which secrets the agent's `check_session_status` tool
  looks up on the broker (`<provider-tokens>/<provider>/<user>`), and which
  concurrent requests may be answered once. Nothing stops a caller from naming
  somebody else, or a new name for every request, so the per-user allowance
  is a fairness tool between clients you trust, not a security limit. What
  bounds the token as a whole is `max_tokens_total` in `[budget]` (`0`, the
  default, means no limit): it counts every request whatever user it names,
  forgetting a user does not give its tokens back, and a refusal is the same
  `429` `budget_exceeded` with a `Retry-After` header and no token counts (they
  would tell each caller what the others used). If users must not be able to
  act as each other, run one gateway and token per trust domain, or put a proxy
  in front that authenticates them and sets `user` itself.
- A `user` has to be one plain name: 1 to 128 bytes, no control characters,
  no `/` or `\`, not `.` or `..`. Anything else is a `400` (`invalid_request`).
  The same rule guards the broker ids, and the provider the model passes to
  `check_session_status` is held to letters, digits, `-`, `_` and `.` (at most
  64 bytes), so neither can name a different secret than the one intended.
- The agent engine is a single shared instance that serves one request at a time,
  so requests routed to it queue behind each other. Every call starts from an
  empty conversation (the chat endpoint puts the request's own messages in the
  prompt): the agent used to keep its history between calls, which put one
  caller's messages in front of the model while it answered the next.
- Keep the environment file mode `0600` and never commit it.
