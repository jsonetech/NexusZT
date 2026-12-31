#!/usr/bin/env sh
set -eu
echo "Running Harbor verification for swift-quorum (2c4a8f9)"
if [ ! -d "verifier/swift" ]; then
  echo "ERROR: verifier/swift directory missing" >&2
  exit 2
fi
cd verifier/swift && swift test --skip-update
