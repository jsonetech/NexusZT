#!/usr/bin/env bash
# Rebuild the WebAssembly module of the Control Center from its Rust source.
#
# ui/wasm/nexus_context_wasm.wasm is built from crates/nexus-context-wasm (the TOON FormatArbiter
# of nexus-context behind a C ABI). It is a committed binary: the gateway embeds it
# (crates/nexus-gateway/src/routes/ui.rs) and serves it to the dashboard, which runs the
# conversion in the browser. Nothing rebuilds it by itself, so rebuild and commit it whenever
# nexus-context or nexus-context-wasm changes.
#
#   scripts/build-wasm.sh                 rebuild and replace ui/wasm/nexus_context_wasm.wasm
#   scripts/build-wasm.sh --out FILE      rebuild into FILE and leave the committed module alone
#   scripts/build-wasm.sh --check         rebuild and say whether the committed module is the same
#
# Needs the wasm target of the toolchain pinned in rust-toolchain.toml:
#   rustup target add wasm32-unknown-unknown
#
# Byte-for-byte identity with the committed file is not guaranteed: the compiler version and the
# absolute paths of the dependencies end up in the binary. A difference after you changed nothing
# means the committed module was built another way; a difference after you changed the source means
# you have to commit the new one. Either way `--check` only reports it (exit status 1).
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

target=wasm32-unknown-unknown
committed=ui/wasm/nexus_context_wasm.wasm
mode=replace
destination=$committed

usage() { sed -n '2,/^set -euo/p' "$0" | sed '$d' | sed 's/^# \{0,1\}//'; }

while [[ $# -gt 0 ]]; do
  case "$1" in
    --out)
      [[ $# -ge 2 ]] || { echo "error: --out needs a file name" >&2; exit 2; }
      mode=out
      destination=$2
      shift 2
      ;;
    --check) mode=check; shift ;;
    -h | --help) usage; exit 0 ;;
    *) echo "error: unknown argument: $1 (see --help)" >&2; exit 2 ;;
  esac
done

sha256() {
  if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1" | cut -d' ' -f1; else shasum -a 256 "$1" | cut -d' ' -f1; fi
}

# Without rustup (a distribution's toolchain, say) cargo itself reports a missing target.
if command -v rustup >/dev/null 2>&1 && ! rustup target list --installed 2>/dev/null | grep -qx "$target"; then
  echo "error: the Rust target $target is not installed; run: rustup target add $target" >&2
  exit 2
fi

cargo build --release --locked --target "$target" -p nexus-context-wasm
# Where cargo put it: honours CARGO_TARGET_DIR and `build.target-dir` in .cargo/config.toml.
target_dir=$(cargo metadata --format-version 1 --no-deps --locked | node -p 'JSON.parse(require("fs").readFileSync(0, "utf8")).target_directory')
built="$target_dir/$target/release/nexus_context_wasm.wasm"
[[ -f $built ]] || { echo "error: the build did not produce $built" >&2; exit 1; }

# The bridge loads the module with no imports and calls its exports by name.
node scripts/ci/check_wasm_abi.mjs "$built"

echo "built: $built ($(wc -c <"$built") bytes, sha256 $(sha256 "$built"))"

case $mode in
  check)
    if [[ ! -f $committed ]]; then
      echo "the committed module $committed does not exist" >&2
      exit 1
    fi
    if cmp -s "$built" "$committed"; then
      echo "ui/wasm is up to date: the committed module is what the source builds"
    else
      echo "the committed module differs from a fresh build:" >&2
      echo "  committed: $(wc -c <"$committed") bytes, sha256 $(sha256 "$committed")" >&2
      echo "  fresh:     $(wc -c <"$built") bytes, sha256 $(sha256 "$built")" >&2
      echo "run scripts/build-wasm.sh and commit the result if the source changed" >&2
      exit 1
    fi
    ;;
  *)
    mkdir -p "$(dirname "$destination")"
    cp "$built" "$destination"
    echo "wrote $destination"
    ;;
esac
