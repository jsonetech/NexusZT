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
- **Service user** (Linux): a dedicated unprivileged `nexus-zt` user (§3 creates it).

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
   sudo useradd --system --no-create-home --shell /usr/sbin/nologin nexus-zt
   sudo mkdir -p /opt/nexus-zt-v5/target/release /opt/nexus-zt-v5/config /etc/nexus-zt
   sudo install -m 0755 target/release/nexus-gateway /opt/nexus-zt-v5/target/release/
   sudo cp -r config/. /opt/nexus-zt-v5/config/
   ```

   The first time only: the environment file will hold your secrets, so do not
   copy the template over it again when you upgrade.
   ```bash
   sudo cp scripts/deploy/nexus-zt.env.template /etc/nexus-zt/nexus-zt.env
   sudo chmod 0600 /etc/nexus-zt/nexus-zt.env
   ```

   There is no data directory to create: the unit's `StateDirectory=` makes
   `/var/lib/nexus-zt` and hands it to the service user (§4). The `cp -r` above
   overwrites the files in `/opt/nexus-zt-v5/config`: re-apply any local edits
   to them after an upgrade.

   **Windows (SCM):**
   ```powershell
   # Place the binary tree under C:\nexus-zt-v5 (target\release\nexus-gateway.exe + config\).
   Copy-Item -Recurse config C:\nexus-zt-v5\config
   Copy-Item scripts\deploy\nexus-zt.env.template C:\nexus-zt-v5\nexus-zt.env
   ```

2. Fill in the environment file with real values **on the host only**. The
   only required variable is `NEXUS_ZT_TOKEN` (the bearer token); the gateway
   refuses to start while it is empty. Optional variables, commented out in the
   template, cover the model provider (`NVIDIA_API_KEY`, `NEXUS_ZT_MODEL_ID`)
   and `NEXUS_ZT_LOG_FILE` (append the JSON logs to a file instead of stdout;
   the Windows installer sets it, see §5). The `WG_*` and `SS_*` variables
   belong to the `[network.*]` sections, which this build cannot use: it
   refuses to start with one (see §8). See
   `scripts/deploy/nexus-zt.env.template`.

   Environment files are read verbatim (no `${...}` expansion), so write plain
   `NAME=value` lines. In the TOML config, `${NAME}` is required and
   `${NAME:-default}` falls back to `default` when `NAME` is unset or empty. It
   works in every string and path of every section, `[routing]` and `[cache]`
   included.

   The gateway does not start with a key it does not know: a typo such as
   `[buget]`, or `max_concurrent_request`, stops it with an error that names
   the key and lists the valid ones, instead of leaving a limit at its default
   without a word. This holds for every section.

3. The gateway selects its config from `NEXUS_ZT_CONFIG`
   (default `config/nexus-zt.toml`). The systemd unit and the Windows install
   script set this to the v5 config path automatically.

## 4. Run under systemd (Linux)

```bash
sudo cp scripts/deploy/nexus-zt-v5.service /etc/systemd/system/
# Edit WorkingDirectory / ExecStart / NEXUS_ZT_CONFIG / EnvironmentFile to
# match the host layout created above.
sudo systemctl daemon-reload
sudo systemctl enable --now nexus-zt-v5
journalctl -u nexus-zt-v5 -f
```

The unit runs as the `nexus-zt` user with hardening (`NoNewPrivileges`,
`ProtectSystem=strict`, `ProtectHome=read-only`, `PrivateTmp`, empty capability
set). The service sees the file system read-only except for its **state
directory**, `/var/lib/nexus-zt`: `StateDirectory=nexus-zt` makes systemd create
it, give it to `nexus-zt` (mode `0700`, the ACP signing key is in there) and
leave it writable. Nothing else has to be created or `chown`ed.

Everything the gateway writes goes there. The shipped configs name their files
`~/.nexus-zt/...`, and so does the ACP state directory (§9). `~` is the
service's `$HOME`, and the unit sets `HOME=/var/lib/nexus-zt`, so the files are:

- `/var/lib/nexus-zt/.nexus-zt/sessions.db`: the session store (`[auth]`);
- `/var/lib/nexus-zt/.nexus-zt/v5/durable.db`: the durable ledger (`[durable]`);
- `/var/lib/nexus-zt/.nexus-zt/v5/response_cache.db`: the response cache (`[cache]`);
- `/var/lib/nexus-zt/.nexus-zt/acp-*`, `acp.json` and the rest of the ACP state (§9 to §11).

Without the `HOME` line `~` would be the home recorded for the `nexus-zt`
account. A system user made with `--no-create-home` has none that exists, and
`/home` is read-only to the service, so the durable ledger could not be created
and the gateway would stop at start-up with `opening the durable ledger`. It is
the one store the gateway cannot run without: when the session store or the
response cache cannot be opened, it logs a warning and carries on without it.

To keep the data somewhere else, change `StateDirectory=` and `HOME=` together,
or write absolute paths in the config and set `NEXUS_ACP_STATE_DIR` for the ACP
files. A path outside the state directory also needs its own `ReadWritePaths=`
line. `[secrets] broker_socket` in the shipped config points into the state
directory as well: if you run a Basil broker, set it to the broker's real socket.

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

The shipped configs name their data files `~/.nexus-zt/...`, and so does the ACP
state directory (§9). `~` is the `USERPROFILE` of the account the service runs
as: the script registers it without `obj=`, which is LocalSystem, whose profile
is under `C:\Windows\System32\config\systemprofile`. To keep the data in the
install directory instead, give `[auth]`, `[durable]` and `[cache]` absolute
paths in the config and set `NEXUS_ACP_STATE_DIR` in the environment file.

## 6. Health and readiness checks

`/health` and the Control Center's static files (`/`, `/ui`, `/fonts`, `/brand`,
`/assets`) answer **without a token**, so a load balancer, a container runtime
or a systemd watchdog can probe them. Every other route needs
`Authorization: Bearer <NEXUS_ZT_TOKEN>`, `/ready` and `/metrics` included.

- **Liveness** — `GET /health` (public) → `200` with
  `{"status":"ok","version":"0.1.0"}` for as long as the process is serving. It
  checks nothing else, so it keeps answering while the model is down or the
  circuit is open. `version` is the version of the build (`[workspace.package]` in
  the root `Cargo.toml`, the same number `/admin/overview` and the MCP `initialize`
  reply give), not the "v5" of the product and the `nexus-zt-v5` names.
- **Readiness** — `GET /ready` (token) → `200` when ready, `503` when a required
  subsystem (crypto provider or durable backend) is absent. The body reports
  per-subsystem state (`crypto`, `durable`, `secrets`, `agent`).
- **Metrics** — `GET /metrics` (token), in the Prometheus text format. A scraper
  needs the token as well (in Prometheus, `authorization.credentials_file` in
  the scrape config).

```bash
curl -fsS http://127.0.0.1:3002/health
curl -fsS -H "Authorization: Bearer $NEXUS_ZT_TOKEN" http://127.0.0.1:3002/ready
```

The default bind address is `127.0.0.1:3002` (set in `config/nexus-zt-v5.toml`).
Anyone who can reach the port can read `/health` and the Control Center's static
files (no secrets in either, but they do tell a stranger what is running); a
missing token, or an empty configured token, yields `401` on every other route.

## 7. Teardown

**Linux:**
```bash
sudo systemctl disable --now nexus-zt-v5
sudo rm /etc/systemd/system/nexus-zt-v5.service
sudo systemctl daemon-reload
# Optionally remove the installation, the data (this deletes the ACP signing key
# and the receipts) and the service user.
sudo rm -rf /opt/nexus-zt-v5 /var/lib/nexus-zt /etc/nexus-zt
sudo userdel nexus-zt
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
- Outbound WireGuard and Shadowsocks tunnels are not available. The
  `[network.wireguard]` and `[network.shadowsocks]` sections are checked and
  nothing more: no tunnel is brought up, so a configured one would only make
  requests leave the host directly while looking tunnelled. The gateway
  therefore refuses to start with either section present (an invalid one is
  reported as invalid). Tunnel the host instead, with a WireGuard interface or
  a system proxy.
