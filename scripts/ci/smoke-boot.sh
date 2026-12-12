#!/usr/bin/env bash
# Boot the gateway binary against every shipped config and check that it serves.
#
# This mirrors a first run on a clean machine: only the one required variable
# (NEXUS_ZT_TOKEN) is set, and HOME points at an empty directory, so the default
# ~/.nexus-zt/... data paths have to be created by the gateway itself. It fails
# if a shipped config cannot start, /health is not public, or a protected route
# answers without the token.
#
# Usage: scripts/ci/smoke-boot.sh [path/to/nexus-gateway]   (default: target/debug/nexus-gateway)
set -euo pipefail

bin="${1:-target/debug/nexus-gateway}"
port=3002 # every shipped config binds 127.0.0.1:3002
token="ci-smoke-token"
configs=(config/nexus-zt.toml config/nexus-zt-v5.toml)

if [[ ! -x "$bin" ]]; then
  echo "error: gateway binary not found or not executable: $bin" >&2
  exit 2
fi

workdir="$(mktemp -d)"
pid=""

stop_gateway() {
  if [[ -n "$pid" ]]; then
    kill "$pid" 2>/dev/null || true
    wait "$pid" 2>/dev/null || true
    pid=""
  fi
}

cleanup() {
  stop_gateway
  rm -rf "$workdir"
}
trap cleanup EXIT

# status <path> [bearer-token] -> prints the HTTP status ("000" if unreachable)
status() {
  local url="http://127.0.0.1:${port}$1"
  if [[ $# -ge 2 ]]; then
    curl -s -o /dev/null -w '%{http_code}' -H "Authorization: Bearer $2" "$url" || true
  else
    curl -s -o /dev/null -w '%{http_code}' "$url" || true
  fi
}

fail() {
  echo "error: $1" >&2
  if [[ -n "${log:-}" && -f "$log" ]]; then
    echo "--- gateway log ---" >&2
    cat "$log" >&2
  fi
  exit 1
}

for config in "${configs[@]}"; do
  name="$(basename "$config" .toml)"
  echo "== smoke boot: $config"
  home="$workdir/home-$name"
  log="$workdir/$name.log"
  mkdir -p "$home"

  env -i PATH="$PATH" HOME="$home" \
    NEXUS_ZT_CONFIG="$config" NEXUS_ZT_TOKEN="$token" RUST_LOG=info \
    "$bin" >"$log" 2>&1 &
  pid=$!

  ready=0
  for _ in $(seq 1 100); do
    kill -0 "$pid" 2>/dev/null || break # the process died: stop waiting
    if [[ "$(status /health)" == "200" ]]; then
      ready=1
      break
    fi
    sleep 0.3
  done
  [[ $ready -eq 1 ]] || fail "$config: the gateway did not answer /health with 200"

  [[ "$(status /admin/arbiter)" == "401" ]] ||
    fail "$config: a protected route answered without a token"
  [[ "$(status /admin/arbiter wrong-token)" == "401" ]] ||
    fail "$config: a protected route accepted a wrong token"
  [[ "$(status /admin/arbiter "$token")" == "200" ]] ||
    fail "$config: a protected route rejected the right token"

  stop_gateway
  echo "   ok"
done

echo "smoke boot OK (${#configs[@]} configs)"
