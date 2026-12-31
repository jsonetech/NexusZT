#!/usr/bin/env sh
set -eu
echo "Running Harbor verification for typescript-format (2c4a8f9)"
if [ ! -d "verifier/typescript" ]; then
  echo "ERROR: verifier/typescript directory missing" >&2
  exit 2
fi
cd verifier/typescript && npm test