- Credentials stay out of log lines. When the configuration is printed with
  `Debug` (`{:?}`), the gateway token, the WireGuard private key, the
  Shadowsocks password and the provider API key show as `<redacted>` (or
  `<empty>` when not set), and so do the cookie values and session payloads the
  gateway holds. The configuration file itself is not touched.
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
- **Overload protection** covers `POST /v1/chat/completions` only. `/health`,
  `/ready`, `/metrics`, `/admin/*` and the UI are never refused by it, so a
  probe still answers while the model is down or the circuit is open.
  - `gateway.max_concurrent_requests` (default 100) is the most chat requests
    handled at once. The next one is not queued: it gets `503` (`overloaded`)
    with `Retry-After: 1`. With the shared agent above, it caps how many callers
    can be waiting for it.
  - The circuit breaker (`[resilience]`, on unless `circuit_breaker_enabled =
    false`) judges the calls of the last `window_secs` (60) seconds, once there
    are `sliding_window_size` (10) of them. If `failure_rate_percent` (50) of
    them failed it opens: for 30 seconds chat requests get `503`
    (`circuit_open`) with `Retry-After: 30` without reaching the model, then one
    request is let through to test it. A call has failed when it answered `502`,
    `504` or `408`, or ran past `timeout_secs` (120), after which it is cut off
    with `504` (`upstream_timeout`). A refused budget (`429`), a bad request
    (`4xx`) and a gateway with no model configured (`503`) do not count. The
    circuit lives in memory, per gateway process.
  - Calls to the upstream provider give up on a connection after 10 seconds and
    on a whole request after 120. A call that failed is repeated, up to
    `retry_max_attempts` (3) attempts, only when a second attempt can succeed: a
    network error or an upstream `408`, `425`, `429`, `500`, `502`, `503` or
    `504`. A rejected key (`401`/`403`), a bad request or an unreadable reply
    is not repeated (a fallback chain still moves on to its next model). Every
    model of a fallback chain gets its own attempts, so one request makes up to
    `retry_max_attempts` times as many upstream calls as the chain has models,
    and only transient failures use them all.
  - The agent is not repeated by the gateway: an agent turn can call tools, and
    running it again would repeat them. The Strands SDK already retries
    throttling and network errors inside a turn (six attempts, exponential
    backoff from four seconds).
