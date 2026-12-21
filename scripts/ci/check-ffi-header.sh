#!/usr/bin/env bash
# Fails when the hand-written C header drifts from the exported ABI.
#
# cbindgen regenerates the header from the Rust exports, but it cannot emit the
# NEXUS_ACP_ERR_* #define table (those macros are maintained by hand and pinned
# by nexus-acp-ffi's code-table test plus the header compile test). So this
# check compares only the function declarations: every function cbindgen
# generates must be declared in the committed header, and vice versa.
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$repo_root"

committed="crates/nexus-acp-ffi/include/nexus_acp.h"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

cbindgen --crate nexus-acp-ffi --output "$tmp/generated.h" >/dev/null

names() { grep -o 'nexus_acp_verify_[a-z_]*' "$1" | sort -u; }
names "$tmp/generated.h" > "$tmp/generated.names"
names "$committed" > "$tmp/committed.names"

if ! diff -u "$tmp/committed.names" "$tmp/generated.names"; then
    echo "FFI header drift: crates/nexus-acp-ffi/include/nexus_acp.h does not declare exactly the exported functions." >&2
    echo "Regenerate it with cbindgen, then re-add the NEXUS_ACP_ERR_* table by hand." >&2
    exit 1
fi

echo "FFI header matches the exported functions ($(wc -l < "$tmp/generated.names") declarations)."
