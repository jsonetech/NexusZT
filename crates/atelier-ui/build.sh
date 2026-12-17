#!/usr/bin/env bash
#
# Reproducible build of the Atelier browser bundle into `ui/atelier/`.
#
# The workspace release profile sets `strip = true`, which drops the
# `target_features` custom section from the wasm module. wasm-bindgen reads that
# section to know which Wasm features (e.g. reference types, multivalue) it may
# emit, so stripping it produces a warning and a conservative, possibly incorrect
# codegen. Overriding the profile for this build keeps the section intact while
# leaving the workspace profile untouched for native release binaries.
#
# Usage: ./build.sh [extra trunk build args]

set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")"

export CARGO_PROFILE_RELEASE_STRIP=false

exec trunk build --release "$@"