- Keep the environment file mode `0600` and never commit it.

## 9. ACP receipts and the signing key

`nexus-gateway acp` and the `nexus-acp-proxy` binary write one signed receipt per
decision to `acp-receipts.jsonl`, hash-chained per session. Both files live in the
ACP state directory (`NEXUS_ACP_STATE_DIR`, default `~/.nexus-zt/`; under the
systemd unit that is `/var/lib/nexus-zt/.nexus-zt/`, §4); `NEXUS_ACP_RECEIPT_LOG`
puts the log somewhere else. The directory belongs to the process that resolves
it: the service's `/admin/acp/*` endpoints show what the service's own directory
holds, while `nexus-gateway acp` or `nexus-acp-proxy` started by another account
write to that account's directory, unless `NEXUS_ACP_STATE_DIR` names the same
one for both.

- **Signing key.** `acp-signing-key.hex` in the state directory holds the 32-byte
  Ed25519 seed as hex. It is created on the first start (`nexus-gateway --setup`,
  `nexus-gateway acp` or `nexus-acp-proxy`), with mode `0600` on Unix; on Windows it
  inherits the ACL of the profile it lives in. There is no in-memory-only key any more:
  a key that was never stored cannot tell anyone later which receipts were yours. Keep
  the file private and back it up. A file that exists but is unusable (not hex, wrong
  length) stops the start instead of being replaced, because a new key would orphan
  every earlier receipt.
- **Durability.** Each receipt is written in one `write` and flushed to disk before the
  decision is returned. If the write fails the call is not decided automatically: the
  gate asks a human (`S1.sink_full`), and the same request sent again is decided and
  recorded afresh rather than treated as a replay. Receipts are written one at a time,
  so a very busy proxy is limited by the disk's flush latency.
- **Startup checks.** The log is read and every receipt is verified (signature, `seq`,
  `prevHash`), so each session continues from its last receipt. A tampered receipt, or
  one missing from the middle of a chain, stops the start with the path in the message:
  move the file aside or point `NEXUS_ACP_RECEIPT_LOG` at a new path. Lines that are not
  receipts at all (a write cut short by a crash) are skipped and reported as a warning.
- **Admin endpoints.** `/admin/acp/receipts`, `/admin/acp/violations` and
  `POST /admin/acp/receipts/verify` report `valid: true` only for a receipt that is
  internally consistent **and** signed by the key in `acp-signing-key.hex`;
  `selfConsistent` and `signedByTrustedKey` give the two halves and `trustedKid` names the
  key. A receipt is checked against the public key it carries, so consistency alone says
  nothing about who wrote it. Before this change `valid` meant only the first half.
  Receipts signed with a key that is no longer in the state directory show as not valid.

## 10. ACP Hub configuration (`acp.json`)

The hub keeps its state in the ACP state directory (section 9): `acp.json` (which
agents are enabled, their mode, the active preset), `acp-policy.json` (written when a
preset is applied) and `registry-cache.json`.

- **First run.** With no `acp.json` yet, `junie`, `claude`, `codex` and
  `github-copilot` start enabled.
- **A damaged file is not a first run.** If `acp.json` exists but cannot be read or
  parsed, has a key this version does not know (a misspelt `enabled`, say), or holds an
  unsafe `command` / `args`, no agent is enabled: `GET /admin/acp-hub/agents` reports
  `configError`, the endpoints that change something answer `500`, and the file is left
  as it is. Fix it on the host, or send a valid one with `PUT /admin/acp-hub/config`
  (`GET /admin/acp-hub/config` returns the damaged text as `raw`). Before, such a file
  was silently replaced by the defaults the next time anything was changed. The same
  goes for `acp-policy.json` when a preset is applied: a damaged policy used to be
  overwritten by an empty default one, dropping its root set.
- **What the API may write.** `PUT /admin/acp-hub/config` takes `version` 1, known
  agents and a known preset, and rejects unknown keys. It may keep or drop an agent's
  `command` / `args` override but not add or change one: what the hub launches is set
  in `acp.json` on the host, not by whoever holds the admin token. A refused body
  changes nothing: it is a `400` with an `error` message, or a `422` from the web
  framework when the body does not even fit the file's schema (an unknown key, say).
- **What a launch override may contain**, when it is saved or loaded: a `command` that
  is non-empty, at most 1 KiB, does not start with `-` and has no shell metacharacters
  (``& | ; ` $ < >``) or control characters; at most 32 `args`, each at most 1 KiB
  without control characters.
- **Writes** go to a temporary file that replaces the target in one step, so a reader
  never sees half a file, and one change at a time per process. Two gateway processes
  on the same state directory (the service and `nexus-gateway acp`, say) do not
  coordinate: the later write wins.

## 11. ACP permission policy

The ACP gate answers each `session/request_permission` from what the agent *reports*: the
tool call's `kind`, its `locations` and the counters of the turn. The policy is
`acp-policy.json` in the state directory (`nexus-gateway --setup` writes one whose only root
is the working directory; applying a preset rewrites its limits): `profile`, `root_set`,
`max_tool_calls_per_turn`, `max_execute_per_turn`. Without the file, `nexus-gateway acp`
uses `NEXUS_ACP_ROOTS` (`;` or `,` separated) or else the working directory.
`nexus-acp-proxy` does not read the file at all: it runs with no root, so it never allows a
`read`, `search` or write without asking (`think` is still allowed, and `delete`, sensitive
paths and the per-turn limits still refuse).

With the `developer` profile (the default):

| Request | Verdict | Rule |
|---|---|---|
| `read` / `search` naming files that are all inside a root | allow | `K3.allow_kind` |
| `read` / `search` with a file outside every root | ask | `P3.read_outside_roots` |
| `read` / `search` that names no file (no `locations`, an empty list, an entry without a `path`) | **ask** | `P4.locations_missing` |
| `think` (a file it names must be inside a root, as for `read`) | allow | `K3.allow_kind` |
| `edit` / `move` inside a root; otherwise (or without locations) | allow; ask | `K4.write_in_roots`; `P2.write_outside_roots` |
| `delete` | refuse | `K1.deny_kind` |
| `execute` (allowed by `operator`, refused by `observer`), `fetch`, `switch_mode`, `other` | ask | `K2.*` |
| any location that is sensitive (below), whatever the kind, profile or root | **refuse** | `P1.sensitive_path` |
| an otherwise allowed request with a symbolic link on the way into a root | **ask** | `P5.symlink_in_path` |
| more than `max_tool_calls_per_turn` tool calls in a turn (32 by default), or more than `max_execute_per_turn` `execute` calls (4), checked before everything above | refuse | `B1.budget_tool_calls`; `B2.budget_execute` |
| elicitation of a credential (below) | **refuse** | `E1.elicitation_deny` |

"Refuse" and "allow" mean the gate answers with the agent's own `reject_once` / `allow_once`
option. An agent that offers none leaves nothing to select, so the answer is **ask**
(`K1.no_reject_option`, `P1.no_reject_option`, `K3.no_allow_once_option`, and so on).

What changed (the receipts of earlier versions stay valid; they just name the rule that applied then):

- A `read` or `search` that did not say what it touched used to be allowed. An agent only had
  to leave `locations` out to skip both the roots and the sensitive-path check, so it is
  asked about now. If your agent never reports locations for searches and the prompts are
  too many, run it under the `observe` profile first and look at the receipts (`P4`) before
  deciding; the engine has no per-rule switch.
- Sensitive paths are matched on whole path segments, case-insensitively, after `.` and `..`
  are resolved, and ignoring what Windows ignores (`name.`, `name `, `name::$DATA`).
  Directories: `.ssh`, `.aws`, `.gnupg`, `.kube`, `.azure`, `.claude`, `.husky`,
  `.config/gcloud`, `.config/gh`, and `hooks`, `config` or `config.worktree` inside a `.git` directory. Files:
  `.npmrc`, `.yarnrc(.yml)`, `.pypirc`, `.netrc` (and `_netrc`), `.pgpass`, `.htpasswd`, `.git-credentials`,
  `.gitconfig`, `.dockercfg`, `.docker/config.json`, `.mcp.json`, `credentials(.json)`,
  `secrets.(json|yml|yaml)`, `id_rsa`, `id_dsa`, `id_ecdsa`, `id_ed25519`; any name starting
  `.env`, `settings.json` or `mcp.json`; and key files by extension (`pem`, `key`, `p12`,
  `pfx`, `jks`, `keystore`, `kdbx`, `ppk`). Before, only `.git/hooks/`, `.ssh/`, `.claude/`,
  `settings.json`, `mcp.json` and `.env*` were covered, so `.git/config` (which can name a
  program to run), `.aws/credentials`, `.npmrc` or a `.pem` inside a root were editable and
  readable without asking. Not covered: CI workflows, shell start-up files, and anything the
  list does not name; they are held to the roots like any other file.
- The engine is pure and reads paths lexically, so `/work/repo/docs/id_ed25519` is "inside"
  `/work/repo` even when `docs` is a link to `~/.ssh`. At the gate, an `Allow` whose location
  gets into a root through an existing symbolic link (or contains `..`, which means something
  else after a link) becomes an `Ask`. Links are not followed to see where they lead, so a
  link that stays inside the root is asked about too; a root that is itself a link is the
  operator's choice and is not. This can only make a verdict stricter. It cannot see a link
  made after the check and before the agent uses the path, hard links, or on Windows names that
  alias another path (8.3 short names).
- A form field is taken to ask for a credential by its name with case and separators ignored
  (`apiKey`, `api-key`, `API_KEY`, `privateKey`, `password`, `passphrase`, `secret`,
  `accessKey`, `credentials`, `authorization`, `bearer`, and any name ending in `token`; not
  `max_tokens`), or by the schema itself (`format: "password"`, `writeOnly: true`). Nested
  fields are read; a form nested more than 8 levels deep is refused. Before, only
  `password`, `secret`, `private_key` and `api_key` as written were seen, so `apiKey` and any
  `token` passed. A field's title, description and the message are the agent's own words and
  are not read (the same reason a tool call's title is not).

What no permission policy can do: the agent reports the `kind` and the paths, and then does
what it does. One that reports a harmless kind or path for something else is not stopped by
this. Run agents you do not trust in a sandbox (a container, a separate user, a read-only
mount); the gate is the audit trail and the guard against an agent that is honest but has been
led astray, for instance by a prompt injected in a file it read.
